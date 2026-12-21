use crate::domain::entities::{ApiSettings, JobComment, JobOffer, JobStatus, UserCriteria};
use crate::domain::ports::JobRepository;
use chrono::Utc;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;
use uuid::Uuid;

pub struct SqliteJobRepository {
    conn: Mutex<Connection>,
}

impl SqliteJobRepository {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.init_schema()?;
        Ok(repo)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS kv_store (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS jobs (
                id TEXT PRIMARY KEY,
                status TEXT NOT NULL,
                decision_at TEXT,
                match_score INTEGER NOT NULL,
                payload TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| e.to_string())
    }
}

impl JobRepository for SqliteJobRepository {
    fn get_criteria(&self) -> Result<UserCriteria, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT value FROM kv_store WHERE key = 'user_criteria'")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let json_str: String = row.get(0).map_err(|e| e.to_string())?;
            serde_json::from_str(&json_str).map_err(|e| e.to_string())
        } else {
            Ok(UserCriteria::default())
        }
    }

    fn save_criteria(&self, criteria: &UserCriteria) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let json_str = serde_json::to_string(criteria).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO kv_store (key, value) VALUES ('user_criteria', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json_str],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn get_settings(&self) -> Result<ApiSettings, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT value FROM kv_store WHERE key = 'api_settings'")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let json_str: String = row.get(0).map_err(|e| e.to_string())?;
            serde_json::from_str(&json_str).map_err(|e| e.to_string())
        } else {
            Ok(ApiSettings::default())
        }
    }

    fn save_settings(&self, settings: &ApiSettings) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let json_str = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO kv_store (key, value) VALUES ('api_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json_str],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn upsert_jobs(&self, jobs: &[JobOffer]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let now = Utc::now().to_rfc3339();

        for job in jobs {
            let existing: Option<(String, Option<String>, String)> = {
                let mut stmt = tx
                    .prepare("SELECT status, decision_at, payload FROM jobs WHERE id = ?1")
                    .map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![job.id]).map_err(|e| e.to_string())?;
                if let Some(row) = rows.next().map_err(|e| e.to_string())? {
                    Some((
                        row.get(0).map_err(|e| e.to_string())?,
                        row.get(1).map_err(|e| e.to_string())?,
                        row.get(2).map_err(|e| e.to_string())?,
                    ))
                } else {
                    None
                }
            };

            let mut to_store = job.clone();
            if let Some((status_str, decision_at, existing_payload)) = existing {
                if let Ok(parsed) = serde_json::from_str::<JobStatus>(&format!("\"{}\"", status_str)) {
                    to_store.status = parsed;
                }
                to_store.decision_at = decision_at;
                if let Ok(existing_job) = serde_json::from_str::<JobOffer>(&existing_payload) {
                    // Merge sources & URLs without duplicates
                    for src in existing_job.sources {
                        if !to_store.sources.contains(&src) {
                            to_store.sources.push(src);
                        }
                    }
                    for u in existing_job.source_urls {
                        if !u.is_empty() && !to_store.source_urls.contains(&u) {
                            to_store.source_urls.push(u);
                        }
                    }
                    // Preserve user comments
                    for c in existing_job.comments {
                        if !to_store.comments.iter().any(|x| x.id == c.id) {
                            to_store.comments.push(c);
                        }
                    }
                    // Preserve existing AI analysis if incoming offer isn't AI-analyzed
                    if !to_store.ai_analyzed && existing_job.ai_analyzed {
                        to_store.ai_summary = existing_job.ai_summary;
                        to_store.ai_pitch = existing_job.ai_pitch;
                        to_store.ai_missing_points = existing_job.ai_missing_points;
                        to_store.ai_cover_letter = existing_job.ai_cover_letter;
                        to_store.ai_analyzed = true;
                    }
                    if to_store.ai_company_info.is_empty() && !existing_job.ai_company_info.is_empty() {
                        to_store.ai_company_info = existing_job.ai_company_info;
                    }
                    if to_store.ai_geo_scope.is_none() && existing_job.ai_geo_scope.is_some() {
                        to_store.ai_geo_scope = existing_job.ai_geo_scope;
                    }
                }
            }

            let status_raw = serde_json::to_string(&to_store.status)
                .map_err(|e| e.to_string())?
                .trim_matches('"')
                .to_string();
            let payload = serde_json::to_string(&to_store).map_err(|e| e.to_string())?;

            tx.execute(
                "INSERT INTO jobs (id, status, decision_at, match_score, payload, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                   status = excluded.status,
                   decision_at = excluded.decision_at,
                   match_score = excluded.match_score,
                   payload = excluded.payload,
                   updated_at = excluded.updated_at",
                params![
                    to_store.id,
                    status_raw,
                    to_store.decision_at,
                    to_store.match_score as i64,
                    payload,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.commit().map_err(|e| e.to_string())
    }

    fn get_all_jobs(&self) -> Result<Vec<JobOffer>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT payload FROM jobs ORDER BY match_score DESC, updated_at DESC")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let payload: String = row.get(0).map_err(|e| e.to_string())?;
            if let Ok(job) = serde_json::from_str::<JobOffer>(&payload) {
                out.push(job);
            }
        }
        Ok(out)
    }

    fn update_job_status(&self, id: &str, status: JobStatus) -> Result<Option<JobOffer>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT payload FROM jobs WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query(params![id]).map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let payload: String = row.get(0).map_err(|e| e.to_string())?;
            let mut job: JobOffer = serde_json::from_str(&payload).map_err(|e| e.to_string())?;
            drop(rows);
            drop(stmt);

            let now = Utc::now().to_rfc3339();
            job.status = status.clone();
            if status != JobStatus::New {
                job.decision_at = Some(now.clone());
            } else {
                job.decision_at = None;
            }

            let status_raw = serde_json::to_string(&job.status)
                .map_err(|e| e.to_string())?
                .trim_matches('"')
                .to_string();
            let new_payload = serde_json::to_string(&job).map_err(|e| e.to_string())?;

            conn.execute(
                "UPDATE jobs SET status = ?1, decision_at = ?2, payload = ?3, updated_at = ?4 WHERE id = ?5",
                params![status_raw, job.decision_at, new_payload, now, id],
            )
            .map_err(|e| e.to_string())?;

            Ok(Some(job))
        } else {
            Ok(None)
        }
    }

    fn add_job_comment(&self, id: &str, content: &str) -> Result<Option<JobOffer>, String> {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return Err("Le commentaire ne peut pas être vide.".to_string());
        }

        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT payload FROM jobs WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query(params![id]).map_err(|e| e.to_string())?;
        let Some(row) = rows.next().map_err(|e| e.to_string())? else {
            return Ok(None);
        };
        let payload: String = row.get(0).map_err(|e| e.to_string())?;
        let mut job: JobOffer = serde_json::from_str(&payload).map_err(|e| e.to_string())?;
        drop(rows);
        drop(stmt);

        let now = Utc::now().to_rfc3339();
        job.comments.push(JobComment {
            id: Uuid::new_v4().to_string(),
            content: trimmed.to_string(),
            created_at: now.clone(),
        });

        let new_payload = serde_json::to_string(&job).map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE jobs SET payload = ?1, updated_at = ?2 WHERE id = ?3",
            params![new_payload, now, id],
        )
        .map_err(|e| e.to_string())?;

        Ok(Some(job))
    }

    fn delete_job_comment(&self, id: &str, comment_id: &str) -> Result<Option<JobOffer>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT payload FROM jobs WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query(params![id]).map_err(|e| e.to_string())?;
        let Some(row) = rows.next().map_err(|e| e.to_string())? else {
            return Ok(None);
        };
        let payload: String = row.get(0).map_err(|e| e.to_string())?;
        let mut job: JobOffer = serde_json::from_str(&payload).map_err(|e| e.to_string())?;
        drop(rows);
        drop(stmt);

        let now = Utc::now().to_rfc3339();
        job.comments.retain(|c| c.id != comment_id);

        let new_payload = serde_json::to_string(&job).map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE jobs SET payload = ?1, updated_at = ?2 WHERE id = ?3",
            params![new_payload, now, id],
        )
        .map_err(|e| e.to_string())?;

        Ok(Some(job))
    }

    fn clear_unseen_jobs(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM jobs WHERE status = 'new'", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
