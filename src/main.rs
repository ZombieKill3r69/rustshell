use std::{
    env,
    fs,
    io::{Write, stdin, stdout},
    path::PathBuf,
    process::{Command, exit},
    str::SplitWhitespace,
};
use users::{get_user_by_uid, get_current_uid};

fn main() {

    // Init some variabled use in the programs
    let mut working_dir: PathBuf = PathBuf::from(env::var("HOME")
        .expect("HOME is not set"));
    let home_directory: String = env::var("HOME").unwrap().to_string();
    let hostname: String = hostname::get().unwrap().into_string().unwrap();
    let username = (get_user_by_uid(get_current_uid()).unwrap())
        .name()
        .to_string_lossy()
        .to_string();

    loop {

        // Convert working directory to string for display and formating
        let mut display_directory: String = (working_dir.to_string_lossy()).to_string();

        // If in home directory then replace /home/username with ~
        if display_directory.contains(&home_directory) {
            display_directory.drain(0..home_directory.len());
            display_directory = format!("~{display_directory}");
        }

        // Display prompt for use to input
        print!("{username}\x1b[32m@\x1b[0m{hostname}\n\x1b[32m{display_directory}\x1b[0m ~> ");
            stdout().flush().unwrap();

        // Get input from user
        let mut input: String = String::new();
        stdin().read_line(&mut input).unwrap();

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
                match arg {
                    ".." => {
                        working_dir.pop();
                    }
                    "." => {}
                    other => {
                        if other.contains('~') {
                            working_dir = PathBuf::from(env::var("HOME")
                                .expect("HOME is not set"));
                        } else if fs::exists(other).unwrap() {
                            working_dir.push(other);
                        } else {
                            println!("No directory found called: '{other}'");
                        }
                    }
                }

                if let Err(error) = std::env::set_current_dir(&working_dir) {
                    eprintln!("cd: {error}");
                }
            }
            // Dont handle as normal command after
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
