use std::path::PathBuf;

use crate::types::{
    Cli, DailyNoteCommand, DashboardCommand, ExerciseCommand, ExerciseNoteCommand, InfoCommand,
    ListSelector, MealCommand, ResourceCommand, WeightCommand,
};

fn usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] meal list [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] meal get ID",
        "  diet_cli [--db PATH] [--config PATH] meal create [--date YYYY-MM-DD] [--meal-type TYPE] --name NAME [--calories N] [--protein N] [--carbs N] [--fat N]",
        "  diet_cli [--db PATH] [--config PATH] meal update ID [--date YYYY-MM-DD] [--meal-type TYPE] [--name NAME] [--calories N|null] [--protein N|null] [--carbs N|null] [--fat N|null]",
        "  diet_cli [--db PATH] [--config PATH] meal delete (--id ID | --date YYYY-MM-DD [--name NAME])",
        "  diet_cli [--db PATH] [--config PATH] meal stats [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] exercise list [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] exercise get ID",
        "  diet_cli [--db PATH] [--config PATH] exercise create [--date YYYY-MM-DD] --name NAME [--duration MIN]",
        "  diet_cli [--db PATH] [--config PATH] exercise update ID [--date YYYY-MM-DD] [--name NAME] [--duration MIN]",
        "  diet_cli [--db PATH] [--config PATH] exercise delete (--id ID | --date YYYY-MM-DD)",
        "  diet_cli [--db PATH] [--config PATH] exercise stats [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] exercise_note get [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] exercise_note create [--date YYYY-MM-DD] [--title TEXT] --content TEXT",
        "  diet_cli [--db PATH] [--config PATH] exercise_note delete [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] weight list [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] weight get [ID | --date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] weight create [--date YYYY-MM-DD] --weight N [--skeletal-muscle-mass N|null] [--body-fat-percentage N|null] [--body-fat-mass N|null] [--bmi N|null] [--note TEXT|null] [--height-cm N]",
        "  diet_cli [--db PATH] [--config PATH] weight upsert [--date YYYY-MM-DD] --weight N [--skeletal-muscle-mass N|null] [--body-fat-percentage N|null] [--body-fat-mass N|null] [--bmi N|null] [--note TEXT|null] [--height-cm N]",
        "  diet_cli [--db PATH] [--config PATH] weight update [--id ID | --date YYYY-MM-DD] [--measured-date YYYY-MM-DD] [--weight N] [--skeletal-muscle-mass N|null] [--body-fat-percentage N|null] [--body-fat-mass N|null] [--bmi N|null] [--note TEXT|null] [--height-cm N]",
        "  diet_cli [--db PATH] [--config PATH] weight delete (--id ID | --date YYYY-MM-DD)",
        "  diet_cli [--db PATH] [--config PATH] daily_note get [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] daily_note create [--date YYYY-MM-DD] --content TEXT",
        "  diet_cli [--db PATH] [--config PATH] daily_note delete [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] dashboard read [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] dashboard monthly-summary",
        "  diet_cli [--db PATH] [--config PATH] info show",
    ]
    .join("\n")
}

fn meal_usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] meal list [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] meal get ID",
        "  diet_cli [--db PATH] [--config PATH] meal create [--date YYYY-MM-DD] [--meal-type TYPE] --name NAME [--calories N] [--protein N] [--carbs N] [--fat N]",
        "  diet_cli [--db PATH] [--config PATH] meal update ID [--date YYYY-MM-DD] [--meal-type TYPE] [--name NAME] [--calories N|null] [--protein N|null] [--carbs N|null] [--fat N|null]",
        "  diet_cli [--db PATH] [--config PATH] meal delete (--id ID | --date YYYY-MM-DD [--name NAME])",
        "  diet_cli [--db PATH] [--config PATH] meal stats [--date YYYY-MM-DD]",
    ]
    .join("\n")
}

fn exercise_usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] exercise list [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] exercise get ID",
        "  diet_cli [--db PATH] [--config PATH] exercise create [--date YYYY-MM-DD] --name NAME [--duration MIN]",
        "  diet_cli [--db PATH] [--config PATH] exercise update ID [--date YYYY-MM-DD] [--name NAME] [--duration MIN]",
        "  diet_cli [--db PATH] [--config PATH] exercise delete (--id ID | --date YYYY-MM-DD)",
        "  diet_cli [--db PATH] [--config PATH] exercise stats [--date YYYY-MM-DD]",
    ]
    .join("\n")
}

fn exercise_note_usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] exercise_note get [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] exercise_note create [--date YYYY-MM-DD] [--title TEXT] --content TEXT",
        "  diet_cli [--db PATH] [--config PATH] exercise_note delete [--date YYYY-MM-DD]",
    ]
    .join("\n")
}

fn weight_usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] weight list [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] weight get [ID | --date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] weight create [--date YYYY-MM-DD] --weight N [--skeletal-muscle-mass N|null] [--body-fat-percentage N|null] [--body-fat-mass N|null] [--bmi N|null] [--note TEXT|null] [--height-cm N]",
        "  diet_cli [--db PATH] [--config PATH] weight upsert [--date YYYY-MM-DD] --weight N [--skeletal-muscle-mass N|null] [--body-fat-percentage N|null] [--body-fat-mass N|null] [--bmi N|null] [--note TEXT|null] [--height-cm N]",
        "  diet_cli [--db PATH] [--config PATH] weight update [--id ID | --date YYYY-MM-DD] [--measured-date YYYY-MM-DD] [--weight N] [--skeletal-muscle-mass N|null] [--body-fat-percentage N|null] [--body-fat-mass N|null] [--bmi N|null] [--note TEXT|null] [--height-cm N]",
        "  diet_cli [--db PATH] [--config PATH] weight delete (--id ID | --date YYYY-MM-DD)",
    ]
    .join("\n")
}

fn daily_note_usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] daily_note get [--date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] daily_note create [--date YYYY-MM-DD] --content TEXT",
        "  diet_cli [--db PATH] [--config PATH] daily_note delete [--date YYYY-MM-DD]",
    ]
    .join("\n")
}

fn dashboard_usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] dashboard read [--date YYYY-MM-DD | --days N | --start-date YYYY-MM-DD --end-date YYYY-MM-DD]",
        "  diet_cli [--db PATH] [--config PATH] dashboard monthly-summary",
    ]
    .join("\n")
}

fn info_usage() -> String {
    [
        "usage:",
        "  diet_cli [--db PATH] [--config PATH] info show",
    ]
    .join("\n")
}

fn is_help_flag(value: &str) -> bool {
    matches!(value, "--help" | "-h" | "help")
}

fn parse_i32(value: &str, label: &str) -> Result<i32, String> {
    value
        .parse::<i32>()
        .map_err(|_| format!("invalid {}: {}", label, value))
}

fn parse_i64(value: &str, label: &str) -> Result<i64, String> {
    value
        .parse::<i64>()
        .map_err(|_| format!("invalid {}: {}", label, value))
}

fn parse_f64(value: &str, label: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .map_err(|_| format!("invalid {}: {}", label, value))
}

fn parse_nullable_i32(value: &str, label: &str) -> Result<Option<i32>, String> {
    if value.eq_ignore_ascii_case("null") {
        Ok(None)
    } else {
        parse_i32(value, label).map(Some)
    }
}

fn parse_nullable_f64(value: &str, label: &str) -> Result<Option<f64>, String> {
    if value.eq_ignore_ascii_case("null") {
        Ok(None)
    } else {
        parse_f64(value, label).map(Some)
    }
}

fn parse_nullable_text(value: &str) -> Option<String> {
    if value.eq_ignore_ascii_case("null") {
        None
    } else {
        Some(value.to_string())
    }
}

fn parse_path_flag(flag: &str, args: &[String], index: &mut usize) -> Result<PathBuf, String> {
    *index += 1;
    let value = args
        .get(*index)
        .ok_or_else(|| format!("{} requires a value", flag))?;
    Ok(PathBuf::from(value))
}

fn parse_value_flag(flag: &str, args: &[String], index: &mut usize) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{} requires a value", flag))
}

fn parse_list_selector(
    args: &[String],
    index: &mut usize,
    resource: &str,
    default_selector: ListSelector,
) -> Result<ListSelector, String> {
    let mut date = None;
    let mut days = None;
    let mut start_date = None;
    let mut end_date = None;

    while let Some(arg) = args.get(*index) {
        match arg.as_str() {
            "--date" => {
                date = Some(parse_value_flag("--date", args, index)?);
                *index += 1;
            }
            "--days" => {
                days = Some(parse_i64(
                    &parse_value_flag("--days", args, index)?,
                    "days",
                )?);
                *index += 1;
            }
            "--start-date" => {
                start_date = Some(parse_value_flag("--start-date", args, index)?);
                *index += 1;
            }
            "--end-date" => {
                end_date = Some(parse_value_flag("--end-date", args, index)?);
                *index += 1;
            }
            _ => return Err(format!("unknown option for {} list: {}", resource, arg)),
        }
    }

    let selector_count = usize::from(date.is_some())
        + usize::from(days.is_some())
        + usize::from(start_date.is_some() || end_date.is_some());
    if selector_count > 1 {
        return Err(format!(
            "{} list accepts only one selector: --date, --days, or --start-date/--end-date",
            resource
        ));
    }

    if let Some(date) = date {
        return Ok(ListSelector::Date(date));
    }
    if let Some(days) = days {
        if days <= 0 {
            return Err("--days must be >= 1".to_string());
        }
        return Ok(ListSelector::Days(days));
    }
    match (start_date, end_date) {
        (Some(start_date), Some(end_date)) => Ok(ListSelector::Range {
            start_date,
            end_date,
        }),
        (Some(_), None) | (None, Some(_)) => {
            Err("--start-date and --end-date must be used together".to_string())
        }
        (None, None) => Ok(default_selector),
    }
}

pub fn parse_cli(args: &[String]) -> Result<Cli, String> {
    let mut index = 0;
    let mut db_path = None;
    let mut config_path = None;

    while let Some(arg) = args.get(index) {
        match arg.as_str() {
            "--db" => {
                db_path = Some(parse_path_flag("--db", args, &mut index)?);
                index += 1;
            }
            "--config" => {
                config_path = Some(parse_path_flag("--config", args, &mut index)?);
                index += 1;
            }
            _ => break,
        }
    }

    if args.get(index).is_none() {
        return Ok(Cli {
            db: db_path,
            config: config_path,
            resource: ResourceCommand::Help { text: usage() },
        });
    }

    if let Some(arg) = args.get(index) {
        if is_help_flag(arg) {
            return Ok(Cli {
                db: db_path,
                config: config_path,
                resource: ResourceCommand::Help { text: usage() },
            });
        }
    }

    let resource = args.get(index).ok_or_else(usage)?.as_str();
    let tail = &args[index + 1..];

    let resource = match resource {
        "meal" if tail.is_empty() || tail.first().is_some_and(|value| is_help_flag(value)) => {
            ResourceCommand::Help { text: meal_usage() }
        }
        "meal" => ResourceCommand::Meal(parse_meal(tail)?),
        "exercise" if tail.is_empty() || tail.first().is_some_and(|value| is_help_flag(value)) => {
            ResourceCommand::Help {
                text: exercise_usage(),
            }
        }
        "exercise" => ResourceCommand::Exercise(parse_exercise(tail)?),
        "exercise_note" | "exercise-note" | "workout_note" | "workout-note"
            if tail.is_empty() || tail.first().is_some_and(|value| is_help_flag(value)) =>
        {
            ResourceCommand::Help {
                text: exercise_note_usage(),
            }
        }
        "exercise_note" | "exercise-note" | "workout_note" | "workout-note" => {
            ResourceCommand::ExerciseNote(parse_exercise_note(tail)?)
        }
        "weight" if tail.is_empty() || tail.first().is_some_and(|value| is_help_flag(value)) => {
            ResourceCommand::Help {
                text: weight_usage(),
            }
        }
        "weight" => ResourceCommand::Weight(parse_weight(tail)?),
        "daily_note" | "note"
            if tail.is_empty() || tail.first().is_some_and(|value| is_help_flag(value)) =>
        {
            ResourceCommand::Help {
                text: daily_note_usage(),
            }
        }
        "daily_note" | "note" => ResourceCommand::DailyNote(parse_daily_note(tail)?),
        "dashboard" if tail.is_empty() || tail.first().is_some_and(|value| is_help_flag(value)) => {
            ResourceCommand::Help {
                text: dashboard_usage(),
            }
        }
        "dashboard" => ResourceCommand::Dashboard(parse_dashboard(tail)?),
        "info" if tail.is_empty() || tail.first().is_some_and(|value| is_help_flag(value)) => {
            ResourceCommand::Help { text: info_usage() }
        }
        "info" => ResourceCommand::Info(parse_info(tail)?),
        _ => return Err(format!("unknown resource: {}\n\n{}", resource, usage())),
    };

    Ok(Cli {
        db: db_path,
        config: config_path,
        resource,
    })
}

fn parse_meal(args: &[String]) -> Result<MealCommand, String> {
    let operation = args.first().ok_or_else(usage)?;
    match operation.as_str() {
        "list" => {
            let mut index = 1;
            let selector = parse_list_selector(args, &mut index, "meal", ListSelector::All)?;
            Ok(MealCommand::List { selector })
        }
        "get" | "show" => {
            let id = args
                .get(1)
                .ok_or_else(|| "meal get requires id".to_string())
                .and_then(|value| parse_i32(value, "id"))?;
            if args.len() > 2 {
                return Err("meal get accepts only one id".to_string());
            }
            Ok(MealCommand::Get { id })
        }
        "create" | "add" => {
            let mut date = None;
            let mut meal_type = "snack".to_string();
            let mut name = None;
            let mut calories = None;
            let mut protein = None;
            let mut carbs = None;
            let mut fat = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--meal-type" => {
                        meal_type = parse_value_flag("--meal-type", args, &mut index)?;
                        index += 1;
                    }
                    "--name" => {
                        name = Some(parse_value_flag("--name", args, &mut index)?);
                        index += 1;
                    }
                    "--calories" => {
                        calories = parse_nullable_i32(
                            &parse_value_flag("--calories", args, &mut index)?,
                            "calories",
                        )?;
                        index += 1;
                    }
                    "--protein" => {
                        protein = parse_nullable_f64(
                            &parse_value_flag("--protein", args, &mut index)?,
                            "protein",
                        )?;
                        index += 1;
                    }
                    "--carbs" => {
                        carbs = parse_nullable_f64(
                            &parse_value_flag("--carbs", args, &mut index)?,
                            "carbs",
                        )?;
                        index += 1;
                    }
                    "--fat" => {
                        fat =
                            parse_nullable_f64(&parse_value_flag("--fat", args, &mut index)?, "fat")?;
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for meal create: {}", arg)),
                }
            }
            Ok(MealCommand::Create {
                date,
                meal_type,
                name: name.ok_or_else(|| "meal create requires --name".to_string())?,
                calories,
                protein,
                carbs,
                fat,
            })
        }
        "update" => {
            let id = args
                .get(1)
                .ok_or_else(|| "meal update requires id".to_string())
                .and_then(|value| parse_i32(value, "id"))?;
            let mut date = None;
            let mut meal_type = None;
            let mut name = None;
            let mut calories = None;
            let mut protein = None;
            let mut carbs = None;
            let mut fat = None;
            let mut index = 2;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--meal-type" => {
                        meal_type = Some(parse_value_flag("--meal-type", args, &mut index)?);
                        index += 1;
                    }
                    "--name" => {
                        name = Some(parse_value_flag("--name", args, &mut index)?);
                        index += 1;
                    }
                    "--calories" => {
                        calories = Some(parse_nullable_i32(
                            &parse_value_flag("--calories", args, &mut index)?,
                            "calories",
                        )?);
                        index += 1;
                    }
                    "--protein" => {
                        protein = Some(parse_nullable_f64(
                            &parse_value_flag("--protein", args, &mut index)?,
                            "protein",
                        )?);
                        index += 1;
                    }
                    "--carbs" => {
                        carbs = Some(parse_nullable_f64(
                            &parse_value_flag("--carbs", args, &mut index)?,
                            "carbs",
                        )?);
                        index += 1;
                    }
                    "--fat" => {
                        fat = Some(parse_nullable_f64(
                            &parse_value_flag("--fat", args, &mut index)?,
                            "fat",
                        )?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for meal update: {}", arg)),
                }
            }
            Ok(MealCommand::Update {
                id,
                date,
                meal_type,
                name,
                calories,
                protein,
                carbs,
                fat,
            })
        }
        "delete" => {
            let mut id = None;
            let mut date = None;
            let mut name = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--id" => {
                        id = Some(parse_i32(&parse_value_flag("--id", args, &mut index)?, "id")?);
                        index += 1;
                    }
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--name" => {
                        name = Some(parse_value_flag("--name", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for meal delete: {}", arg)),
                }
            }
            Ok(MealCommand::Delete { id, date, name })
        }
        "stats" => {
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for meal stats: {}", arg)),
                }
            }
            Ok(MealCommand::Stats { date })
        }
        _ => Err(format!("unknown meal operation: {}", operation)),
    }
}

fn parse_exercise(args: &[String]) -> Result<ExerciseCommand, String> {
    let operation = args.first().ok_or_else(usage)?;
    match operation.as_str() {
        "list" => {
            let mut index = 1;
            let selector = parse_list_selector(args, &mut index, "exercise", ListSelector::All)?;
            Ok(ExerciseCommand::List { selector })
        }
        "get" | "show" => {
            let id = args
                .get(1)
                .ok_or_else(|| "exercise get requires id".to_string())
                .and_then(|value| parse_i32(value, "id"))?;
            if args.len() > 2 {
                return Err("exercise get accepts only one id".to_string());
            }
            Ok(ExerciseCommand::Get { id })
        }
        "create" | "add" => {
            let mut date = None;
            let mut name = None;
            let mut duration = 0;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--name" => {
                        name = Some(parse_value_flag("--name", args, &mut index)?);
                        index += 1;
                    }
                    "--duration" => {
                        duration = parse_i32(
                            &parse_value_flag("--duration", args, &mut index)?,
                            "duration",
                        )?;
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for exercise create: {}", arg)),
                }
            }
            Ok(ExerciseCommand::Create {
                date,
                name: name.ok_or_else(|| "exercise create requires --name".to_string())?,
                duration,
            })
        }
        "update" => {
            let id = args
                .get(1)
                .ok_or_else(|| "exercise update requires id".to_string())
                .and_then(|value| parse_i32(value, "id"))?;
            let mut date = None;
            let mut name = None;
            let mut duration = None;
            let mut index = 2;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--name" => {
                        name = Some(parse_value_flag("--name", args, &mut index)?);
                        index += 1;
                    }
                    "--duration" => {
                        duration = Some(parse_i32(
                            &parse_value_flag("--duration", args, &mut index)?,
                            "duration",
                        )?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for exercise update: {}", arg)),
                }
            }
            Ok(ExerciseCommand::Update {
                id,
                date,
                name,
                duration,
            })
        }
        "delete" => {
            let mut id = None;
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--id" => {
                        id = Some(parse_i32(&parse_value_flag("--id", args, &mut index)?, "id")?);
                        index += 1;
                    }
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for exercise delete: {}", arg)),
                }
            }
            Ok(ExerciseCommand::Delete { id, date })
        }
        "stats" => {
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for exercise stats: {}", arg)),
                }
            }
            Ok(ExerciseCommand::Stats { date })
        }
        _ => Err(format!("unknown exercise operation: {}", operation)),
    }
}

fn parse_exercise_note(args: &[String]) -> Result<ExerciseNoteCommand, String> {
    let operation = args.first().ok_or_else(usage)?;
    match operation.as_str() {
        "get" | "show" => {
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for exercise_note get: {}", arg)),
                }
            }
            Ok(ExerciseNoteCommand::Get { date })
        }
        "create" | "add" => {
            let mut date = None;
            let mut title = None;
            let mut content = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--title" => {
                        title = Some(parse_value_flag("--title", args, &mut index)?);
                        index += 1;
                    }
                    "--content" => {
                        content = Some(parse_value_flag("--content", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for exercise_note create: {}", arg)),
                }
            }
            Ok(ExerciseNoteCommand::Create {
                date,
                title,
                content: content
                    .ok_or_else(|| "exercise_note create requires --content".to_string())?,
            })
        }
        "delete" => {
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for exercise_note delete: {}", arg)),
                }
            }
            Ok(ExerciseNoteCommand::Delete { date })
        }
        _ => Err(format!("unknown exercise_note operation: {}", operation)),
    }
}

fn parse_weight(args: &[String]) -> Result<WeightCommand, String> {
    let operation = args.first().ok_or_else(usage)?;
    match operation.as_str() {
        "list" => {
            let mut index = 1;
            let selector = parse_list_selector(args, &mut index, "weight", ListSelector::Days(7))?;
            Ok(WeightCommand::List { selector })
        }
        "get" | "show" => {
            let mut id = None;
            let mut date = None;
            let mut index = 1;
            if let Some(value) = args.get(index) {
                if !value.starts_with("--") {
                    id = Some(parse_i32(value, "id")?);
                    index += 1;
                }
            }
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for weight get: {}", arg)),
                }
            }
            Ok(WeightCommand::Get { id, date })
        }
        "create" | "upsert" => {
            let mut date = None;
            let mut weight = None;
            let mut skeletal_muscle_mass = None;
            let mut body_fat_percentage = None;
            let mut body_fat_mass = None;
            let mut bmi = None;
            let mut note = None;
            let mut height_cm = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--weight" => {
                        weight = Some(parse_f64(
                            &parse_value_flag("--weight", args, &mut index)?,
                            "weight",
                        )?);
                        index += 1;
                    }
                    "--skeletal-muscle-mass" => {
                        skeletal_muscle_mass = Some(parse_nullable_f64(
                            &parse_value_flag("--skeletal-muscle-mass", args, &mut index)?,
                            "skeletal-muscle-mass",
                        )?);
                        index += 1;
                    }
                    "--body-fat-percentage" => {
                        body_fat_percentage = Some(parse_nullable_f64(
                            &parse_value_flag("--body-fat-percentage", args, &mut index)?,
                            "body-fat-percentage",
                        )?);
                        index += 1;
                    }
                    "--body-fat-mass" => {
                        body_fat_mass = Some(parse_nullable_f64(
                            &parse_value_flag("--body-fat-mass", args, &mut index)?,
                            "body-fat-mass",
                        )?);
                        index += 1;
                    }
                    "--bmi" => {
                        bmi = Some(parse_nullable_f64(
                            &parse_value_flag("--bmi", args, &mut index)?,
                            "bmi",
                        )?);
                        index += 1;
                    }
                    "--note" => {
                        note =
                            Some(parse_nullable_text(&parse_value_flag("--note", args, &mut index)?));
                        index += 1;
                    }
                    "--height-cm" => {
                        height_cm = Some(parse_f64(
                            &parse_value_flag("--height-cm", args, &mut index)?,
                            "height-cm",
                        )?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for weight {}: {}", operation, arg)),
                }
            }
            let weight = weight.ok_or_else(|| format!("weight {} requires --weight", operation))?;
            if operation == "create" {
                Ok(WeightCommand::Create {
                    date,
                    weight,
                    skeletal_muscle_mass,
                    body_fat_percentage,
                    body_fat_mass,
                    bmi,
                    note,
                    height_cm,
                })
            } else {
                Ok(WeightCommand::Upsert {
                    date,
                    weight,
                    skeletal_muscle_mass,
                    body_fat_percentage,
                    body_fat_mass,
                    bmi,
                    note,
                    height_cm,
                })
            }
        }
        "update" => {
            let mut id = None;
            let mut date = None;
            let mut measured_date = None;
            let mut weight = None;
            let mut skeletal_muscle_mass = None;
            let mut body_fat_percentage = None;
            let mut body_fat_mass = None;
            let mut bmi = None;
            let mut note = None;
            let mut height_cm = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--id" => {
                        id = Some(parse_i32(&parse_value_flag("--id", args, &mut index)?, "id")?);
                        index += 1;
                    }
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--measured-date" => {
                        measured_date = Some(parse_value_flag("--measured-date", args, &mut index)?);
                        index += 1;
                    }
                    "--weight" => {
                        weight = Some(parse_f64(
                            &parse_value_flag("--weight", args, &mut index)?,
                            "weight",
                        )?);
                        index += 1;
                    }
                    "--skeletal-muscle-mass" => {
                        skeletal_muscle_mass = Some(parse_nullable_f64(
                            &parse_value_flag("--skeletal-muscle-mass", args, &mut index)?,
                            "skeletal-muscle-mass",
                        )?);
                        index += 1;
                    }
                    "--body-fat-percentage" => {
                        body_fat_percentage = Some(parse_nullable_f64(
                            &parse_value_flag("--body-fat-percentage", args, &mut index)?,
                            "body-fat-percentage",
                        )?);
                        index += 1;
                    }
                    "--body-fat-mass" => {
                        body_fat_mass = Some(parse_nullable_f64(
                            &parse_value_flag("--body-fat-mass", args, &mut index)?,
                            "body-fat-mass",
                        )?);
                        index += 1;
                    }
                    "--bmi" => {
                        bmi = Some(parse_nullable_f64(
                            &parse_value_flag("--bmi", args, &mut index)?,
                            "bmi",
                        )?);
                        index += 1;
                    }
                    "--note" => {
                        note =
                            Some(parse_nullable_text(&parse_value_flag("--note", args, &mut index)?));
                        index += 1;
                    }
                    "--height-cm" => {
                        height_cm = Some(parse_f64(
                            &parse_value_flag("--height-cm", args, &mut index)?,
                            "height-cm",
                        )?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for weight update: {}", arg)),
                }
            }
            Ok(WeightCommand::Update {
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
            })
        }
        "delete" => {
            let mut id = None;
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--id" => {
                        id = Some(parse_i32(&parse_value_flag("--id", args, &mut index)?, "id")?);
                        index += 1;
                    }
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for weight delete: {}", arg)),
                }
            }
            Ok(WeightCommand::Delete { id, date })
        }
        _ => Err(format!("unknown weight operation: {}", operation)),
    }
}

fn parse_daily_note(args: &[String]) -> Result<DailyNoteCommand, String> {
    let operation = args.first().ok_or_else(usage)?;
    match operation.as_str() {
        "get" | "show" => {
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for daily_note get: {}", arg)),
                }
            }
            Ok(DailyNoteCommand::Get { date })
        }
        "create" | "add" => {
            let mut date = None;
            let mut content = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--content" => {
                        content = Some(parse_value_flag("--content", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for daily_note create: {}", arg)),
                }
            }
            Ok(DailyNoteCommand::Create {
                date,
                content: content.ok_or_else(|| "daily_note create requires --content".to_string())?,
            })
        }
        "delete" => {
            let mut date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for daily_note delete: {}", arg)),
                }
            }
            Ok(DailyNoteCommand::Delete { date })
        }
        _ => Err(format!("unknown daily_note operation: {}", operation)),
    }
}

fn parse_dashboard(args: &[String]) -> Result<DashboardCommand, String> {
    let operation = args.first().ok_or_else(usage)?;
    match operation.as_str() {
        "read" => {
            let mut date = None;
            let mut days = None;
            let mut start_date = None;
            let mut end_date = None;
            let mut index = 1;
            while let Some(arg) = args.get(index) {
                match arg.as_str() {
                    "--date" => {
                        date = Some(parse_value_flag("--date", args, &mut index)?);
                        index += 1;
                    }
                    "--days" => {
                        days = Some(parse_i32(
                            &parse_value_flag("--days", args, &mut index)?,
                            "days",
                        )?);
                        index += 1;
                    }
                    "--start-date" => {
                        start_date = Some(parse_value_flag("--start-date", args, &mut index)?);
                        index += 1;
                    }
                    "--end-date" => {
                        end_date = Some(parse_value_flag("--end-date", args, &mut index)?);
                        index += 1;
                    }
                    _ => return Err(format!("unknown option for dashboard read: {}", arg)),
                }
            }
            Ok(DashboardCommand::Read {
                date,
                days,
                start_date,
                end_date,
            })
        }
        "monthly-summary" => Ok(DashboardCommand::MonthlySummary),
        _ => Err(format!("unknown dashboard operation: {}", operation)),
    }
}

fn parse_info(args: &[String]) -> Result<InfoCommand, String> {
    match args.first().map(|value| value.as_str()) {
        Some("show") => Ok(InfoCommand::Show),
        Some(other) => Err(format!("unknown info operation: {}", other)),
        None => Err(usage()),
    }
}
