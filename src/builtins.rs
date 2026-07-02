use std::env;

pub fn run_builtin(argv: &Vec<String>) -> bool {

    if argv.is_empty() {
        return true;
    }

    match argv[0].as_str() {

        "pwd" => {

            match env::current_dir() {

                Ok(path) => println!("{}", path.display()),

                Err(e) => println!("{}", e),
            }

            true
        }

        "cd" => {

            if argv.len() < 2 {
                println!("missing directory");
                return true;
            }

            if let Err(e) = env::set_current_dir(&argv[1]) {
                println!("{}", e);
            }

            true
        }

        "exit" => {
            std::process::exit(0);
        }

        _ => false,
    }
}