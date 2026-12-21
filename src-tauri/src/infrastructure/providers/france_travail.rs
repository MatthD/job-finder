use crate::application::matching_service::parse_title_or_clauses;
use crate::domain::entities::{ApiSettings, ApiSource, ContractType, JobOffer, JobStatus, RemotePolicy, UserCriteria};
use crate::infrastructure::providers::{
    decode_html_entities_if_escaped, detect_is_html, detect_language, extract_salary_from_text,
    guess_company_logo, infer_remote_policy,
};
use reqwest::Client;
use serde::Deserialize;

#[derive(Deserialize)]
struct TokenResp {
    access_token: String,
}

#[derive(Deserialize)]
struct FtSearchResp {
    resultats: Option<Vec<FtOffer>>,
}

#[derive(Deserialize)]
struct FtOffer {
    id: String,
    intitule: Option<String>,
    description: Option<String>,
    #[serde(rename = "dateCreation")]
    date_creation: Option<String>,
    #[serde(rename = "typeContrat")]
    type_contrat: Option<String>,
    entreprise: Option<FtCompany>,
    #[serde(rename = "lieuTravail")]
    lieu_travail: Option<FtLocation>,
    salaire: Option<FtSalary>,
    #[serde(rename = "origineOffre")]
    origine_offre: Option<FtOrigin>,
}

#[derive(Deserialize)]
struct FtCompany {
    nom: Option<String>,
    logo: Option<String>,
}

#[derive(Deserialize)]
struct FtLocation {
    libelle: Option<String>,
}

#[derive(Deserialize)]
struct FtSalary {
    libelle: Option<String>,
}

#[derive(Deserialize)]
struct FtOrigin {
    #[serde(rename = "urlOrigine")]
    url_origine: Option<String>,
}

pub async fn fetch(
    client: &Client,
    criteria: &UserCriteria,
    settings: &ApiSettings,
) -> Result<Vec<JobOffer>, String> {
    if settings.france_travail_client_id.trim().is_empty()
        || settings.france_travail_client_secret.trim().is_empty()
    {
        return Err("SKIP: Clés France Travail non configurées".to_string());
    }

    let token_resp = client
        .post("https://entreprise.francetravail.fr/connexion/oauth2/access_token?realm=%2Fpartenaire")
        .form(&[
            ("grant_type", "client_credentials"),
            ("client_id", settings.france_travail_client_id.trim()),
            ("client_secret", settings.france_travail_client_secret.trim()),
            ("scope", "api_offresdemploiv2 o2dsoffre"),
        ])
        .send()
        .await
        .map_err(|e| format!("OAuth2 error: {e}"))?;

    if !token_resp.status().is_success() {
        return Err(format!("OAuth2 HTTP {}", token_resp.status()));
    }
    let token: TokenResp = token_resp.json().await.map_err(|e| e.to_string())?;

    let first_title = parse_title_or_clauses(&criteria.job_title)
        .into_iter()
        .next()
        .unwrap_or_else(|| criteria.job_title.clone());
    let keywords = urlencoding::encode(&first_title);
    let url = format!(
        "https://api.francetravail.io/partenaire/offresdemploi/v2/offres/search?motsCles={}&range=0-24",
        keywords
    );

    let resp = client
        .get(&url)
        .bearer_auth(&token.access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    let data: FtSearchResp = resp.json().await.map_err(|e| e.to_string())?;
    let mut jobs = Vec::new();
    for item in data.resultats.unwrap_or_default() {
        let title = item.intitule.unwrap_or_else(|| "Poste sans titre".to_string());
        let desc = decode_html_entities_if_escaped(&item.description.unwrap_or_default());
        let description_is_html = detect_is_html(&desc);
        let language = detect_language(&desc);
        let company_name = item
            .entreprise
            .as_ref()
            .and_then(|e| e.nom.clone())
            .unwrap_or_else(|| "Entreprise confidentielle".to_string());
        let offer_url = item
            .origine_offre
            .and_then(|o| o.url_origine)
            .unwrap_or_else(|| format!("https://candidat.francetravail.fr/offres/recherche/detail/{}", item.id));
        let company_logo = item
            .entreprise
            .and_then(|e| e.logo)
            .or_else(|| guess_company_logo(&company_name, &offer_url));
        let city = item.lieu_travail.and_then(|l| l.libelle);

        let contract_raw = item.type_contrat.unwrap_or_default().to_uppercase();
        let contract_type = if contract_raw.contains("LIB") || desc.to_lowercase().contains("freelance") {
            ContractType::Freelance
        } else {
            ContractType::Cdi
        };

        let sal_text = item.salaire.and_then(|s| s.libelle);
        let (salary_display, salary_min, salary_max, is_tjm) = match sal_text {
            Some(ref t) => {
                let parsed = extract_salary_from_text(t);
                if parsed.0.is_some() {
                    parsed
                } else {
                    (Some(t.clone()), None, None, false)
                }
            }
            None => extract_salary_from_text(&desc),
        };

        let remote_policy = {
            let r = infer_remote_policy(&format!("{title} {desc}"));
            if r == RemotePolicy::Unknown && city.is_some() {
                RemotePolicy::Onsite
            } else {
                r
            }
        };

        jobs.push(JobOffer {
            id: format!("ft_{}", item.id),
            title,
            company_name,
            company_logo,
            remote_policy,
            city,
            country: Some("France".to_string()),
            contract_type,
            salary_display,
            salary_min,
            salary_max,
            is_tjm,
            currency: "EUR".to_string(),
            description: desc,
            description_is_html,
            language,
            url: offer_url.clone(),
            sources: vec![ApiSource::FranceTravail],
            source_urls: vec![offer_url],
            published_at: item.date_creation,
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
