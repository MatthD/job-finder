use crate::models::{ApiSettings, ApiSource, JobOffer, JobStatus, RemotePolicy, UserCriteria};
use crate::providers::{extract_salary_from_text, infer_contract_type, infer_remote_policy};
use reqwest::Client;
use serde::Deserialize;

#[derive(Deserialize)]
struct JSearchResp {
    data: Option<Vec<JSearchJob>>,
}

#[derive(Deserialize)]
struct JSearchJob {
    job_id: Option<String>,
    job_title: Option<String>,
    employer_name: Option<String>,
    employer_logo: Option<String>,
    job_description: Option<String>,
    job_apply_link: Option<String>,
    job_is_remote: Option<bool>,
    job_city: Option<String>,
    job_country: Option<String>,
    job_employment_type: Option<String>,
    job_min_salary: Option<f64>,
    job_max_salary: Option<f64>,
    job_salary_currency: Option<String>,
    job_posted_at_datetime_utc: Option<String>,
}

pub async fn fetch(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    if settings.rapidapi_key.trim().is_empty() {
        return Err("SKIP: Clé RapidAPI (Google Jobs) non configurée".to_string());
    }

    let query_str = if criteria.city.trim().is_empty() {
        criteria.job_title.clone()
    } else {
        format!("{} {}", criteria.job_title, criteria.city)
    };
    let url = format!(
        "https://jsearch.p.rapidapi.com/search?query={}&num_pages=1&page=1",
        urlencoding::encode(&query_str)
    );

    let resp = client
        .get(&url)
        .header("X-RapidAPI-Key", settings.rapidapi_key.trim())
        .header("X-RapidAPI-Host", "jsearch.p.rapidapi.com")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    let parsed: JSearchResp = resp.json().await.map_err(|e| e.to_string())?;
    let mut jobs = Vec::new();

    for item in parsed.data.unwrap_or_default() {
        let id = item.job_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let title = item.job_title.unwrap_or_default();
        let desc = item.job_description.unwrap_or_default();
        let company_name = item.employer_name.unwrap_or_else(|| "Entreprise".to_string());
        let offer_url = item.job_apply_link.unwrap_or_default();

        let remote_policy = if item.job_is_remote.unwrap_or(false) {
            RemotePolicy::FullRemote
        } else {
            let inferred = infer_remote_policy(&format!("{title} {desc}"));
            if inferred == RemotePolicy::Unknown && item.job_city.is_some() {
                RemotePolicy::Onsite
            } else {
                inferred
            }
        };

        let contract_type = infer_contract_type(&format!(
            "{} {} {}",
            title,
            item.job_employment_type.unwrap_or_default(),
            desc
        ));

        let currency = item.job_salary_currency.unwrap_or_else(|| "EUR".to_string());
        let (salary_display, salary_min, salary_max, is_tjm) = match (item.job_min_salary, item.job_max_salary) {
            (Some(min), Some(max)) => (
                Some(format!("{:.0}k - {:.0}k {}", min / 1000.0, max / 1000.0, currency)),
                Some(min),
                Some(max),
                false,
            ),
            (Some(min), None) => (Some(format!("{:.0}k {}", min / 1000.0, currency)), Some(min), None, false),
            _ => extract_salary_from_text(&desc),
        };

        jobs.push(JobOffer {
            id: format!("gg_{}", id),
            title,
            company_name,
            company_logo: item.employer_logo,
            remote_policy,
            city: item.job_city,
            country: item.job_country,
            contract_type,
            salary_display,
            salary_min,
            salary_max,
            is_tjm,
            currency,
            description: desc,
            url: offer_url.clone(),
            sources: vec![ApiSource::GoogleJobs],
            source_urls: vec![offer_url],
            published_at: item.job_posted_at_datetime_utc,
            match_score: 0,
            match_reasons: vec![],
            status: JobStatus::New,
            decision_at: None,
        });
    }

    Ok(jobs)
}
