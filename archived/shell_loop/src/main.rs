/*
    shell loop

    Runs a simple shell-like loop and interface
    that can run some commands
*/
use std::io::{self, Write};
use std::process::Command;

fn main() {
    loop {
        // Print the prompt and flush stdout so it displays immediately
        print!("rust shell$ ");
        io::stdout().flush().unwrap();

        // Read user input
        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break; // Exit on Ctrl + D (EOF)
        }

        // filter input
        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "exit" {
            break;
        }

        // tokenize the input into command and args
        let mut parts = trimmed.split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;

        // execute the command in a new thread
        match Command::new(command).args(args).spawn() {
            Ok(mut child) => {
                child.wait().unwrap();
            }
            Err(e) => eprintln!("Error executing command: {}", e),
        }
    }
}
