// Diet domain action handlers
// Handles meal, exercise, weight CRUD operations via action tags

use sea_orm::*;
use std::collections::HashMap;

use crate::commands::settings::load_settings;
use crate::commands::utils::{effective_today_string, parse_date};
use super::{
    daily_notes as diet_daily_notes, exercises as diet_exercises, meals as diet_meals, reads,
    weights as diet_weights, DuplicateWeightStrategy, ExerciseCreateInput, ExercisePatch,
    MealCreateInput, MealPatch, WeightCreateInput, WeightPatch,
};

/// Check if action type belongs to diet domain
pub fn is_diet_action(action_type: &str) -> bool {
    matches!(
        action_type,
        "meal"
            | "exercise"
            | "weight"
            | "daily_note"
            | "update_meal"
            | "update_exercise"
            | "update_weight"
            | "delete_meal"
            | "delete_exercise"
            | "delete_weight"
            | "delete_daily_note"
            | "read_meal"
            | "read_exercise"
            | "read_weight"
            | "read_daily_note"
            | "read_dashboard"
            | "read_dashboard_monthly_summary"
    )
}

/// Get noun for action label formatting
pub fn get_action_noun(action_type: &str) -> Option<&'static str> {
    match action_type {
        "meal" | "update_meal" | "delete_meal" | "read_meal" => Some("meal"),
        "exercise" | "update_exercise" | "delete_exercise" | "read_exercise" => Some("exercise"),
        "weight" | "update_weight" | "delete_weight" | "read_weight" => Some("weight"),
        "daily_note" | "delete_daily_note" | "read_daily_note" => Some("daily note"),
        "read_dashboard" | "read_dashboard_monthly_summary" => Some("dashboard"),
        _ => None,
    }
}

/// Execute a read action for diet domain
pub async fn execute_read_action(
    action_type: &str,
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    match action_type {
        "read_meal" => read_meal(data, db).await,
        "read_exercise" => read_exercise(data, db).await,
        "read_weight" => read_weight(data, db).await,
        "read_daily_note" => read_daily_note(data, db).await,
        "read_dashboard" => read_dashboard_text(data, db).await,
        "read_dashboard_monthly_summary" => read_dashboard_monthly_summary_text(data, db).await,
        _ => Err(format!("Unknown diet read action: {}", action_type)),
    }
}

/// Execute a CUD (Create/Update/Delete) action for diet domain
pub async fn execute_cud_action(
    action_type: &str,
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    match action_type {
        "meal" => create_meal(data, db).await,
        "exercise" => create_exercise(data, db).await,
        "weight" => create_weight(data, db).await,
        "daily_note" => create_daily_note(data, db).await,
        "update_meal" => update_meal(data, db).await,
        "update_exercise" => update_exercise(data, db).await,
        "update_weight" => update_weight(data, db).await,
        "delete_meal" => delete_meal(data, db).await,
        "delete_exercise" => delete_exercise(data, db).await,
        "delete_weight" => delete_weight(data, db).await,
        "delete_daily_note" => delete_daily_note(data, db).await,
        _ => Err(format!("Unknown diet CUD action: {}", action_type)),
    }
}

// ============================================================
// Helper functions
// ============================================================

fn parse_i32(value: Option<&String>) -> Result<i32, String> {
    value
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| "id is required".to_string())
}

fn load_height_cm() -> Option<f64> {
    load_settings().ok().and_then(|settings| settings.height_cm)
}

// ============================================================
// Meal actions
// ============================================================

async fn create_meal(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let meal_date = data
        .get("date")
        .cloned()
        .unwrap_or_else(effective_today_string);
    diet_meals::create_meal(
        db,
        MealCreateInput {
            meal_date: parse_date(&meal_date)?,
            meal_type: data.get("meal_type").cloned().unwrap_or_default(),
            food_name: data.get("name").cloned().unwrap_or_default(),
            calories: data.get("calories").and_then(|v| v.parse().ok()),
            protein: data.get("protein").and_then(|v| v.parse().ok()),
            carbs: data.get("carbs").and_then(|v| v.parse().ok()),
            fat: data.get("fat").and_then(|v| v.parse().ok()),
        },
    )
    .await?;
    Ok("OK".to_string())
}

async fn update_meal(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let id = parse_i32(data.get("id"))?;
    diet_meals::update_meal(
        db,
        id,
        MealPatch {
            meal_date: match data.get("date") {
                Some(value) => Some(parse_date(value)?),
                None => None,
            },
            meal_type: data.get("meal_type").cloned(),
            food_name: data.get("name").cloned(),
            calories: data.get("calories").and_then(|v| v.parse().ok()).map(Some),
            protein: data.get("protein").and_then(|v| v.parse().ok()).map(Some),
            carbs: data.get("carbs").and_then(|v| v.parse().ok()).map(Some),
            fat: data.get("fat").and_then(|v| v.parse().ok()).map(Some),
        },
    )
    .await?;
    Ok("OK".to_string())
}

async fn delete_meal(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    if let Some(id) = data.get("id") {
        let id = parse_i32(Some(id))?;
        if !diet_meals::delete_meal_by_id(db, id).await? {
            return Err(format!("Meal record not found: {}", id));
        }
        return Ok("OK".to_string());
    }

    if let (Some(date), Some(name)) = (data.get("date"), data.get("name")) {
        let target_date = parse_date(date)?;
        let matches = diet_meals::find_meals_by_date_and_name(db, target_date, name).await?;

        if matches.len() == 1 {
            if !diet_meals::delete_meal_by_id(db, matches[0].id).await? {
                return Err(format!("Meal record not found: {}", matches[0].id));
            }
            return Ok("OK".to_string());
        }

        let meals_for_date = diet_meals::get_meals_by_date(db, target_date).await?;
        let read_text = reads::format_meal_read_results(date, &meals_for_date);

        if matches.is_empty() {
            return Err(format!(
                "삭제 실패: {}에 '{}' 이름의 식단이 없습니다.\n{}",
                date, name, read_text
            ));
        }

        return Err(format!(
            "삭제 실패: {}에 '{}' 이름의 식단이 여러 개입니다.\n{}",
            date, name, read_text
        ));
    }

    if let Some(date) = data.get("date") {
        let target_date = parse_date(date)?;
        diet_meals::delete_meals_by_date(db, target_date).await?;
        return Ok("OK".to_string());
    }

    Err("ID or date required for deletion".to_string())
}

async fn read_meal(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    reads::read_meal(data, db).await
}

// ============================================================
// Exercise actions
// ============================================================

async fn create_exercise(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let exercise_date = data
        .get("date")
        .cloned()
        .unwrap_or_else(effective_today_string);
    diet_exercises::create_exercise(
        db,
        ExerciseCreateInput {
            exercise_date: parse_date(&exercise_date)?,
            exercise_name: data.get("name").cloned().unwrap_or_default(),
            duration: data
                .get("duration")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
        },
    )
    .await?;
    Ok("OK".to_string())
}

async fn update_exercise(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let id = parse_i32(data.get("id"))?;
    diet_exercises::update_exercise(
        db,
        id,
        ExercisePatch {
            exercise_date: match data.get("date") {
                Some(value) => Some(parse_date(value)?),
                None => None,
            },
            exercise_name: data.get("name").cloned(),
            duration: data.get("duration").and_then(|v| v.parse().ok()),
        },
    )
    .await?;
    Ok("OK".to_string())
}

async fn delete_exercise(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    if let Some(id) = data.get("id") {
        let id = parse_i32(Some(id))?;
        if !diet_exercises::delete_exercise_by_id(db, id).await? {
            return Err(format!("Exercise record not found: {}", id));
        }
        return Ok("OK".to_string());
    }

    if let Some(date) = data.get("date") {
        let target_date = parse_date(date)?;
        if diet_exercises::delete_exercises_by_date(db, target_date).await? == 0 {
            return Err(format!("No exercise records found for {}", date));
        }
        return Ok("OK".to_string());
    }

    Err("ID or date required for deletion".to_string())
}

async fn read_exercise(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    reads::read_exercise(data, db).await
}

// ============================================================
// Weight actions
// ============================================================

async fn create_weight(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let measured_date = data
        .get("date")
        .cloned()
        .unwrap_or_else(effective_today_string);
    let height_cm = data
        .get("height_cm")
        .and_then(|v| v.parse().ok())
        .or_else(load_height_cm);
    diet_weights::create_weight(
        db,
        WeightCreateInput {
            measured_date: parse_date(&measured_date)?,
            weight: data
                .get("weight")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            skeletal_muscle_mass: data
                .get("skeletal_muscle_mass")
                .and_then(|v| v.parse().ok()),
            body_fat_percentage: data.get("body_fat_percentage").and_then(|v| v.parse().ok()),
            body_fat_mass: data.get("body_fat_mass").and_then(|v| v.parse().ok()),
            bmi: data.get("bmi").and_then(|v| v.parse().ok()),
            note: data.get("note").cloned(),
            height_cm,
        },
        DuplicateWeightStrategy::UpdateExisting,
    )
    .await?;
    Ok("OK".to_string())
}

async fn update_weight(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let patch = WeightPatch {
        measured_date: match data.get("date") {
            Some(date) => Some(parse_date(date)?),
            None => None,
        },
        weight: data.get("weight").and_then(|v| v.parse().ok()),
        skeletal_muscle_mass: data
            .get("skeletal_muscle_mass")
            .and_then(|v| v.parse().ok())
            .map(Some),
        body_fat_percentage: data
            .get("body_fat_percentage")
            .and_then(|v| v.parse().ok())
            .map(Some),
        body_fat_mass: data
            .get("body_fat_mass")
            .and_then(|v| v.parse().ok())
            .map(Some),
        bmi: data.get("bmi").and_then(|v| v.parse().ok()).map(Some),
        note: data.get("note").cloned().map(Some),
        height_cm: data
            .get("height_cm")
            .and_then(|v| v.parse().ok())
            .or_else(load_height_cm),
    };

    if let Some(id) = data.get("id") {
        diet_weights::update_weight_by_id(db, parse_i32(Some(id))?, patch).await?;
    } else if let Some(date) = data.get("date") {
        diet_weights::update_weight_by_date(db, parse_date(date)?, patch).await?;
    } else {
        return Err("체중 수정은 id 또는 date가 필요합니다.".to_string());
    }

    Ok("OK".to_string())
}

async fn delete_weight(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    if let Some(id) = data.get("id") {
        let id = parse_i32(Some(id))?;
        if !diet_weights::delete_weight_by_id(db, id).await? {
            return Err(format!("Weight record not found: {}", id));
        }
        return Ok("OK".to_string());
    }

    if let Some(date) = data.get("date") {
        let target_date = parse_date(date)?;
        if !diet_weights::delete_weight_by_date(db, target_date).await? {
            return Err(format!("No weight record found for {}", date));
        }
        return Ok("OK".to_string());
    }

    Err("ID or date required for deletion".to_string())
}

async fn create_daily_note(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let date = data
        .get("date")
        .cloned()
        .unwrap_or_else(effective_today_string);
    let target_date = parse_date(&date)?;
    let content = data
        .get("content")
        .or_else(|| data.get("note"))
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Daily note create requires content.".to_string())?;

    let result = diet_daily_notes::upsert_daily_note(db, target_date, content.to_string()).await?;

    if result.overwrote_previous {
        let previous = result.previous_content.unwrap_or_default();
        return Ok(format!(
            "Daily note {} overwritten. previous=\"{}\" new=\"{}\"",
            date, previous, content
        ));
    }

    Ok(format!("Daily note {} created: {}", date, content))
}

async fn read_daily_note(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    reads::read_daily_note(data, db).await
}

async fn delete_daily_note(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    let date = data
        .get("date")
        .cloned()
        .ok_or_else(|| "Daily note delete requires date.".to_string())?;
    let target_date = parse_date(&date)?;

    let existing = diet_daily_notes::get_daily_note_by_date(db, target_date).await?;
    let Some(existing) = existing else {
        return Err(format!("No daily note found for {}", date));
    };

    let deleted_content = existing.content.clone();
    if !diet_daily_notes::delete_daily_note_by_date(db, target_date).await? {
        return Err(format!("No daily note found for {}", date));
    }

    Ok(format!("Daily note {} deleted: {}", date, deleted_content))
}

async fn read_weight(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    reads::read_weight(data, db).await
}

// ============================================================
// Dashboard actions
// ============================================================

async fn read_dashboard_text(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    reads::read_dashboard_text(data, db).await
}

async fn read_dashboard_monthly_summary_text(
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    reads::read_dashboard_monthly_summary_text(data, db).await
}
