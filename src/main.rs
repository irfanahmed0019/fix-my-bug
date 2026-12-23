use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use std::fs;

fn main() 
{
    //get file
    let file = match get_file()
    {
        Some(value) => value,
        None => return,
    };

    //check file
    if !check_file(&file)
    {
        return;
    }

    //check extension (c)
    if !check_extension(&file)
    {
        return;
    }
    
    //read source file
    let source_file = match read_source_file(&file)
    {
        Some(value) => value,
        None => return,
    };

    //source file has the complete code
    
    //compile using gcc
    if !compile_and_run(&file)
    {
        return;
    }
    
}

//show error
fn show_error(module :&str,message :&str,explanantion :&str)
{
    // let mut var = String::new();
    // print!("\nAn Error Happened!!\nWanna See Error ?(y/n) : ");
    // io::stdout().flush().unwrap();
    // io::stdin().read_line(&mut var).unwrap();

    // match var.trim()
    // {
    //     "y" | "Y" => 
    //     {
    //         println!("\nModule      : {}",module);
    //         println!("Message     : {}",message);
    //         println!("Explanation : {}\n",explanantion);
    //     },
    //     "n" | "N" => return,
    //     _ => println!("Invalid option"),
    // }
    println!("\nModule      : {}",module);
    println!("Message     : {}",message);
    println!("Explanation : {}\n",explanantion);
}

//get file
fn get_file() ->Option<String>
{
    let args: Vec<String> = env::args().collect();
    
    match args.get(1).ok_or("
    Module: get_argument
    Reason: Missing source file argument.
    Usage: fmb hello.c")
    {
        Ok(value) =>
        {
            println!("\nSource file : {}",value);
            return Some(value.clone())
        },
        Err(_) =>
        {
            show_error("get_file","No file detected","No valid file detected try (cargo run filename.c)");
            return None;

        },
    }
}

//check file
fn check_file(value :&str) -> bool
{
    let path = Path::new(value);
    if path.is_file()
    {
        
        true
    }
    else
    {
        show_error("check_file","No source file provided", "Please provide a C source file.");
        false
    }

}

//check extension
fn check_extension(value :&str) -> bool
{
    let path = Path::new(value);
    match path.extension().and_then(|ext| ext.to_str() )
    {
        Some("c") => true,
        _ =>
        {
            show_error("check_extension","Unsupported extension","Please provide a valid C source file eg:demo.c");
            false
        },
    }
}


fn read_source_file(value: &str) -> Option<String>
{
    match fs::read_to_string(value)
    {
        Ok(source) => Some(source),

        Err(error) =>
        {
            show_error(
                "read_source_file",
                "Unable to read the file",
                &error.to_string()
            );

            None
        },
    }
}

fn compile_and_run(value: &str) -> bool
{
    let name = match Path::new(value).file_stem()
    {
        Some(name) => name,
        None => return false,
    };

    let executable = Path::new(".").join(name);

    // Compile
    let output = Command::new("gcc")
        .arg(value)
        .arg("-o")
        .arg(&executable)
        .output();

    match output
    {
        Ok(result) =>
        {
            if !result.status.success()
            {
                show_error(
                    "compile_and_run",
                    "Compilation failed",
                    &String::from_utf8_lossy(&result.stderr)
                );

                return false;
            }
        },

        Err(error) =>
        {
            show_error(
                "compile_and_run",
                "Unable to start GCC",
                &error.to_string()
            );

            return false;
        },
    }

    // Execute
    match Command::new(&executable).status()
    {
        Ok(status) => status.success(),

        Err(error) =>
        {
            show_error(
                "compile_and_run",
                "Execution failed",
                &error.to_string()
            );

            false
        },
    }
}
