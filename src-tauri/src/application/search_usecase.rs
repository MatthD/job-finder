use crate::application::dedup_service::merge_and_deduplicate;
use crate::application::matching_service::{apply_filters, score_heuristic};
use crate::domain::entities::{JobOffer, JobStatus, SearchFilter, SearchSummary};
use crate::domain::ports::JobRepository;
use crate::infrastructure::ai_client::{classify_jobs_geo_scope, score_all_jobs_with_ai};
use crate::infrastructure::providers::fetch_all_sources_with_progress;
use serde::Serialize;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, Serialize)]
pub struct SearchProgressEvent {
    pub phase: String, // "fetching" | "provider_done" | "dedup" | "geo" | "scoring" | "done"
    pub provider: String,
    pub fetched_so_far: usize,
    pub provider_count: usize,
    pub skipped: bool,
    pub unique_count: usize,
    pub duplicates_merged: usize,
}

pub async fn execute_search<F>(
    repo: &dyn JobRepository,
    filter: Option<SearchFilter>,
    emit_progress: F,
) -> Result<(Vec<JobOffer>, SearchSummary), String>
where
    F: Fn(SearchProgressEvent) + Sync,
{
    let criteria = repo.get_criteria()?;
    let settings = repo.get_settings()?;

    emit_progress(SearchProgressEvent {
        phase: "fetching".to_string(),
        provider: String::new(),
        fetched_so_far: 0,
        provider_count: 0,
        skipped: false,
        unique_count: 0,
        duplicates_merged: 0,
    });

    let fetched_counter = AtomicUsize::new(0);
    let (raw_jobs, source_counts, warnings) =
        fetch_all_sources_with_progress(&criteria, &settings, |name, count, skipped| {
            let total = fetched_counter.fetch_add(count, Ordering::Relaxed) + count;
            emit_progress(SearchProgressEvent {
                phase: "provider_done".to_string(),
                provider: name.to_string(),
                fetched_so_far: total,
                provider_count: count,
                skipped,
                unique_count: 0,
                duplicates_merged: 0,
            });
        })
        .await;
    let total_fetched = raw_jobs.len();

    emit_progress(SearchProgressEvent {
        phase: "dedup".to_string(),
        provider: String::new(),
        fetched_so_far: total_fetched,
        provider_count: 0,
        skipped: false,
        unique_count: 0,
        duplicates_merged: 0,
    });

    // Keep tracked offers (status != New) FIRST so they stay canonical and are merged rather than overwritten
    let existing_all = repo.get_all_jobs()?;
    let tracked_existing: Vec<JobOffer> = existing_all
        .into_iter()
        .filter(|j| j.status != JobStatus::New)
        .collect();
    let tracked_count = tracked_existing.len();

    let mut combined = tracked_existing;
    combined.extend(raw_jobs);

    let (deduped, duplicates_merged) = merge_and_deduplicate(combined);

    // Only rescore & AI-process pending (`New`) offers so tracked offers stay untouched
    let (tracked_merged, mut new_offers): (Vec<JobOffer>, Vec<JobOffer>) = deduped
        .into_iter()
        .partition(|j| j.status != JobStatus::New);

    for job in &mut new_offers {
        score_heuristic(job, &criteria);
    }

    emit_progress(SearchProgressEvent {
        phase: "geo".to_string(),
        provider: String::new(),
        fetched_so_far: total_fetched,
        provider_count: 0,
        skipped: false,
        unique_count: new_offers.len() + tracked_merged.len().saturating_sub(tracked_count),
        duplicates_merged,
    });
    classify_jobs_geo_scope(&mut new_offers, &settings).await;

    emit_progress(SearchProgressEvent {
        phase: "scoring".to_string(),
        provider: String::new(),
        fetched_so_far: total_fetched,
        provider_count: 0,
        skipped: false,
        unique_count: new_offers.len() + tracked_merged.len().saturating_sub(tracked_count),
        duplicates_merged,
    });
    score_all_jobs_with_ai(&mut new_offers, &criteria, &settings).await;
    new_offers.sort_by(|a, b| b.match_score.cmp(&a.match_score));

    // Persist tracked offers (with any newly merged sources/URLs) + new offers
    let mut to_save = tracked_merged;
    let total_after_dedup = to_save.len() + new_offers.len();
    to_save.extend(new_offers);
    repo.upsert_jobs(&to_save)?;

    let all_jobs = repo.get_all_jobs()?;
    let filtered = match filter {
        Some(f) => apply_filters(all_jobs, &f),
        None => all_jobs,
    };

    let summary = SearchSummary {
        total_fetched,
        total_after_dedup,
        duplicates_merged,
        source_counts,
        warnings,
    };

    emit_progress(SearchProgressEvent {
        phase: "done".to_string(),
        provider: String::new(),
        fetched_so_far: total_fetched,
        provider_count: 0,
        skipped: false,
        unique_count: total_after_dedup,
        duplicates_merged,
    });

    Ok((filtered, summary))
}
