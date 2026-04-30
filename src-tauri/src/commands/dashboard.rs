use sea_orm::*;
use tauri::State;

use crate::commands::utils::{effective_today, parse_date};
use crate::services::diet::{
    build_dashboard_range, build_dashboard_today, build_dashboard_week, DashboardTodayResponse,
    DashboardWeekResponse,
};

// ==================== Tauri Commands ====================

/// Get today's dashboard summary
#[tauri::command(rename_all = "camelCase")]
pub async fn get_dashboard(
    target_date: Option<String>,
    db: State<'_, DatabaseConnection>,
) -> Result<DashboardTodayResponse, String> {
    let target_date = if let Some(date_str) = target_date {
        parse_date(&date_str)?
    } else {
        effective_today()
    };
    build_dashboard_today(&db, target_date).await
}

/// Get weekly dashboard summary (date-based aggregated data)
#[tauri::command]
pub async fn get_weekly_dashboard(
    days: Option<i32>,
    start_date: Option<String>,
    end_date: Option<String>,
    db: State<'_, DatabaseConnection>,
) -> Result<DashboardWeekResponse, String> {
    match (start_date, end_date) {
        (Some(start), Some(end)) => {
            let start_date = parse_date(&start)?;
            let end_date = parse_date(&end)?;
            build_dashboard_range(&db, start_date, end_date).await
        }
        (Some(_), None) | (None, Some(_)) => {
            Err("startDate and endDate must be used together".to_string())
        }
        (None, None) => {
            let days = days.unwrap_or(7);
            build_dashboard_week(&db, days).await
        }
    }
}
