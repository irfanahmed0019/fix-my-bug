//! Optional, per-user cache for trusted single-file exercises.
//! Only the analysis and build are reused. Every call starts a new program.
use crate::show_error;
use std::{
    collections::hash_map::DefaultHasher,
    env, fs,
    ffi::OsStr,
    hash::{Hash, Hasher},
    io::{self, Read, Write},
    os::unix::{ffi::OsStrExt, fs::{DirBuilderExt, MetadataExt}, process::ExitStatusExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn driver(tool: &str, mode: &str, file: &str) -> Command {
    let mut cmd = Command::new("python3");
    cmd.args(["-I", "-S", "-B", "-c", include_str!("runner.py"), tool, mode, file]);
    cmd
}

fn private_dir(path: &Path, uid: u32) -> Option<()> {
    let _ = fs::DirBuilder::new().mode(0o700).create(path);
    let meta = fs::symlink_metadata(path).ok()?;
    (meta.is_dir() && meta.uid() == uid && meta.mode() & 0o077 == 0).then_some(())
}

fn stamp(path: &Path, hash: &mut DefaultHasher) -> Option<()> {
    let meta = fs::metadata(path).ok()?;
    (meta.dev(),meta.ino(),meta.len(),meta.ctime(),meta.ctime_nsec()).hash(hash);
    Some(())
}

fn key(tool: &str, file: &str) -> Option<u64> {
    let mut hash = DefaultHasher::new();
    env::current_dir().ok()?.hash(&mut hash);
    stamp(&env::current_exe().ok()?, &mut hash)?;
    (file, tool).hash(&mut hash);
    stamp(Path::new(file), &mut hash)?;
    fs::read(file).ok()?.hash(&mut hash);
    // Do not persist environment values. Ignore shell bookkeeping that
    // changes on every invocation.
    let mut vars: Vec<_> = env::vars_os().filter(|(k,_)| k != "_" && k != "SHLVL").collect();
    vars.sort();
    vars.retain(|(k,_)| k!="FMB_CACHE_TRACE");
    vars.hash(&mut hash);
    let path = env::var_os("PATH")?;
    for name in match tool {
        "fmbr" => &["rustc","cc","ld","python3"][..],
        "fmbcpp" => &["g++","as","ld","python3"],
        "fmbj" => &["java","javac","python3"],
        _ => &["python3"],
    } {
        if let Some(p) = env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file()) {
            stamp(&p,&mut hash)?;
        }
    }
    Some(hash.finish())
}

fn fingerprint(dir: &Path, tool: &str) -> Option<String> {
    let mut hash = DefaultHasher::new();
    if matches!(tool, "fmbr" | "fmbcpp") {
        let deps = fs::read(dir.join("inputs")).ok()?;
        for name in deps.split(|&b| b == 0) {
            stamp(Path::new(OsStr::from_bytes(name)), &mut hash)?;
        }
    }
    if tool != "fmbp" {
        let path = dir.join("program");
        let meta = fs::symlink_metadata(&path).ok()?;
        if !meta.is_file() { return None; }
        stamp(&path,&mut hash)?;
    }
    Some(hash.finish().to_string())
}

fn trace(s: &str) {
    if env::var_os("FMB_CACHE_TRACE").is_some() { eprintln!("FMB cache: {s}"); }
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

// Bound cache growth on frequently edited exercises. Never remove the
// staging directories of another invocation.
fn prune(root: &Path, keep: &Path) {
    let Ok(entries) = fs::read_dir(root) else { return; };
    let mut builds = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let bytes = name.as_bytes();
        if bytes.len()!=16 || !bytes.iter().all(u8::is_ascii_hexdigit) || entry.path()==keep {
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() { builds.push((meta.mtime(),entry.path())); }
        }
    }
    builds.sort_unstable();
    let excess = builds.len().saturating_sub(31);
    for (_,path) in builds.into_iter().take(excess) { let _ = fs::remove_dir_all(path); }
}

pub fn python(file: &str) -> Result<u8, ()> {
    // Check the AST once, then launch the source directly. No temporary
    // bytecode or per-run Python driver thread is needed.
    let status = driver("fmbp","prime",file).status().map_err(|err|
        show_error("Python","Cannot run the analyzer",&err.to_string(),"Install Python 3.10 or newer."))?;
    if !status.success() { return Ok(status.code().unwrap_or(1) as u8); }
    execute("fmbp",file,Path::new("."))
}

pub fn run(tool: &str, file: &str) -> Option<Result<u8, ()>> {
    let uid = fs::metadata("/proc/self").ok()?.uid();
    let root = PathBuf::from(format!("/tmp/fmb-{uid}-{}", env!("CARGO_PKG_VERSION")));
    private_dir(&root,uid)?;
    let id = key(tool,file)?;
    let dir = root.join(format!("{id:016x}"));
    if let Some(actual) = fingerprint(&dir,tool) {
        if fs::read_to_string(dir.join("stamp")).ok().as_ref() == Some(&actual) {
            if let Ok(warnings) = fs::read(dir.join("warnings")) {
                trace("hit");
                let _ = io::stderr().write_all(&warnings);
                return Some(execute(tool,file,&dir));
            }
        }
    }
    trace("miss");
    let tmp = root.join(format!("build-{}",std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&tmp).ok()?;
    let work = Scratch(tmp);
    let output = driver(tool,"prime",file)
        .arg(format!("--output={}",work.0.display())).output().ok()?;
    let _ = io::stderr().write_all(&output.stderr);
    if !output.status.success() {
        return Some(Ok(output.status.code().unwrap_or(1) as u8));
    }
    // An edit during compilation must never populate the previous key.
    if key(tool,file)? != id { return None; }
    let mut target = &work.0;
    if let Some(value) = fingerprint(&work.0,tool) {
        let saved = fs::write(work.0.join("warnings"),output.stderr)
            .and_then(|_|fs::write(work.0.join("stamp"),value));
        if saved.is_ok() {
            // A private staging directory prevents partially written hits.
            if dir.exists() && fingerprint(&dir,tool).as_ref() != fs::read_to_string(dir.join("stamp")).ok().as_ref() {
                let _ = fs::remove_dir_all(&dir);
            }
            if fs::rename(&work.0,&dir).is_ok() {
                target = &dir;
                prune(&root, &dir);
            }
        }
    }
    Some(execute(tool,file,target))
}

fn execute(tool: &str, file: &str, dir: &Path) -> Result<u8, ()> {
    let artifact = dir.join("program");
    let mut cmd = match tool {
        "fmbp" => {
            let mut p = Command::new("python3");
            p.args(["-B","--"]).arg(file);
            p
        }
        "fmbj" => {
            let mut p = Command::new("java");
            p.arg("-jar").arg(artifact);
            p
        }
        _ => Command::new(artifact),
    };
    let fail = |err: io::Error| show_error("Run","Unable to run program",&err.to_string(),"Retry without --fast.");
    let mut proc = cmd.stderr(Stdio::piped()).spawn().map_err(fail)?;
    // Drain stderr concurrently. Waiting on the child must not depend on
    // descendants closing inherited file descriptors.
    let mut pipe = proc.stderr.take().unwrap();
    let (tx,rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut tail = Vec::new();
        let mut block = [0u8;4096];
        loop {
            match pipe.read(&mut block) {
                Ok(0) => break,
                Ok(n) => {
                    let _ = io::stderr().write_all(&block[..n]);
                    tail.extend_from_slice(&block[..n]);
                    if tail.len()>32768 { tail.drain(..tail.len()-32768); }
                }
                Err(e) if e.kind()==io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        let _ = tx.send(tail);
    });
    let status = proc.wait().map_err(fail)?;
    let code = status.code().unwrap_or_else(||128+status.signal().unwrap_or(1));
    let tail = rx.recv_timeout(std::time::Duration::from_secs(1)).unwrap_or_default();
    if code != 0 && !tail.is_empty() {
        if let Ok(mut report) = driver(tool,"runtime",file).arg(format!("--status={code}"))
            .stdin(Stdio::piped()).spawn() {
            if let Some(mut input) = report.stdin.take() { let _ = input.write_all(&tail); }
            let _ = report.wait();
        }
    }
    Ok(code as u8)
}
