use crate::builtin_commands::{BuiltinCommand, CommandArguments, echo::echo};

pub fn builtin_type(args: CommandArguments) {
    let command_input = args.first().cloned().unwrap_or_default();
    let command: BuiltinCommand = BuiltinCommand::from(command_input.clone());
    let mut messages = vec![];
    messages.push(command_input);

    if matches!(command, BuiltinCommand::NotFound(_)) {
        messages.push(": not found".to_owned());
    } else {
        messages.push(" is a shell builtin".to_owned());
    }
    let message = messages.join("");
    echo(&[message]);
}
