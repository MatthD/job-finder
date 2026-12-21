use crate::application::matching_service::parse_title_or_clauses;
use crate::domain::entities::{
    ApiSettings, ApiSource, ContractType, GeoScope, JobOffer, JobStatus, RemotePolicy, UserCriteria,
};
use crate::infrastructure::providers::{
    decode_html_entities_if_escaped, detect_is_html, detect_language, extract_salary_from_text,
    guess_company_logo, infer_contract_type, infer_remote_policy,
};
use reqwest::Client;
use serde::Deserialize;

#[derive(Deserialize)]
struct JSearchResp {
    data: Option<JSearchData>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum JSearchData {
    V2 { jobs: Vec<JSearchJob> },
    V1(Vec<JSearchJob>),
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
        return Err("SKIP: Clé RapidAPI (JSearch) non configurée".to_string());
    }

    let first_title = parse_title_or_clauses(&criteria.job_title)
        .into_iter()
        .next()
        .unwrap_or_else(|| criteria.job_title.clone());

    let geo_hint = match criteria.geo_scope {
        GeoScope::France => {
            if criteria.city.trim().is_empty() {
                "France"
            } else {
                criteria.city.trim()
            }
        }
        GeoScope::Germany => "Germany",
        GeoScope::Luxembourg => "Luxembourg",
        GeoScope::UnitedKingdom => "United Kingdom",
        GeoScope::Switzerland => "Switzerland",
        GeoScope::Europe => "Europe",
        GeoScope::Us => "United States",
        GeoScope::Asia => "Asia",
        GeoScope::World => "Remote",
    };

    let query_str = format!("{} {}", first_title, geo_hint);
    let employment_types = match criteria.contract_type {
        ContractType::Cdi => "FULLTIME",
        ContractType::Freelance => "CONTRACTOR",
        ContractType::Both => "FULLTIME,CONTRACTOR",
    };

    let mut params: Vec<(&str, String)> = vec![
        ("query", query_str),
        ("num_pages", "1".to_string()),
        ("date_posted", "month".to_string()),
        ("employment_types", employment_types.to_string()),
    ];

    if criteria.geo_scope == GeoScope::France {
        params.push(("country", "fr".to_string()));
    }
    if !criteria.preferred_language.trim().is_empty() {
        params.push(("language", criteria.preferred_language.trim().to_string()));
    }
    if !criteria.city.trim().is_empty() && criteria.geo_scope != GeoScope::World {
        params.push(("location", criteria.city.trim().to_string()));
    }
    if !criteria.any_remote && criteria.remote_preference == RemotePolicy::FullRemote {
        params.push(("work_from_home", "true".to_string()));
    }

    eprintln!("[JSearch] Appel https://jsearch.p.rapidapi.com/search-v2 params={:?}", params);
    let resp = client
        .get("https://jsearch.p.rapidapi.com/search-v2")
        .query(&params)
        .header("X-RapidAPI-Key", settings.rapidapi_key.trim())
        .header("X-RapidAPI-Host", "jsearch.p.rapidapi.com")
        .send()
        .await
        .map_err(|e| {
            eprintln!("[JSearch] Erreur réseau: {}", e);
            e.to_string()
        })?;

    if !resp.status().is_success() {
        let status = resp.status();
        let err_body = resp.text().await.unwrap_or_default();
        eprintln!("[JSearch] HTTP {} — {}", status, err_body);
        return Err(format!("HTTP {} — {}", status, err_body));
    }

    let parsed: JSearchResp = resp.json().await.map_err(|e| {
        eprintln!("[JSearch] Erreur JSON: {}", e);
        e.to_string()
    })?;
    let job_list = match parsed.data {
        Some(JSearchData::V2 { jobs }) => jobs,
        Some(JSearchData::V1(jobs)) => jobs,
        None => Vec::new(),
    };
    eprintln!("[JSearch] {} offres reçues", job_list.len());
    let mut jobs = Vec::new();

    for item in job_list {
        let id = item.job_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let title = item.job_title.unwrap_or_default();
        let desc = decode_html_entities_if_escaped(&item.job_description.unwrap_or_default());
        let description_is_html = detect_is_html(&desc);
        let language = detect_language(&desc);
        let company_name = item.employer_name.unwrap_or_else(|| "Entreprise".to_string());
        let offer_url = item.job_apply_link.unwrap_or_default();
        let company_logo = item
            .employer_logo
            .or_else(|| guess_company_logo(&company_name, &offer_url));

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
            company_logo,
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
            description_is_html,
            language,
            url: offer_url.clone(),
            sources: vec![ApiSource::GoogleJobs],
            source_urls: vec![offer_url],
            published_at: item.job_posted_at_datetime_utc,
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
