use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ApiSource {
    FranceTravail,
    Adzuna,
    GoogleJobs,
    TheirStack,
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
    pub url: String,
    pub sources: Vec<ApiSource>,
    pub source_urls: Vec<String>,
    pub published_at: Option<String>,
    pub match_score: u8,
    pub match_reasons: Vec<String>,
    pub status: JobStatus,
    pub decision_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCriteria {
    pub job_title: String,
    pub keywords: Vec<String>,
    pub remote_preference: RemotePolicy,
    pub any_remote: bool,
    pub contract_type: ContractType,
    pub salary_min: Option<f64>,
    pub salary_max: Option<f64>,
    pub tjm_min: Option<f64>,
    pub tjm_max: Option<f64>,
    pub city: String,
}

impl Default for UserCriteria {
    fn default() -> Self {
        Self {
            job_title: "Développeur Fullstack Rust / TypeScript".to_string(),
            keywords: vec![
                "Rust".to_string(),
                "TypeScript".to_string(),
                "Vue".to_string(),
                "Nuxt".to_string(),
                "API".to_string(),
            ],
            remote_preference: RemotePolicy::FullRemote,
            any_remote: false,
            contract_type: ContractType::Both,
            salary_min: Some(55000.0),
            salary_max: Some(85000.0),
            tjm_min: Some(550.0),
            tjm_max: Some(850.0),
            city: "Paris".to_string(),
        }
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
    pub greenhouse_boards: Vec<String>,
    pub lever_companies: Vec<String>,
    pub ashby_boards: Vec<String>,
    pub ai_provider: String, // "none" | "gemini" | "openai" | "ollama"
    pub ai_api_key: String,
    pub ai_model: String,
    pub ai_base_url: String,
    pub use_demo_fallback: bool,
}

impl Default for ApiSettings {
    fn default() -> Self {
        Self {
            france_travail_client_id: String::new(),
            france_travail_client_secret: String::new(),
            adzuna_app_id: String::new(),
            adzuna_app_key: String::new(),
            adzuna_country: "fr".to_string(),
            rapidapi_key: String::new(),
            theirstack_api_key: String::new(),
            greenhouse_boards: vec!["alan".to_string(), "datadog".to_string()],
            lever_companies: vec!["mistral".to_string(), "ledger".to_string()],
            ashby_boards: vec!["linear".to_string(), "ramp".to_string()],
            ai_provider: "none".to_string(),
            ai_api_key: String::new(),
            ai_model: "gemini-2.5-flash".to_string(),
            ai_base_url: String::new(),
            use_demo_fallback: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SearchFilter {
    pub query: String,
    pub contract_type: Option<ContractType>,
    pub remote_policy: Option<RemotePolicy>,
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
