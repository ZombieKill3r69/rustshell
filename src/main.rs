use std::{
    io::{Write, stdin, stdout},
    path::Path,
    process::{Command, exit,},
    str::SplitWhitespace,
};

fn main() {

    let working_dir = Path::new("/home/me/");

    loop {

        // Display prompt for use to input
        print!("{} ~> ", working_dir.to_string_lossy());
        stdout().flush().unwrap();

        // Get input from user
        let mut input: String = String::new();
        stdin().read_line(&mut input).unwrap();

        // Format the command from its arguments
        let mut parts: SplitWhitespace = input.trim().split_whitespace();
        let command: String = parts.next().unwrap().to_string();
        let args: SplitWhitespace = parts;

        // Exit the shell
        if command == "exit" {
            exit(0x0010)
        }

        // Run command and check for and handle errors
        let _child = match Command::new(command).args(args).spawn() {
            Ok(mut child) => child.wait().unwrap(),
            Err(err) => {
                eprintln!("Commad {} not found", err);
                continue;
            }
        };

    }
}
