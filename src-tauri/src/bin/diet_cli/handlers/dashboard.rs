use std::path::PathBuf;
use std::process::ExitCode;

use ai_diet_lib::commands::utils::{effective_today, parse_date};
use ai_diet_lib::services::diet::{
    build_dashboard_monthly_summary, build_dashboard_range, build_dashboard_today,
    build_dashboard_week, DashboardMonthlySummaryResponse, DashboardTodayResponse,
    DashboardWeekResponse,
};
use sea_orm::DatabaseConnection;
use serde_json::Value;

use crate::payload::print_success;
use crate::types::DashboardCommand;

fn hide_exercise_note_content(value: Value) -> Value {
    match value {
        Value::Object(mut map) => {
            if let Some(note) = map.get("exerciseNote") {
                map.insert("exerciseNote".to_string(), Value::Bool(!note.is_null()));
            }

            for child in map.values_mut() {
                let current = std::mem::take(child);
                *child = hide_exercise_note_content(current);
            }

            Value::Object(map)
        }
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(hide_exercise_note_content)
                .collect(),
        ),
        other => other,
    }
}

fn dashboard_cli_data<T: serde::Serialize>(data: T) -> Result<Value, (String, String)> {
    serde_json::to_value(data)
        .map(hide_exercise_note_content)
        .map_err(|err| ("dashboard.read".to_string(), err.to_string()))
}

pub async fn handle(
    operation: DashboardCommand,
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    match operation {
        DashboardCommand::Read {
            date,
            days,
            start_date,
            end_date,
        } => match (start_date.as_deref(), end_date.as_deref()) {
            (Some(start), Some(end)) => {
                let start_date =
                    parse_date(start).map_err(|err| ("dashboard.read".to_string(), err))?;
                let end_date =
                    parse_date(end).map_err(|err| ("dashboard.read".to_string(), err))?;
                let data: DashboardWeekResponse = build_dashboard_range(db_conn, start_date, end_date)
                    .await
                    .map_err(|err| ("dashboard.read".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "dashboard.read",
                    format!("range={}..{}", start, end),
                    dashboard_cli_data(data)?,
                ))
            }
            (Some(_), None) | (None, Some(_)) => Err((
                "dashboard.read".to_string(),
                "--start-date and --end-date must be used together".to_string(),
            )),
            (None, None) => {
                if let Some(days) = days {
                    if days <= 0 {
                        return Err(("dashboard.read".to_string(), "--days must be >= 1".to_string()));
                    }
                    let data: DashboardWeekResponse = build_dashboard_week(db_conn, days)
                        .await
                        .map_err(|err| ("dashboard.read".to_string(), err))?;
                    return Ok(print_success(
                        db_path,
                        "dashboard.read",
                        format!("days={}", days),
                        dashboard_cli_data(data)?,
                    ));
                }

                let target_date = date
                    .as_deref()
                    .map(parse_date)
                    .transpose()
                    .map_err(|err| ("dashboard.read".to_string(), err))?
                    .unwrap_or_else(effective_today);
                let data: DashboardTodayResponse = build_dashboard_today(db_conn, target_date)
                    .await
                    .map_err(|err| ("dashboard.read".to_string(), err))?;
                Ok(print_success(
                    db_path,
                    "dashboard.read",
                    format!("date={}", target_date),
                    dashboard_cli_data(data)?,
                ))
            }
        },
        DashboardCommand::MonthlySummary => {
            let data: DashboardMonthlySummaryResponse = build_dashboard_monthly_summary(db_conn)
                .await
                .map_err(|err| ("dashboard.monthly_summary".to_string(), err))?;
            Ok(print_success(
                db_path,
                "dashboard.monthly_summary",
                format!("months={}", data.month_count),
                data,
            ))
        }
    }
}
