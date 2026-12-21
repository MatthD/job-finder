use crate::domain::entities::{AiProviderConfig, ApiSettings, JobOffer, UserCriteria};
use crate::infrastructure::ai_protocol::{
    apply_bulk_scores, apply_geo_classifications, apply_parsed_ai_jobs, build_batch_prompt,
    build_bulk_score_prompt, build_company_info_prompt, build_geo_classification_prompt,
    parse_batch_response, parse_bulk_score_response, parse_geo_classification_response,
    BatchSeparators,
};
use reqwest::Client;
use serde_json::json;

/// Research structured company information via AI (uses Gemini Google Search grounding when available).
pub async fn fetch_company_info_with_ai(
    job: &mut JobOffer,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<String, String> {
    let provider = settings.ai_provider.trim().to_lowercase();
    if provider.is_empty() || provider == "none" {
        return Err("Aucun provider IA configuré dans Critères & APIs.".to_string());
    }
    let config = settings.effective_ai_config(&provider);
    let needs_key = !matches!(provider.as_str(), "ollama" | "pollinations");
    if needs_key && config.api_key.is_empty() {
        return Err(format!("Clé API manquante pour {provider}."));
    }

    let prompt = build_company_info_prompt(
        &job.company_name,
        &job.title,
        &job.url,
        &criteria.preferred_language,
    );
    let client = match Client::builder().timeout(std::time::Duration::from_secs(60)).build() {
        Ok(c) => c,
        Err(_) => Client::new(),
    };

    let raw = if provider == "gemini" {
        match call_gemini_with_search(&client, &config, &prompt).await {
            Some(txt) => Some(txt),
            None => call_gemini(&client, &config, &prompt).await,
        }
    } else {
        dispatch_provider(&provider, &client, &config, &prompt).await
    };

    match raw {
        Some(text) if !text.trim().is_empty() => {
            job.ai_company_info = text.trim().to_string();
            Ok(job.ai_company_info.clone())
        }
        _ => Err("L'IA n'a retourné aucune information sur cette entreprise.".to_string()),
    }
}

async fn call_gemini_with_search(
    client: &Client,
    config: &AiProviderConfig,
    prompt: &str,
) -> Option<String> {
    let model = if config.model.is_empty() || config.model == "gemini-2.5-flash" {
        "gemini-3.5-flash-lite"
    } else {
        &config.model
    };
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, config.api_key
    );
    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "tools": [{ "google_search": {} }],
        "generationConfig": { "temperature": 0.25, "maxOutputTokens": 4096 }
    });
    let resp = client.post(&url).json(&body).send().await.ok()?;
    if !resp.status().is_success() {
        eprintln!(
            "[AI:gemini-search] HTTP {} (model={}), fallback sans google_search",
            resp.status(),
            model
        );
        return None;
    }
    let val: serde_json::Value = resp.json().await.ok()?;
    val["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(String::from)
}

/// Compute AI match scores (0..100) for ALL received jobs in compact chunks of 80.
/// Does not generate full summaries/cover letters (those run lazily when an offer is shown).
pub async fn score_all_jobs_with_ai(
    jobs: &mut [JobOffer],
    criteria: &UserCriteria,
    settings: &ApiSettings,
) {
    let provider = settings.ai_provider.trim().to_lowercase();
    if provider.is_empty() || provider == "none" || jobs.is_empty() {
        return;
    }
    let config = settings.effective_ai_config(&provider);
    let needs_key = !matches!(provider.as_str(), "ollama" | "pollinations");
    if needs_key && config.api_key.is_empty() {
        return;
    }

    let client = match Client::builder().timeout(std::time::Duration::from_secs(60)).build() {
        Ok(c) => c,
        Err(_) => Client::new(),
    };

    let mut total_scored = 0usize;
    for chunk in jobs.chunks_mut(80) {
        let token = BatchSeparators::generate().token;
        let prompt = build_bulk_score_prompt(chunk, criteria, &token);
        let Some(raw) = dispatch_provider(&provider, &client, &config, &prompt).await else {
            break;
        };
        let mappings = parse_bulk_score_response(&raw, &token);
        total_scored += apply_bulk_scores(chunk, mappings);
    }
    eprintln!("[AI:{}] {} offres scorées sur {} reçues.", provider, total_scored, jobs.len());
}

/// Classify macro geo scope (`france` | `europe` | `world`) for all unclassified jobs
/// in a single lightweight AI call.
pub async fn classify_jobs_geo_scope(jobs: &mut [JobOffer], settings: &ApiSettings) {
    let provider = settings.ai_provider.trim().to_lowercase();
    if provider.is_empty() || provider == "none" {
        return;
    }
    let config = settings.effective_ai_config(&provider);
    let needs_key = !matches!(provider.as_str(), "ollama" | "pollinations");
    if needs_key && config.api_key.is_empty() {
        return;
    }

    let pending: Vec<JobOffer> = jobs
        .iter()
        .filter(|j| j.ai_geo_scope.is_none())
        .take(80)
        .cloned()
        .collect();
    if pending.is_empty() {
        return;
    }

    let token = BatchSeparators::generate().token;
    let prompt = build_geo_classification_prompt(&pending, &token);
    let client = match Client::builder().timeout(std::time::Duration::from_secs(60)).build() {
        Ok(c) => c,
        Err(_) => Client::new(),
    };

    let Some(raw) = dispatch_provider(&provider, &client, &config, &prompt).await else {
        return;
    };
    let mappings = parse_geo_classification_response(&raw, &token);
    let count = apply_geo_classifications(jobs, mappings);
    eprintln!("[AI:{}] {} offres classées par zone géographique.", provider, count);
}

/// Enrich a single job offer using the same unified separator protocol.
pub async fn enrich_single_job_with_ai(
    job: &mut JobOffer,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) {
    let slice = std::slice::from_mut(job);
    enrich_with_ai(slice, criteria, settings).await;
}

/// Enrich up to 10 jobs in ONE AI request using unique timestamp+ID separators.
pub async fn enrich_with_ai(jobs: &mut [JobOffer], criteria: &UserCriteria, settings: &ApiSettings) {
    let provider = settings.ai_provider.trim().to_lowercase();
    if provider.is_empty() || provider == "none" || jobs.is_empty() {
        return;
    }

    let config = settings.effective_ai_config(&provider);
    let needs_key = !matches!(provider.as_str(), "ollama" | "pollinations");
    if needs_key && config.api_key.is_empty() {
        eprintln!("[AI:{}] Clé API manquante, fallback heuristique Rust.", provider);
        return;
    }

    let sep = BatchSeparators::generate();
    let prompt = build_batch_prompt(jobs, criteria, &sep);
    let client = match Client::builder().timeout(std::time::Duration::from_secs(60)).build() {
        Ok(c) => c,
        Err(_) => Client::new(),
    };

    let raw_text = if provider == "gemini" && jobs.len() == 1 {
        match call_gemini_with_search(&client, &config, &prompt).await {
            Some(txt) => Some(txt),
            None => call_gemini(&client, &config, &prompt).await,
        }
    } else {
        dispatch_provider(&provider, &client, &config, &prompt).await
    };
    let Some(text) = raw_text else {
        eprintln!("[AI:{}] Aucune réponse (fallback heuristique).", provider);
        return;
    };

    let parsed = parse_batch_response(&text, &sep);
    let updated = apply_parsed_ai_jobs(jobs, parsed);
    eprintln!("[AI:{}] Batch {} offres analysées avec token={}", provider, updated, sep.token);
}

async fn dispatch_provider(
    provider: &str,
    client: &Client,
    config: &AiProviderConfig,
    prompt: &str,
) -> Option<String> {
    match provider {
        "pollinations" => call_pollinations(client, config, prompt).await,
        "groq" => call_openai_compatible(client, "https://api.groq.com/openai/v1", "llama-3.3-70b-versatile", config, prompt).await,
        "gemini" => call_gemini(client, config, prompt).await,
        "openai" => {
            let base = if config.base_url.is_empty() { "https://api.openai.com/v1" } else { &config.base_url };
            call_openai_compatible(client, base, "gpt-4o-mini", config, prompt).await
        }
        "ollama" => call_ollama(client, config, prompt).await,
        _ => None,
    }
}

async fn call_pollinations(client: &Client, config: &AiProviderConfig, prompt: &str) -> Option<String> {
    let model = resolve_pollinations_model(&config.model);
    let body = json!({
        "model": model,
        "messages": [{ "role": "user", "content": prompt }]
    });

    eprintln!("[AI:pollinations] Envoi model={} (key={})", model, if config.api_key.is_empty() { "aucune" } else { "configurée" });

    for attempt in 0..3 {
        let mut req = client.post("https://text.pollinations.ai/openai").json(&body);
        if !config.api_key.is_empty() {
            req = req.bearer_auth(&config.api_key);
        }

        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                eprintln!("[AI:pollinations] Erreur réseau: {}", e);
                return None;
            }
        };

        if resp.status().is_success() {
            let val: serde_json::Value = resp.json().await.ok()?;
            return val["choices"][0]["message"]["content"].as_str().map(String::from);
        }

        let code = resp.status().as_u16();
        let err_txt = resp.text().await.unwrap_or_default();
        eprintln!("[AI:pollinations] Tentative {} HTTP {} — {}", attempt + 1, code, err_txt);

        if matches!(code, 400 | 429 | 503) && attempt < 2 {
            tokio::time::sleep(std::time::Duration::from_millis(800)).await;
            continue;
        }
        return None;
    }

    None
}

fn resolve_pollinations_model(configured: &str) -> &str {
    let invalid = configured.is_empty()
        || configured == "openai"
        || configured.contains("gemini")
        || configured.contains("llama");
    if invalid {
        "openai-fast"
    } else {
        configured
    }
}

async fn call_openai_compatible(
    client: &Client,
    default_base: &str,
    default_model: &str,
    config: &AiProviderConfig,
    prompt: &str,
) -> Option<String> {
    let base = default_base.trim_end_matches('/');
    let model = if config.model.is_empty() { default_model } else { &config.model };
    let url = format!("{base}/chat/completions");
    let body = json!({
        "model": model,
        "temperature": 0.25,
        "messages": [{ "role": "user", "content": prompt }]
    });

    let resp = client
        .post(&url)
        .bearer_auth(&config.api_key)
        .json(&body)
        .send()
        .await
        .ok()?;

    if !resp.status().is_success() {
        eprintln!("[AI:openai-compat] HTTP {} sur {}", resp.status(), url);
        return None;
    }
    let val: serde_json::Value = resp.json().await.ok()?;
    val["choices"][0]["message"]["content"].as_str().map(String::from)
}

async fn call_gemini(client: &Client, config: &AiProviderConfig, prompt: &str) -> Option<String> {
    let primary = if config.model.is_empty() || config.model == "gemini-2.5-flash" {
        "gemini-3.5-flash-lite"
    } else {
        &config.model
    };
    let mut candidates = vec![primary];
    for fallback in [
        "gemini-3.5-flash-lite",
        "gemini-3.1-flash-lite",
        "gemini-flash-lite-latest",
    ] {
        if !candidates.contains(&fallback) {
            candidates.push(fallback);
        }
    }

    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": { "temperature": 0.25, "maxOutputTokens": 4096 }
    });

    for (idx, model) in candidates.iter().enumerate() {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            model, config.api_key
        );

        for retry in 0..2 {
            let resp = match client.post(&url).json(&body).send().await {
                Ok(r) => r,
                Err(e) => {
                    let kind = if e.is_timeout() {
                        "timeout"
                    } else if e.is_connect() {
                        "connexion"
                    } else {
                        "réseau"
                    };
                    eprintln!("[AI:gemini] Erreur {kind} (model={model}, tentative={})", retry + 1);
                    if e.is_timeout() && retry == 0 {
                        tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                        continue;
                    }
                    break;
                }
            };

            if resp.status().is_success() {
                let val: serde_json::Value = resp.json().await.ok()?;
                let text = val["candidates"][0]["content"]["parts"][0]["text"]
                    .as_str()
                    .map(String::from);
                if text.is_some() {
                    eprintln!("[AI:gemini] Succès avec model={}", model);
                }
                return text;
            }

            let code = resp.status().as_u16();
            let err_txt = resp.text().await.unwrap_or_default();
            eprintln!("[AI:gemini] HTTP {} (model={}, tentative={}) — {}", code, model, retry + 1, err_txt);

            if matches!(code, 429 | 503) && retry == 0 {
                let wait_ms = if retry == 0 { 1200 } else { 2200 };
                tokio::time::sleep(std::time::Duration::from_millis(wait_ms)).await;
                continue;
            }
            if matches!(code, 404 | 429 | 503) && idx + 1 < candidates.len() {
                eprintln!("[AI:gemini] Fallback vers model={}", candidates[idx + 1]);
                break;
            }
            return None;
        }
    }

    None
}

async fn call_ollama(client: &Client, config: &AiProviderConfig, prompt: &str) -> Option<String> {
    let base = if config.base_url.is_empty() { "http://localhost:11434" } else { config.base_url.trim_end_matches('/') };
    let model = if config.model.is_empty() { "llama3.2" } else { &config.model };
    let url = format!("{base}/api/chat");
    let body = json!({
        "model": model,
        "stream": false,
        "messages": [{ "role": "user", "content": prompt }]
    });

    let resp = client.post(&url).json(&body).send().await.ok()?;
    if !resp.status().is_success() {
        eprintln!("[AI:ollama] HTTP {}", resp.status());
        return None;
    }
    let val: serde_json::Value = resp.json().await.ok()?;
    val["message"]["content"].as_str().map(String::from)
}
