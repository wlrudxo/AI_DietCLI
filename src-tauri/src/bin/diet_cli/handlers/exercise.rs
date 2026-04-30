use std::path::PathBuf;
use std::process::ExitCode;
use std::collections::BTreeMap;

use chrono::{Duration, NaiveDate};
use ai_diet_lib::commands::utils::{effective_today, parse_date};
use ai_diet_lib::services::diet::{self, ExerciseCreateInput, ExercisePatch};
use sea_orm::DatabaseConnection;

use crate::payload::{
    map_exercise_row, print_success, DeleteDateData, ExerciseListData, ExerciseListDayData,
    ExerciseListRangeData, ExerciseStatsData, IdData,
};
use crate::types::{ExerciseCommand, ListSelector};

fn resolve_range(selector: ListSelector) -> Result<(NaiveDate, NaiveDate), (String, String)> {
    match selector {
        ListSelector::Days(days) => {
            let end_date = effective_today();
            Ok((end_date - Duration::days(days - 1), end_date))
        }
        ListSelector::Range {
            start_date,
            end_date,
        } => {
            let start_date =
                parse_date(&start_date).map_err(|err| ("exercise.list".to_string(), err))?;
            let end_date =
                parse_date(&end_date).map_err(|err| ("exercise.list".to_string(), err))?;
            if start_date > end_date {
                return Err((
                    "exercise.list".to_string(),
                    "startDate must be <= endDate".to_string(),
                ));
            }
            Ok((start_date, end_date))
        }
        _ => Err((
            "exercise.list".to_string(),
            "internal error: selector is not a range".to_string(),
        )),
    }
}

async fn get_exercise_note_fields(
    db_conn: &DatabaseConnection,
    date: NaiveDate,
) -> Result<(Option<String>, Option<String>), (String, String)> {
    let note = diet::get_exercise_note_by_date(db_conn, date)
        .await
        .map_err(|err| ("exercise.list".to_string(), err))?;
    Ok(match note {
        Some(note) => (note.title, Some(note.content)),
        None => (None, None),
    })
}

async fn list_exercise_range(
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
    selector: ListSelector,
) -> Result<ExitCode, (String, String)> {
    let (start_date, end_date) = resolve_range(selector)?;
    let rows = diet::get_exercises_by_date_range(db_conn, start_date, end_date)
        .await
        .map_err(|err| ("exercise.list".to_string(), err))?;
    let mut rows_by_date = BTreeMap::<String, Vec<_>>::new();
    for row in rows {
        rows_by_date
            .entry(row.exercise_date.to_string())
            .or_default()
            .push(row);
    }

    let days = (end_date - start_date).num_days() + 1;
    let mut daily_data = Vec::new();
    for i in 0..days {
        let date = start_date + Duration::days(i);
        let date_string = date.to_string();
        let rows = rows_by_date.remove(&date_string).unwrap_or_default();
        let total_duration = rows.iter().map(|row| row.duration).sum();
        let (exercise_note_title, exercise_note) = get_exercise_note_fields(db_conn, date).await?;
        daily_data.push(ExerciseListDayData {
            date: date_string,
            exercise_note_title,
            exercise_note,
            total_duration,
            rows: rows.into_iter().map(map_exercise_row).collect(),
        });
    }

    Ok(print_success(
        db_path,
        "exercise.list",
        format!("range={}..{}", start_date, end_date),
        ExerciseListRangeData {
            start_date: start_date.to_string(),
            end_date: end_date.to_string(),
            days,
            daily_data,
        },
    ))
}

pub async fn handle(
    operation: ExerciseCommand,
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    match operation {
        ExerciseCommand::List { selector } => match selector {
            ListSelector::All => {
                let rows = diet::list_exercises(db_conn, None)
                    .await
                    .map_err(|err| ("exercise.list".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "exercise.list",
                    format!("{} row(s)", rows.len()),
                    ExerciseListData {
                        exercise_note_title: None,
                        exercise_note: None,
                        rows: rows.into_iter().map(map_exercise_row).collect(),
                    },
                ))
            }
            ListSelector::Date(date) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("exercise.list".to_string(), err))?;
                let rows = diet::get_exercises_by_date(db_conn, target_date)
                    .await
                    .map_err(|err| ("exercise.list".to_string(), err))?;
                let (exercise_note_title, exercise_note) =
                    get_exercise_note_fields(db_conn, target_date).await?;
                Ok(print_success(
                    db_path,
                    "exercise.list",
                    format!("{} row(s)", rows.len()),
                    ExerciseListData {
                        exercise_note_title,
                        exercise_note,
                        rows: rows.into_iter().map(map_exercise_row).collect(),
                    },
                ))
            }
            ListSelector::Days(_) | ListSelector::Range { .. } => {
                list_exercise_range(db_conn, db_path, selector).await
            }
        },
        ExerciseCommand::Get { id } => {
            let row = diet::get_exercise_by_id(db_conn, id)
                .await
                .map_err(|err| ("exercise.get".to_string(), err))?;
            Ok(print_success(
                db_path,
                "exercise.get",
                format!("id={}", id),
                map_exercise_row(row),
            ))
        }
        ExerciseCommand::Create { date, name, duration } => {
            let name = name.trim().to_string();
            if name.is_empty() {
                return Err(("exercise.create".to_string(), "name is required".to_string()));
            }
            let target_date = date
                .as_deref()
                .map(parse_date)
                .transpose()
                .map_err(|err| ("exercise.create".to_string(), err))?
                .unwrap_or_else(effective_today);
            let created = diet::create_exercise(
                db_conn,
                ExerciseCreateInput {
                    exercise_date: target_date,
                    exercise_name: name,
                    duration,
                },
            )
            .await
            .map_err(|err| ("exercise.create".to_string(), err))?;
            Ok(print_success(
                db_path,
                "exercise.create",
                format!("id={}", created.id),
                IdData { id: created.id },
            ))
        }
        ExerciseCommand::Update {
            id,
            date,
            name,
            duration,
        } => {
            let name = name.map(|value| value.trim().to_string());
            if matches!(name.as_deref(), Some("")) {
                return Err(("exercise.update".to_string(), "name cannot be empty".to_string()));
            }
            let patch = ExercisePatch {
                exercise_date: date
                    .as_deref()
                    .map(parse_date)
                    .transpose()
                    .map_err(|err| ("exercise.update".to_string(), err))?,
                exercise_name: name,
                duration,
            };
            if patch.exercise_date.is_none()
                && patch.exercise_name.is_none()
                && patch.duration.is_none()
            {
                return Err(("exercise.update".to_string(), "no fields to update".to_string()));
            }
            let updated = diet::update_exercise(db_conn, id, patch)
                .await
                .map_err(|err| ("exercise.update".to_string(), err))?;
            Ok(print_success(
                db_path,
                "exercise.update",
                format!("id={}", updated.id),
                IdData { id: updated.id },
            ))
        }
        ExerciseCommand::Delete { id, date } => match (id, date) {
            (Some(id), None) => {
                let deleted = diet::delete_exercise_by_id(db_conn, id)
                    .await
                    .map_err(|err| ("exercise.delete".to_string(), err))?;
                if !deleted {
                    return Err(("exercise.delete".to_string(), format!("not found: id={}", id)));
                }
                Ok(print_success(
                    db_path,
                    "exercise.delete",
                    format!("id={}", id),
                    IdData { id },
                ))
            }
            (None, Some(date)) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("exercise.delete".to_string(), err))?;
                let rows = diet::delete_exercises_by_date(db_conn, target_date)
                    .await
                    .map_err(|err| ("exercise.delete".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "exercise.delete",
                    format!("rows={} for date={}", rows, date),
                    DeleteDateData { rows, date },
                ))
            }
            _ => Err((
                "exercise.delete".to_string(),
                "use exactly one of --id or --date".to_string(),
            )),
        },
        ExerciseCommand::Stats { date } => {
            let target_date = date
                .as_deref()
                .map(parse_date)
                .transpose()
                .map_err(|err| ("exercise.stats".to_string(), err))?
                .unwrap_or_else(effective_today);
            let rows = diet::get_exercises_by_date(db_conn, target_date)
                .await
                .map_err(|err| ("exercise.stats".to_string(), err))?;
            let total_duration = rows.iter().map(|row| row.duration).sum();
            Ok(print_success(
                db_path,
                "exercise.stats",
                format!("date={}", target_date),
                ExerciseStatsData {
                    date: target_date.to_string(),
                    total_duration,
                    exercise_count: rows.len(),
                },
            ))
        }
    }
}
