mod builtin_commands;
mod errors;
pub mod utilities;

#[allow(unused_imports)]
use std::io::{self, Write};

use anyhow::{Context, Result};

use crate::{
    builtin_commands::{BuiltinCommand, builtin_type::builtin_type, echo::echo},
    errors::CustomError,
    utilities::{get_command, print_error, print_prompt},
};

pub fn run() -> Result<()> {
    loop {
        print_prompt();
        let command = get_command().context("Getting command")?;

        match command {
            BuiltinCommand::Echo(args) => echo(&args),
            BuiltinCommand::Exit => break,
            BuiltinCommand::Type(args) => builtin_type(args),
            BuiltinCommand::NotFound(command) => print_error(CustomError::CommandNotFound(command)),
        }
    }
    Ok(())
}
