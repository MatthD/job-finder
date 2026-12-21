use crate::application::matching_service::parse_title_or_clauses;
use crate::domain::entities::{ApiSettings, ApiSource, JobOffer, JobStatus, RemotePolicy, UserCriteria};
use crate::infrastructure::providers::{
    decode_html_entities_if_escaped, detect_is_html, detect_language, extract_salary_from_text,
    guess_company_logo, infer_contract_type, infer_remote_policy,
};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct TheirStackResp {
    data: Option<Vec<TheirStackJob>>,
}

#[derive(Deserialize)]
struct TheirStackJob {
    id: Option<serde_json::Value>,
    job_title: Option<String>,
    url: Option<String>,
    date_posted: Option<String>,
    remote: Option<bool>,
    hybrid: Option<bool>,
    location: Option<String>,
    country: Option<String>,
    description: Option<String>,
    min_annual_salary_usd: Option<f64>,
    max_annual_salary_usd: Option<f64>,
    company_object: Option<TheirStackCompany>,
    company: Option<String>,
}

#[derive(Deserialize)]
struct TheirStackCompany {
    name: Option<String>,
    logo: Option<String>,
}

pub async fn fetch(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    if settings.theirstack_api_key.trim().is_empty() {
        return Err("SKIP: Clé TheirStack non configurée".to_string());
    }

    let title_or = parse_title_or_clauses(&criteria.job_title);
    let body = json!({
        "page": 0,
        "limit": 25,
        "job_title_or": if title_or.is_empty() { vec![criteria.job_title.clone()] } else { title_or },
        "posted_at_max_age_days": 30
    });

    let resp = client
        .post("https://api.theirstack.com/v1/jobs/search")
        .bearer_auth(settings.theirstack_api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    let parsed: TheirStackResp = resp.json().await.map_err(|e| e.to_string())?;
    let mut jobs = Vec::new();

    for item in parsed.data.unwrap_or_default() {
        let id = item
            .id
            .map(|v| v.to_string().trim_matches('"').to_string())
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let title = item.job_title.unwrap_or_default();
        let desc = decode_html_entities_if_escaped(&item.description.unwrap_or_default());
        let description_is_html = detect_is_html(&desc);
        let language = detect_language(&desc);
        let company_name = item
            .company_object
            .as_ref()
            .and_then(|c| c.name.clone())
            .or(item.company)
            .unwrap_or_else(|| "Entreprise".to_string());
        let offer_url = item.url.unwrap_or_default();
        let company_logo = item
            .company_object
            .and_then(|c| c.logo)
            .or_else(|| guess_company_logo(&company_name, &offer_url));

        let remote_policy = if item.remote.unwrap_or(false) {
            RemotePolicy::FullRemote
        } else if item.hybrid.unwrap_or(false) {
            RemotePolicy::Hybrid
        } else {
            infer_remote_policy(&format!("{title} {desc}"))
        };

        let contract_type = infer_contract_type(&format!("{title} {desc}"));
        let (salary_display, salary_min, salary_max, is_tjm) =
            match (item.min_annual_salary_usd, item.max_annual_salary_usd) {
                (Some(min), Some(max)) => (
                    Some(format!("{:.0}k - {:.0}k $", min / 1000.0, max / 1000.0)),
                    Some(min),
                    Some(max),
                    false,
                ),
                (Some(min), None) => (Some(format!("{:.0}k $", min / 1000.0)), Some(min), None, false),
                _ => extract_salary_from_text(&desc),
            };

        jobs.push(JobOffer {
            id: format!("ts_{}", id),
            title,
            company_name,
            company_logo,
            remote_policy,
            city: item.location,
            country: item.country,
            contract_type,
            salary_display,
            salary_min,
            salary_max,
            is_tjm,
            currency: "USD".to_string(),
            description: desc,
            description_is_html,
            language,
            url: offer_url.clone(),
            sources: vec![ApiSource::TheirStack],
            source_urls: vec![offer_url],
            published_at: item.date_posted,
            match_score: 0,
            match_reasons: vec![],
            matched_terms: vec![],
            matched_term_details: vec![],
            ai_summary: vec![],
            ai_pitch: String::new(),
            ai_missing_points: vec![],
            ai_cover_letter: String::new(),
            ai_company_info: String::new(),
            ai_geo_scope: None,
            ai_analyzed: false,
            status: JobStatus::New,
            decision_at: None,
            comments: vec![],
        });
    }

    Ok(jobs)
}
