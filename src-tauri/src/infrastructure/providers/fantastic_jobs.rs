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
struct FantasticJob {
    id: Option<serde_json::Value>,
    title: Option<String>,
    organization: Option<String>,
    org_linkedin_name: Option<String>,
    org_logo_permalink: Option<String>,
    url: Option<String>,
    date_posted: Option<String>,
    description_html: Option<String>,
    description_text: Option<String>,
    locations_normalized: Option<Vec<String>>,
    ai_work_arrangement: Option<String>,
    ai_employment_type: Option<Vec<String>>,
    ai_salary_currency: Option<String>,
    ai_salary_value: Option<f64>,
    ai_salary_min_value: Option<f64>,
    ai_salary_max_value: Option<f64>,
    ai_salary_unit_text: Option<String>,
}

fn geo_scope_to_location(geo: &GeoScope) -> Option<&'static str> {
    match geo {
        GeoScope::France => Some("France"),
        GeoScope::Germany => Some("Germany"),
        GeoScope::Luxembourg => Some("Luxembourg"),
        GeoScope::UnitedKingdom => Some("United Kingdom"),
        GeoScope::Switzerland => Some("Switzerland"),
        GeoScope::Europe => Some("Europe"),
        GeoScope::Us => Some("United States"),
        GeoScope::Asia => Some("Asia"),
        GeoScope::World => None,
    }
}

fn map_remote(arrangement: Option<&str>, fallback_text: &str) -> RemotePolicy {
    match arrangement.map(|s| s.to_lowercase()).as_deref() {
        Some("remote solely") | Some("remote ok") => RemotePolicy::FullRemote,
        Some("hybrid") => RemotePolicy::Hybrid,
        Some("on-site") | Some("onsite") => RemotePolicy::Onsite,
        _ => infer_remote_policy(fallback_text),
    }
}

fn map_contract(emp_types: Option<&[String]>, fallback_text: &str) -> ContractType {
    if let Some(types) = emp_types {
        let has_full = types.iter().any(|t| t.eq_ignore_ascii_case("FULL_TIME"));
        let has_contract = types
            .iter()
            .any(|t| t.eq_ignore_ascii_case("CONTRACTOR") || t.eq_ignore_ascii_case("TEMPORARY"));
        if has_full && has_contract {
            return ContractType::Both;
        }
        if has_contract {
            return ContractType::Freelance;
        }
        if has_full {
            return ContractType::Cdi;
        }
    }
    infer_contract_type(fallback_text)
}

fn format_salary(job: &FantasticJob, desc: &str) -> (Option<String>, Option<f64>, Option<f64>, bool, String) {
    let currency = job
        .ai_salary_currency
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "EUR".to_string());
    let unit = job.ai_salary_unit_text.as_deref().unwrap_or("YEAR").to_uppercase();
    let is_tjm = unit == "DAY";

    let min = job.ai_salary_min_value.or(job.ai_salary_value);
    let max = job.ai_salary_max_value.or(job.ai_salary_value);

    if let Some(min_v) = min {
        let suffix = match unit.as_str() {
            "DAY" => "/j",
            "HOUR" => "/h",
            "MONTH" => "/mois",
            "WEEK" => "/sem",
            _ => "",
        };
        let disp = if let Some(max_v) = max.filter(|&v| v > min_v) {
            if unit == "YEAR" && min_v >= 1000.0 {
                format!("{:.0}k - {:.0}k {}", min_v / 1000.0, max_v / 1000.0, currency)
            } else {
                format!("{:.0} - {:.0} {}{}", min_v, max_v, currency, suffix)
            }
        } else if unit == "YEAR" && min_v >= 1000.0 {
            format!("{:.0}k {}", min_v / 1000.0, currency)
        } else {
            format!("{:.0} {}{}", min_v, currency, suffix)
        };
        return (Some(disp), Some(min_v), max, is_tjm, currency);
    }

    let (d, mn, mx, tjm) = extract_salary_from_text(desc);
    (d, mn, mx, tjm, currency)
}

pub async fn fetch(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    let api_key = settings.fantastic_jobs_api_key.trim();
    if api_key.is_empty() {
        return Err("SKIP: Clé Fantastic.jobs non configurée".to_string());
    }

    let mut params: Vec<(&str, String)> = vec![
        ("time_frame", "7d".to_string()),
        ("limit", "25".to_string()),
        ("description_format", "html".to_string()),
        ("include_basic_organization_details", "true".to_string()),
    ];

    let title_or = parse_title_or_clauses(&criteria.job_title);
    if !title_or.is_empty() {
        let query = title_or
            .into_iter()
            .take(5)
            .map(|t| format!("\"{}\"", t.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" OR ");
        params.push(("title", query));
    }

    if let Some(loc) = geo_scope_to_location(&criteria.geo_scope) {
        params.push(("location", loc.to_string()));
    }

    if !criteria.any_remote {
        let arr = match criteria.remote_preference {
            RemotePolicy::FullRemote => Some("Remote Solely,Remote OK"),
            RemotePolicy::Hybrid => Some("Hybrid"),
            RemotePolicy::Onsite => Some("On-site"),
            RemotePolicy::Unknown => None,
        };
        if let Some(a) = arr {
            params.push(("ai_work_arrangement", a.to_string()));
        }
    }

    match criteria.contract_type {
        ContractType::Cdi => params.push(("ai_employment_type", "FULL_TIME".to_string())),
        ContractType::Freelance => params.push(("ai_employment_type", "CONTRACTOR".to_string())),
        ContractType::Both => {}
    }

    let resp = client
        .get("https://data.fantastic.jobs/v1/active-ats")
        .bearer_auth(api_key)
        .query(&params)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        let snippet: String = body.chars().take(200).collect();
        return Err(format!("HTTP {} — {}", status, snippet));
    }

    let items: Vec<FantasticJob> = resp.json().await.map_err(|e| e.to_string())?;
    let mut jobs = Vec::new();

    for item in items {
        let id = item
            .id
            .as_ref()
            .map(|v| v.to_string().trim_matches('"').to_string())
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let title = item.title.clone().unwrap_or_default();
        let company_name = item
            .org_linkedin_name
            .clone()
            .or_else(|| item.organization.clone())
            .unwrap_or_else(|| "Entreprise".to_string());
        let offer_url = item.url.clone().unwrap_or_default();

        let raw_desc = item
            .description_html
            .clone()
            .or_else(|| item.description_text.clone())
            .unwrap_or_default();
        let desc = decode_html_entities_if_escaped(&raw_desc);
        let description_is_html = detect_is_html(&desc);
        let language = detect_language(&desc);

        let company_logo = item
            .org_logo_permalink
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| guess_company_logo(&company_name, &offer_url));

        let combined = format!("{title} {desc}");
        let remote_policy = map_remote(item.ai_work_arrangement.as_deref(), &combined);
        let contract_type = map_contract(item.ai_employment_type.as_deref(), &combined);
        let (salary_display, salary_min, salary_max, is_tjm, currency) = format_salary(&item, &desc);

        let first_loc = item.locations_normalized.as_ref().and_then(|v| v.first());
        let (city, country) = match first_loc {
            Some(loc) => {
                let parts: Vec<&str> = loc.split(',').map(|s| s.trim()).collect();
                let c = parts.first().map(|s| s.to_string());
                let co = parts.last().filter(|_| parts.len() > 1).map(|s| s.to_string());
                (c, co)
            }
            None => (None, None),
        };

        jobs.push(JobOffer {
            id: format!("fj_{}", id),
            title,
            company_name,
            company_logo,
            remote_policy,
            city,
            country,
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
            sources: vec![ApiSource::FantasticJobs],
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
