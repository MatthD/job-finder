pub mod adzuna;
pub mod ats;
pub mod demo;
pub mod france_travail;
pub mod google_jobs;
pub mod theirstack;

use crate::models::{ApiSettings, ContractType, JobOffer, RemotePolicy, UserCriteria};
use regex::Regex;
use reqwest::Client;

pub fn infer_remote_policy(text: &str) -> RemotePolicy {
    let lower = text.to_lowercase();
    if lower.contains("full remote")
        || lower.contains("full-remote")
        || lower.contains("100% remote")
        || lower.contains("télétravail total")
        || lower.contains("teletravail total")
        || lower.contains("100% télétravail")
        || lower.contains("anywhere")
    {
        RemotePolicy::FullRemote
    } else if lower.contains("hybrid")
        || lower.contains("hybride")
        || lower.contains("télétravail partiel")
        || lower.contains("teletravail partiel")
        || lower.contains("remote")
        || lower.contains("télétravail")
    {
        RemotePolicy::Hybrid
    } else if lower.contains("sur site")
        || lower.contains("on-site")
        || lower.contains("onsite")
        || lower.contains("présentiel")
    {
        RemotePolicy::Onsite
    } else {
        RemotePolicy::Unknown
    }
}

pub fn infer_contract_type(text: &str) -> ContractType {
    let lower = text.to_lowercase();
    let is_freelance = lower.contains("freelance")
        || lower.contains("indépendant")
        || lower.contains("independant")
        || lower.contains("tjm")
        || lower.contains("prestataire")
        || lower.contains("contract")
        || lower.contains("b2b");
    let is_cdi = lower.contains("cdi")
        || lower.contains("permanent")
        || lower.contains("full-time")
        || lower.contains("full time");

    match (is_cdi, is_freelance) {
        (true, true) => ContractType::Both,
        (false, true) => ContractType::Freelance,
        _ => ContractType::Cdi,
    }
}

pub fn extract_salary_from_text(text: &str) -> (Option<String>, Option<f64>, Option<f64>, bool) {
    let lower = text.to_lowercase();
    // Check TJM pattern: e.g. "550 - 700 €/j" or "TJM 600€"
    let re_tjm = Regex::new(r"(?i)(?:tjm\s*[:\-]?\s*)?(\d{3,4})\s*(?:[-à/]\s*(\d{3,4}))?\s*(?:€|eur)?\s*/\s*(?:j|jour|day)").unwrap();
    if let Some(cap) = re_tjm.captures(&lower) {
        let min = cap.get(1).and_then(|m| m.as_str().parse::<f64>().ok());
        let max = cap.get(2).and_then(|m| m.as_str().parse::<f64>().ok()).or(min);
        if let Some(min_v) = min {
            let disp = if let Some(max_v) = max.filter(|&v| v > min_v) {
                format!("{:.0} - {:.0} €/j", min_v, max_v)
            } else {
                format!("{:.0} €/j", min_v)
            };
            return (Some(disp), Some(min_v), max, true);
        }
    }

    // Check annual k€ pattern: e.g. "55k - 70k €" or "60 000 €"
    let re_k = Regex::new(r"(?i)(\d{2,3})\s*k\s*(?:[-à/]\s*(\d{2,3})\s*k)?\s*(?:€|eur)?").unwrap();
    if let Some(cap) = re_k.captures(&lower) {
        let min = cap.get(1).and_then(|m| m.as_str().parse::<f64>().ok()).map(|v| v * 1000.0);
        let max = cap.get(2).and_then(|m| m.as_str().parse::<f64>().ok()).map(|v| v * 1000.0).or(min);
        if let Some(min_v) = min {
            let disp = if let Some(max_v) = max.filter(|&v| v > min_v) {
                format!("{:.0}k - {:.0}k €", min_v / 1000.0, max_v / 1000.0)
            } else {
                format!("{:.0}k €", min_v / 1000.0)
            };
            return (Some(disp), Some(min_v), max, false);
        }
    }

    (None, None, None, false)
}

pub fn strip_html(html: &str) -> String {
    let re_tag = Regex::new(r"<[^>]+>").unwrap();
    let text = re_tag.replace_all(html, " ");
    let re_ws = Regex::new(r"\s+").unwrap();
    re_ws
        .replace_all(&text, " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
        .trim()
        .to_string()
}

pub async fn fetch_all_sources(
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> (Vec<JobOffer>, Vec<(String, usize)>, Vec<String>) {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(18))
        .user_agent("JobFinder-Tauri/0.1")
        .build()
        .unwrap_or_else(|_| Client::new());

    let (ft_res, adz_res, gg_res, ts_res, gh_res, lv_res, ab_res) = tokio::join!(
        france_travail::fetch(&client, criteria, settings),
        adzuna::fetch(&client, criteria, settings),
        google_jobs::fetch(&client, criteria, settings),
        theirstack::fetch(&client, criteria, settings),
        ats::fetch_greenhouse(&client, criteria, settings),
        ats::fetch_lever(&client, criteria, settings),
        ats::fetch_ashby(&client, criteria, settings),
    );

    let mut all_jobs = Vec::new();
    let mut source_counts = Vec::new();
    let mut warnings = Vec::new();

    let results = [
        ("France Travail", ft_res),
        ("Adzuna", adz_res),
        ("Google Jobs", gg_res),
        ("TheirStack", ts_res),
        ("Greenhouse", gh_res),
        ("Lever", lv_res),
        ("Ashby", ab_res),
    ];

    for (name, res) in results {
        match res {
            Ok(jobs) => {
                source_counts.push((name.to_string(), jobs.len()));
                all_jobs.extend(jobs);
            }
            Err(err) => {
                source_counts.push((name.to_string(), 0));
                if !err.starts_with("SKIP:") {
                    warnings.push(format!("{}: {}", name, err));
                }
            }
        }
    }

    if all_jobs.is_empty() && settings.use_demo_fallback {
        let demo_jobs = demo::sample_jobs();
        source_counts.push(("Demo (Fallback)".to_string(), demo_jobs.len()));
        all_jobs.extend(demo_jobs);
        warnings.push("Mode démo activé (aucune offre API retournée ou clés non configurées).".to_string());
    }

    (all_jobs, source_counts, warnings)
}
