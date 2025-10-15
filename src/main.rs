use std::env; 
use std::error::Error;
use std::fs; 
use std::process;
use minigrep::{search,search_case_insensitive};




fn main() {


    let config = Config::build(env::args()).unwrap_or_else(|err|{
        eprintln!("Problem parsing argumennts : {err}"); 
        process::exit(1)
    });

    println!("searching for {}", config.query); 
    println!("In file {}", config.file_path);

    if let Err(e) = run(config) {
        eprintln!("application error: {e}"); 
        process::exit(1);
    }

      
    // run(config).unwrap_or_else(|err|{
    //     println!("problem parsing : {err}"); 
    //     process::exit(1)
    // });



}



fn run(config: Config) -> Result<(), Box<dyn Error >> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)    
    };

    for line in results {
        println!("{line}"); 
    }

    Ok(())
}

pub struct  Config {
   pub query: String,
   pub file_path: String,
   pub ignore_case: bool,
    
}

impl Config {
   pub fn build(mut args: std::env::Args) -> Result<Config, &'static str> {
   
        args.next(); 

        let query = match args.next() {
            Some(arg) => arg, 
            None => return Err ("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg, 
            None => return  Err ("Didn't get a file name"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {query, file_path, ignore_case,})
    }
}


