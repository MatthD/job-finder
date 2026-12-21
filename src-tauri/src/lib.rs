pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

use domain::ports::JobRepository;
use infrastructure::sqlite_repo::SqliteJobRepository;
use presentation::commands;
use std::sync::Arc;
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
            let repo: Arc<dyn JobRepository> =
                Arc::new(SqliteJobRepository::open(&db_path).expect("Impossible d'ouvrir SQLite"));
            app.manage(repo);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_criteria,
            commands::save_criteria,
            commands::get_settings,
            commands::save_settings,
            commands::get_ats_presets,
            commands::search_jobs,
            commands::get_jobs,
            commands::update_job_status,
            commands::add_job_comment,
            commands::delete_job_comment,
            commands::rescore_saved_jobs,
            commands::reanalyze_ai_jobs,
            commands::ensure_ai_for_top_jobs,
            commands::classify_all_geo_scopes,
            commands::fetch_company_info,
            commands::extract_cv_text,
            commands::clear_unseen_jobs,
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors du lancement de Tauri");
}
