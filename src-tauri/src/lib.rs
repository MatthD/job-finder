pub mod commands;
pub mod db;
pub mod dedup;
pub mod matching;
pub mod models;
pub mod providers;

use db::Database;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("Impossible de résoudre app_data_dir");
            let db_path = app_dir.join("job_finder.db");
            let database = Database::open(&db_path).expect("Impossible d'ouvrir SQLite");
            app.manage(database);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_criteria,
            commands::save_criteria,
            commands::get_settings,
            commands::save_settings,
            commands::search_jobs,
            commands::get_jobs,
            commands::update_job_status,
            commands::rescore_saved_jobs,
            commands::clear_unseen_jobs,
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors du lancement de Tauri");
}
