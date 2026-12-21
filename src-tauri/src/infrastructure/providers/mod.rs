pub mod adzuna;
pub mod ats;
pub mod demo;
pub mod fantastic_jobs;
pub mod france_travail;
pub mod google_jobs;
pub mod theirstack;

use crate::domain::entities::{ApiSettings, ContractType, JobOffer, RemotePolicy, UserCriteria};
use regex::Regex;
use reqwest::Client;

pub fn detect_is_html(text: &str) -> bool {
    let re = Regex::new(r"(?i)<\s*(p|div|br|ul|ol|li|h[1-6]|strong|em|b|i|a|section|article)\b[^>]*>").unwrap();
    re.is_match(text)
}

pub fn decode_html_entities_if_escaped(text: &str) -> String {
    if text.contains("&lt;") && text.contains("&gt;") && !text.contains("<p") {
        text.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
    } else {
        text.to_string()
    }
}

pub fn detect_language(text: &str) -> String {
    let re_tag = Regex::new(r"<[^>]+>").unwrap();
    let clean = re_tag.replace_all(text, " ").to_lowercase();
    let words: Vec<&str> = clean.split_whitespace().collect();
    if words.is_empty() {
        return "fr".to_string();
    }

    let fr_words = ["le", "la", "les", "des", "une", "pour", "avec", "dans", "nous", "vous", "poste", "équipe", "expérience", "télétravail", "mission"];
    let en_words = ["the", "and", "for", "with", "you", "our", "team", "experience", "remote", "role", "engineering", "build", "work", "skills"];
    let es_words = ["el", "la", "los", "para", "con", "equipo", "experiencia", "trabajo", "remoto"];
    let de_words = ["und", "für", "mit", "wir", "sie", "team", "erfahrung", "entwicklung"];

    let count = |list: &[&str]| -> usize { words.iter().filter(|w| list.contains(w)).count() };
    let fr = count(&fr_words);
    let en = count(&en_words);
    let es = count(&es_words);
    let de = count(&de_words);

    let max = fr.max(en).max(es).max(de);
    if max == 0 {
        return "en".to_string();
    }
    if fr == max {
        "fr".to_string()
    } else if en == max {
        "en".to_string()
    } else if es == max {
        "es".to_string()
    } else {
        "de".to_string()
    }
}

pub fn guess_company_logo(company_name: &str, offer_url: &str) -> Option<String> {
    // Try extracting domain from offer_url if it's a direct company site
    let domain_from_url = extract_company_domain(offer_url);
    let domain = domain_from_url.unwrap_or_else(|| {
        let slug: String = company_name
            .to_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        format!("{}.com", slug)
    });
    if domain == ".com" || domain.is_empty() {
        return None;
    }
    Some(format!("https://www.google.com/s2/favicons?domain={}&sz=128", domain))
}

fn extract_company_domain(url: &str) -> Option<String> {
    let without_proto = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = without_proto.split('/').next()?.to_lowercase();
    let job_boards = [
        "francetravail.fr",
        "adzuna.",
        "greenhouse.io",
        "lever.co",
        "ashbyhq.com",
        "linkedin.com",
        "indeed.",
        "welcometothejungle.com",
        "google.com",
    ];
    if job_boards.iter().any(|b| host.contains(b)) {
        return None;
    }
    Some(host.trim_start_matches("www.").trim_start_matches("careers.").to_string())
}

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
    let cleaned = lower
        .replace("smart contract", "")
        .replace("contractual", "");

    let re_freelance = Regex::new(r"(?i)\b(freelance|indépendant|independant|tjm|prestataire|b2b|contractor)\b").unwrap();
    let re_cdi = Regex::new(r"(?i)\b(cdi|permanent|full-time|full time|ftc)\b").unwrap();

    match (re_cdi.is_match(&cleaned), re_freelance.is_match(&cleaned)) {
        (true, true) => ContractType::Both,
        (false, true) => ContractType::Freelance,
        _ => ContractType::Cdi,
    }
}

pub fn extract_salary_from_text(text: &str) -> (Option<String>, Option<f64>, Option<f64>, bool) {
    let lower = text.to_lowercase();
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

pub async fn fetch_all_sources(
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> (Vec<JobOffer>, Vec<(String, usize)>, Vec<String>) {
    fetch_all_sources_with_progress(criteria, settings, |_, _, _| {}).await
}

pub async fn fetch_all_sources_with_progress<F>(
    criteria: &UserCriteria,
    settings: &ApiSettings,
    on_provider_done: F,
) -> (Vec<JobOffer>, Vec<(String, usize)>, Vec<String>)
where
    F: Fn(&str, usize, bool) + Sync,
{
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(18))
        .user_agent("JobFinder-Tauri/0.1")
        .build()
        .unwrap_or_else(|_| Client::new());

    let notify = |name: &'static str, res: Result<Vec<JobOffer>, String>| {
        let count = res.as_ref().map(|v| v.len()).unwrap_or(0);
        let skipped = matches!(&res, Err(e) if e.starts_with("SKIP:"));
        on_provider_done(name, count, skipped);
        (name, res)
    };

    let (ft_res, adz_res, gg_res, ts_res, fj_res, gh_res, lv_res, ab_res) = tokio::join!(
        async { notify("France Travail", france_travail::fetch(&client, criteria, settings).await) },
        async { notify("Adzuna", adzuna::fetch(&client, criteria, settings).await) },
        async { notify("Google Jobs", google_jobs::fetch(&client, criteria, settings).await) },
        async { notify("TheirStack", theirstack::fetch(&client, criteria, settings).await) },
        async { notify("Fantastic.jobs", fantastic_jobs::fetch(&client, criteria, settings).await) },
        async { notify("Greenhouse", ats::fetch_greenhouse(&client, criteria, settings).await) },
        async { notify("Lever", ats::fetch_lever(&client, criteria, settings).await) },
        async { notify("Ashby", ats::fetch_ashby(&client, criteria, settings).await) },
    );

    let mut all_jobs = Vec::new();
    let mut source_counts = Vec::new();
    let mut warnings = Vec::new();

    let results = [ft_res, adz_res, gg_res, ts_res, fj_res, gh_res, lv_res, ab_res];

    for (name, res) in results {
        match res {
            Ok(jobs) => {
                eprintln!("[Providers] {}: {} offres", name, jobs.len());
                source_counts.push((name.to_string(), jobs.len()));
                all_jobs.extend(jobs);
            }
            Err(err) => {
                eprintln!("[Providers] {}: {}", name, err);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infer_contract_avoids_smart_contract_false_positive() {
        assert_eq!(
            infer_contract_type("CDI Backend Engineer working on smart contract auditing"),
            ContractType::Cdi
        );
        assert_eq!(
            infer_contract_type("Mission Freelance TJM 650 EUR/j"),
            ContractType::Freelance
        );
        assert_eq!(
            infer_contract_type("Poste ouvert en CDI ou Freelance"),
            ContractType::Both
        );
    }
}
