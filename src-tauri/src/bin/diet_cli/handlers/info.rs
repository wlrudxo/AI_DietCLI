use std::path::PathBuf;
use std::process::ExitCode;

use crate::payload::{print_success, InfoShowData};
use crate::types::InfoCommand;

pub async fn handle(
    operation: InfoCommand,
    db_path: &PathBuf,
    config_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    match operation {
        InfoCommand::Show => Ok(print_success(
            db_path,
            "info.show",
            "resolved paths".to_string(),
            InfoShowData {
                db_path: db_path.display().to_string(),
                config_path: config_path.display().to_string(),
            },
        )),
    }
}
