use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ai_diet_lib::db;

#[path = "diet_cli/handlers/mod.rs"]
mod handlers;
#[path = "diet_cli/parser.rs"]
mod parser;
#[path = "diet_cli/payload.rs"]
mod payload;
#[path = "diet_cli/types.rs"]
mod types;

fn resolve_db_path(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    explicit.map(Ok).unwrap_or_else(db::get_db_path)
}

fn resolve_config_path(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    explicit.map(Ok).unwrap_or_else(db::get_config_path)
}

#[tokio::main]
async fn main() -> ExitCode {
    unsafe {
        env::set_var("AI_DIET_SILENT_DB_INIT", "1");
    }

    let raw_args: Vec<String> = env::args().skip(1).collect();
    let cli = match parser::parse_cli(&raw_args) {
        Ok(cli) => cli,
        Err(err) => {
            let fallback = PathBuf::from("<unknown>");
            return payload::print_error(&fallback, "cli.parse", err);
        }
    };

    if let types::ResourceCommand::Help { text } = &cli.resource {
        println!("{}", text);
        return ExitCode::SUCCESS;
    }

    let db_path = match resolve_db_path(cli.db.clone()) {
        Ok(path) => path,
        Err(err) => {
            let fallback = PathBuf::from("<unknown>");
            return payload::print_error(&fallback, "cli.init", err);
        }
    };
    let config_path = match resolve_config_path(cli.config.clone()) {
        Ok(path) => path,
        Err(err) => return payload::print_error(&db_path, "cli.init", err),
    };
    let db_conn_result = if cli.resource.is_read_only() {
        db::connect_db_read_only_at_path(Some(db_path.clone())).await
    } else {
        db::init_db_at_path(Some(db_path.clone())).await
    };
    let db_conn = match db_conn_result {
        Ok(conn) => conn,
        Err(err) => return payload::print_error(&db_path, "cli.init", err.to_string()),
    };

    match handlers::run(cli.resource, &db_conn, &db_path, &config_path).await {
        Ok(code) => code,
        Err((action, message)) => payload::print_error(&db_path, &action, message),
    }
}
