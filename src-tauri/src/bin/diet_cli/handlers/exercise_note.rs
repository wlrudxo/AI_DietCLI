use std::path::PathBuf;
use std::process::ExitCode;

use ai_diet_lib::commands::utils::{effective_today, parse_date};
use ai_diet_lib::services::diet;
use sea_orm::DatabaseConnection;

use crate::payload::{
    map_exercise_note_row, print_success, print_success_no_data, ExerciseNoteCreateData,
    ExerciseNoteDeleteData,
};
use crate::types::ExerciseNoteCommand;

pub async fn handle(
    operation: ExerciseNoteCommand,
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    match operation {
        ExerciseNoteCommand::Get { date } => {
            let target_date = date.unwrap_or_else(|| effective_today().to_string());
            let parsed_date =
                parse_date(&target_date).map_err(|err| ("exercise_note.get".to_string(), err))?;
            let note = diet::get_exercise_note_by_date(db_conn, parsed_date)
                .await
                .map_err(|err| ("exercise_note.get".to_string(), err))?;

            match note {
                Some(note) => Ok(print_success(
                    db_path,
                    "exercise_note.get",
                    format!("date={}", target_date),
                    map_exercise_note_row(note),
                )),
                None => Ok(print_success_no_data(
                    db_path,
                    "exercise_note.get",
                    format!("date={}", target_date),
                )),
            }
        }
        ExerciseNoteCommand::Create {
            date,
            title,
            content,
        } => {
            let target_date = date.unwrap_or_else(|| effective_today().to_string());
            let parsed_date = parse_date(&target_date)
                .map_err(|err| ("exercise_note.create".to_string(), err))?;
            let result = diet::upsert_exercise_note(db_conn, parsed_date, title, content)
                .await
                .map_err(|err| ("exercise_note.create".to_string(), err))?;

            Ok(print_success(
                db_path,
                "exercise_note.create",
                format!("id={}", result.note.id),
                ExerciseNoteCreateData {
                    id: Some(result.note.id),
                    note_date: target_date,
                    title: result.note.title,
                    overwrote_previous: result.overwrote_previous,
                    previous_title: result.previous_title,
                    previous_content: result.previous_content,
                },
            ))
        }
        ExerciseNoteCommand::Delete { date } => {
            let target_date = date.unwrap_or_else(|| effective_today().to_string());
            let parsed_date = parse_date(&target_date)
                .map_err(|err| ("exercise_note.delete".to_string(), err))?;
            let deleted = diet::delete_exercise_note_by_date(db_conn, parsed_date)
                .await
                .map_err(|err| ("exercise_note.delete".to_string(), err))?;

            if !deleted {
                return Err((
                    "exercise_note.delete".to_string(),
                    format!("not found: date={}", target_date),
                ));
            }

            Ok(print_success(
                db_path,
                "exercise_note.delete",
                format!("date={}", target_date),
                ExerciseNoteDeleteData {
                    note_date: target_date,
                },
            ))
        }
    }
}
