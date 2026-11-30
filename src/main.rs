use std::{
    io::{Write, stdin, stdout}, process::{
        Command,
        exit,
    }, str::SplitWhitespace,
};

fn main() {

    loop {

        // Display prompt for use to input
        print!("> ");
        stdout().flush().unwrap();

        let mut input: String = String::new();
        stdin().read_line(&mut input).unwrap();

        let mut parts: SplitWhitespace = input.trim().split_whitespace();
        let command: String = parts.next().unwrap().to_string();
        let args: SplitWhitespace = parts;

        if command == "exit" {
            exit(0x0010)
        }

        let mut child = Command::new(command)
            .args(args)
            .spawn()
            .unwrap();

        child.wait().unwrap();
    }
}
