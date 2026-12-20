use crate::models::{ApiSettings, ContractType, JobOffer, RemotePolicy, SearchFilter, UserCriteria};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use strsim::jaro_winkler;

/// Deterministic local matching score (0-100) + human-readable reasons.
pub fn score_heuristic(job: &mut JobOffer, criteria: &UserCriteria) {
    let mut score: f64 = 0.0;
    let mut reasons: Vec<String> = Vec::new();

    // 1. Title & Keywords similarity (max 45 pts)
    let job_text = format!("{} {}", job.title, job.description).to_lowercase();
    let target_title = criteria.job_title.to_lowercase();
    let title_words: Vec<&str> = target_title.split_whitespace().filter(|w| w.len() >= 2).collect();

    let title_sim = jaro_winkler(&job.title.to_lowercase(), &target_title);
    let word_hits = title_words
        .iter()
        .filter(|w| job.title.to_lowercase().contains(*w))
        .count();
    let title_ratio = if title_words.is_empty() {
        0.5
    } else {
        word_hits as f64 / title_words.len() as f64
    };
    let title_pts = (title_sim.max(title_ratio)) * 25.0;
    score += title_pts;

    let kw_total = criteria.keywords.len();
    if kw_total > 0 {
        let matched_kws: Vec<&String> = criteria
            .keywords
            .iter()
            .filter(|k| !k.trim().is_empty() && job_text.contains(&k.trim().to_lowercase()))
            .collect();
        let kw_pts = (matched_kws.len() as f64 / kw_total as f64) * 20.0;
        score += kw_pts;
        if !matched_kws.is_empty() {
            let joined = matched_kws.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ");
            reasons.push(format!("Mots-clés : {}", joined));
        }
    } else {
        score += 12.0;
    }

    // 2. Contract type match (max 20 pts)
    let contract_ok = match (&criteria.contract_type, &job.contract_type) {
        (ContractType::Both, _) => true,
        (_, ContractType::Both) => true,
        (a, b) => a == b,
    };
    if contract_ok {
        score += 20.0;
        let label = match job.contract_type {
            ContractType::Cdi => "CDI",
            ContractType::Freelance => "Freelance",
            ContractType::Both => "CDI / Freelance",
        };
        reasons.push(format!("Contrat compatible ({})", label));
    } else {
        reasons.push("Type de contrat différent".to_string());
    }

    // 3. Remote policy & city (max 20 pts)
    if criteria.any_remote {
        score += 18.0;
    } else {
        match (&criteria.remote_preference, &job.remote_policy) {
            (RemotePolicy::FullRemote, RemotePolicy::FullRemote) => {
                score += 20.0;
                reasons.push("100% Full Remote".to_string());
            }
            (RemotePolicy::FullRemote, RemotePolicy::Hybrid) => {
                score += 10.0;
                reasons.push("Hybride (partiel)".to_string());
            }
            (RemotePolicy::Hybrid, RemotePolicy::FullRemote | RemotePolicy::Hybrid) => {
                score += 20.0;
                reasons.push("Remote / Hybride compatible".to_string());
            }
            (RemotePolicy::Onsite, _) => {
                score += 16.0;
            }
            (_, RemotePolicy::Unknown) => {
                score += 10.0;
            }
            _ => {
                // Check city match if onsite
                if let Some(ref c) = job.city {
                    if !criteria.city.is_empty()
                        && c.to_lowercase().contains(&criteria.city.to_lowercase())
                    {
                        score += 8.0;
                        reasons.push(format!("Localisation : {}", c));
                    }
                }
            }
        }
    }

    // 4. Salary / TJM range (max 15 pts)
    if let (Some(j_min), j_max_opt) = (job.salary_min, job.salary_max) {
        let j_max = j_max_opt.unwrap_or(j_min);
        let (target_min, target_max) = if job.is_tjm {
            (criteria.tjm_min, criteria.tjm_max)
        } else {
            (criteria.salary_min, criteria.salary_max)
        };
        match (target_min, target_max) {
            (Some(t_min), Some(t_max)) => {
                if j_max >= t_min && j_min <= t_max * 1.3 {
                    score += 15.0;
                    reasons.push("Rémunération dans votre fourchette".to_string());
                } else if j_max >= t_min * 0.85 {
                    score += 8.0;
                }
            }
            (Some(t_min), None) => {
                if j_max >= t_min {
                    score += 15.0;
                    reasons.push("Rémunération >= minimum souhaité".to_string());
                }
            }
            _ => {
                score += 10.0;
            }
        }
    } else {
        // Neutral partial score when salary isn't disclosed
        score += 7.0;
    }

    job.match_score = score.round().clamp(5.0, 99.0) as u8;
    job.match_reasons = reasons;
}

#[derive(Deserialize)]
struct AiMatchItem {
    id: String,
    score: u8,
    reasons: Option<Vec<String>>,
}

/// Optional AI enrichment using Gemini, OpenAI, or local Ollama.
/// Always runs heuristic scoring first so every job has a valid score even offline.
pub async fn score_jobs(jobs: &mut [JobOffer], criteria: &UserCriteria, settings: &ApiSettings) {
    for job in jobs.iter_mut() {
        score_heuristic(job, criteria);
    }

    let provider = settings.ai_provider.trim().to_lowercase();
    if provider == "none" || provider.is_empty() {
        return;
    }
    if provider != "ollama" && settings.ai_api_key.trim().is_empty() {
        return;
    }

    // Score top 20 candidates via LLM in one structured JSON call
    let batch: Vec<_> = jobs
        .iter()
        .take(20)
        .map(|j| {
            json!({
                "id": j.id,
                "title": j.title,
                "company": j.company_name,
                "contract": j.contract_type,
                "remote": j.remote_policy,
                "city": j.city,
                "salary": j.salary_display,
                "snippet": j.description.chars().take(350).collect::<String>()
            })
        })
        .collect();

    if batch.is_empty() {
        return;
    }

    let prompt = format!(
        "Tu es un expert en recrutement tech. Évalue la compatibilité (0 à 100%) de chaque offre avec le profil candidat.\n\
        Critères candidat: {}\n\
        Offres: {}\n\
        Réponds UNIQUEMENT avec un tableau JSON valide: [{{\"id\":\"...\",\"score\":85,\"reasons\":[\"court motif 1\",\"court motif 2\"]}}]",
        serde_json::to_string(criteria).unwrap_or_default(),
        serde_json::to_string(&batch).unwrap_or_default()
    );

    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(25))
        .build()
        .unwrap_or_else(|_| Client::new());

    let raw_text = match provider.as_str() {
        "gemini" => call_gemini(&client, settings, &prompt).await,
        "openai" => call_openai(&client, settings, &prompt).await,
        "ollama" => call_ollama(&client, settings, &prompt).await,
        _ => None,
    };

    if let Some(text) = raw_text {
        if let Some(items) = extract_json_array(&text) {
            for item in items {
                if let Some(job) = jobs.iter_mut().find(|j| j.id == item.id) {
                    job.match_score = item.score.clamp(1, 100);
                    if let Some(r) = item.reasons {
                        if !r.is_empty() {
                            job.match_reasons = r;
                        }
                    }
                }
            }
        }
    }
}

async fn call_gemini(client: &Client, settings: &ApiSettings, prompt: &str) -> Option<String> {
    let model = if settings.ai_model.trim().is_empty() {
        "gemini-2.5-flash"
    } else {
        settings.ai_model.trim()
    };
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model,
        settings.ai_api_key.trim()
    );
    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": { "temperature": 0.2, "responseMimeType": "application/json" }
    });
    let resp = client.post(&url).json(&body).send().await.ok()?;
    let val: serde_json::Value = resp.json().await.ok()?;
    val["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(|s| s.to_string())
}

async fn call_openai(client: &Client, settings: &ApiSettings, prompt: &str) -> Option<String> {
    let base = if settings.ai_base_url.trim().is_empty() {
        "https://api.openai.com/v1"
    } else {
        settings.ai_base_url.trim().trim_end_matches('/')
    };
    let model = if settings.ai_model.trim().is_empty() {
        "gpt-4o-mini"
    } else {
        settings.ai_model.trim()
    };
    let url = format!("{}/chat/completions", base);
    let body = json!({
        "model": model,
        "temperature": 0.2,
        "messages": [{ "role": "user", "content": prompt }]
    });
    let resp = client
        .post(&url)
        .bearer_auth(settings.ai_api_key.trim())
        .json(&body)
        .send()
        .await
        .ok()?;
    let val: serde_json::Value = resp.json().await.ok()?;
    val["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
}

async fn call_ollama(client: &Client, settings: &ApiSettings, prompt: &str) -> Option<String> {
    let base = if settings.ai_base_url.trim().is_empty() {
        "http://localhost:11434"
    } else {
        settings.ai_base_url.trim().trim_end_matches('/')
    };
    let model = if settings.ai_model.trim().is_empty() {
        "llama3.2"
    } else {
        settings.ai_model.trim()
    };
    let url = format!("{}/api/chat", base);
    let body = json!({
        "model": model,
        "stream": false,
        "messages": [{ "role": "user", "content": prompt }]
    });
    let resp = client.post(&url).json(&body).send().await.ok()?;
    let val: serde_json::Value = resp.json().await.ok()?;
    val["message"]["content"].as_str().map(|s| s.to_string())
}

fn extract_json_array(raw: &str) -> Option<Vec<AiMatchItem>> {
    let start = raw.find('[')?;
    let end = raw.rfind(']')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<Vec<AiMatchItem>>(&raw[start..=end]).ok()
}

pub fn apply_filters(jobs: Vec<JobOffer>, filter: &SearchFilter) -> Vec<JobOffer> {
    let q = filter.query.trim().to_lowercase();
    jobs.into_iter()
        .filter(|job| {
            if filter.only_with_salary && job.salary_display.is_none() {
                return false;
            }
            if job.match_score < filter.min_match_score {
                return false;
            }
            if let Some(ref c) = filter.contract_type {
                if *c != ContractType::Both
                    && job.contract_type != ContractType::Both
                    && job.contract_type != *c
                {
                    return false;
                }
            }
            if let Some(ref r) = filter.remote_policy {
                if job.remote_policy != *r {
                    return false;
                }
            }
            if !q.is_empty() {
                let hay = format!(
                    "{} {} {} {}",
                    job.title,
                    job.company_name,
                    job.city.as_deref().unwrap_or(""),
                    job.description
                )
                .to_lowercase();
                if !q.split_whitespace().all(|term| hay.contains(term)) {
                    return false;
                }
            }
            true
        })
        .collect()
}
