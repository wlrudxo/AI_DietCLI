use chrono::{Duration, NaiveDate};
use sea_orm::*;
use std::collections::HashMap;

use crate::commands::utils::{effective_today, effective_today_string, parse_date};
use crate::db::models::{daily_note, exercise, meal, weight};

use super::{
    build_dashboard_monthly_summary, build_dashboard_range, build_dashboard_today,
    build_dashboard_week, daily_notes as diet_daily_notes, exercises as diet_exercises,
    meals as diet_meals, weights as diet_weights, DashboardMonthlyBodyMetrics,
    DashboardMonthlySummaryResponse, DashboardTodayResponse, DashboardWeekResponse,
};

pub fn format_meal_read_results(date: &str, meals: &[meal::Model]) -> String {
    if meals.is_empty() {
        return format!("Meals {}: none", date);
    }

    let total_calories: i32 = meals.iter().map(|m| m.calories.unwrap_or(0)).sum();
    let mut lines = vec![format!("Meals {}: count={}, kcal={}", date, meals.len(), total_calories)];
    for meal in meals {
        let calories = meal.calories.unwrap_or(0);
        lines.push(format!(
            "- [{}] {} ({} kcal) [id={}]",
            meal.meal_type, meal.food_name, calories, meal.id
        ));
    }
    lines.join("\n")
}

fn parse_read_range(
    data: &HashMap<String, String>,
) -> Result<Option<(NaiveDate, NaiveDate, String)>, String> {
    let start_date = data.get("start_date").cloned();
    let end_date = data.get("end_date").cloned();

    match (start_date.as_deref(), end_date.as_deref()) {
        (Some(start), Some(end)) => {
            let start = parse_date(start)?;
            let end = parse_date(end)?;
            if start > end {
                return Err("Range read requires start_date <= end_date.".to_string());
            }
            Ok(Some((start, end, format!("{}..{}", start, end))))
        }
        (Some(_), None) | (None, Some(_)) => {
            Err("Range read requires both start_date and end_date.".to_string())
        }
        (None, None) => {
            if let Some(days) = data.get("days").and_then(|v| v.parse::<i64>().ok()) {
                if days <= 0 {
                    return Err("days must be >= 1".to_string());
                }
                let end = effective_today();
                let start = end - Duration::days(days - 1);
                return Ok(Some((start, end, format!("{}d", days))));
            }

            Ok(None)
        }
    }
}

fn format_exercise_read_results(date: &str, exercises: &[exercise::Model]) -> String {
    if exercises.is_empty() {
        return format!("Exercises {}: none", date);
    }

    let total_duration: i32 = exercises.iter().map(|e| e.duration).sum();
    let mut lines = vec![format!(
        "Exercises {}: count={}, duration={} min",
        date,
        exercises.len(),
        total_duration
    )];
    for exercise in exercises {
        lines.push(format!(
            "- {} ({} min) [id={}]",
            exercise.exercise_name, exercise.duration, exercise.id
        ));
    }
    lines.join("\n")
}

fn format_daily_note_read_result(date: &str, note: Option<&daily_note::Model>) -> String {
    match note {
        Some(note) => format!("Daily note {}: {}", date, note.content),
        None => format!("Daily note {}: none", date),
    }
}

pub async fn read_meal(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    if let Some(id) = data.get("id") {
        let id = id
            .parse::<i32>()
            .map_err(|_| "id is required".to_string())?;
        let meal = diet_meals::get_meal_by_id(db, id).await?;

        let calories = meal.calories.unwrap_or(0);
        return Ok(format!(
            "[meal #{}] {} {}: {} ({} kcal)",
            meal.id, meal.meal_date, meal.meal_type, meal.food_name, calories
        ));
    }

    if let Some(date) = data.get("date") {
        let target_date = parse_date(date)?;
        let meals = diet_meals::get_meals_by_date(db, target_date).await?;

        return Ok(format_meal_read_results(date, &meals));
    }

    if let Some((start_date, end_date, label)) = parse_read_range(data)? {
        let mut lines = vec![format!("Meals {}", label)];
        let days = (end_date - start_date).num_days() + 1;

        for i in 0..days {
            let current_date = start_date + Duration::days(i);
            let current_date_str = current_date.to_string();
            let meals = diet_meals::get_meals_by_date(db, current_date).await?;
            lines.push(format!("\n{}", format_meal_read_results(&current_date_str, &meals)));
        }

        return Ok(lines.join("\n"));
    }

    Ok("Meal read requires id, date, days, or start_date/end_date.".to_string())
}

pub async fn read_exercise(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    if let Some(id) = data.get("id") {
        let id = id
            .parse::<i32>()
            .map_err(|_| "id is required".to_string())?;
        let exercise = diet_exercises::get_exercise_by_id(db, id).await?;

        return Ok(format!(
            "[exercise #{}] {}: {} ({} min)",
            exercise.id,
            exercise.exercise_date,
            exercise.exercise_name,
            exercise.duration
        ));
    }

    if let Some(date) = data.get("date") {
        let target_date = parse_date(date)?;
        let exercises = diet_exercises::get_exercises_by_date(db, target_date).await?;
        return Ok(format_exercise_read_results(date, &exercises));
    }

    if let Some((start_date, end_date, label)) = parse_read_range(data)? {
        let mut lines = vec![format!("Exercises {}", label)];
        let days = (end_date - start_date).num_days() + 1;

        for i in 0..days {
            let current_date = start_date + Duration::days(i);
            let current_date_str = current_date.to_string();
            let exercises = diet_exercises::get_exercises_by_date(db, current_date).await?;
            lines.push(format!(
                "\n{}",
                format_exercise_read_results(&current_date_str, &exercises)
            ));
        }

        return Ok(lines.join("\n"));
    }

    Ok("Exercise read requires id, date, days, or start_date/end_date.".to_string())
}

pub async fn read_daily_note(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    if let Some(date) = data.get("date") {
        let target_date = parse_date(date)?;
        let note = diet_daily_notes::get_daily_note_by_date(db, target_date).await?;

        return Ok(format_daily_note_read_result(date, note.as_ref()));
    }

    if let Some((start_date, end_date, label)) = parse_read_range(data)? {
        let mut lines = vec![format!("Daily notes {}", label)];
        let days = (end_date - start_date).num_days() + 1;

        for i in 0..days {
            let current_date = start_date + Duration::days(i);
            let current_date_str = current_date.to_string();
            let note = diet_daily_notes::get_daily_note_by_date(db, current_date).await?;
            lines.push(format!(
                "\n{}",
                format_daily_note_read_result(&current_date_str, note.as_ref())
            ));
        }

        return Ok(lines.join("\n"));
    }

    let date = effective_today_string();
    let target_date = parse_date(&date)?;
    let note = diet_daily_notes::get_daily_note_by_date(db, target_date).await?;
    Ok(format_daily_note_read_result(&date, note.as_ref()))
}

pub async fn read_weight(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let format_body = |record: &weight::Model| {
        let mut parts = vec![format!("weight {} kg", record.weight)];
        if let Some(value) = record.skeletal_muscle_mass {
            parts.push(format!("smm {} kg", value));
        }
        if let Some(value) = record.body_fat_percentage {
            parts.push(format!("body_fat {}%", value));
        }
        if let Some(value) = record.body_fat_mass {
            parts.push(format!("fat_mass {} kg", value));
        }
        if let Some(value) = record.bmi {
            parts.push(format!("BMI {}", value));
        }
        parts.join(", ")
    };

    if let Some(id) = data.get("id") {
        let id = id
            .parse::<i32>()
            .map_err(|_| "id is required".to_string())?;
        let record = diet_weights::get_weight_by_id(db, id).await?;
        let note = record.note.as_deref().unwrap_or("");
        let note = if note.is_empty() {
            String::new()
        } else {
            format!(" (note: {})", note)
        };
        return Ok(format!(
            "[body #{}] {}: {}{}",
            record.id,
            record.measured_date,
            format_body(&record),
            note
        ));
    }

    if let Some(date) = data.get("date") {
        let record = diet_weights::get_weight_by_date(db, parse_date(date)?).await?;
        let note = record.note.as_deref().unwrap_or("");
        let note = if note.is_empty() {
            String::new()
        } else {
            format!(" (note: {})", note)
        };
        return Ok(format!(
            "Body {}: {}{} [id={}]",
            date,
            format_body(&record),
            note,
            record.id
        ));
    }

    if let Some((start_date, end_date, label)) = parse_read_range(data)? {
        let mut lines = vec![format!("Body {}", label)];
        let days = (end_date - start_date).num_days() + 1;

        for i in 0..days {
            let current_date = start_date + Duration::days(i);
            let current_date_str = current_date.to_string();
            let record = weight::Entity::find()
                .filter(weight::Column::MeasuredDate.eq(current_date))
                .one(db)
                .await
                .map_err(|e| e.to_string())?;

            match record {
                Some(record) => {
                    let note = record.note.as_deref().unwrap_or("");
                    let note = if note.is_empty() {
                        String::new()
                    } else {
                        format!(" (note: {})", note)
                    };
                    lines.push(format!(
                        "\nBody {}: {}{} [id={}]",
                        current_date_str,
                        format_body(&record),
                        note,
                        record.id
                    ));
                }
                None => lines.push(format!("\nBody {}: none", current_date_str)),
            }
        }

        return Ok(lines.join("\n"));
    }

    Ok("Body read requires id, date, days, or start_date/end_date.".to_string())
}

pub async fn read_dashboard_text(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let start_date = data.get("start_date").cloned();
    let end_date = data.get("end_date").cloned();

    match (start_date.as_deref(), end_date.as_deref()) {
        (Some(start), Some(end)) => read_dashboard_range_text(start, end, db).await,
        (Some(_), None) | (None, Some(_)) => {
            Err("Dashboard range read requires both start_date and end_date.".to_string())
        }
        (None, None) => {
            if let Some(days) = data.get("days").and_then(|v| v.parse::<i64>().ok()) {
                return read_dashboard_week_text(days, db).await;
            }

            let date = data
                .get("date")
                .cloned()
                .unwrap_or_else(effective_today_string);
            read_dashboard_day_text(&date, db).await
        }
    }
}

fn format_optional_decimal(value: Option<f64>) -> String {
    value
        .map(|v| format!("{v:.1}"))
        .unwrap_or_else(|| "-".to_string())
}

fn format_optional_slope(value: Option<f64>, unit: &str) -> String {
    value
        .map(|v| format!("{v:+.4} {unit}/day"))
        .unwrap_or_else(|| "insufficient data".to_string())
}

pub async fn read_dashboard_monthly_summary_text(
    _data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let summary = build_dashboard_monthly_summary(db).await?;
    Ok(format_dashboard_monthly_summary_text(&summary))
}

async fn read_dashboard_day_text(date: &str, db: &DatabaseConnection) -> Result<String, String> {
    let target_date = parse_date(date)?;
    let dashboard = build_dashboard_today(db, target_date).await?;
    Ok(format_dashboard_day_text(&dashboard))
}

async fn read_dashboard_week_text(days: i64, db: &DatabaseConnection) -> Result<String, String> {
    if days <= 0 {
        return Err("days must be >= 1".to_string());
    }
    let dashboard = build_dashboard_week(db, days as i32).await?;
    Ok(format_dashboard_week_text_response(
        &format!("Dashboard {}d", days),
        &dashboard,
    ))
}

async fn read_dashboard_range_text(
    start_date: &str,
    end_date: &str,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let start = parse_date(start_date)?;
    let end = parse_date(end_date)?;
    let dashboard = build_dashboard_range(db, start, end).await?;
    Ok(format_dashboard_week_text_response(
        &format!("Dashboard {}..{}", start_date, end_date),
        &dashboard,
    ))
}

fn format_dashboard_day_text(dashboard: &DashboardTodayResponse) -> String {
    let mut lines = vec![format!("Dashboard {}", dashboard.date)];

    if let Some(note) = &dashboard.daily_note {
        lines.push(format!("\nDaily note: {}", note));
    }
    if let Some(weight) = &dashboard.weight {
        let mut weight_parts = vec![format!("weight {} kg", weight.weight)];
        if let Some(value) = weight.skeletal_muscle_mass {
            weight_parts.push(format!("smm {} kg", value));
        }
        if let Some(value) = weight.body_fat_percentage {
            weight_parts.push(format!("body_fat {}%", value));
        }
        lines.push(format!("\nBody: {}", weight_parts.join(" / ")));
    }

    if dashboard.meals.meal_count > 0 {
        lines.push(format!(
            "\nMeals: count={}, kcal={}",
            dashboard.meals.meal_count, dashboard.meals.total_calories
        ));
        for meal in &dashboard.meals.meals {
            lines.push(format!(
                "- [{}] {} ({} kcal)",
                meal.meal_type,
                meal.food_name,
                meal.calories.unwrap_or(0)
            ));
        }
    }

    if dashboard.exercises.exercise_count > 0 {
        lines.push(format!(
            "\nExercises: count={}, duration={} min",
            dashboard.exercises.exercise_count, dashboard.exercises.total_duration
        ));
        for exercise in &dashboard.exercises.exercises {
            lines.push(format!(
                "- {} ({} min)",
                exercise.exercise_name, exercise.duration
            ));
        }
    }

    lines.join("\n")
}

fn format_dashboard_week_text_response(header: &str, dashboard: &DashboardWeekResponse) -> String {
    let mut lines = vec![header.to_string()];

    for day in &dashboard.daily_data {
        let weight_str = if let Some(value) = day.weight {
            format!("weight {} kg", value)
        } else {
            "-".to_string()
        };

        lines.push(format!(
            "\n{}: {}, meals {} kcal, exercise {} min",
            day.date, weight_str, day.meals.total_calories, day.exercises.total_duration
        ));

        if let Some(note) = &day.daily_note {
            lines.push(format!("- note {}", note));
        }

        for meal in &day.meals.items {
            lines.push(format!("- meal {}", meal));
        }

        for exercise in &day.exercises.items {
            lines.push(format!("- exercise {}", exercise));
        }
    }

    lines.join("\n")
}

fn format_dashboard_monthly_summary_text(summary: &DashboardMonthlySummaryResponse) -> String {
    let mut lines = vec!["Dashboard monthly summary".to_string()];

    if let (Some(first_date), Some(last_date)) = (&summary.first_date, &summary.last_date) {
        lines.push(format!("- range: {}..{}", first_date, last_date));
    }

    for month in &summary.months {
        lines.push(format!("\n[{}]", month.month));
        lines.push(format!("- meal days: {}", month.meal_days));
        lines.push(format!(
            "- avg intake calories: {}",
            month.avg_intake_calories
                .map(|v| format!("{v:.0} kcal/day"))
                .unwrap_or_else(|| "no meal data".to_string())
        ));
        lines.push(format!("- exercise days: {}", month.exercise_days));
        lines.push(format!(
            "- total exercise duration: {} min",
            month.total_exercise_duration
        ));
        lines.push(format!(
            "- weight slope: {}",
            format_optional_slope(month.weight_slope, "kg")
        ));
        lines.push(format!(
            "- skeletal muscle slope: {}",
            format_optional_slope(month.skeletal_muscle_slope, "kg")
        ));
        lines.push(format!(
            "- body fat percentage slope: {}",
            format_optional_slope(month.body_fat_percentage_slope, "%p")
        ));
        lines.push(format!(
            "- body fat mass slope: {}",
            format_optional_slope(month.body_fat_mass_slope, "kg")
        ));
        if let Some(metrics) = &month.latest_body_metrics {
            lines.push(format_monthly_metrics_line(metrics));
        }
    }

    lines.push("\n[Total]".to_string());
    lines.push(format!("- meal days: {}", summary.total_summary.meal_days));
    lines.push(format!(
        "- avg intake calories: {}",
        summary
            .total_summary
            .avg_intake_calories
            .map(|v| format!("{v:.0} kcal/day"))
            .unwrap_or_else(|| "no meal data".to_string())
    ));
    lines.push(format!(
        "- exercise days: {}",
        summary.total_summary.exercise_days
    ));
    lines.push(format!(
        "- total exercise duration: {} min",
        summary.total_summary.total_exercise_duration
    ));
    lines.push(format!(
        "- weight slope: {}",
        format_optional_slope(summary.total_summary.weight_slope, "kg")
    ));
    lines.push(format!(
        "- skeletal muscle slope: {}",
        format_optional_slope(summary.total_summary.skeletal_muscle_slope, "kg")
    ));
    lines.push(format!(
        "- body fat percentage slope: {}",
        format_optional_slope(summary.total_summary.body_fat_percentage_slope, "%p")
    ));
    lines.push(format!(
        "- body fat mass slope: {}",
        format_optional_slope(summary.total_summary.body_fat_mass_slope, "kg")
    ));
    if let Some(metrics) = &summary.total_summary.latest_body_metrics {
        lines.push(format_monthly_metrics_line(metrics));
    }

    lines.join("\n")
}

fn format_monthly_metrics_line(metrics: &DashboardMonthlyBodyMetrics) -> String {
    format!(
        "- latest body metrics ({}): weight {} kg | smm {} kg | body_fat {}% | fat_mass {} kg",
        metrics.measured_date,
        format_optional_decimal(Some(metrics.weight)),
        format_optional_decimal(metrics.skeletal_muscle_mass),
        format_optional_decimal(metrics.body_fat_percentage),
        format_optional_decimal(metrics.body_fat_mass)
    )
}
