use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ContractType {
    Cdi,
    Freelance,
    Both,
}

impl Default for ContractType {
    fn default() -> Self {
        Self::Both
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RemotePolicy {
    FullRemote,
    Hybrid,
    Onsite,
    Unknown,
}

impl Default for RemotePolicy {
    fn default() -> Self {
        Self::FullRemote
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GeoScope {
    France,
    Germany,
    Luxembourg,
    UnitedKingdom,
    Switzerland,
    Europe,
    Us,
    Asia,
    World,
}

impl Default for GeoScope {
    fn default() -> Self {
        Self::France
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ApiSource {
    FranceTravail,
    Adzuna,
    GoogleJobs,
    TheirStack,
    FantasticJobs,
    Greenhouse,
    Lever,
    Ashby,
    Demo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    New,
    Liked,
    Applied,
    InProcess,
    Rejected,
    Passed,
}

impl Default for JobStatus {
    fn default() -> Self {
        Self::New
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatchedTerm {
    pub term: String,
    pub kind: String, // "job_title" | "keyword" | "both"
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobComment {
    pub id: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOffer {
    pub id: String,
    pub title: String,
    pub company_name: String,
    pub company_logo: Option<String>,
    pub remote_policy: RemotePolicy,
    pub city: Option<String>,
    pub country: Option<String>,
    pub contract_type: ContractType,
    pub salary_display: Option<String>,
    pub salary_min: Option<f64>,
    pub salary_max: Option<f64>,
    pub is_tjm: bool,
    pub currency: String,
    pub description: String,
    #[serde(default)]
    pub description_is_html: bool,
    #[serde(default = "default_lang")]
    pub language: String,
    pub url: String,
    pub sources: Vec<ApiSource>,
    pub source_urls: Vec<String>,
    pub published_at: Option<String>,
    pub match_score: u8,
    pub match_reasons: Vec<String>,
    #[serde(default)]
    pub matched_terms: Vec<String>,
    #[serde(default)]
    pub matched_term_details: Vec<MatchedTerm>,
    #[serde(default)]
    pub ai_summary: Vec<String>,
    #[serde(default)]
    pub ai_pitch: String,
    #[serde(default)]
    pub ai_missing_points: Vec<String>,
    #[serde(default)]
    pub ai_cover_letter: String,
    #[serde(default)]
    pub ai_company_info: String,
    #[serde(default)]
    pub ai_geo_scope: Option<GeoScope>,
    #[serde(default)]
    pub ai_analyzed: bool,
    pub status: JobStatus,
    pub decision_at: Option<String>,
    #[serde(default)]
    pub comments: Vec<JobComment>,
}

fn default_lang() -> String {
    "fr".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCriteria {
    pub job_title: String,
    pub keywords: Vec<String>,
    pub remote_preference: RemotePolicy,
    pub any_remote: bool,
    #[serde(default)]
    pub geo_scope: GeoScope,
    #[serde(default = "default_user_lang")]
    pub preferred_language: String,
    pub contract_type: ContractType,
    pub salary_min: Option<f64>,
    pub salary_max: Option<f64>,
    pub tjm_min: Option<f64>,
    pub tjm_max: Option<f64>,
    pub city: String,
    #[serde(default)]
    pub cv_filename: String,
    #[serde(default)]
    pub cv_text: String,
}

fn default_user_lang() -> String {
    "en".to_string()
}

impl UserCriteria {
    pub fn has_profile_data(&self) -> bool {
        !self.cv_text.trim().is_empty()
    }

    pub fn build_profile_text(&self) -> String {
        if self.cv_text.trim().is_empty() {
            return String::new();
        }
        format!(
            "CV (texte):\n{}",
            self.cv_text.trim().chars().take(12000).collect::<String>()
        )
    }
}

impl Default for UserCriteria {
    fn default() -> Self {
        Self {
            job_title: "Développeur Fullstack, Rust Engineer, TypeScript".to_string(),
            keywords: vec![
                "Rust".to_string(),
                "TypeScript".to_string(),
                "Vue".to_string(),
                "Nuxt".to_string(),
                "API".to_string(),
            ],
            remote_preference: RemotePolicy::FullRemote,
            any_remote: false,
            geo_scope: GeoScope::France,
            preferred_language: "fr".to_string(),
            contract_type: ContractType::Both,
            salary_min: Some(55000.0),
            salary_max: Some(85000.0),
            tjm_min: Some(550.0),
            tjm_max: Some(850.0),
            city: "Paris".to_string(),
            cv_filename: String::new(),
            cv_text: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AiProviderConfig {
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub base_url: String,
}

pub fn default_model_for_provider(provider: &str) -> &'static str {
    match provider {
        "pollinations" => "openai-fast",
        "groq" => "llama-3.3-70b-versatile",
        "gemini" => "gemini-3.5-flash-lite",
        "openai" => "gpt-4o-mini",
        "ollama" => "llama3.2",
        _ => "",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSettings {
    pub france_travail_client_id: String,
    pub france_travail_client_secret: String,
    pub adzuna_app_id: String,
    pub adzuna_app_key: String,
    pub adzuna_country: String,
    pub rapidapi_key: String,
    pub theirstack_api_key: String,
    #[serde(default)]
    pub fantastic_jobs_api_key: String,
    pub greenhouse_boards: Vec<String>,
    pub lever_companies: Vec<String>,
    pub ashby_boards: Vec<String>,
    pub ai_provider: String,
    pub ai_api_key: String,
    pub ai_model: String,
    pub ai_base_url: String,
    #[serde(default)]
    pub ai_configs: HashMap<String, AiProviderConfig>,
    pub use_demo_fallback: bool,
}

impl ApiSettings {
    /// Resolve the active API key, model, and base URL for a given AI provider.
    /// Prefers `ai_configs[provider]`, falling back cleanly to legacy flat fields & defaults.
    pub fn effective_ai_config(&self, provider: &str) -> AiProviderConfig {
        let key_name = provider.trim().to_lowercase();
        let default_model = default_model_for_provider(&key_name).to_string();

        let stored = self.ai_configs.get(&key_name);
        let is_legacy_active = self.ai_provider.trim().to_lowercase() == key_name;

        let api_key = stored
            .map(|c| c.api_key.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| is_legacy_active.then(|| self.ai_api_key.trim().to_string()))
            .unwrap_or_default();

        let model = stored
            .map(|c| c.model.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                is_legacy_active
                    .then(|| self.ai_model.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or(default_model);

        let base_url = stored
            .map(|c| c.base_url.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| is_legacy_active.then(|| self.ai_base_url.trim().to_string()))
            .unwrap_or_default();

        AiProviderConfig {
            api_key,
            model,
            base_url,
        }
    }
}

impl Default for ApiSettings {
    fn default() -> Self {
        let mut ai_configs = HashMap::new();
        for p in ["pollinations", "groq", "gemini", "openai", "ollama"] {
            ai_configs.insert(
                p.to_string(),
                AiProviderConfig {
                    api_key: String::new(),
                    model: default_model_for_provider(p).to_string(),
                    base_url: String::new(),
                },
            );
        }

        Self {
            france_travail_client_id: String::new(),
            france_travail_client_secret: String::new(),
            adzuna_app_id: String::new(),
            adzuna_app_key: String::new(),
            adzuna_country: "fr".to_string(),
            rapidapi_key: String::new(),
            theirstack_api_key: String::new(),
            fantastic_jobs_api_key: String::new(),
            greenhouse_boards: vec!["alan".to_string(), "datadog".to_string()],
            lever_companies: vec!["mistral".to_string(), "ledger".to_string()],
            ashby_boards: vec!["linear".to_string(), "ramp".to_string()],
            ai_provider: "pollinations".to_string(),
            ai_api_key: String::new(),
            ai_model: "openai-fast".to_string(),
            ai_base_url: String::new(),
            ai_configs,
            use_demo_fallback: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SortBy {
    MatchScore,
    HighestSalary,
}

impl Default for SortBy {
    fn default() -> Self {
        Self::MatchScore
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SearchFilter {
    pub query: String,
    pub contract_type: Option<ContractType>,
    pub remote_policy: Option<RemotePolicy>,
    pub geo_scope: Option<GeoScope>,
    #[serde(default)]
    pub source: Option<ApiSource>,
    #[serde(default)]
    pub sort_by: SortBy,
    pub only_with_salary: bool,
    pub min_match_score: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSummary {
    pub total_fetched: usize,
    pub total_after_dedup: usize,
    pub duplicates_merged: usize,
    pub source_counts: Vec<(String, usize)>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtsPresets {
    pub greenhouse: Vec<String>,
    pub lever: Vec<String>,
    pub ashby: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolates_api_key_and_model_per_provider() {
        let mut settings = ApiSettings::default();
        settings.ai_provider = "groq".into();
        settings.ai_configs.insert(
            "groq".into(),
            AiProviderConfig {
                api_key: "gsk_123".into(),
                model: "llama-3.3-70b-versatile".into(),
                base_url: String::new(),
            },
        );
        settings.ai_configs.insert(
            "gemini".into(),
            AiProviderConfig {
                api_key: "AIza_456".into(),
                model: "gemini-2.5-pro".into(),
                base_url: String::new(),
            },
        );

        let groq = settings.effective_ai_config("groq");
        let gemini = settings.effective_ai_config("gemini");
        assert_eq!(groq.api_key, "gsk_123");
        assert_eq!(groq.model, "llama-3.3-70b-versatile");
        assert_eq!(gemini.api_key, "AIza_456");
        assert_eq!(gemini.model, "gemini-2.5-pro");
    }

    #[test]
    fn detects_profile_data_and_builds_text() {
        let mut criteria = UserCriteria::default();
        assert!(!criteria.has_profile_data());
        criteria.cv_text = "Rust expert".into();
        assert!(criteria.has_profile_data());
        let txt = criteria.build_profile_text();
        assert!(txt.contains("Rust expert"));
    }
}
