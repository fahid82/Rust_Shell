use crate::builtin_commands::{BuiltinCommand, CommandArguments, echo::echo};
use crate::utilities::find_file;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

pub fn builtin_type(args: CommandArguments, paths: &[PathBuf]) {
    let type_input = args.first().cloned().unwrap_or_default();
    let builtin_command = BuiltinCommand::from(type_input.clone());
    let mut messages: Vec<String> = vec![];
    messages.push(type_input.clone());

    if matches!(builtin_command, BuiltinCommand::NotFound(_)) {
        // search paths to see if its an executable
        if let Some(dir_entry) = find_file(&type_input, paths) {
            let Ok(meta_data) = dir_entry.metadata() else {
                echo(&["Error", "couldnt read file metadata"]);
                return;
            };
            let mode = meta_data.permissions().mode();
            let user_exec = mode & 0o100 != 0;
            let group_exec = mode & 0o010 != 0;
            let other_exec = mode & 0o001 != 0;

            if user_exec && group_exec && other_exec {
                let path_buf = dir_entry.path();
                let path = path_buf
                    .into_os_string()
                    .into_string()
                    .unwrap_or("Invalid path".to_string());
                messages.push(" is ".to_string());
                messages.push(path);
            }
        } else {
            messages.push(": not found".to_owned());
        };
    } else {
        messages.push(" is a shell builtin".to_string());
    }

    let message = messages.join("");
    echo(&[message]);
}
