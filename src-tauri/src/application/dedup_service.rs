use crate::domain::entities::{ContractType, JobOffer, RemotePolicy};
use regex::Regex;
use strsim::jaro_winkler;

pub fn normalize_company(name: &str) -> String {
    let lower = fold_accents(&name.to_lowercase());
    let re_punct = Regex::new(r"[^a-z0-9\s]").unwrap();
    let cleaned = re_punct.replace_all(&lower, " ");
    let suffixes = [
        "sas", "sasu", "sarl", "eurl", "sa", "inc", "llc", "ltd", "gmbh", "corp", "co",
        "france", "group", "groupe", "tech", "technologies",
    ];
    cleaned
        .split_whitespace()
        .filter(|w| !suffixes.contains(w))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn normalize_title(title: &str) -> String {
    let lower = fold_accents(&title.to_lowercase());
    let re_noise = Regex::new(r"\((h/f|f/h|m/f|f/m|cdi|cdd|freelance|remote|full remote|hybrid|hybride)\)").unwrap();
    let without_parens = re_noise.replace_all(&lower, " ");
    let re_punct = Regex::new(r"[^a-z0-9\s\+\#]").unwrap();
    let cleaned = re_punct.replace_all(&without_parens, " ");
    let noise_words = ["hf", "fh", "mf", "cdi", "freelance", "independant"];
    cleaned
        .split_whitespace()
        .filter(|w| !noise_words.contains(w))
        .collect::<Vec<_>>()
        .join(" ")
}

fn fold_accents(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

pub fn merge_and_deduplicate(offers: Vec<JobOffer>) -> (Vec<JobOffer>, usize) {
    let mut merged: Vec<JobOffer> = Vec::new();
    let mut norm_keys: Vec<(String, String)> = Vec::new();
    let mut duplicates_count = 0;

    for offer in offers {
        let comp_norm = normalize_company(&offer.company_name);
        let title_norm = normalize_title(&offer.title);

        let mut matched_idx: Option<usize> = None;
        for (idx, (existing_comp, existing_title)) in norm_keys.iter().enumerate() {
            let comp_sim = if comp_norm.is_empty() || existing_comp.is_empty() {
                0.0
            } else if comp_norm == *existing_comp {
                1.0
            } else {
                jaro_winkler(&comp_norm, existing_comp)
            };

            let title_sim = if title_norm.is_empty() || existing_title.is_empty() {
                0.0
            } else if title_norm == *existing_title {
                1.0
            } else {
                jaro_winkler(&title_norm, existing_title)
            };

            if comp_sim >= 0.86 && title_sim >= 0.82 {
                matched_idx = Some(idx);
                break;
            }
        }

        if let Some(idx) = matched_idx {
            duplicates_count += 1;
            merge_into(&mut merged[idx], offer);
        } else {
            norm_keys.push((comp_norm, title_norm));
            merged.push(offer);
        }
    }

    (merged, duplicates_count)
}

fn merge_into(target: &mut JobOffer, incoming: JobOffer) {
    for src in incoming.sources {
        if !target.sources.contains(&src) {
            target.sources.push(src);
        }
    }
    for u in incoming.source_urls {
        if !u.is_empty() && !target.source_urls.contains(&u) {
            target.source_urls.push(u);
        }
    }
    for c in incoming.comments {
        if !target.comments.iter().any(|existing| existing.id == c.id) {
            target.comments.push(c);
        }
    }
    if !target.ai_analyzed && incoming.ai_analyzed {
        target.ai_summary = incoming.ai_summary;
        target.ai_pitch = incoming.ai_pitch;
        target.ai_missing_points = incoming.ai_missing_points;
        target.ai_cover_letter = incoming.ai_cover_letter;
        target.ai_analyzed = true;
    }
    if target.ai_company_info.is_empty() && !incoming.ai_company_info.is_empty() {
        target.ai_company_info = incoming.ai_company_info;
    }
    if target.ai_geo_scope.is_none() && incoming.ai_geo_scope.is_some() {
        target.ai_geo_scope = incoming.ai_geo_scope;
    }
    if !incoming.url.is_empty() && !target.source_urls.contains(&incoming.url) {
        target.source_urls.push(incoming.url.clone());
    }
    if target.company_logo.is_none() && incoming.company_logo.is_some() {
        target.company_logo = incoming.company_logo;
    }
    if target.salary_display.is_none() && incoming.salary_display.is_some() {
        target.salary_display = incoming.salary_display;
        target.salary_min = incoming.salary_min;
        target.salary_max = incoming.salary_max;
        target.is_tjm = incoming.is_tjm;
    }
    if target.remote_policy == RemotePolicy::Unknown && incoming.remote_policy != RemotePolicy::Unknown {
        target.remote_policy = incoming.remote_policy;
    }
    if target.city.is_none() && incoming.city.is_some() {
        target.city = incoming.city;
    }
    if target.country.is_none() && incoming.country.is_some() {
        target.country = incoming.country;
    }
    if target.contract_type != incoming.contract_type {
        target.contract_type = ContractType::Both;
    }
    if incoming.description.len() > target.description.len() {
        target.description = incoming.description;
        target.description_is_html = incoming.description_is_html;
        target.language = incoming.language;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::{ApiSource, JobStatus};

    fn make_offer(id: &str, company: &str, title: &str, source: ApiSource, salary: Option<&str>) -> JobOffer {
        JobOffer {
            id: id.to_string(),
            title: title.to_string(),
            company_name: company.to_string(),
            company_logo: None,
            remote_policy: RemotePolicy::FullRemote,
            city: Some("Paris".to_string()),
            country: Some("France".to_string()),
            contract_type: ContractType::Cdi,
            salary_display: salary.map(|s| s.to_string()),
            salary_min: None,
            salary_max: None,
            is_tjm: false,
            currency: "EUR".to_string(),
            description: "Desc".to_string(),
            description_is_html: false,
            language: "fr".to_string(),
            url: format!("https://example.com/{id}"),
            sources: vec![source],
            source_urls: vec![format!("https://example.com/{id}")],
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
        }
    }

    #[test]
    fn deduplicates_similar_company_and_title() {
        let a = make_offer("1", "Alan SAS", "Senior Rust Engineer (H/F)", ApiSource::FranceTravail, None);
        let b = make_offer("2", "Alan", "Senior Rust Engineer", ApiSource::Greenhouse, Some("75k€"));
        let c = make_offer("3", "Mistral AI", "Backend Rust Engineer", ApiSource::Lever, Some("80k€"));

        let (res, merged_count) = merge_and_deduplicate(vec![a, b, c]);
        assert_eq!(merged_count, 1);
        assert_eq!(res.len(), 2);
        assert_eq!(res[0].sources.len(), 2);
        assert_eq!(res[0].salary_display.as_deref(), Some("75k€"));
    }
}
