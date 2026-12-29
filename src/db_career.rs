use crate::db::Database;
use crate::gemini::DEFAULT_GEMINI_MODEL;
use crate::models::{
    AppSettingsPublic, CandidateRecord, GeneratedCvRecord, InterviewSessionRecord, ProfileRecord,
    UpdateSettingsRequest, UpsertProfileRequest,
};
use anyhow::{anyhow, Result};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::env;

pub fn init_career_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS candidate_base (
            id INTEGER PRIMARY KEY CHECK(id = 1),
            data_json TEXT NOT NULL DEFAULT '{}',
            evaluation_json TEXT NOT NULL DEFAULT '{}',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            tagline TEXT NOT NULL DEFAULT '',
            summary TEXT NOT NULL DEFAULT '',
            target_roles_json TEXT NOT NULL DEFAULT '[]',
            search_queries_json TEXT NOT NULL DEFAULT '[]',
            preferred_country TEXT NOT NULL DEFAULT '',
            preferred_city TEXT NOT NULL DEFAULT '',
            preferred_work_mode TEXT NOT NULL DEFAULT 'all',
            core_skills_json TEXT NOT NULL DEFAULT '[]',
            paradigms_json TEXT NOT NULL DEFAULT '[]',
            is_primary INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS interview_sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            stage TEXT NOT NULL DEFAULT 'contexto',
            progress_pct INTEGER NOT NULL DEFAULT 10,
            messages_json TEXT NOT NULL DEFAULT '[]',
            quick_replies_json TEXT NOT NULL DEFAULT '[]',
            ready_to_synthesize INTEGER NOT NULL DEFAULT 0,
            synthesized INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS generated_cvs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id INTEGER REFERENCES profiles(id) ON DELETE SET NULL,
            job_id INTEGER REFERENCES jobs(id) ON DELETE SET NULL,
            title TEXT NOT NULL,
            language TEXT NOT NULL DEFAULT 'es',
            ats_score INTEGER NOT NULL DEFAULT 0,
            matched_keywords_json TEXT NOT NULL DEFAULT '[]',
            missing_keywords_json TEXT NOT NULL DEFAULT '[]',
            tailoring_notes_json TEXT NOT NULL DEFAULT '[]',
            structured_cv_json TEXT NOT NULL DEFAULT '{}',
            cv_markdown TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );
        ",
    )?;
    Ok(())
}

fn mask_key(k: &str) -> String {
    let chars: Vec<char> = k.chars().collect();
    if chars.len() <= 8 {
        return "••••••••".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{}••••{}", head, tail)
}

impl Database {
    fn get_setting_raw(&self, conn: &Connection, key: &str) -> Result<Option<String>> {
        let val = conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![key],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        Ok(val)
    }

    fn set_setting_raw(&self, conn: &Connection, key: &str, value: &str) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value, now],
        )?;
        Ok(())
    }

    pub fn resolve_gemini_credentials(&self) -> Result<(String, String)> {
        let conn = self.open_conn()?;
        let env_key = env::var("GEMINI_API_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let db_key = self
            .get_setting_raw(&conn, "gemini_api_key")?
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let key = env_key.or(db_key).unwrap_or_default();
        let model = self
            .get_setting_raw(&conn, "gemini_model")?
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_string());
        Ok((key, model))
    }

    pub fn get_settings_public(&self) -> Result<AppSettingsPublic> {
        let conn = self.open_conn()?;
        let env_key = env::var("GEMINI_API_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let db_key = self
            .get_setting_raw(&conn, "gemini_api_key")?
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let env_override = env_key.is_some();
        let effective = env_key.or(db_key);
        let gemini_model = self
            .get_setting_raw(&conn, "gemini_model")?
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_string());
        let auto_translate = self
            .get_setting_raw(&conn, "auto_translate")?
            .map(|v| v != "false")
            .unwrap_or(true);
        let home_country = self
            .get_setting_raw(&conn, "home_country")?
            .unwrap_or_default();

        Ok(AppSettingsPublic {
            has_api_key: effective.is_some(),
            api_key_preview: effective.as_deref().map(mask_key),
            env_override,
            gemini_model,
            auto_translate,
            home_country,
        })
    }

    pub fn update_settings(&self, req: &UpdateSettingsRequest) -> Result<AppSettingsPublic> {
        let conn = self.open_conn()?;
        if req.clear_api_key == Some(true) {
            conn.execute("DELETE FROM app_settings WHERE key = 'gemini_api_key'", [])?;
        } else if let Some(ref key) = req.gemini_api_key {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                self.set_setting_raw(&conn, "gemini_api_key", trimmed)?;
            }
        }
        if let Some(ref model) = req.gemini_model {
            let trimmed = model.trim();
            if !trimmed.is_empty() {
                self.set_setting_raw(&conn, "gemini_model", trimmed)?;
            }
        }
        if let Some(at) = req.auto_translate {
            self.set_setting_raw(&conn, "auto_translate", if at { "true" } else { "false" })?;
        }
        if let Some(ref hc) = req.home_country {
            self.set_setting_raw(&conn, "home_country", hc.trim().to_lowercase().as_str())?;
        }
        self.get_settings_public()
    }

    pub fn save_job_translation(
        &self,
        job_id: i64,
        title_es: &str,
        description_es: &str,
        ai_summary_es: &str,
    ) -> Result<()> {
        let conn = self.open_conn()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE jobs SET
                title_es = ?1,
                description_es = ?2,
                ai_summary = COALESCE(NULLIF(ai_summary, ''), ?3),
                updated_at = ?4
             WHERE id = ?5",
            params![title_es, description_es, ai_summary_es, now, job_id],
        )?;
        Ok(())
    }

    // --- Candidate Base ---

    pub fn get_candidate(&self) -> Result<CandidateRecord> {
        let conn = self.open_conn()?;
        let row = conn
            .query_row(
                "SELECT data_json, evaluation_json, updated_at FROM candidate_base WHERE id = 1",
                [],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()?;

        if let Some((d_str, e_str, updated_at)) = row {
            Ok(CandidateRecord {
                data: serde_json::from_str(&d_str).unwrap_or_else(|_| default_candidate_json()),
                evaluation: serde_json::from_str(&e_str).unwrap_or_else(|_| json!({})),
                updated_at,
            })
        } else {
            Ok(CandidateRecord {
                data: default_candidate_json(),
                evaluation: json!({}),
                updated_at: String::new(),
            })
        }
    }

    pub fn save_candidate(&self, data: &Value, evaluation: Option<&Value>) -> Result<CandidateRecord> {
        let conn = self.open_conn()?;
        let now = Utc::now().to_rfc3339();
        let existing_eval = self.get_candidate()?.evaluation;
        let eval_val = evaluation.unwrap_or(&existing_eval);
        let d_str = serde_json::to_string(data)?;
        let e_str = serde_json::to_string(eval_val)?;
        conn.execute(
            "INSERT INTO candidate_base (id, data_json, evaluation_json, updated_at)
             VALUES (1, ?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET
                data_json = excluded.data_json,
                evaluation_json = excluded.evaluation_json,
                updated_at = excluded.updated_at",
            params![d_str, e_str, now],
        )?;
        self.get_candidate()
    }

    // --- Profiles ---

    pub fn list_profiles(&self) -> Result<Vec<ProfileRecord>> {
        let conn = self.open_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, tagline, summary, target_roles_json, search_queries_json,
                    preferred_country, preferred_city, preferred_work_mode,
                    core_skills_json, paradigms_json, is_primary, created_at, updated_at
             FROM profiles ORDER BY is_primary DESC, id DESC",
        )?;
        let rows = stmt
            .query_map([], map_profile)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn get_profile(&self, id: i64) -> Result<Option<ProfileRecord>> {
        let conn = self.open_conn()?;
        let row = conn
            .query_row(
                "SELECT id, name, tagline, summary, target_roles_json, search_queries_json,
                        preferred_country, preferred_city, preferred_work_mode,
                        core_skills_json, paradigms_json, is_primary, created_at, updated_at
                 FROM profiles WHERE id = ?1",
                params![id],
                map_profile,
            )
            .optional()?;
        Ok(row)
    }

    pub fn create_profile(&self, req: &UpsertProfileRequest) -> Result<ProfileRecord> {
        let name = req.name.trim();
        if name.is_empty() {
            return Err(anyhow!("El nombre del perfil no puede estar vacío"));
        }
        let mut conn = self.open_conn()?;
        let now = Utc::now().to_rfc3339();
        let tx = conn.transaction()?;
        let is_primary = req.is_primary.unwrap_or(false);
        if is_primary {
            tx.execute("UPDATE profiles SET is_primary = 0", [])?;
        }
        tx.execute(
            "INSERT INTO profiles (
                name, tagline, summary, target_roles_json, search_queries_json,
                preferred_country, preferred_city, preferred_work_mode,
                core_skills_json, paradigms_json, is_primary, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
            params![
                name,
                req.tagline.as_deref().unwrap_or(""),
                req.summary.as_deref().unwrap_or(""),
                serde_json::to_string(&req.target_roles.clone().unwrap_or_default())?,
                serde_json::to_string(&req.search_queries.clone().unwrap_or_default())?,
                req.preferred_country.as_deref().unwrap_or(""),
                req.preferred_city.as_deref().unwrap_or(""),
                req.preferred_work_mode.as_deref().unwrap_or("all"),
                serde_json::to_string(&req.core_skills.clone().unwrap_or_default())?,
                serde_json::to_string(&req.paradigms.clone().unwrap_or_default())?,
                if is_primary { 1 } else { 0 },
                now
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        self.get_profile(id)?
            .ok_or_else(|| anyhow!("No se pudo recuperar el perfil creado"))
    }

    pub fn update_profile(&self, id: i64, req: &UpsertProfileRequest) -> Result<Option<ProfileRecord>> {
        let mut conn = self.open_conn()?;
        let now = Utc::now().to_rfc3339();
        let tx = conn.transaction()?;
        let is_primary = req.is_primary.unwrap_or(false);
        if is_primary {
            tx.execute("UPDATE profiles SET is_primary = 0", [])?;
        }
        let changed = tx.execute(
            "UPDATE profiles SET
                name = ?1,
                tagline = ?2,
                summary = ?3,
                target_roles_json = ?4,
                search_queries_json = ?5,
                preferred_country = ?6,
                preferred_city = ?7,
                preferred_work_mode = ?8,
                core_skills_json = ?9,
                paradigms_json = ?10,
                is_primary = ?11,
                updated_at = ?12
             WHERE id = ?13",
            params![
                req.name.trim(),
                req.tagline.as_deref().unwrap_or(""),
                req.summary.as_deref().unwrap_or(""),
                serde_json::to_string(&req.target_roles.clone().unwrap_or_default())?,
                serde_json::to_string(&req.search_queries.clone().unwrap_or_default())?,
                req.preferred_country.as_deref().unwrap_or(""),
                req.preferred_city.as_deref().unwrap_or(""),
                req.preferred_work_mode.as_deref().unwrap_or("all"),
                serde_json::to_string(&req.core_skills.clone().unwrap_or_default())?,
                serde_json::to_string(&req.paradigms.clone().unwrap_or_default())?,
                if is_primary { 1 } else { 0 },
                now,
                id
            ],
        )?;
        tx.commit()?;
        if changed == 0 {
            return Ok(None);
        }
        self.get_profile(id)
    }

    pub fn delete_profile(&self, id: i64) -> Result<bool> {
        let conn = self.open_conn()?;
        let n = conn.execute("DELETE FROM profiles WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Interview Sessions ---

    pub fn list_interviews(&self) -> Result<Vec<InterviewSessionRecord>> {
        let conn = self.open_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, stage, progress_pct, messages_json, quick_replies_json,
                    ready_to_synthesize, synthesized, created_at, updated_at
             FROM interview_sessions ORDER BY id DESC LIMIT 30",
        )?;
        let rows = stmt
            .query_map([], map_interview)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn get_interview(&self, id: i64) -> Result<Option<InterviewSessionRecord>> {
        let conn = self.open_conn()?;
        let row = conn
            .query_row(
                "SELECT id, title, stage, progress_pct, messages_json, quick_replies_json,
                        ready_to_synthesize, synthesized, created_at, updated_at
                 FROM interview_sessions WHERE id = ?1",
                params![id],
                map_interview,
            )
            .optional()?;
        Ok(row)
    }

    pub fn create_interview(
        &self,
        title: &str,
        stage: &str,
        progress_pct: i32,
        messages: &[Value],
        quick_replies: &[String],
    ) -> Result<InterviewSessionRecord> {
        let conn = self.open_conn()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO interview_sessions (
                title, stage, progress_pct, messages_json, quick_replies_json,
                ready_to_synthesize, synthesized, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, 0, 0, ?6, ?6)",
            params![
                title,
                stage,
                progress_pct,
                serde_json::to_string(messages)?,
                serde_json::to_string(quick_replies)?,
                now
            ],
        )?;
        let id = conn.last_insert_rowid();
        self.get_interview(id)?
            .ok_or_else(|| anyhow!("No se pudo leer la entrevista creada"))
    }

    pub fn update_interview(
        &self,
        id: i64,
        stage: &str,
        progress_pct: i32,
        messages: &[Value],
        quick_replies: &[String],
        ready_to_synthesize: bool,
        synthesized: bool,
    ) -> Result<Option<InterviewSessionRecord>> {
        let conn = self.open_conn()?;
        let now = Utc::now().to_rfc3339();
        let n = conn.execute(
            "UPDATE interview_sessions SET
                stage = ?1,
                progress_pct = ?2,
                messages_json = ?3,
                quick_replies_json = ?4,
                ready_to_synthesize = ?5,
                synthesized = ?6,
                updated_at = ?7
             WHERE id = ?8",
            params![
                stage,
                progress_pct.clamp(0, 100),
                serde_json::to_string(messages)?,
                serde_json::to_string(quick_replies)?,
                if ready_to_synthesize { 1 } else { 0 },
                if synthesized { 1 } else { 0 },
                now,
                id
            ],
        )?;
        if n == 0 {
            return Ok(None);
        }
        self.get_interview(id)
    }

    pub fn delete_interview(&self, id: i64) -> Result<bool> {
        let conn = self.open_conn()?;
        let n = conn.execute("DELETE FROM interview_sessions WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    // --- Generated ATS CVs ---

    pub fn list_cvs(&self) -> Result<Vec<GeneratedCvRecord>> {
        let conn = self.open_conn()?;
        let mut stmt = conn.prepare(
            "SELECT c.id, c.profile_id, p.name, c.job_id, j.title, j.company,
                    c.title, c.language, c.ats_score,
                    c.matched_keywords_json, c.missing_keywords_json, c.tailoring_notes_json,
                    c.structured_cv_json, c.cv_markdown, c.created_at
             FROM generated_cvs c
             LEFT JOIN profiles p ON p.id = c.profile_id
             LEFT JOIN jobs j ON j.id = c.job_id
             ORDER BY c.id DESC LIMIT 40",
        )?;
        let rows = stmt
            .query_map([], map_cv)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn save_generated_cv(
        &self,
        profile_id: Option<i64>,
        job_id: Option<i64>,
        payload: &Value,
    ) -> Result<GeneratedCvRecord> {
        let conn = self.open_conn()?;
        let now = Utc::now().to_rfc3339();
        let title = payload
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Hoja de Vida ATS")
            .to_string();
        let language = payload
            .get("language")
            .and_then(|v| v.as_str())
            .unwrap_or("es")
            .to_string();
        let ats_score = payload
            .get("ats_score")
            .and_then(|v| v.as_i64())
            .unwrap_or(80) as i32;
        let matched = payload
            .get("matched_keywords")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let missing = payload
            .get("missing_keywords")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let notes = payload
            .get("tailoring_notes")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let structured = payload
            .get("structured_cv")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let markdown = payload
            .get("cv_markdown")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        conn.execute(
            "INSERT INTO generated_cvs (
                profile_id, job_id, title, language, ats_score,
                matched_keywords_json, missing_keywords_json, tailoring_notes_json,
                structured_cv_json, cv_markdown, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                profile_id,
                job_id,
                title,
                language,
                ats_score,
                serde_json::to_string(&matched)?,
                serde_json::to_string(&missing)?,
                serde_json::to_string(&notes)?,
                serde_json::to_string(&structured)?,
                markdown,
                now
            ],
        )?;
        let id = conn.last_insert_rowid();
        let row = conn.query_row(
            "SELECT c.id, c.profile_id, p.name, c.job_id, j.title, j.company,
                    c.title, c.language, c.ats_score,
                    c.matched_keywords_json, c.missing_keywords_json, c.tailoring_notes_json,
                    c.structured_cv_json, c.cv_markdown, c.created_at
             FROM generated_cvs c
             LEFT JOIN profiles p ON p.id = c.profile_id
             LEFT JOIN jobs j ON j.id = c.job_id
             WHERE c.id = ?1",
            params![id],
            map_cv,
        )?;
        Ok(row)
    }

    pub fn delete_cv(&self, id: i64) -> Result<bool> {
        let conn = self.open_conn()?;
        let n = conn.execute("DELETE FROM generated_cvs WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }
}

fn default_candidate_json() -> Value {
    json!({
        "full_name": "",
        "headline": "",
        "email": "",
        "phone": "",
        "location": "",
        "country": "",
        "city": "",
        "portfolio_links": [],
        "summary": "",
        "experience": [],
        "projects": [],
        "education": [],
        "certifications": [],
        "languages": [],
        "skills": []
    })
}

fn map_profile(r: &rusqlite::Row<'_>) -> rusqlite::Result<ProfileRecord> {
    Ok(ProfileRecord {
        id: r.get(0)?,
        name: r.get(1)?,
        tagline: r.get(2)?,
        summary: r.get(3)?,
        target_roles: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or_default(),
        search_queries: serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or_default(),
        preferred_country: r.get(6)?,
        preferred_city: r.get(7)?,
        preferred_work_mode: r.get(8)?,
        core_skills: serde_json::from_str(&r.get::<_, String>(9)?).unwrap_or_default(),
        paradigms: serde_json::from_str(&r.get::<_, String>(10)?).unwrap_or_default(),
        is_primary: r.get::<_, i64>(11)? != 0,
        created_at: r.get(12)?,
        updated_at: r.get(13)?,
    })
}

fn map_interview(r: &rusqlite::Row<'_>) -> rusqlite::Result<InterviewSessionRecord> {
    Ok(InterviewSessionRecord {
        id: r.get(0)?,
        title: r.get(1)?,
        stage: r.get(2)?,
        progress_pct: r.get(3)?,
        messages: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or_default(),
        quick_replies: serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or_default(),
        ready_to_synthesize: r.get::<_, i64>(6)? != 0,
        synthesized: r.get::<_, i64>(7)? != 0,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

fn map_cv(r: &rusqlite::Row<'_>) -> rusqlite::Result<GeneratedCvRecord> {
    Ok(GeneratedCvRecord {
        id: r.get(0)?,
        profile_id: r.get(1)?,
        profile_name: r.get(2)?,
        job_id: r.get(3)?,
        job_title: r.get(4)?,
        job_company: r.get(5)?,
        title: r.get(6)?,
        language: r.get(7)?,
        ats_score: r.get(8)?,
        matched_keywords: serde_json::from_str(&r.get::<_, String>(9)?).unwrap_or_default(),
        missing_keywords: serde_json::from_str(&r.get::<_, String>(10)?).unwrap_or_default(),
        tailoring_notes: serde_json::from_str(&r.get::<_, String>(11)?).unwrap_or_default(),
        structured_cv: serde_json::from_str(&r.get::<_, String>(12)?).unwrap_or_else(|_| json!({})),
        cv_markdown: r.get(13)?,
        created_at: r.get(14)?,
    })
}
