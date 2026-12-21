use crate::application::matching_service::{apply_filters, score_heuristic, score_jobs};
use crate::application::search_usecase::execute_search;
use crate::domain::entities::{ApiSettings, AtsPresets, JobOffer, JobStatus, SearchFilter, SearchSummary, UserCriteria};
use crate::domain::ports::JobRepository;
use crate::infrastructure::ai_client::enrich_single_job_with_ai;
use crate::infrastructure::profile_import;
use crate::infrastructure::providers::ats::default_ats_presets;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

fn reset_ai_fields(job: &mut JobOffer) {
    job.ai_summary.clear();
    job.ai_pitch.clear();
    job.ai_missing_points.clear();
    job.ai_cover_letter.clear();
    job.ai_analyzed = false;
}

fn filter_or_all(jobs: Vec<JobOffer>, filter: Option<SearchFilter>) -> Vec<JobOffer> {
    match filter {
        Some(f) => apply_filters(jobs, &f),
        None => jobs,
    }
}

#[tauri::command]
pub fn get_criteria(repo: State<'_, Arc<dyn JobRepository>>) -> Result<UserCriteria, String> {
    repo.get_criteria()
}

#[tauri::command]
pub fn save_criteria(repo: State<'_, Arc<dyn JobRepository>>, criteria: UserCriteria) -> Result<(), String> {
    repo.save_criteria(&criteria)
}

#[tauri::command]
pub fn get_settings(repo: State<'_, Arc<dyn JobRepository>>) -> Result<ApiSettings, String> {
    repo.get_settings()
}

#[tauri::command]
pub fn save_settings(repo: State<'_, Arc<dyn JobRepository>>, settings: ApiSettings) -> Result<(), String> {
    repo.save_settings(&settings)
}

#[tauri::command]
pub fn get_ats_presets() -> AtsPresets {
    default_ats_presets()
}

#[tauri::command]
pub async fn search_jobs(
    app: AppHandle,
    repo: State<'_, Arc<dyn JobRepository>>,
    filter: Option<SearchFilter>,
) -> Result<(Vec<JobOffer>, SearchSummary), String> {
    execute_search(repo.inner().as_ref(), filter, |evt| {
        let _ = app.emit("search-progress", evt);
    })
    .await
}

#[tauri::command]
pub fn get_jobs(
    repo: State<'_, Arc<dyn JobRepository>>,
    filter: Option<SearchFilter>,
) -> Result<Vec<JobOffer>, String> {
    let all_jobs = repo.get_all_jobs()?;
    Ok(filter_or_all(all_jobs, filter))
}

#[tauri::command]
pub fn update_job_status(
    repo: State<'_, Arc<dyn JobRepository>>,
    id: String,
    status: JobStatus,
) -> Result<Option<JobOffer>, String> {
    repo.update_job_status(&id, status)
}

#[tauri::command]
pub fn add_job_comment(
    repo: State<'_, Arc<dyn JobRepository>>,
    id: String,
    content: String,
) -> Result<Option<JobOffer>, String> {
    repo.add_job_comment(&id, &content)
}

#[tauri::command]
pub fn delete_job_comment(
    repo: State<'_, Arc<dyn JobRepository>>,
    id: String,
    comment_id: String,
) -> Result<Option<JobOffer>, String> {
    repo.delete_job_comment(&id, &comment_id)
}

#[tauri::command]
pub fn rescore_saved_jobs(repo: State<'_, Arc<dyn JobRepository>>) -> Result<Vec<JobOffer>, String> {
    let criteria = repo.get_criteria()?;
    let mut jobs = repo.get_all_jobs()?;
    for job in jobs.iter_mut() {
        reset_ai_fields(job);
        score_heuristic(job, &criteria);
    }
    repo.upsert_jobs(&jobs)?;
    repo.get_all_jobs()
}

/// Re-run AI analysis on a single displayed offer (if `job_id` is passed),
/// or on the top 10 pending offers (`status == New`) matching the current filter.
#[tauri::command]
pub async fn reanalyze_ai_jobs(
    repo: State<'_, Arc<dyn JobRepository>>,
    job_id: Option<String>,
    filter: Option<SearchFilter>,
) -> Result<Vec<JobOffer>, String> {
    let criteria = repo.get_criteria()?;
    let settings = repo.get_settings()?;

    if let Some(target_id) = job_id {
        let mut all_jobs = repo.get_all_jobs()?;
        if let Some(job) = all_jobs.iter_mut().find(|j| j.id == target_id) {
            reset_ai_fields(job);
            score_heuristic(job, &criteria);
            enrich_single_job_with_ai(job, &criteria, &settings).await;
            repo.upsert_jobs(&[job.clone()])?;
        }
        return Ok(filter_or_all(repo.get_all_jobs()?, filter));
    }

    let ordered = filter_or_all(repo.get_all_jobs()?, filter.clone());
    let mut batch: Vec<JobOffer> = ordered
        .into_iter()
        .filter(|j| j.status == JobStatus::New)
        .take(10)
        .collect();
    for job in batch.iter_mut() {
        reset_ai_fields(job);
    }
    score_jobs(&mut batch, &criteria, &settings).await;
    repo.upsert_jobs(&batch)?;
    Ok(filter_or_all(repo.get_all_jobs()?, filter))
}

/// Ensure the top 10 pending offers for the current filter/sort have been AI-analyzed.
/// Sends ONE batch request only for those missing `ai_analyzed == true`.
#[tauri::command]
pub async fn ensure_ai_for_top_jobs(
    repo: State<'_, Arc<dyn JobRepository>>,
    filter: Option<SearchFilter>,
) -> Result<Vec<JobOffer>, String> {
    let ordered = filter_or_all(repo.get_all_jobs()?, filter.clone());
    let missing: Vec<JobOffer> = ordered
        .into_iter()
        .filter(|j| j.status == JobStatus::New)
        .take(10)
        .filter(|j| !j.ai_analyzed)
        .collect();

    if missing.is_empty() {
        return Ok(filter_or_all(repo.get_all_jobs()?, filter));
    }

    let criteria = repo.get_criteria()?;
    let settings = repo.get_settings()?;
    let mut batch = missing;
    score_jobs(&mut batch, &criteria, &settings).await;
    repo.upsert_jobs(&batch)?;
    Ok(filter_or_all(repo.get_all_jobs()?, filter))
}

#[tauri::command]
pub async fn classify_all_geo_scopes(
    repo: State<'_, Arc<dyn JobRepository>>,
) -> Result<Vec<JobOffer>, String> {
    let settings = repo.get_settings()?;
    let mut jobs = repo.get_all_jobs()?;
    crate::infrastructure::ai_client::classify_jobs_geo_scope(&mut jobs, &settings).await;
    repo.upsert_jobs(&jobs)?;
    repo.get_all_jobs()
}

#[tauri::command]
pub async fn fetch_company_info(
    repo: State<'_, Arc<dyn JobRepository>>,
    job_id: String,
) -> Result<Option<JobOffer>, String> {
    let criteria = repo.get_criteria()?;
    let settings = repo.get_settings()?;
    let mut jobs = repo.get_all_jobs()?;

    let Some(job) = jobs.iter_mut().find(|j| j.id == job_id) else {
        return Ok(None);
    };

    crate::infrastructure::ai_client::fetch_company_info_with_ai(job, &criteria, &settings).await?;
    let updated = job.clone();
    repo.upsert_jobs(&[updated.clone()])?;
    Ok(Some(updated))
}

#[tauri::command]
pub fn extract_cv_text(filename: String, bytes: Vec<u8>) -> Result<String, String> {
    profile_import::extract_cv_text(&filename, &bytes)
}

#[tauri::command]
pub fn clear_unseen_jobs(repo: State<'_, Arc<dyn JobRepository>>) -> Result<(), String> {
    repo.clear_unseen_jobs()
}
