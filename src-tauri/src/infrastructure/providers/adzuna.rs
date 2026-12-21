use crate::application::matching_service::parse_title_or_clauses;
use crate::domain::entities::{ApiSettings, ApiSource, GeoScope, JobOffer, JobStatus, RemotePolicy, UserCriteria};
use crate::infrastructure::providers::{
    decode_html_entities_if_escaped, detect_is_html, detect_language, guess_company_logo,
    infer_contract_type, infer_remote_policy,
};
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

    let country = match criteria.geo_scope {
        GeoScope::France => {
            if settings.adzuna_country.trim().is_empty() {
                "fr"
            } else {
                settings.adzuna_country.trim()
            }
        }
        GeoScope::Germany => "de",
        GeoScope::UnitedKingdom => "gb",
        GeoScope::Switzerland => "ch",
        GeoScope::Luxembourg | GeoScope::Europe => "fr",
        GeoScope::Us => "us",
        GeoScope::Asia => "sg",
        GeoScope::World => "us",
    };

    let first_title = parse_title_or_clauses(&criteria.job_title)
        .into_iter()
        .next()
        .unwrap_or_else(|| criteria.job_title.clone());
    let what = urlencoding::encode(&first_title);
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
        let title = item.title.unwrap_or_default();
        let desc = decode_html_entities_if_escaped(&item.description.unwrap_or_default());
        let description_is_html = detect_is_html(&desc);
        let language = detect_language(&desc);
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
            company_logo: guess_company_logo(&company_name, &offer_url),
            company_name,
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
            description_is_html,
            language,
            url: offer_url.clone(),
            sources: vec![ApiSource::Adzuna],
            source_urls: vec![offer_url],
            published_at: item.created,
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
