use std::path::PathBuf;
use std::process::ExitCode;
use std::collections::BTreeMap;

use chrono::{Duration, NaiveDate};
use ai_diet_lib::commands::utils::{effective_today, parse_date};
use ai_diet_lib::services::diet::{self, DuplicateWeightStrategy, WeightCreateInput, WeightPatch};
use sea_orm::DatabaseConnection;

use crate::payload::{
    map_weight_row, print_success, IdData, WeightDeleteDateData, WeightListData,
    WeightListDayData, WeightListRangeData,
};
use crate::types::{ListSelector, WeightCommand};

use super::load_height_cm;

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
                parse_date(&start_date).map_err(|err| ("weight.list".to_string(), err))?;
            let end_date =
                parse_date(&end_date).map_err(|err| ("weight.list".to_string(), err))?;
            if start_date > end_date {
                return Err((
                    "weight.list".to_string(),
                    "startDate must be <= endDate".to_string(),
                ));
            }
            Ok((start_date, end_date))
        }
        _ => Err((
            "weight.list".to_string(),
            "internal error: selector is not a range".to_string(),
        )),
    }
}

async fn list_weight_range(
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
    selector: ListSelector,
) -> Result<ExitCode, (String, String)> {
    let (start_date, end_date) = resolve_range(selector)?;
    let rows = diet::list_weights_by_date_range(db_conn, start_date, end_date)
        .await
        .map_err(|err| ("weight.list".to_string(), err))?;
    let mut rows_by_date = BTreeMap::new();
    for row in rows {
        rows_by_date.insert(row.measured_date.to_string(), row);
    }

    let days = (end_date - start_date).num_days() + 1;
    let mut daily_data = Vec::new();
    for i in 0..days {
        let date = start_date + Duration::days(i);
        let date_string = date.to_string();
        daily_data.push(WeightListDayData {
            row: rows_by_date.remove(&date_string).map(map_weight_row),
            date: date_string,
        });
    }

    Ok(print_success(
        db_path,
        "weight.list",
        format!("range={}..{}", start_date, end_date),
        WeightListRangeData {
            start_date: start_date.to_string(),
            end_date: end_date.to_string(),
            days,
            daily_data,
        },
    ))
}

pub async fn handle(
    operation: WeightCommand,
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
    config_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    let default_height_cm = load_height_cm(config_path);

    match operation {
        WeightCommand::List { selector } => match selector {
            ListSelector::All => {
                let rows = diet::list_recent_weights(db_conn, 7)
                    .await
                    .map_err(|err| ("weight.list".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "weight.list",
                    format!("{} row(s)", rows.len()),
                    WeightListData {
                        rows: rows.into_iter().map(map_weight_row).collect(),
                    },
                ))
            }
            ListSelector::Date(date) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("weight.list".to_string(), err))?;
                let rows = vec![
                    diet::get_weight_by_date(db_conn, target_date)
                        .await
                        .map_err(|err| ("weight.list".to_string(), err))?,
                ];
                Ok(print_success(
                    db_path,
                    "weight.list",
                    format!("{} row(s)", rows.len()),
                    WeightListData {
                        rows: rows.into_iter().map(map_weight_row).collect(),
                    },
                ))
            }
            ListSelector::Days(_) | ListSelector::Range { .. } => {
                list_weight_range(db_conn, db_path, selector).await
            }
        },
        WeightCommand::Get { id, date } => match (id, date) {
            (Some(id), None) => {
                let row = diet::get_weight_by_id(db_conn, id)
                    .await
                    .map_err(|err| ("weight.get".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "weight.get",
                    "1 row".to_string(),
                    map_weight_row(row),
                ))
            }
            (None, Some(date)) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("weight.get".to_string(), err))?;
                let row = diet::get_weight_by_date(db_conn, target_date)
                    .await
                    .map_err(|err| ("weight.get".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "weight.get",
                    "1 row".to_string(),
                    map_weight_row(row),
                ))
            }
            _ => Err((
                "weight.get".to_string(),
                "weight.get requires exactly one selector: id, date".to_string(),
            )),
        },
        WeightCommand::Create {
            date,
            weight,
            skeletal_muscle_mass,
            body_fat_percentage,
            body_fat_mass,
            bmi,
            note,
            height_cm,
        } => {
            let target_date = date
                .as_deref()
                .map(parse_date)
                .transpose()
                .map_err(|err| ("weight.create".to_string(), err))?
                .unwrap_or_else(effective_today);
            let created = diet::create_weight(
                db_conn,
                WeightCreateInput {
                    measured_date: target_date,
                    weight,
                    skeletal_muscle_mass: skeletal_muscle_mass.unwrap_or(None),
                    body_fat_percentage: body_fat_percentage.unwrap_or(None),
                    body_fat_mass: body_fat_mass.unwrap_or(None),
                    bmi: bmi.unwrap_or(None),
                    note: note.unwrap_or(None),
                    height_cm: height_cm.or(default_height_cm),
                },
                DuplicateWeightStrategy::Reject,
            )
            .await
            .map_err(|err| ("weight.create".to_string(), err))?;
            Ok(print_success(
                db_path,
                "weight.create",
                format!("id={}", created.id),
                IdData { id: created.id },
            ))
        }
        WeightCommand::Upsert {
            date,
            weight,
            skeletal_muscle_mass,
            body_fat_percentage,
            body_fat_mass,
            bmi,
            note,
            height_cm,
        } => {
            let target_date = date
                .as_deref()
                .map(parse_date)
                .transpose()
                .map_err(|err| ("weight.upsert".to_string(), err))?
                .unwrap_or_else(effective_today);
            let created = match diet::get_weight_by_date(db_conn, target_date).await {
                Ok(existing) => diet::update_weight_by_id(
                    db_conn,
                    existing.id,
                    WeightPatch {
                        measured_date: Some(target_date),
                        weight: Some(weight),
                        skeletal_muscle_mass,
                        body_fat_percentage,
                        body_fat_mass,
                        bmi,
                        note,
                        height_cm: height_cm.or(default_height_cm),
                    },
                )
                .await
                .map_err(|err| ("weight.upsert".to_string(), err))?,
                Err(_) => diet::create_weight(
                    db_conn,
                    WeightCreateInput {
                        measured_date: target_date,
                        weight,
                        skeletal_muscle_mass: skeletal_muscle_mass.unwrap_or(None),
                        body_fat_percentage: body_fat_percentage.unwrap_or(None),
                        body_fat_mass: body_fat_mass.unwrap_or(None),
                        bmi: bmi.unwrap_or(None),
                        note: note.unwrap_or(None),
                        height_cm: height_cm.or(default_height_cm),
                    },
                    DuplicateWeightStrategy::Reject,
                )
                .await
                .map_err(|err| ("weight.upsert".to_string(), err))?,
            };
            Ok(print_success(
                db_path,
                "weight.upsert",
                format!("id={}", created.id),
                IdData { id: created.id },
            ))
        }
        WeightCommand::Update {
            id,
            date,
            measured_date,
            weight,
            skeletal_muscle_mass,
            body_fat_percentage,
            body_fat_mass,
            bmi,
            note,
            height_cm,
        } => {
            let patch = WeightPatch {
                measured_date: measured_date
                    .as_deref()
                    .map(parse_date)
                    .transpose()
                    .map_err(|err| ("weight.update".to_string(), err))?,
                weight,
                skeletal_muscle_mass,
                body_fat_percentage,
                body_fat_mass,
                bmi,
                note,
                height_cm: height_cm.or(default_height_cm),
            };
            if patch.measured_date.is_none()
                && patch.weight.is_none()
                && patch.skeletal_muscle_mass.is_none()
                && patch.body_fat_percentage.is_none()
                && patch.body_fat_mass.is_none()
                && patch.bmi.is_none()
                && patch.note.is_none()
            {
                return Err(("weight.update".to_string(), "no fields to update".to_string()));
            }
            let updated = match (id, date) {
                (Some(id), None) => diet::update_weight_by_id(db_conn, id, patch)
                    .await
                    .map_err(|err| ("weight.update".to_string(), err))?,
                (None, Some(date)) => {
                    let target_date =
                        parse_date(&date).map_err(|err| ("weight.update".to_string(), err))?;
                    diet::update_weight_by_date(db_conn, target_date, patch)
                        .await
                        .map_err(|err| ("weight.update".to_string(), err))?
                }
                _ => {
                    return Err((
                        "weight.update".to_string(),
                        "weight.update requires exactly one selector: id, date".to_string(),
                    ))
                }
            };
            Ok(print_success(
                db_path,
                "weight.update",
                format!("id={}", updated.id),
                IdData { id: updated.id },
            ))
        }
        WeightCommand::Delete { id, date } => match (id, date) {
            (Some(id), None) => {
                let deleted = diet::delete_weight_by_id(db_conn, id)
                    .await
                    .map_err(|err| ("weight.delete".to_string(), err))?;
                if !deleted {
                    return Err(("weight.delete".to_string(), format!("not found: id={}", id)));
                }
                Ok(print_success(
                    db_path,
                    "weight.delete",
                    format!("id={}", id),
                    IdData { id },
                ))
            }
            (None, Some(date)) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("weight.delete".to_string(), err))?;
                let deleted = diet::delete_weight_by_date(db_conn, target_date)
                    .await
                    .map_err(|err| ("weight.delete".to_string(), err))?;
                if !deleted {
                    return Err(("weight.delete".to_string(), format!("not found: date={}", date)));
                }
                Ok(print_success(
                    db_path,
                    "weight.delete",
                    format!("date={}", date),
                    WeightDeleteDateData { date },
                ))
            }
            _ => Err((
                "weight.delete".to_string(),
                "weight.delete requires exactly one selector: id, date".to_string(),
            )),
        },
    }
}
