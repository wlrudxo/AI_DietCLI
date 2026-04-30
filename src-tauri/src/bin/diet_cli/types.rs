use std::path::PathBuf;

#[derive(Debug)]
pub struct Cli {
    pub db: Option<PathBuf>,
    pub config: Option<PathBuf>,
    pub resource: ResourceCommand,
}

#[derive(Debug)]
pub enum ResourceCommand {
    Help {
        text: String,
    },
    Meal(MealCommand),
    Exercise(ExerciseCommand),
    ExerciseNote(ExerciseNoteCommand),
    Weight(WeightCommand),
    DailyNote(DailyNoteCommand),
    Dashboard(DashboardCommand),
    Info(InfoCommand),
}

#[derive(Debug, Clone)]
pub enum ListSelector {
    All,
    Date(String),
    Days(i64),
    Range {
        start_date: String,
        end_date: String,
    },
}

#[derive(Debug)]
pub enum MealCommand {
    List {
        selector: ListSelector,
    },
    Get {
        id: i32,
    },
    Create {
        date: Option<String>,
        meal_type: String,
        name: String,
        calories: Option<i32>,
        protein: Option<f64>,
        carbs: Option<f64>,
        fat: Option<f64>,
    },
    Update {
        id: i32,
        date: Option<String>,
        meal_type: Option<String>,
        name: Option<String>,
        calories: Option<Option<i32>>,
        protein: Option<Option<f64>>,
        carbs: Option<Option<f64>>,
        fat: Option<Option<f64>>,
    },
    Delete {
        id: Option<i32>,
        date: Option<String>,
        name: Option<String>,
    },
    Stats {
        date: Option<String>,
    },
}

#[derive(Debug)]
pub enum ExerciseCommand {
    List {
        selector: ListSelector,
    },
    Get {
        id: i32,
    },
    Create {
        date: Option<String>,
        name: String,
        duration: i32,
    },
    Update {
        id: i32,
        date: Option<String>,
        name: Option<String>,
        duration: Option<i32>,
    },
    Delete {
        id: Option<i32>,
        date: Option<String>,
    },
    Stats {
        date: Option<String>,
    },
}

#[derive(Debug)]
pub enum ExerciseNoteCommand {
    Get {
        date: Option<String>,
    },
    Create {
        date: Option<String>,
        title: Option<String>,
        content: String,
    },
    Delete {
        date: Option<String>,
    },
}

#[derive(Debug)]
pub enum WeightCommand {
    List {
        selector: ListSelector,
    },
    Get {
        id: Option<i32>,
        date: Option<String>,
    },
    Create {
        date: Option<String>,
        weight: f64,
        skeletal_muscle_mass: Option<Option<f64>>,
        body_fat_percentage: Option<Option<f64>>,
        body_fat_mass: Option<Option<f64>>,
        bmi: Option<Option<f64>>,
        note: Option<Option<String>>,
        height_cm: Option<f64>,
    },
    Upsert {
        date: Option<String>,
        weight: f64,
        skeletal_muscle_mass: Option<Option<f64>>,
        body_fat_percentage: Option<Option<f64>>,
        body_fat_mass: Option<Option<f64>>,
        bmi: Option<Option<f64>>,
        note: Option<Option<String>>,
        height_cm: Option<f64>,
    },
    Update {
        id: Option<i32>,
        date: Option<String>,
        measured_date: Option<String>,
        weight: Option<f64>,
        skeletal_muscle_mass: Option<Option<f64>>,
        body_fat_percentage: Option<Option<f64>>,
        body_fat_mass: Option<Option<f64>>,
        bmi: Option<Option<f64>>,
        note: Option<Option<String>>,
        height_cm: Option<f64>,
    },
    Delete {
        id: Option<i32>,
        date: Option<String>,
    },
}

#[derive(Debug)]
pub enum DailyNoteCommand {
    Get {
        date: Option<String>,
    },
    Create {
        date: Option<String>,
        content: String,
    },
    Delete {
        date: Option<String>,
    },
}

#[derive(Debug)]
pub enum DashboardCommand {
    Read {
        date: Option<String>,
        days: Option<i32>,
        start_date: Option<String>,
        end_date: Option<String>,
    },
    MonthlySummary,
}

#[derive(Debug)]
pub enum InfoCommand {
    Show,
}

impl ResourceCommand {
    pub fn is_read_only(&self) -> bool {
        match self {
            ResourceCommand::Help { .. } => true,
            ResourceCommand::Meal(command) => command.is_read_only(),
            ResourceCommand::Exercise(command) => command.is_read_only(),
            ResourceCommand::ExerciseNote(command) => command.is_read_only(),
            ResourceCommand::Weight(command) => command.is_read_only(),
            ResourceCommand::DailyNote(command) => command.is_read_only(),
            ResourceCommand::Dashboard(_) => true,
            ResourceCommand::Info(_) => true,
        }
    }
}

impl MealCommand {
    fn is_read_only(&self) -> bool {
        matches!(
            self,
            MealCommand::List { .. } | MealCommand::Get { .. } | MealCommand::Stats { .. }
        )
    }
}

impl ExerciseCommand {
    fn is_read_only(&self) -> bool {
        matches!(
            self,
            ExerciseCommand::List { .. }
                | ExerciseCommand::Get { .. }
                | ExerciseCommand::Stats { .. }
        )
    }
}

impl ExerciseNoteCommand {
    fn is_read_only(&self) -> bool {
        matches!(self, ExerciseNoteCommand::Get { .. })
    }
}

impl WeightCommand {
    fn is_read_only(&self) -> bool {
        matches!(self, WeightCommand::List { .. } | WeightCommand::Get { .. })
    }
}

impl DailyNoteCommand {
    fn is_read_only(&self) -> bool {
        matches!(self, DailyNoteCommand::Get { .. })
    }
}
