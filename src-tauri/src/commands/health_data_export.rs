use chrono::Datelike;
use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use tauri::State;

use crate::db::models::{daily_note, exercise, exercise_note, meal, weight};

fn format_optional_decimal(value: Option<f64>) -> String {
    value
        .map(|v| format!("{v:.1}"))
        .unwrap_or_else(|| "-".to_string())
}

fn format_slope_with_count(points: &[(f64, f64)], unit: &str) -> String {
    let count = points.len();
    match calculate_slope(points) {
        Some(value) => format!("{value:+.4} {unit}/day (n={count})"),
        None => format!("insufficient data (n={count})"),
    }
}

fn calculate_slope(samples: &[(f64, f64)]) -> Option<f64> {
    if samples.len() < 3 {
        return None;
    }

    let n = samples.len() as f64;
    let sum_x: f64 = samples.iter().map(|(x, _)| *x).sum();
    let sum_y: f64 = samples.iter().map(|(_, y)| *y).sum();
    let mean_x = sum_x / n;
    let mean_y = sum_y / n;

    let numerator: f64 = samples
        .iter()
        .map(|(x, y)| (*x - mean_x) * (*y - mean_y))
        .sum();
    let denominator: f64 = samples.iter().map(|(x, _)| (*x - mean_x).powi(2)).sum();

    if denominator == 0.0 {
        None
    } else {
        Some(numerator / denominator)
    }
}

#[tauri::command]
pub async fn export_health_data_text(
    destination: String,
    db: State<'_, DatabaseConnection>,
) -> Result<String, String> {
    let today = chrono::Local::now().date_naive().to_string();
    let meals = meal::Entity::find()
        .order_by_asc(meal::Column::MealDate)
        .order_by_asc(meal::Column::CreatedAt)
        .all(&*db)
        .await
        .map_err(|e| format!("Failed to load meals: {}", e))?;

    let exercises = exercise::Entity::find()
        .order_by_asc(exercise::Column::ExerciseDate)
        .order_by_asc(exercise::Column::CreatedAt)
        .all(&*db)
        .await
        .map_err(|e| format!("Failed to load exercises: {}", e))?;

    let weights = weight::Entity::find()
        .order_by_asc(weight::Column::MeasuredDate)
        .order_by_asc(weight::Column::CreatedAt)
        .all(&*db)
        .await
        .map_err(|e| format!("Failed to load body metrics: {}", e))?;

    let notes = daily_note::Entity::find()
        .order_by_asc(daily_note::Column::NoteDate)
        .all(&*db)
        .await
        .map_err(|e| format!("Failed to load daily notes: {}", e))?;

    let exercise_notes = exercise_note::Entity::find()
        .order_by_asc(exercise_note::Column::NoteDate)
        .all(&*db)
        .await
        .map_err(|e| format!("Failed to load exercise notes: {}", e))?;

    let mut all_dates = BTreeSet::new();
    let mut meals_by_date: BTreeMap<String, Vec<meal::Model>> = BTreeMap::new();
    let mut exercises_by_date: BTreeMap<String, Vec<exercise::Model>> = BTreeMap::new();
    let mut weights_by_date: BTreeMap<String, weight::Model> = BTreeMap::new();
    let mut notes_by_date: BTreeMap<String, daily_note::Model> = BTreeMap::new();
    let mut exercise_notes_by_date: BTreeMap<String, exercise_note::Model> = BTreeMap::new();

    let mut monthly_meal_totals: HashMap<String, HashMap<String, i32>> = HashMap::new();
    let mut monthly_exercise_days: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut monthly_exercise_duration: HashMap<String, i32> = HashMap::new();
    let mut monthly_weight_samples: HashMap<String, Vec<(f64, weight::Model)>> = HashMap::new();

    for item in meals {
        let date = item.meal_date.to_string();
        let month = format!("{:04}-{:02}", item.meal_date.year(), item.meal_date.month());
        all_dates.insert(date.clone());
        meals_by_date.entry(date.clone()).or_default().push(item.clone());
        if date != today {
            *monthly_meal_totals
                .entry(month)
                .or_default()
                .entry(date)
                .or_default() += item.calories.unwrap_or(0);
        }
    }

    for item in exercises {
        let date = item.exercise_date.to_string();
        let month = format!(
            "{:04}-{:02}",
            item.exercise_date.year(),
            item.exercise_date.month()
        );
        all_dates.insert(date.clone());
        exercises_by_date.entry(date.clone()).or_default().push(item.clone());
        if date != today {
            monthly_exercise_days
                .entry(month.clone())
                .or_default()
                .insert(date);
            *monthly_exercise_duration.entry(month).or_default() += item.duration;
        }
    }

    for item in weights {
        let date = item.measured_date.to_string();
        let month = format!("{:04}-{:02}", item.measured_date.year(), item.measured_date.month());
        let day_index = item.measured_date.day0() as f64;
        all_dates.insert(date.clone());
        weights_by_date.insert(date, item.clone());
        if item.measured_date.to_string() != today {
            monthly_weight_samples
                .entry(month)
                .or_default()
                .push((day_index, item));
        }
    }

    for item in notes {
        let date = item.note_date.to_string();
        all_dates.insert(date.clone());
        notes_by_date.insert(date, item);
    }

    for item in exercise_notes {
        let date = item.note_date.to_string();
        all_dates.insert(date.clone());
        exercise_notes_by_date.insert(date, item);
    }

    let mut lines = vec![
        "# AI Diet Export".to_string(),
        format!("generatedAt: {}", chrono::Local::now().to_rfc3339()),
        String::new(),
    ];

    for date in &all_dates {
        lines.push(format!("## {}", date));

        if let Some(note) = notes_by_date.get(date) {
            lines.push("[Daily Note]".to_string());
            lines.push(format!("- {}", note.content));
            lines.push(String::new());
        }

        if let Some(weight) = weights_by_date.get(date) {
            lines.push("[Body Metrics]".to_string());
            let mut body_parts = vec![format!("weight {:.1} kg", weight.weight)];
            if let Some(value) = weight.skeletal_muscle_mass {
                body_parts.push(format!("smm {:.1} kg", value));
            }
            if let Some(value) = weight.body_fat_percentage {
                body_parts.push(format!("body_fat {:.1}%", value));
            }
            if let Some(value) = weight.body_fat_mass {
                body_parts.push(format!("fat_mass {:.1} kg", value));
            }
            if let Some(value) = weight.bmi {
                body_parts.push(format!("bmi {:.1}", value));
            }
            if let Some(note) = &weight.note {
                if !note.trim().is_empty() {
                    body_parts.push(format!("note: {}", note));
                }
            }
            lines.push(format!("- {}", body_parts.join(" | ")));
            lines.push(String::new());
        }

        if let Some(day_meals) = meals_by_date.get(date) {
            lines.push("[Meals]".to_string());
            let meal_total: i32 = day_meals.iter().map(|item| item.calories.unwrap_or(0)).sum();
            for item in day_meals {
                let mut meal_parts = vec![item.meal_type.clone(), item.food_name.clone()];
                if let Some(value) = item.calories {
                    meal_parts.push(format!("{} kcal", value));
                }
                if let Some(value) = item.protein {
                    meal_parts.push(format!("P {:.1}g", value));
                }
                if let Some(value) = item.carbs {
                    meal_parts.push(format!("C {:.1}g", value));
                }
                if let Some(value) = item.fat {
                    meal_parts.push(format!("F {:.1}g", value));
                }
                lines.push(format!("- {}", meal_parts.join(" | ")));
            }
            lines.push(format!("- meal total: {} kcal", meal_total));
            lines.push(String::new());
        }

        if let Some(day_exercises) = exercises_by_date.get(date) {
            lines.push("[Exercises]".to_string());
            let exercise_total: i32 = day_exercises.iter().map(|item| item.duration).sum();
            for item in day_exercises {
                lines.push(format!("- {} | {} min", item.exercise_name, item.duration));
            }
            lines.push(format!("- exercise total: {} min", exercise_total));
            lines.push(String::new());
        }

        if let Some(note) = exercise_notes_by_date.get(date) {
            lines.push("[Exercise Note]".to_string());
            if let Some(title) = &note.title {
                lines.push(format!("- title: {}", title));
            }
            lines.push(format!("- {}", note.content));
            lines.push(String::new());
        }
    }

    let mut months: BTreeSet<String> = BTreeSet::new();
    months.extend(monthly_meal_totals.keys().cloned());
    months.extend(monthly_exercise_days.keys().cloned());
    months.extend(monthly_weight_samples.keys().cloned());

    if !months.is_empty() {
        let total_meal_days = monthly_meal_totals.values().map(|days| days.len()).sum::<usize>();
        let total_meal_calories = monthly_meal_totals
            .values()
            .flat_map(|days| days.values())
            .sum::<i32>();
        let total_avg_intake = if total_meal_days > 0 {
            Some(total_meal_calories as f64 / total_meal_days as f64)
        } else {
            None
        };
        let total_exercise_days = monthly_exercise_days.values().map(|days| days.len()).sum::<usize>();
        let total_exercise_duration = monthly_exercise_duration.values().sum::<i32>();
        let total_weight_samples: Vec<(f64, f64)> = monthly_weight_samples
            .values()
            .flat_map(|samples| samples.iter().map(|(x, w)| (*x, w.weight)))
            .collect();
        let total_smm_samples: Vec<(f64, f64)> = monthly_weight_samples
            .values()
            .flat_map(|samples| {
                samples
                    .iter()
                    .filter_map(|(x, w)| w.skeletal_muscle_mass.map(|v| (*x, v)))
            })
            .collect();
        let total_body_fat_pct_samples: Vec<(f64, f64)> = monthly_weight_samples
            .values()
            .flat_map(|samples| {
                samples
                    .iter()
                    .filter_map(|(x, w)| w.body_fat_percentage.map(|v| (*x, v)))
            })
            .collect();
        let total_body_fat_mass_samples: Vec<(f64, f64)> = monthly_weight_samples
            .values()
            .flat_map(|samples| {
                samples
                    .iter()
                    .filter_map(|(x, w)| w.body_fat_mass.map(|v| (*x, v)))
            })
            .collect();
        let latest_overall = monthly_weight_samples
            .values()
            .flat_map(|samples| samples.iter())
            .max_by(|(_, a), (_, b)| a.measured_date.cmp(&b.measured_date));

        lines.push("## Total Summary".to_string());
        lines.push(String::new());
        lines.push(format!("- meal days: {}", total_meal_days));
        lines.push(format!(
            "- avg intake calories (recorded days): {}",
            total_avg_intake
                .map(|v| format!("{v:.0} kcal/day"))
                .unwrap_or_else(|| "no meal data".to_string())
        ));
        lines.push(format!("- exercise days: {}", total_exercise_days));
        lines.push(format!("- total exercise duration: {} min", total_exercise_duration));
        lines.push(format!(
            "- weight slope: {}",
            format_slope_with_count(&total_weight_samples, "kg")
        ));
        lines.push(format!(
            "- skeletal muscle slope: {}",
            format_slope_with_count(&total_smm_samples, "kg")
        ));
        lines.push(format!(
            "- body fat percentage slope: {}",
            format_slope_with_count(&total_body_fat_pct_samples, "%p")
        ));
        lines.push(format!(
            "- body fat mass slope: {}",
            format_slope_with_count(&total_body_fat_mass_samples, "kg")
        ));
        if let Some((_, latest)) = latest_overall {
            lines.push(format!(
                "- latest body metrics ({}): weight {} kg | smm {} kg | body_fat {}% | fat_mass {} kg",
                latest.measured_date,
                format_optional_decimal(Some(latest.weight)),
                format_optional_decimal(latest.skeletal_muscle_mass),
                format_optional_decimal(latest.body_fat_percentage),
                format_optional_decimal(latest.body_fat_mass)
            ));
        }
        lines.push(String::new());

        lines.push("## Monthly Summary".to_string());
        lines.push(String::new());
    }

    for month in months {
        let meal_days = monthly_meal_totals.get(&month);
        let meal_day_count = meal_days.map(|m| m.len()).unwrap_or(0);
        let days_in_month = month
            .split_once('-')
            .and_then(|(year, month)| {
                let year = year.parse::<i32>().ok()?;
                let month = month.parse::<u32>().ok()?;
                let start = chrono::NaiveDate::from_ymd_opt(year, month, 1)?;
                let next = if month == 12 {
                    chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)?
                } else {
                    chrono::NaiveDate::from_ymd_opt(year, month + 1, 1)?
                };
                Some((next - start).num_days())
            })
            .unwrap_or(0);
        let avg_intake = meal_days.and_then(|m| {
            if m.is_empty() {
                None
            } else {
                Some(m.values().sum::<i32>() as f64 / m.len() as f64)
            }
        });

        let exercise_days = monthly_exercise_days
            .get(&month)
            .map(|days| days.len())
            .unwrap_or(0);
        let total_exercise_duration = monthly_exercise_duration.get(&month).copied().unwrap_or(0);

        let weight_samples = monthly_weight_samples.get(&month).cloned().unwrap_or_default();
        let weight_points: Vec<(f64, f64)> =
            weight_samples.iter().map(|(x, w)| (*x, w.weight)).collect();
        let smm_points: Vec<(f64, f64)> = weight_samples
            .iter()
            .filter_map(|(x, w)| w.skeletal_muscle_mass.map(|v| (*x, v)))
            .collect();
        let body_fat_pct_points: Vec<(f64, f64)> = weight_samples
            .iter()
            .filter_map(|(x, w)| w.body_fat_percentage.map(|v| (*x, v)))
            .collect();
        let body_fat_mass_points: Vec<(f64, f64)> = weight_samples
            .iter()
            .filter_map(|(x, w)| w.body_fat_mass.map(|v| (*x, v)))
            .collect();

        lines.push(format!("[{}]", month));
        lines.push(format!("- meal days: {}/{}", meal_day_count, days_in_month));
        lines.push(format!(
            "- avg intake calories (recorded days): {}",
            avg_intake
                .map(|v| format!("{v:.0} kcal/day"))
                .unwrap_or_else(|| "no meal data".to_string())
        ));
        lines.push(format!("- exercise days: {}", exercise_days));
        lines.push(format!("- total exercise duration: {} min", total_exercise_duration));
        lines.push(format!(
            "- weight slope: {}",
            format_slope_with_count(&weight_points, "kg")
        ));
        lines.push(format!(
            "- skeletal muscle slope: {}",
            format_slope_with_count(&smm_points, "kg")
        ));
        lines.push(format!(
            "- body fat percentage slope: {}",
            format_slope_with_count(&body_fat_pct_points, "%p")
        ));
        lines.push(format!(
            "- body fat mass slope: {}",
            format_slope_with_count(&body_fat_mass_points, "kg")
        ));

        if let Some((_, latest)) = weight_samples.last() {
            lines.push(format!(
                "- latest body metrics ({}): weight {} kg | smm {} kg | body_fat {}% | fat_mass {} kg",
                latest.measured_date,
                format_optional_decimal(Some(latest.weight)),
                format_optional_decimal(latest.skeletal_muscle_mass),
                format_optional_decimal(latest.body_fat_percentage),
                format_optional_decimal(latest.body_fat_mass)
            ));
        }

        lines.push(String::new());
    }

    let output = lines.join("\n").trim().to_string() + "\n";
    fs::write(&destination, output).map_err(|e| format!("Failed to write export file: {}", e))?;
    Ok(format!("Health data exported to: {}", destination))
}
