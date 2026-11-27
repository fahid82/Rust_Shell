use crate::builtin_commands::{BuiltinCommand, CommandArguments, echo::echo};
use anyhow::Context;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

pub fn builtin_type(args: CommandArguments, paths: &[PathBuf]) {
    let type_input = args.first().cloned().unwrap_or_default();
    let builtin_command = BuiltinCommand::from(type_input.clone());
    let mut messages: Vec<String> = vec![];
    messages.push(type_input.clone());

    if matches!(builtin_command, BuiltinCommand::NotFound(_)) {
        // search paths to see if its an executable
        for path in paths {
            let Ok(dir_entries) = std::fs::read_dir(path).context("Getting dir entries") else {
                continue;
            };

            for dir_entry in dir_entries {
                let Ok(dir_entry) = dir_entry else {
                    continue;
                };

                if dir_entry.file_name().to_str().unwrap_or_default() != type_input {
                    continue;
                }

                let Ok(meta_data) = dir_entry.metadata() else {
                    continue;
                };

                let mode = meta_data.permissions().mode();
                let user_exec = mode & 0o100 != 0;
                let group_exec = mode & 0o010 != 0;
                let other_exec = mode & 0o001 != 0;

                if !user_exec && !group_exec && !other_exec {
                    continue;
                }

                let path_buf = dir_entry.path();
                let path = path_buf
                    .into_os_string()
                    .into_string()
                    .unwrap_or("Invalid path".to_string());
                messages.push(" is ".to_string());
                messages.push(path);
                break;
            }
            if messages.len() > 1 {
                break;
            }
        }
    } else {
        messages.push(" is a shell builtin".to_string());
    }

    if messages.len() == 1 {
        messages.push(" not found".to_string());
    }

    let message = messages.join("");
    echo(&[message]);
}
