use crate::domain::entities::{ApiSettings, JobOffer, JobStatus, UserCriteria};

/// Persistence port for criteria, settings, and job offers.
pub trait JobRepository: Send + Sync {
    fn get_criteria(&self) -> Result<UserCriteria, String>;
    fn save_criteria(&self, criteria: &UserCriteria) -> Result<(), String>;
    fn get_settings(&self) -> Result<ApiSettings, String>;
    fn save_settings(&self, settings: &ApiSettings) -> Result<(), String>;
    fn upsert_jobs(&self, jobs: &[JobOffer]) -> Result<(), String>;
    fn get_all_jobs(&self) -> Result<Vec<JobOffer>, String>;
    fn update_job_status(&self, id: &str, status: JobStatus) -> Result<Option<JobOffer>, String>;
    fn add_job_comment(&self, id: &str, content: &str) -> Result<Option<JobOffer>, String>;
    fn delete_job_comment(&self, id: &str, comment_id: &str) -> Result<Option<JobOffer>, String>;
    fn clear_unseen_jobs(&self) -> Result<(), String>;
}
