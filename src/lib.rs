mod large;
mod backend;
mod compiler;
mod diagnostics;
mod lexer;
mod logic;
mod languages;
mod fast;

use diagnostics::{show_error, source_error};
use std::{env, fs, path::Path, process::ExitCode};

const HELP: &str = "fmb file.c compiles and runs the program. Use --build to save without running.\nUsage: fmb [--safe] [--gcc | --audit] [--count N] [--pass-mark N] [--build | --check | --tokens | --run | -S] file.c [-o output] [--loop-limit N] (default 1000000, 0 disables)";

#[derive(PartialEq)]
enum Mode
{
    Build,
    Run,
    Check,
    Tokens,
    Assembly,
}

struct Options
{
    limit: u32,
    explicit_limit: bool,
    timeout: Option<u32>,
    file: String,
    safe: bool,
    gcc: bool,
    audit: bool,
    fast: bool,
    count: Option<i32>,
    pass_mark: Option<i32>,
    mode: Mode,
    output: Option<String>,
}

pub fn entry() -> ExitCode
{
    match start()
    {
        Ok(code) => ExitCode::from(code),
        Err(()) => ExitCode::FAILURE,
    }
}

fn start() -> Result<u8, ()>
{
    if env::args().nth(1).as_deref()==Some("--native") { let a:Vec<_>=env::args().collect(); if a.len()!=5 || a[3]!="-o" { eprintln!("Try : fmb --native file.c -o app"); return Err(()) } languages::select(&a[2])?; return large::build(&a[2],&a[4]); }
    if env::args().any(|arg|arg=="--time")
    {
        use std::os::unix::process::CommandExt;
        let files: Vec<_> = env::args().skip(1).filter(|a|a!="--time").collect();
        if files.len()!=1 || files[0].starts_with('-')
        {
            return Err(show_error("Timer","Expected one file","Timing uses a fresh temporary build.","Try Fmbc --time demo.c or fmb-time --help."));
        }
        languages::select(&files[0])?;
        check_file(&files[0])?;
        let driver=env::current_exe().map_err(|_|show_error("Timer","Cannot locate FMB","The executable path is unavailable.","Try fmb-time."))?;
        let err=std::process::Command::new("python3").args(["-I","-c",include_str!("timer.py"),"--driver"]).arg(driver).arg(&files[0]).exec();
        return Err(show_error("Timer","Could not start Python",&err.to_string(),"Install python3."));
    }
    if env::args().nth(1).as_deref() == Some("--doctor") {return languages::doctor();}
    if env::args().nth(1).as_deref() == Some("--version")
    {
        println!("FMB {}", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    if env::args()
        .skip(1)
        .any(|arg| arg == "--help" || arg == "-h")
    {
        languages::help();
        return Ok(0);
    }

    // Check the input before doing any compiler work.
    let options = get_file()?;
    let file = &options.file;
    let command=languages::select(file)?;
    check_file(file)?;
    if options.fast {
        if command == "fmbc" || options.mode != Mode::Run || options.output.is_some()
            || options.safe || options.audit || options.timeout.is_some() || options.explicit_limit
            || options.count.is_some() || options.pass_mark.is_some() || options.gcc {
            return Err(show_error("Options","Use --fast with a plain non-C run",
                "Special checks, guards, timers and saved builds use the full driver.",
                "Remove --fast or use fmb --fast demo.py."));
        }
        if let Some(result) = fast::run(command, file) { return result; }
    }
    if command == "fmbp" && options.mode == Mode::Run && options.output.is_none()
        && !options.safe && !options.audit && !options.gcc && options.timeout.is_none()
        && !options.explicit_limit && options.count.is_none() && options.pass_mark.is_none() {
        return fast::python(file);
    }
    if command != "fmbc" { return languages::dispatch(command,&options); }
    check_extension(file)?;
    let source = read_source_file(file)?;

    if options.gcc || options.audit
    {
        if options.gcc && options.mode == Mode::Run
        {
            eprintln!("GCC mode runs without FMB loop and arithmetic guards.");
        }
        if options.audit || options.mode == Mode::Check
        {
            let status = backend::gcc_check(file).map_err(|e|
            {
                show_error(
                    "GCC",
                    "Check failed",
                    &e.to_string(),
                    "Install gcc and libc development headers.",
                )
            })?;
            if !status || options.gcc
            {
                return Ok(if status { 0 } else { 1 });
            }
        }
        if options.gcc
        {
            return finish(&options, "");
        }
    }

    // Every token borrows its text from the source file.
    let tokens = lexer::tokenizer(&source)
        .map_err(|(position, message)| source_error("Lexer", file, &source, position, &message))?;

    if options.mode == Mode::Tokens
    {
        lexer::show_tokens(&tokens);
        return Ok(0);
    }

    // The parser checks names and emits assembly as it reads statements.
    let (assembly, mut warnings) =
        compiler::compile(&tokens, file, &source, options.safe, options.limit).map_err(
            |(index, message)|
            {
                let mut position = tokens[index].as_ptr() as usize - source.as_ptr() as usize;
                if message.starts_with("Missing ';'") && index > 0
                {
                    let previous = tokens[index - 1];
                    position =
                        previous.as_ptr() as usize - source.as_ptr() as usize + previous.len();
                }
                source_error("Compiler", file, &source, position, &message)
            },
        )?;

    logic::analyze(&tokens, &options, &mut warnings);
    diagnostics::show_warnings(file, &source, &tokens, &warnings);
    if options.mode == Mode::Check
    {
        println!(
            "Checked {file} with {} warning(s) and no errors.",
            warnings.len()
        );
        return Ok(0);
    }

    finish(&options, &assembly)
}

fn finish(options: &Options, assembly: &str) -> Result<u8, ()>
{
    backend::finish(options, assembly).map_err(|error|
    {
        show_error("Build", "Could not finish the build", &error.to_string(),
        "Check the output path and permissions. Install build-essential if the system tools are missing.")
    })
}

fn get_file() -> Result<Options, ()>
{
    let mut args = env::args().skip(1);
    let mut file = None;
    let mut mode = None;
    let mut output = None;
    let mut safe = false;
    let mut gcc = false;
    let mut audit = false;
    let mut fast = false;
    let mut count = None;
    let mut pass_mark = None;
    let mut timeout=None;
    let mut limit_set = false;
    let mut limit = 1_000_000;
    while let Some(arg) = args.next()
    {
        match arg.as_str()
        {
            "--safe" => safe = true,
            "--gcc" => gcc = true,
            "--audit" => audit = true,
            "--fast" => fast = true,
            "--count" | "--pass-mark" =>
            {
                let n = args
                    .next()
                    .and_then(|x| x.parse::<i32>().ok())
                    .filter(|&x| x >= 0)
                    .ok_or_else(||
                    {
                        show_error(
                            "Options",
                            "Invalid number",
                            &arg,
                            "Use a nonnegative integer.",
                        )
                    })?;
                if arg == "--count"
                {
                    count = Some(n);
                }
                else
                {
                    pass_mark = Some(n);
                }
            }
            "--build" if mode.is_none() => mode = Some(Mode::Build),
            "--run" if mode.is_none() => mode = Some(Mode::Run),
            "--tokens" if mode.is_none() => mode = Some(Mode::Tokens),
            "--check" if mode.is_none() => mode = Some(Mode::Check),
            "-S" if mode.is_none() => mode = Some(Mode::Assembly),
            "--timeout" if timeout.is_none() =>
            {
                let secs=args.next().and_then(|value|value.parse::<u32>().ok()).filter(|n|*n>0)
                    .ok_or_else(||show_error("Options","Invalid timeout","Use a positive number of seconds.","Try --timeout 10."))?;
                timeout=Some(secs);
            }
            "--loop-limit" =>
            {
                limit_set = true;
                limit = args
                    .next()
                    .and_then(|n| n.parse::<u32>().ok())
                    .ok_or_else(||
                    {
                        show_error(
                            "Options",
                            "Invalid loop limit",
                            "Use a whole number from 0 to 4294967295.",
                            "Try --loop-limit 10000.",
                        )
                    })?;
            }
            "-o" if output.is_none() =>
            {
                output = Some(args.next().ok_or_else(||
                {
                    show_error(
                        "get_file",
                        "Missing output name",
                        "The -o flag needs a filename.",
                        "Try -o my_program.",
                    )
                })?);
            }
            _ if !arg.starts_with('-') && file.is_none() => file = Some(arg),
            _ =>
            {
                return Err(show_error(
                    "get_file",
                    "Unexpected argument",
                    &format!("I couldn't use '{arg}' here."),
                    HELP,
                ))
            }
        }
    }
    let file = file.ok_or_else(||
    {
        show_error(
            "get_file",
            "Missing source file",
            "FMB needs a source file to read.",
            "Use --help to see the supported commands.",
        )
    })?;
    let mode = mode.unwrap_or(if output.is_some()
    {
        Mode::Build
    }
    else
    {
        Mode::Run
    });
    if output.is_some() && matches!(mode, Mode::Check | Mode::Tokens)
    {
        return Err(show_error(
            "get_file",
            "Unused output name",
            "This mode only prints information.",
            "Remove -o and the output name.",
        ));
    }
    if (gcc
        && (safe
            || audit
            || limit_set
            || mode == Mode::Tokens
            || count.is_some()
            || pass_mark.is_some()))
        || (mode == Mode::Tokens && (audit || count.is_some() || pass_mark.is_some()))
    {
        return Err(show_error(
            "Options",
            "Incompatible modes",
            "Native analysis and guards require the FMB compiler.",
            HELP,
        ));
    }
    if timeout.is_some() && mode!=Mode::Run {
        return Err(show_error("Options","No program to time","--timeout applies to execution.","Use --run or omit --timeout."));
    }
    Ok(Options
    {
        explicit_limit:limit_set,timeout,
        safe,
        gcc,
        audit, fast,
        count,
        pass_mark,
        limit,
        file,
        mode,
        output,
    })
}

// Suggest only a single close match. Never run a guessed path.
fn nearby_file(path: &Path) -> Option<std::path::PathBuf>
{
    let name = path.file_name()?.to_str()?;
    let parent = path.parent()?;
    let local = parent.as_os_str().is_empty();
    let mut folders = vec![if local { Path::new(".") } else { parent }];
    if local
    {
        folders.push(Path::new("examples"));
    }
    let mut candidate = None;
    for folder in folders
    {
        let exact = folder.join(name);
        if exact.is_file()
        {
            return Some(exact);
        }
        if !name.is_ascii()
        {
            continue;
        }
        let Ok(entries) = fs::read_dir(folder) else
        {
            continue;
        };
        for entry in entries.flatten()
        {
            let other = entry.file_name();
            let Some(other) = other.to_str() else
            {
                continue;
            };
            if other.is_ascii()
                && Path::new(other).extension()==path.extension()
                && compiler::similar(name, other)
                && entry.path().is_file()
            {
                if candidate.is_some()
                {
                    return None;
                }
                candidate = Some(if folder == Path::new(".")
                {
                    other.into()
                }
                else
                {
                    entry.path()
                });
            }
        }
    }
    candidate
}

fn check_file(file: &str) -> Result<(), ()>
{
    if Path::new(file).is_file()
    {
        return Ok(());
    }
    let hint = match nearby_file(Path::new(file))
    {
        Some(path) => format!("Did you mean '{}'?", path.display()),
        None => String::from("Run ls to check the filename or enter its full path."),
    };
    Err(show_error(
        "check_file",
        "Source file unavailable",
        &format!("I couldn't find '{file}' as a regular file."),
        &hint,
    ))
}

fn check_extension(file: &str) -> Result<(), ()>
{
    if Path::new(file).extension().is_some_and(|ext| ext == "c")
    {
        return Ok(());
    }
    Err(show_error(
        "check_extension",
        "Unsupported file extension",
        &format!("'{file}' doesn't end in .c."),
        "Choose a C source file such as hello.c.",
    ))
}

fn read_source_file(file: &str) -> Result<String, ()>
{
    fs::read_to_string(file).map_err(|error|
    {
        show_error(
            "read_source_file",
            "Unable to read source",
            &format!("{file}: {error}"),
            "Check read permissions and save the file as UTF-8.",
        )
    })
}
