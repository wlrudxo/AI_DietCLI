// Shared utility functions for commands

use chrono::{Duration, Local, NaiveDate, NaiveDateTime, Timelike};

/// Parse date string in YYYY-MM-DD format
pub fn parse_date(date_str: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|e| format!("Invalid date format: {}", e))
}

/// Effective today (4am cutoff)
pub fn effective_today() -> NaiveDate {
    let now = Local::now();
    if now.hour() < 4 {
        (now - Duration::days(1)).date_naive()
    } else {
        now.date_naive()
    }
}

pub fn effective_today_string() -> String {
    effective_today().to_string()
}

/// Convert NaiveDate to string (YYYY-MM-DD)
pub fn to_date_string(date: &NaiveDate) -> String {
    date.to_string()
}

/// Convert NaiveDateTime to string
pub fn to_datetime_string(datetime: &NaiveDateTime) -> String {
    datetime.to_string()
}

/// Calculate body fat mass from weight and body fat percentage
pub fn calculate_body_fat_mass(weight_value: f64, body_fat_percentage: f64) -> f64 {
    weight_value * (body_fat_percentage / 100.0)
}

/// Calculate BMI from weight (kg) and height (cm)
pub fn calculate_bmi(weight_value: f64, height_cm: f64) -> Option<f64> {
    if height_cm <= 0.0 {
        return None;
    }
    let height_m = height_cm / 100.0;
    Some(weight_value / (height_m * height_m))
}
