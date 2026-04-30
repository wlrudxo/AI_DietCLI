use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};
use tauri_plugin_autostart::MacosLauncher;

// Database module
pub mod db;

// Commands module
pub mod commands;

// Domain services (diet, spend, etc.)
pub mod services;

// Action executor - routes to domain services
pub mod actions;

// Logging
pub mod logging;

const AUTO_BACKUP_INTERVAL_SECS: u64 = 6 * 60 * 60;
const AUTO_BACKUP_KEEP_COUNT: usize = 10;

fn sync_on_exit() {
    if let Err(err) = db::sync::sync_on_shutdown() {
        eprintln!("⚠️ Shutdown sync failed: {}", err);
        logging::log_line(&format!("shutdown sync failed: {}", err));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::init_panic_hook();
    logging::log_line("app starting");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .invoke_handler(tauri::generate_handler![
            // Meals
            commands::get_meals,
            commands::get_meal_by_id,
            commands::get_meals_by_date,
            commands::get_meal_stats,
            commands::create_meal,
            commands::update_meal,
            commands::delete_meal,
            commands::delete_meals_by_date,
            // Weights
            commands::get_weights,
            commands::get_weight_by_id,
            commands::get_weight_by_date,
            commands::create_weight,
            commands::update_weight,
            commands::update_weight_by_date,
            commands::delete_weight,
            commands::delete_weight_by_date,
            // Exercises
            commands::get_exercises,
            commands::get_exercise_by_id,
            commands::get_exercises_by_date,
            commands::get_exercise_stats,
            commands::create_exercise,
            commands::update_exercise,
            commands::delete_exercise,
            commands::delete_exercises_by_date,
            // Dashboard
            commands::get_dashboard,
            commands::get_weekly_dashboard,
            commands::get_daily_note_by_date,
            commands::create_daily_note,
            commands::delete_daily_note_by_date,
            commands::get_exercise_note_by_date,
            commands::create_exercise_note,
            commands::delete_exercise_note_by_date,
            // Settings
            commands::get_settings,
            commands::update_settings,
            commands::settings_health,
            commands::get_db_timestamp,
            commands::sync_db_on_shutdown,
            // Database Management
            commands::export_db,
            commands::export_health_data_text,
            commands::import_db,
            commands::get_db_info,
            commands::open_app_data_folder,
            commands::restore_backup,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                logging::log_exit(&format!("window close requested: {}", window.label()));
            }
        })
        .setup(|app| {
            logging::log_line("app setup begin");

            // Initialize database connection
            let db = tauri::async_runtime::block_on(async { db::init_db().await });

            match db {
                Ok(connection) => {
                    println!("✅ Database initialized successfully");
                    logging::log_line("database initialized successfully");
                    app.manage(connection);
                    start_periodic_backup();
                }
                Err(e) => {
                    eprintln!("❌ Database initialization failed: {}", e);
                    logging::log_line(&format!("database initialization failed: {}", e));
                    return Err(e.into());
                }
            }

            // 트레이 메뉴 생성
            let open_item = MenuItem::with_id(app, "open", "열기", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "종료", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

            // 트레이 아이콘 생성
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    use tauri::Emitter;
                    match event.id().as_ref() {
                        "open" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                                let _ = window.emit("tray-restore", ());
                            }
                        }
                        "quit" => {
                            logging::log_exit("tray menu quit");
                            sync_on_exit();
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    use tauri::Emitter;
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                            let _ = window.emit("tray-restore", ());
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn start_periodic_backup() {
    tauri::async_runtime::spawn(async move {
        let start_at = tokio::time::Instant::now()
            + std::time::Duration::from_secs(AUTO_BACKUP_INTERVAL_SECS);
        let mut interval = tokio::time::interval_at(
            start_at,
            std::time::Duration::from_secs(AUTO_BACKUP_INTERVAL_SECS),
        );

        loop {
            interval.tick().await;

            let settings = match commands::settings::load_settings() {
                Ok(settings) => settings,
                Err(err) => {
                    eprintln!("⚠️ Failed to load settings for auto backup: {}", err);
                    continue;
                }
            };

            if !settings.database_backup_enabled {
                continue;
            }

            if let Err(err) = db::sync::create_backup() {
                eprintln!("⚠️ Auto backup failed: {}", err);
                continue;
            }

            if let Err(err) = db::sync::cleanup_old_backups(AUTO_BACKUP_KEEP_COUNT) {
                eprintln!("⚠️ Auto backup cleanup failed: {}", err);
            }
        }
    });
}
