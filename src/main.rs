fn main() {
    loop {

        let mut input: String = String::new();

        std::io::stdin()
            .read_line(&mut input)
            .expect("Expected command, no command given");

        let command: String = input
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();

        let mut args = input.split_whitespace();
        let command: String = args.next().unwrap_or("").to_string();

        let output = std::process::Command::new(&command)
            .args(args)
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .unwrap();
    }
}
