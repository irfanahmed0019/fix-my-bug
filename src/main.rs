use std::env;
use std::path::Path;
use std::process::Command;

fn main()
{
    let args : Vec<String> = env::args().collect();
    match args.get(1)
    {
        Some(value) => {
            println!("Source file : {}",value);
            let path = Path::new(value);
            if path.is_file()
            {
                match path.extension().and_then(|ext| ext.to_str())
                {
                    Some("c") => {
                        println!("Valid C file found");
                        //adding gcc {value} -o demo 
                        let output = Command::new("gcc").arg(value).arg("-o").arg("demo").output();
                        match output
                        {
                            Ok(result) =>
                            {
                                //Check whether it has no error
                                match result.status.success()
                                {
                                    true =>
                                    {
                                        println!("Compilation sucessfull");
                                        println!("Running program....\n");

                                        match Command::new("./demo").status()
                                        {
                                            Ok(status) =>
                                            {
                                                println!("\n\n{}",status);
                                            },

                                            Err(error) =>
                                            {
                                                println!("Execution failed :{}",error);
                                                return;
                                            },
                                        }

                                    },

                                    false => 
                                    {
                                        println!("Compilation failed");
                                        //convert the bytes into readable string error
                                        println!("{}",String::from_utf8_lossy(&result.stderr));
                                    },
                                }
                            },
                            Err(error) =>
                            {
                                println!("Failed to execute GCC : \n{}",error);
                            }
                        }
                    }
                    _ => {
                        println!("Unsupported file found");
                        return;
                    }
                } 
            }
            else
            {
                println!("Unable to locate that file {}",value);
                return;
            }
        }
        None => {
            println!("Error ! No argumnets recived ...");
            return;
        }
    }
   
    

}