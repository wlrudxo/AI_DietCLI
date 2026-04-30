use chrono::Local;
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;

use crate::db::get_app_data_dir;

pub fn init_panic_hook() {
    std::panic::set_hook(Box::new(|panic_info| {
        let payload = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic payload".to_string()
        };

        let location = panic_info
            .location()
            .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()))
            .unwrap_or_else(|| "unknown location".to_string());

        let backtrace = std::backtrace::Backtrace::capture();
        log_line(&format!(
            "panic at {}: {}\nbacktrace:\n{}",
            location, payload, backtrace
        ));
    }));
}

pub fn log_line(message: &str) {
    let Ok(app_dir) = get_app_data_dir() else {
        return;
    };

    if create_dir_all(&app_dir).is_err() {
        return;
    }

    let log_path = app_dir.join("app.log");
    let mut file = match OpenOptions::new().create(true).append(true).open(log_path) {
        Ok(file) => file,
        Err(_) => return,
    };

    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let pid = std::process::id();
    let line = format!("[{}] pid={} {}\n", timestamp, pid, message);
    let _ = file.write_all(line.as_bytes());
}

pub fn log_exit(reason: &str) {
    log_line(&format!("app exit requested: {}", reason));
}
