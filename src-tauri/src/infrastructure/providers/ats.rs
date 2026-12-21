use crate::application::matching_service::parse_title_or_clauses;
use crate::domain::entities::{ApiSettings, ApiSource, AtsPresets, JobOffer, JobStatus, RemotePolicy, UserCriteria};
use crate::infrastructure::providers::{
    decode_html_entities_if_escaped, detect_is_html, detect_language, extract_salary_from_text,
    guess_company_logo, infer_contract_type, infer_remote_policy,
};
use reqwest::Client;
use serde::Deserialize;

pub fn default_ats_presets() -> AtsPresets {
    AtsPresets {
        greenhouse: vec![
            "alan", "datadog", "stripe", "figma", "notion", "airbnb", "gitlab", "coinbase",
            "discord", "cloudflare", "databricks", "anthropic",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        lever: vec![
            "mistral", "ledger", "spotify", "netflix", "palantir", "welcometothejungle", "pennylane",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        ashby: vec![
            "linear", "ramp", "vercel", "openai", "replit", "perplexity", "cursor", "supabase",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

/// OR logic: matches if ANY title clause word appears in title OR ANY keyword appears in title/desc.
fn matches_query_or(title: &str, desc: &str, criteria: &UserCriteria) -> bool {
    let title_lower = title.to_lowercase();
    let desc_lower = desc.to_lowercase();
    let clauses = parse_title_or_clauses(&criteria.job_title);

    let has_title_clauses = !clauses.is_empty();
    let has_keywords = criteria.keywords.iter().any(|k| !k.trim().is_empty());

    if !has_title_clauses && !has_keywords {
        return true;
    }

    let title_match = clauses.iter().any(|clause| {
        clause
            .split_whitespace()
            .filter(|w| w.len() >= 3)
            .any(|w| title_lower.contains(&w.to_lowercase()))
    });

    let kw_match = criteria.keywords.iter().any(|k| {
        let kt = k.trim().to_lowercase();
        !kt.is_empty() && (title_lower.contains(&kt) || desc_lower.contains(&kt))
    });

    title_match || kw_match
}

fn capitalize_slug(slug: &str) -> String {
    let mut chars = slug.chars();
    match chars.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

// ---------------- GREENHOUSE ----------------
#[derive(Deserialize)]
struct GhResp {
    jobs: Option<Vec<GhJob>>,
}

#[derive(Deserialize)]
struct GhJob {
    id: u64,
    title: String,
    absolute_url: String,
    content: Option<String>,
    updated_at: Option<String>,
    location: Option<GhLocation>,
}

#[derive(Deserialize)]
struct GhLocation {
    name: Option<String>,
}

pub async fn fetch_greenhouse(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    if settings.greenhouse_boards.is_empty() {
        return Err("SKIP: Aucun board Greenhouse configuré".to_string());
    }
    let mut all = Vec::new();
    for board in &settings.greenhouse_boards {
        let slug = board.trim();
        if slug.is_empty() {
            continue;
        }
        let url = format!("https://boards-api.greenhouse.io/v1/boards/{}/jobs?content=true", slug);
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(data) = resp.json::<GhResp>().await {
                    for j in data.jobs.unwrap_or_default() {
                        let desc = decode_html_entities_if_escaped(&j.content.unwrap_or_default());
                        if !matches_query_or(&j.title, &desc, criteria) {
                            continue;
                        }
                        let description_is_html = detect_is_html(&desc);
                        let language = detect_language(&desc);
                        let city = j.location.and_then(|l| l.name);
                        let remote_policy = infer_remote_policy(&format!(
                            "{} {} {}",
                            j.title,
                            city.as_deref().unwrap_or(""),
                            desc
                        ));
                        let (salary_display, salary_min, salary_max, is_tjm) = extract_salary_from_text(&desc);
                        let contract_type = infer_contract_type(&format!("{} {}", j.title, desc));
                        let company_name = capitalize_slug(slug);
                        all.push(JobOffer {
                            id: format!("gh_{}_{}", slug, j.id),
                            title: j.title,
                            company_logo: guess_company_logo(&company_name, &j.absolute_url),
                            company_name,
                            remote_policy: if remote_policy == RemotePolicy::Unknown && city.is_some() {
                                RemotePolicy::Onsite
                            } else {
                                remote_policy
                            },
                            city,
                            country: None,
                            contract_type,
                            salary_display,
                            salary_min,
                            salary_max,
                            is_tjm,
                            currency: "EUR".to_string(),
                            description: desc,
                            description_is_html,
                            language,
                            url: j.absolute_url.clone(),
                            sources: vec![ApiSource::Greenhouse],
                            source_urls: vec![j.absolute_url],
                            published_at: j.updated_at,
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
                }
            }
        }
    }
    Ok(all)
}

// ---------------- LEVER ----------------
#[derive(Deserialize)]
struct LeverJob {
    id: String,
    text: String,
    #[serde(rename = "hostedUrl")]
    hosted_url: String,
    #[serde(rename = "description")]
    description_html: Option<String>,
    #[serde(rename = "descriptionPlain")]
    description_plain: Option<String>,
    #[serde(rename = "workplaceType")]
    workplace_type: Option<String>,
    categories: Option<LeverCat>,
}

#[derive(Deserialize)]
struct LeverCat {
    location: Option<String>,
    commitment: Option<String>,
}

pub async fn fetch_lever(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    if settings.lever_companies.is_empty() {
        return Err("SKIP: Aucune entreprise Lever configurée".to_string());
    }
    let mut all = Vec::new();
    for company in &settings.lever_companies {
        let slug = company.trim();
        if slug.is_empty() {
            continue;
        }
        let url = format!("https://api.lever.co/v0/postings/{}?mode=json", slug);
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(list) = resp.json::<Vec<LeverJob>>().await {
                    for j in list {
                        let raw_desc = j
                            .description_html
                            .filter(|s| !s.trim().is_empty())
                            .or(j.description_plain)
                            .unwrap_or_default();
                        let desc = decode_html_entities_if_escaped(&raw_desc);
                        if !matches_query_or(&j.text, &desc, criteria) {
                            continue;
                        }
                        let description_is_html = detect_is_html(&desc);
                        let language = detect_language(&desc);
                        let city = j.categories.as_ref().and_then(|c| c.location.clone());
                        let commitment = j.categories.as_ref().and_then(|c| c.commitment.clone()).unwrap_or_default();
                        let wp = j.workplace_type.unwrap_or_default().to_lowercase();
                        let remote_policy = if wp == "remote" {
                            RemotePolicy::FullRemote
                        } else if wp == "hybrid" {
                            RemotePolicy::Hybrid
                        } else if wp == "onsite" {
                            RemotePolicy::Onsite
                        } else {
                            infer_remote_policy(&format!("{} {}", j.text, desc))
                        };
                        let (salary_display, salary_min, salary_max, is_tjm) = extract_salary_from_text(&desc);
                        let contract_type = infer_contract_type(&format!("{} {} {}", j.text, commitment, desc));
                        let company_name = capitalize_slug(slug);

                        all.push(JobOffer {
                            id: format!("lv_{}_{}", slug, j.id),
                            title: j.text,
                            company_logo: guess_company_logo(&company_name, &j.hosted_url),
                            company_name,
                            remote_policy,
                            city,
                            country: None,
                            contract_type,
                            salary_display,
                            salary_min,
                            salary_max,
                            is_tjm,
                            currency: "EUR".to_string(),
                            description: desc,
                            description_is_html,
                            language,
                            url: j.hosted_url.clone(),
                            sources: vec![ApiSource::Lever],
                            source_urls: vec![j.hosted_url],
                            published_at: None,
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
                }
            }
        }
    }
    Ok(all)
}

// ---------------- ASHBY ----------------
#[derive(Deserialize)]
struct AshbyResp {
    jobs: Option<Vec<AshbyJob>>,
}

#[derive(Deserialize)]
struct AshbyJob {
    id: String,
    title: String,
    location: Option<String>,
    #[serde(rename = "isRemote")]
    is_remote: Option<bool>,
    #[serde(rename = "employmentType")]
    employment_type: Option<String>,
    #[serde(rename = "jobUrl")]
    job_url: String,
    #[serde(rename = "descriptionHtml")]
    description_html: Option<String>,
    #[serde(rename = "descriptionPlain")]
    description_plain: Option<String>,
    #[serde(rename = "publishedAt")]
    published_at: Option<String>,
}

pub async fn fetch_ashby(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    if settings.ashby_boards.is_empty() {
        return Err("SKIP: Aucun board Ashby configuré".to_string());
    }
    let mut all = Vec::new();
    for board in &settings.ashby_boards {
        let slug = board.trim();
        if slug.is_empty() {
            continue;
        }
        let url = format!("https://api.ashbyhq.com/posting-api/job-board/{}", slug);
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(data) = resp.json::<AshbyResp>().await {
                    for j in data.jobs.unwrap_or_default() {
                        let raw_desc = j
                            .description_html
                            .filter(|s| !s.trim().is_empty())
                            .or(j.description_plain)
                            .unwrap_or_default();
                        let desc = decode_html_entities_if_escaped(&raw_desc);
                        if !matches_query_or(&j.title, &desc, criteria) {
                            continue;
                        }
                        let description_is_html = detect_is_html(&desc);
                        let language = detect_language(&desc);
                        let remote_policy = if j.is_remote.unwrap_or(false) {
                            RemotePolicy::FullRemote
                        } else {
                            infer_remote_policy(&format!("{} {}", j.title, desc))
                        };
                        let (salary_display, salary_min, salary_max, is_tjm) = extract_salary_from_text(&desc);
                        let contract_type = infer_contract_type(&format!(
                            "{} {} {}",
                            j.title,
                            j.employment_type.unwrap_or_default(),
                            desc
                        ));
                        let company_name = capitalize_slug(slug);

                        all.push(JobOffer {
                            id: format!("ab_{}_{}", slug, j.id),
                            title: j.title,
                            company_logo: guess_company_logo(&company_name, &j.job_url),
                            company_name,
                            remote_policy,
                            city: j.location,
                            country: None,
                            contract_type,
                            salary_display,
                            salary_min,
                            salary_max,
                            is_tjm,
                            currency: "EUR".to_string(),
                            description: desc,
                            description_is_html,
                            language,
                            url: j.job_url.clone(),
                            sources: vec![ApiSource::Ashby],
                            source_urls: vec![j.job_url],
                            published_at: j.published_at,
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
                }
            }
        }
    }
    Ok(all)
}
