pub mod builtin_type;
pub mod echo;

pub type CommandArguments = Vec<String>;

pub enum BuiltinCommand {
    Exit,
    NotFound(String),
    Echo(CommandArguments),
    Type(CommandArguments),
}

// Primary conversion: maps a command string + arguments into the appropriate variant
impl From<(String, CommandArguments)> for BuiltinCommand {
    fn from((command, arguments): (String, CommandArguments)) -> Self {
        match command.as_str() {
            "echo" => Self::Echo(arguments),
            "exit" => Self::Exit,
            "type" => Self::Type(arguments),
            _ => Self::NotFound(command),
        }
    }
}

// Convenience conversion: allows converting a bare command string with no arguments
impl From<String> for BuiltinCommand {
    fn from(command: String) -> Self {
        Self::from((command, vec![]))
    }
}
