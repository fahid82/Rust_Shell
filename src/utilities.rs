use crate::builtin_commands::BuiltinCommand;
use anyhow::{Context, Result};
use std::fmt::Display;
use std::io::{self, Write, stdin};
pub use std::process::exit;

pub fn get_user_input() -> Result<String> {
    let mut user_input: String = String::new();
    stdin()
        .read_line(&mut user_input)
        .context("Reading user input")?;
    Ok(user_input.trim().to_owned())
}

pub fn print_error(message: impl Display) {
    eprintln!("{message}");
}

pub fn print_prompt() {
    print!("$ ");
    io::stdout().flush().unwrap();
}

pub fn get_command() -> Result<BuiltinCommand> {
    let user_input = get_user_input()?;
    let mut parts = user_input.split_whitespace();
    let command_input = parts.next().unwrap_or("").to_owned();
    let args = parts.map(ToOwned::to_owned).collect::<Vec<String>>();
    let command = BuiltinCommand::from((command_input, args));
    Ok(command)
}
