mod commands;
mod errors;
pub mod utilities;

#[allow(unused_imports)]
use std::io::{self, Write};

use anyhow::{Context, Result};

use crate::{
    commands::{Command, builtin_type::builtin_type, echo::echo},
    errors::CustomError,
    utilities::{get_command, print_error, print_prompt},
};

pub fn run() -> Result<()> {
    loop {
        print_prompt();
        let command = get_command().context("Getting command")?;

        match command {
            Command::Echo(args) => echo(&args),
            Command::Exit => break,
            Command::Type(args) => builtin_type(args),
            Command::NotFound(command) => print_error(CustomError::CommandNotFound(command)),
        }
    }
    Ok(())
}
