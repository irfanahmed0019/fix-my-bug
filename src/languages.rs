// All launchers share this entry point. The C compiler remains entirely native.
use crate::{show_error, Mode, Options};
use std::{env, os::unix::process::CommandExt, path::Path, process::Command};

const TOOLS: &[(&str, &str, &str)] = &[
    ("fmbc", "c", "C"),
    ("fmbp", "py", "Python"),
    ("fmbr", "rs", "Rust"),
    ("fmbj", "java", "Java"),
    ("fmbcpp", "cpp", "C++"),
];

pub fn help() {
    println!("FMB {}  |  FixMyBug\n", env!("CARGO_PKG_VERSION"));
    for &(cmd, ext, lang) in TOOLS {
        let example = if ext == "java" { "Demo" } else { "demo" };
        println!("  {cmd:<8} examples/{example}.{ext:<6} {lang}");
    }
    println!(
        "
fmb selects by extension. A filename alone builds and runs a trusted program.
  --fast        Reuse checked single-file builds (Python, Rust, Java, C++)
  --time        Live build and execution timer for a noninteractive program
  --check       Analyze without starting the program
  --tokens      Show learning tokens
  --build       Save a binary, .pyc or runnable .jar
  --run         Run (also save when combined with -o)
  -o PATH       Save without running unless --run is given
  -S            Save assembly or a bytecode listing
  --safe        Enable language-specific protections
  --audit       Enable extra language checks
  --loop-limit N   Guard supported loops (0 disables)
  --timeout N      Limit the run to N seconds
  --count N        Expected number of iterations
  --pass-mark N    Inclusive passing score for learning hints
  --gcc            C only, bypass native guards
  --doctor         Check installed toolchains
  --version        Show FMB version
See README.md for the exact rules and limitations of each backend."
    );
}

pub fn select(file: &str) -> Result<&'static str, ()> {
    let arg = env::args().next().unwrap_or_default();
    let invoked = Path::new(&arg)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("fmb")
        .to_ascii_lowercase();
    let ext = Path::new(file)
        .extension()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let normalized = match ext {
        "cc" | "cxx" | "C" => "cpp",
        _ => ext,
    };
    let Some(&(cmd, _, lang)) = TOOLS
        .iter()
        .find(|(_, extension, _)| *extension == normalized)
    else {
        return Err(show_error(
            "Input",
            "Unsupported source type",
            file,
            "Use .c, .py, .rs, .java, .cpp, .cc or .cxx.",
        ));
    };
    if invoked != "fmb" && invoked != cmd {
        return Err(show_error(
            "Input",
            "Wrong language command",
            &format!("This file contains {lang} code."),
            &format!("Try {cmd} {file}"),
        ));
    }
    Ok(cmd)
}

pub fn dispatch(command: &str, options: &Options) -> Result<u8, ()> {
    if options.gcc {
        return Err(show_error(
            "Options",
            "--gcc is a C option",
            "Other commands already use the matching toolchain.",
            "Remove --gcc.",
        ));
    }
    let mode = match options.mode {
        Mode::Run => "run",
        Mode::Check => "check",
        Mode::Assembly => "listing",
        Mode::Build => "build",
        Mode::Tokens => "tokens",
    };
    // Isolated mode keeps modules next to an input file from shadowing
    // the driver's standard library. The user's process gets normal stdin.
    let mut driver = Command::new("python3");
    driver.args([
        "-I",
        "-S",
        "-B",
        "-c",
        include_str!("runner.py"),
        command,
        mode,
        &options.file,
    ]);
    if let Some(output) = &options.output {
        driver.arg(format!("--output={output}"));
    }
    if options.audit {
        driver.arg("--audit");
    }
    if options.safe {
        driver.arg("--safe");
    }
    if options.explicit_limit {
        driver.arg(format!("--limit={}", options.limit));
    }
    if let Some(v) = options.timeout {
        driver.arg(format!("--timeout={v}"));
    }
    if let Some(v) = options.count {
        driver.arg(format!("--count={v}"));
    }
    if let Some(v) = options.pass_mark {
        driver.arg(format!("--pass={v}"));
    }
    let err = driver.exec();
    Err(show_error(
        "Driver",
        "Cannot start Python 3",
        &err.to_string(),
        "Install python3 (3.10 or later).",
    ))
}

pub fn doctor() -> Result<u8, ()> {
    println!("FMB {}  |  toolchain check", env!("CARGO_PKG_VERSION"));
    let mut ready = true;
    for (name, arguments, alternative, package) in [
        ("as", &["--version"][..], "", "binutils"),
        ("ld", &["--version"][..], "", "binutils"),
        ("gcc", &["--version"][..], "", "build-essential"),
        ("g++", &["--version"][..], "", "build-essential"),
        (
            "python3",
            &[
                "-I",
                "-c",
                "import sys;print(sys.version.split()[0]);sys.exit(sys.version_info<(3,10))",
            ][..],
            "",
            "python3 (>=3.10)",
        ),
        ("rustc", &["--version"][..], "", "rustc"),
        ("java", &["-version"][..], "", "default-jdk-headless"),
        (
            "javac",
            &["-version"][..],
            "jdk.compiler/com.sun.tools.javac.Main",
            "default-jdk-headless",
        ),
        (
            "javap",
            &["-version"][..],
            "jdk.jdeps/com.sun.tools.javap.Main",
            "default-jdk-headless",
        ),
        ("timeout", &["--version"][..], "", "coreutils"),
    ] {
        let mut result = Command::new(name).args(arguments).output();
        if result.is_err() && !alternative.is_empty() {
            result = Command::new("java")
                .args(["-m", alternative, "-version"])
                .output();
        }
        match result {
            Ok(out) if out.status.success() => {
                let text = String::from_utf8_lossy(if out.stdout.is_empty() {
                    &out.stderr
                } else {
                    &out.stdout
                });
                println!("  OK  {name:<9} {}", text.lines().next().unwrap_or(""));
            }
            _ => {
                ready = false;
                println!("  --  {name:<9} Check PATH or install {package}.");
            }
        }
    }
    Ok(if ready { 0 } else { 1 })
}
