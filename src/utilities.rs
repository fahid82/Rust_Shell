use crate::builtin_commands::BuiltinCommand;
#[allow(unused_imports)]
use crate::builtin_commands::echo::echo;
use anyhow::{Context, Result, bail};
use std::env::{self, split_paths};
use std::fmt::Display;
use std::io::{self, Write, stdin};
use std::path::PathBuf;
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

pub fn get_path() -> Result<Vec<PathBuf>> {
    let path: String = env::var("PATH").context("Getting PATH environment variable")?;
    let split_paths = split_paths(&path).map(|path| {
        if path.is_file() {
            bail!("PATH from env is a file")
        } else {
            Ok(path)
        }
    });

    split_paths.collect() 
}
