use std::path::PathBuf;
use std::process::ExitCode;
use std::collections::BTreeMap;

use chrono::{Duration, NaiveDate};
use ai_diet_lib::commands::utils::{effective_today, parse_date};
use ai_diet_lib::services::diet::{self, MealCreateInput, MealPatch};
use sea_orm::DatabaseConnection;

use crate::payload::{
    map_meal_row, print_success, DeleteDateData, IdData, MealDeleteByNameData, MealListData,
    MealListDayData, MealListRangeData, MealStatsData,
};
use crate::types::{ListSelector, MealCommand};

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
                parse_date(&start_date).map_err(|err| ("meal.list".to_string(), err))?;
            let end_date = parse_date(&end_date).map_err(|err| ("meal.list".to_string(), err))?;
            if start_date > end_date {
                return Err((
                    "meal.list".to_string(),
                    "startDate must be <= endDate".to_string(),
                ));
            }
            Ok((start_date, end_date))
        }
        _ => Err((
            "meal.list".to_string(),
            "internal error: selector is not a range".to_string(),
        )),
    }
}

async fn list_meal_range(
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
    selector: ListSelector,
) -> Result<ExitCode, (String, String)> {
    let (start_date, end_date) = resolve_range(selector)?;
    let rows = diet::get_meals_by_date_range(db_conn, start_date, end_date)
        .await
        .map_err(|err| ("meal.list".to_string(), err))?;
    let mut rows_by_date = BTreeMap::<String, Vec<_>>::new();
    for row in rows {
        rows_by_date
            .entry(row.meal_date.to_string())
            .or_default()
            .push(row);
    }

    let days = (end_date - start_date).num_days() + 1;
    let mut daily_data = Vec::new();
    for i in 0..days {
        let date = start_date + Duration::days(i);
        let date_string = date.to_string();
        let rows = rows_by_date.remove(&date_string).unwrap_or_default();
        let total_calories = rows.iter().map(|row| row.calories.unwrap_or(0)).sum();
        daily_data.push(MealListDayData {
            date: date_string,
            total_calories,
            rows: rows.into_iter().map(map_meal_row).collect(),
        });
    }

    Ok(print_success(
        db_path,
        "meal.list",
        format!("range={}..{}", start_date, end_date),
        MealListRangeData {
            start_date: start_date.to_string(),
            end_date: end_date.to_string(),
            days,
            daily_data,
        },
    ))
}

pub async fn handle(
    operation: MealCommand,
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    match operation {
        MealCommand::List { selector } => match selector {
            ListSelector::All => {
                let rows = diet::list_meals(db_conn, None)
                    .await
                    .map_err(|err| ("meal.list".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "meal.list",
                    format!("{} row(s)", rows.len()),
                    MealListData {
                        rows: rows.into_iter().map(map_meal_row).collect(),
                    },
                ))
            }
            ListSelector::Date(date) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("meal.list".to_string(), err))?;
                let rows = diet::get_meals_by_date(db_conn, target_date)
                    .await
                    .map_err(|err| ("meal.list".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "meal.list",
                    format!("{} row(s)", rows.len()),
                    MealListData {
                        rows: rows.into_iter().map(map_meal_row).collect(),
                    },
                ))
            }
            ListSelector::Days(_) | ListSelector::Range { .. } => {
                list_meal_range(db_conn, db_path, selector).await
            }
        },
        MealCommand::Get { id } => {
            let row = diet::get_meal_by_id(db_conn, id)
                .await
                .map_err(|err| ("meal.get".to_string(), err))?;
            Ok(print_success(
                db_path,
                "meal.get",
                format!("id={}", id),
                map_meal_row(row),
            ))
        }
        MealCommand::Create {
            date,
            meal_type,
            name,
            calories,
            protein,
            carbs,
            fat,
        } => {
            let name = name.trim().to_string();
            if name.is_empty() {
                return Err(("meal.create".to_string(), "name is required".to_string()));
            }
            let target_date = date
                .as_deref()
                .map(parse_date)
                .transpose()
                .map_err(|err| ("meal.create".to_string(), err))?
                .unwrap_or_else(effective_today);
            let created = diet::create_meal(
                db_conn,
                MealCreateInput {
                    meal_date: target_date,
                    meal_type,
                    food_name: name,
                    calories,
                    protein,
                    carbs,
                    fat,
                },
            )
            .await
            .map_err(|err| ("meal.create".to_string(), err))?;
            Ok(print_success(
                db_path,
                "meal.create",
                format!("id={}", created.id),
                IdData { id: created.id },
            ))
        }
        MealCommand::Update {
            id,
            date,
            meal_type,
            name,
            calories,
            protein,
            carbs,
            fat,
        } => {
            let name = name.map(|value| value.trim().to_string());
            if matches!(name.as_deref(), Some("")) {
                return Err(("meal.update".to_string(), "name cannot be empty".to_string()));
            }
            let patch = MealPatch {
                meal_date: date
                    .as_deref()
                    .map(parse_date)
                    .transpose()
                    .map_err(|err| ("meal.update".to_string(), err))?,
                meal_type,
                food_name: name,
                calories,
                protein,
                carbs,
                fat,
            };
            if patch.meal_date.is_none()
                && patch.meal_type.is_none()
                && patch.food_name.is_none()
                && patch.calories.is_none()
                && patch.protein.is_none()
                && patch.carbs.is_none()
                && patch.fat.is_none()
            {
                return Err(("meal.update".to_string(), "no fields to update".to_string()));
            }
            let updated = diet::update_meal(db_conn, id, patch)
                .await
                .map_err(|err| ("meal.update".to_string(), err))?;
            Ok(print_success(
                db_path,
                "meal.update",
                format!("id={}", updated.id),
                IdData { id: updated.id },
            ))
        }
        MealCommand::Delete { id, date, name } => match (id, date, name) {
            (Some(id), None, None) => {
                let deleted = diet::delete_meal_by_id(db_conn, id)
                    .await
                    .map_err(|err| ("meal.delete".to_string(), err))?;
                if !deleted {
                    return Err(("meal.delete".to_string(), format!("not found: id={}", id)));
                }
                Ok(print_success(
                    db_path,
                    "meal.delete",
                    format!("id={}", id),
                    IdData { id },
                ))
            }
            (None, Some(date), Some(name)) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("meal.delete".to_string(), err))?;
                let rows = diet::find_meals_by_date_and_name(db_conn, target_date, &name)
                    .await
                    .map_err(|err| ("meal.delete".to_string(), err))?;
                if rows.is_empty() {
                    return Err((
                        "meal.delete".to_string(),
                        format!("no meal named {:?} found on {}", name, date),
                    ));
                }
                if rows.len() > 1 {
                    return Err((
                        "meal.delete".to_string(),
                        format!("multiple meals named {:?} found on {}; use id instead", name, date),
                    ));
                }
                let id = rows[0].id;
                let deleted = diet::delete_meal_by_id(db_conn, id)
                    .await
                    .map_err(|err| ("meal.delete".to_string(), err))?;
                if !deleted {
                    return Err(("meal.delete".to_string(), format!("not found: id={}", id)));
                }
                Ok(print_success(
                    db_path,
                    "meal.delete",
                    format!("deleted name={:?} on date={}", name, date),
                    MealDeleteByNameData { id, date, name },
                ))
            }
            (None, Some(date), None) => {
                let target_date =
                    parse_date(&date).map_err(|err| ("meal.delete".to_string(), err))?;
                let rows = diet::delete_meals_by_date(db_conn, target_date)
                    .await
                    .map_err(|err| ("meal.delete".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "meal.delete",
                    format!("rows={} for date={}", rows, date),
                    DeleteDateData { rows, date },
                ))
            }
            _ => Err((
                "meal.delete".to_string(),
                "use --id or --date; name deletion also requires --date".to_string(),
            )),
        },
        MealCommand::Stats { date } => {
            let target_date = date
                .as_deref()
                .map(parse_date)
                .transpose()
                .map_err(|err| ("meal.stats".to_string(), err))?
                .unwrap_or_else(effective_today);
            let rows = diet::get_meals_by_date(db_conn, target_date)
                .await
                .map_err(|err| ("meal.stats".to_string(), err))?;
            let total_calories: i32 = rows.iter().map(|row| row.calories.unwrap_or(0)).sum();
            let total_protein: f64 = rows.iter().map(|row| row.protein.unwrap_or(0.0)).sum();
            let total_carbs: f64 = rows.iter().map(|row| row.carbs.unwrap_or(0.0)).sum();
            let total_fat: f64 = rows.iter().map(|row| row.fat.unwrap_or(0.0)).sum();
            Ok(print_success(
                db_path,
                "meal.stats",
                format!("date={}", target_date),
                MealStatsData {
                    date: target_date.to_string(),
                    total_calories,
                    total_protein: (total_protein * 10.0).round() / 10.0,
                    total_carbs: (total_carbs * 10.0).round() / 10.0,
                    total_fat: (total_fat * 10.0).round() / 10.0,
                    meal_count: rows.len(),
                },
            ))
        }
    }
}
