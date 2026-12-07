use std::{
    env,
    io::{Write, stdin, stdout},
    path::PathBuf,
    process::{Command, exit},
    str::SplitWhitespace,
};

struct ClientInfo {
    home_dir:   String,
    hostname:   String,
    username:   String,
}

fn main() {

    // Init some variabled use in the programs
    let mut working_dir: PathBuf = PathBuf::from(env::var("HOME")
        .expect("HOME is not set"));
    let client_info = ClientInfo {
        home_dir: env::var("HOME").unwrap().to_string(),
        hostname: hostname::get().unwrap().into_string().unwrap().to_string(),
        username: users::get_current_username().unwrap().into_string().unwrap(),
    };

    loop {

        // Convert working directory to string for display and formating
        let mut display_directory: String = (working_dir.to_string_lossy()).to_string();

        // If in home directory then replace /home/username with ~
        if display_directory.contains(&client_info.home_dir) {
            display_directory.drain(0..client_info.home_dir.len());
            display_directory = format!("~{display_directory}");
        }

        // Display prompt for use to input
        print!("{0}\x1b[32m@\x1b[0m{1}\n\x1b[32m{2}\x1b[0m ~> ",
            client_info.username,
            client_info.hostname,
            display_directory);

        // Clear input or something like that
        stdout().flush().unwrap();

        // Get input from user
        let mut input: String = String::new();
        stdin().read_line(&mut input).unwrap();

        // If no command is given then skip
        if input == "\n" { continue; }

        // Format the command from its arguments
        let mut parts: SplitWhitespace = input.trim().split_whitespace();
        let command: String = parts.next().unwrap().to_string();
        let mut args: SplitWhitespace = parts;

        // Exit the shell
        if command == "exit" {
            exit(0x0010)
        }

        // Dont allow the use to run commands as root
        if command == "sudo" || command == "su" {
            println!("Do not run commands as root as there is high risk of unexpected beavior");
            continue;
        }

        // Change the current working directory
        if command == "cd" {
            if let Some(arg) = args.next() {
                let target = match arg {
                    "~" => PathBuf::from(&client_info.home_dir),
                    _ if arg.starts_with("~/") => {
                        PathBuf::from(&client_info.home_dir).join(&arg[2..])
                    }
                    _ => {
                        let path = PathBuf::from(arg);
                        if path.is_absolute() {
                            path
                        } else {
                            working_dir.join(path)
                        }
                    }
                };

                if target.is_dir() {
                    working_dir = target;
                    if let Err(error) = std::env::set_current_dir(&working_dir) {
                        eprintln!("cd: {error}");
                    }
                } else {
                    eprintln!("cd: no such directory: {arg}");
                }
            }
            continue;
        }

        // Run command and check for and handle errors
        match Command::new(&command)
            .current_dir(&working_dir)
            .args(args)
            .spawn()
        {
            Ok(mut child) => child.wait().unwrap(),
            Err(_) => {
                eprintln!("Commad '{}' not found", &command);
                continue;
            }
        };
    }
}

