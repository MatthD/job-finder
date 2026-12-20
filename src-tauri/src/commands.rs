use crate::db::Database;
use crate::dedup::merge_and_deduplicate;
use crate::matching::{apply_filters, score_jobs};
use crate::models::{ApiSettings, JobOffer, JobStatus, SearchFilter, SearchSummary, UserCriteria};
use crate::providers::fetch_all_sources;
use tauri::State;

#[tauri::command]
pub fn get_criteria(db: State<'_, Database>) -> Result<UserCriteria, String> {
    db.get_criteria()
}

#[tauri::command]
pub fn save_criteria(db: State<'_, Database>, criteria: UserCriteria) -> Result<(), String> {
    db.save_criteria(&criteria)
}

#[tauri::command]
pub fn get_settings(db: State<'_, Database>) -> Result<ApiSettings, String> {
    db.get_settings()
}

#[tauri::command]
pub fn save_settings(db: State<'_, Database>, settings: ApiSettings) -> Result<(), String> {
    db.save_settings(&settings)
}

#[tauri::command]
pub async fn search_jobs(
    db: State<'_, Database>,
    filter: Option<SearchFilter>,
) -> Result<(Vec<JobOffer>, SearchSummary), String> {
    let criteria = db.get_criteria()?;
    let settings = db.get_settings()?;

    let (raw_jobs, source_counts, warnings) = fetch_all_sources(&criteria, &settings).await;
    let total_fetched = raw_jobs.len();

    let (mut deduped, duplicates_merged) = merge_and_deduplicate(raw_jobs);
    score_jobs(&mut deduped, &criteria, &settings).await;
    deduped.sort_by(|a, b| b.match_score.cmp(&a.match_score));

    db.upsert_jobs(&deduped)?;
    let all_jobs = db.get_all_jobs()?;

    let filtered = match filter {
        Some(f) => apply_filters(all_jobs, &f),
        None => all_jobs,
    };

    let summary = SearchSummary {
        total_fetched,
        total_after_dedup: deduped.len(),
        duplicates_merged,
        source_counts,
        warnings,
    };

    Ok((filtered, summary))
}

#[tauri::command]
pub fn get_jobs(
    db: State<'_, Database>,
    filter: Option<SearchFilter>,
) -> Result<Vec<JobOffer>, String> {
    let all_jobs = db.get_all_jobs()?;
    Ok(match filter {
        Some(f) => apply_filters(all_jobs, &f),
        None => all_jobs,
    })
}

#[tauri::command]
pub fn update_job_status(
    db: State<'_, Database>,
    id: String,
    status: JobStatus,
) -> Result<Option<JobOffer>, String> {
    db.update_job_status(&id, status)
}

#[tauri::command]
pub fn rescore_saved_jobs(db: State<'_, Database>) -> Result<Vec<JobOffer>, String> {
    let criteria = db.get_criteria()?;
    let mut jobs = db.get_all_jobs()?;
    for job in jobs.iter_mut() {
        crate::matching::score_heuristic(job, &criteria);
    }
    db.upsert_jobs(&jobs)?;
    db.get_all_jobs()
}

#[tauri::command]
pub fn clear_unseen_jobs(db: State<'_, Database>) -> Result<(), String> {
    db.clear_unseen_jobs()
}
