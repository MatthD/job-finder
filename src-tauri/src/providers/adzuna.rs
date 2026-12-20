use crate::models::{ApiSettings, ApiSource, JobOffer, JobStatus, RemotePolicy, UserCriteria};
use crate::providers::{infer_contract_type, infer_remote_policy, strip_html};
use reqwest::Client;
use serde::Deserialize;

#[derive(Deserialize)]
struct AdzunaResp {
    results: Option<Vec<AdzunaJob>>,
}

#[derive(Deserialize)]
struct AdzunaJob {
    id: Option<String>,
    title: Option<String>,
    description: Option<String>,
    redirect_url: Option<String>,
    created: Option<String>,
    salary_min: Option<f64>,
    salary_max: Option<f64>,
    contract_type: Option<String>,
    company: Option<AdzunaCompany>,
    location: Option<AdzunaLocation>,
}

#[derive(Deserialize)]
struct AdzunaCompany {
    display_name: Option<String>,
}

#[derive(Deserialize)]
struct AdzunaLocation {
    display_name: Option<String>,
}

pub async fn fetch(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    if settings.adzuna_app_id.trim().is_empty() || settings.adzuna_app_key.trim().is_empty() {
        return Err("SKIP: Clés Adzuna non configurées".to_string());
    }

    let country = if settings.adzuna_country.trim().is_empty() {
        "fr"
    } else {
        settings.adzuna_country.trim()
    };

    let what = urlencoding::encode(&criteria.job_title);
    let url = format!(
        "https://api.adzuna.com/v1/api/jobs/{}/search/1?app_id={}&app_key={}&results_per_page=25&what={}",
        country,
        urlencoding::encode(settings.adzuna_app_id.trim()),
        urlencoding::encode(settings.adzuna_app_key.trim()),
        what
    );

    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    let data: AdzunaResp = resp.json().await.map_err(|e| e.to_string())?;
    let mut jobs = Vec::new();
    for item in data.results.unwrap_or_default() {
        let id = item.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let title = strip_html(&item.title.unwrap_or_default());
        let desc = strip_html(&item.description.unwrap_or_default());
        let company_name = item
            .company
            .and_then(|c| c.display_name)
            .unwrap_or_else(|| "Entreprise".to_string());
        let city = item.location.and_then(|l| l.display_name);
        let offer_url = item.redirect_url.unwrap_or_default();

        let salary_display = match (item.salary_min, item.salary_max) {
            (Some(min), Some(max)) if max > min => Some(format!("{:.0}k - {:.0}k €", min / 1000.0, max / 1000.0)),
            (Some(min), _) => Some(format!("{:.0}k €", min / 1000.0)),
            _ => None,
        };

        let contract_text = format!("{} {} {}", title, item.contract_type.unwrap_or_default(), desc);
        let contract_type = infer_contract_type(&contract_text);
        let remote_policy = {
            let r = infer_remote_policy(&format!("{title} {desc}"));
            if r == RemotePolicy::Unknown && city.is_some() {
                RemotePolicy::Onsite
            } else {
                r
            }
        };

        jobs.push(JobOffer {
            id: format!("adz_{}", id),
            title,
            company_name,
            company_logo: None,
            remote_policy,
            city,
            country: Some(country.to_uppercase()),
            contract_type,
            salary_display,
            salary_min: item.salary_min,
            salary_max: item.salary_max,
            is_tjm: false,
            currency: "EUR".to_string(),
            description: desc,
            url: offer_url.clone(),
            sources: vec![ApiSource::Adzuna],
            source_urls: vec![offer_url],
            published_at: item.created,
            match_score: 0,
            match_reasons: vec![],
            status: JobStatus::New,
            decision_at: None,
        });
    }

    Ok(jobs)
}
