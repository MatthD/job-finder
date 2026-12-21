use crate::application::dedup_service::merge_and_deduplicate;
use crate::application::matching_service::{apply_filters, score_heuristic};
use crate::domain::entities::{JobOffer, SearchFilter, SearchSummary};
use crate::domain::ports::JobRepository;
use crate::infrastructure::ai_client::{classify_jobs_geo_scope, score_all_jobs_with_ai};
use crate::infrastructure::providers::fetch_all_sources;

pub async fn execute_search(
    repo: &dyn JobRepository,
    filter: Option<SearchFilter>,
) -> Result<(Vec<JobOffer>, SearchSummary), String> {
    let criteria = repo.get_criteria()?;
    let settings = repo.get_settings()?;

    let (raw_jobs, source_counts, warnings) = fetch_all_sources(&criteria, &settings).await;
    let total_fetched = raw_jobs.len();

    let (mut deduped, duplicates_merged) = merge_and_deduplicate(raw_jobs);
    for job in &mut deduped {
        score_heuristic(job, &criteria);
    }
    classify_jobs_geo_scope(&mut deduped, &settings).await;
    score_all_jobs_with_ai(&mut deduped, &criteria, &settings).await;
    deduped.sort_by(|a, b| b.match_score.cmp(&a.match_score));

    repo.upsert_jobs(&deduped)?;
    let all_jobs = repo.get_all_jobs()?;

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
