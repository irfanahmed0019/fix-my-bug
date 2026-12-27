use crate::{Mode, Options};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::DirBuilderExt,
    path::Path,
    process::{Command, Stdio},
};

pub fn finish(options: &Options, assembly: &str) -> io::Result<u8>
{
    let extension = if options.mode == Mode::Assembly
    {
        "s"
    }
    else
    {
        ""
    };
    let output = options
        .output
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(&options.file).with_extension(extension));
    let output = std::env::current_dir()?.join(output);
    let keep = options.mode != Mode::Run || options.output.is_some();
    if keep && output.try_exists()?
    {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "{} already exists. Use -o with a fresh name.",
                output.display()
            ),
        ));
    }
    if options.mode == Mode::Assembly && !options.gcc
    {
        fs::File::create_new(output)?.write_all(assembly.as_bytes())?;
        return Ok(0);
    }

    // Build beside the destination so we can publish without overwriting files.
    let folder = output.with_file_name(format!(".fmb-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&folder)?;
    let program = folder.join("program");
    let result = (||
    {
        if options.gcc
        {
            let mut cmd = gcc_command(&options.file)?;
            if options.mode == Mode::Assembly
            {
                cmd.arg("-S");
            }
            if !cmd.arg("-o").arg(&program).arg("-lm").status()?.success()
            {
                return Ok(1);
            }
        }
        else
        {
            build(assembly, &folder, &program)?;
        }
        if keep
        {
            fs::hard_link(&program, &output)?;
        }
        if options.mode == Mode::Run
        {
            return run_program(if keep { &output } else { &program },options.timeout);
        }
        println!("Built {}", output.display());
        Ok(0)
    })();
    let _ = fs::remove_dir_all(folder);
    result
}

fn run_program(program: &Path, seconds:Option<u32>) -> io::Result<u8>
{
    let status = match seconds {
        Some(n)=>Command::new("timeout").args(["--kill-after=1", &n.to_string()]).arg(program).status()?,
        None=>Command::new(program).status()?,
    };
    if seconds.is_some() && status.code()==Some(124) {eprintln!("FMB: time limit reached or program returned 124. Check loop conditions and input.");}
    Ok(status.code().unwrap_or(1) as u8)
}

fn assemble(command: &mut Command, assembly: &str) -> io::Result<()>
{
    let mut child = command.stdin(Stdio::piped()).spawn()?;
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("Assembler input unavailable"))?;
    let written = input.write_all(assembly.as_bytes());
    drop(input);
    if !child.wait()?.success()
    {
        return Err(io::Error::other(
            "Assembler failed. See the diagnostic above.",
        ));
    }
    written
}

fn build(assembly: &str, folder: &Path, program: &Path) -> io::Result<()>
{
    // Debian's startup objects call main and handle libc initialization.
    let startup = Path::new("/usr/lib/x86_64-linux-gnu/Scrt1.o");
    let loader = "/lib64/ld-linux-x86-64.so.2";
    if !startup.is_file() || !Path::new(loader).is_file()
    {
        return assemble(
            Command::new("cc")
                .args(["-x", "assembler", "-", "-o"])
                .arg(program),
            assembly,
        );
    }

    let object = folder.join("main.o");
    assemble(
        Command::new("as").args(["--64", "-o"]).arg(&object),
        assembly,
    )?;
    let status = Command::new("ld")
        .args([
            "-pie",
            "-z",
            "relro",
            "-z",
            "now",
            "--dynamic-linker",
            loader,
        ])
        .arg(startup)
        .arg(startup.with_file_name("crti.o"))
        .arg(object)
        .arg("-lc")
        .arg(startup.with_file_name("crtn.o"))
        .arg("-o")
        .arg(program)
        .status()?;
    if !status.success()
    {
        return Err(io::Error::other(
            "Linking failed. See the diagnostic above.",
        ));
    }
    Ok(())
}

// Use the installed GCC for its own C dialect and diagnostics.
fn gcc_command(file: &str) -> io::Result<Command>
{
    let mut cmd = Command::new("gcc");
    cmd.args([
        "-std=c17",
        "-Wall",
        "-Wextra",
        "-Wpedantic",
        "-Wshadow",
        "-Wconversion",
        "-Wformat=2",
    ])
    .arg(std::env::current_dir()?.join(file));
    Ok(cmd)
}

pub fn gcc_check(file: &str) -> io::Result<bool>
{
    Ok(gcc_command(file)?.arg("-fsyntax-only").status()?.success())
}
