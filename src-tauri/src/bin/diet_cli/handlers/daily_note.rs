use std::path::PathBuf;
use std::process::ExitCode;

use ai_diet_lib::commands::utils::{effective_today, parse_date};
use ai_diet_lib::services::diet;
use sea_orm::DatabaseConnection;

use crate::payload::{
    map_daily_note_row, print_success, print_success_no_data, DailyNoteCreateData,
    DailyNoteDeleteData,
};
use crate::types::DailyNoteCommand;

pub async fn handle(
    operation: DailyNoteCommand,
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    match operation {
        DailyNoteCommand::Get { date } => {
            let target_date = date.unwrap_or_else(|| effective_today().to_string());
            let parsed_date =
                parse_date(&target_date).map_err(|err| ("daily_note.get".to_string(), err))?;
            let note = diet::get_daily_note_by_date(db_conn, parsed_date)
                .await
                .map_err(|err| ("daily_note.get".to_string(), err))?;

            match note {
                Some(note) => Ok(print_success(
                    db_path,
                    "daily_note.get",
                    format!("date={}", target_date),
                    map_daily_note_row(note),
                )),
                None => Ok(print_success_no_data(
                    db_path,
                    "daily_note.get",
                    format!("date={}", target_date),
                )),
            }
        }
        DailyNoteCommand::Create { date, content } => {
            let target_date = date.unwrap_or_else(|| effective_today().to_string());
            let parsed_date =
                parse_date(&target_date).map_err(|err| ("daily_note.create".to_string(), err))?;
            let result = diet::upsert_daily_note(db_conn, parsed_date, content)
                .await
                .map_err(|err| ("daily_note.create".to_string(), err))?;

            Ok(print_success(
                db_path,
                "daily_note.create",
                format!("id={}", result.note.id),
                DailyNoteCreateData {
                    id: Some(result.note.id),
                    note_date: target_date,
                    overwrote_previous: result.overwrote_previous,
                    previous_content: result.previous_content,
                },
            ))
        }
        DailyNoteCommand::Delete { date } => {
            let target_date = date.unwrap_or_else(|| effective_today().to_string());
            let parsed_date =
                parse_date(&target_date).map_err(|err| ("daily_note.delete".to_string(), err))?;
            let deleted = diet::delete_daily_note_by_date(db_conn, parsed_date)
                .await
                .map_err(|err| ("daily_note.delete".to_string(), err))?;

            if !deleted {
                return Err((
                    "daily_note.delete".to_string(),
                    format!("not found: date={}", target_date),
                ));
            }

            Ok(print_success(
                db_path,
                "daily_note.delete",
                format!("date={}", target_date),
                DailyNoteDeleteData {
                    note_date: target_date,
                },
            ))
        }
    }
}
