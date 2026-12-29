use crate::models::{
    is_valid_status, AnnotationUpdate, BlockRule, BulkStatusRequest, CreateBlockRuleRequest,
    IngestResult, JobDetail, JobFilter, JobSummary, PaginatedJobs, PortalCount, ReviewCandidate,
    SearchRun, StatsResponse, StatusCounts, UpdateJobRequest,
};
use crate::slop::{evaluate_slop, excerpt, normalize_job};
use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use rusqlite::{params, params_from_iter, types::Value as SqlValue, Connection, OptionalExtension};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn new(path: PathBuf) -> Result<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("No se pudo crear directorio de BD: {}", parent.display())
                })?;
            }
        }
        let db = Self { path };
        db.init()?;
        Ok(db)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn connect(&self) -> Result<Connection> {
        let conn = Connection::open(&self.path)
            .with_context(|| format!("No se pudo abrir SQLite en {}", self.path.display()))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 5000;
             PRAGMA foreign_keys = ON;
             PRAGMA synchronous = NORMAL;",
        )?;
        Ok(conn)
    }

    fn init(&self) -> Result<()> {
        let conn = self.connect()?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS search_runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                label TEXT NOT NULL,
                query TEXT,
                location TEXT,
                portals_json TEXT NOT NULL DEFAULT '[]',
                source_file TEXT,
                total_raw INTEGER NOT NULL DEFAULT 0,
                inserted INTEGER NOT NULL DEFAULT 0,
                updated INTEGER NOT NULL DEFAULT 0,
                quarantined INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS jobs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                fingerprint TEXT UNIQUE NOT NULL,
                search_run_id INTEGER REFERENCES search_runs(id) ON DELETE SET NULL,
                title TEXT NOT NULL,
                company TEXT NOT NULL,
                company_url TEXT,
                location TEXT,
                country TEXT,
                is_remote INTEGER,
                job_type TEXT,
                site TEXT NOT NULL,
                portals_json TEXT NOT NULL DEFAULT '[]',
                job_url TEXT,
                job_url_direct TEXT,
                has_direct_url INTEGER NOT NULL DEFAULT 0,
                direct_ats TEXT,
                salary_min REAL,
                salary_max REAL,
                salary_currency TEXT,
                salary_interval TEXT,
                salary_text TEXT,
                date_posted TEXT,
                description TEXT,
                raw_json TEXT,
                ai_summary TEXT,
                quality_score INTEGER NOT NULL DEFAULT 70,
                slop_score INTEGER NOT NULL DEFAULT 0,
                slop_reasons_json TEXT NOT NULL DEFAULT '[]',
                status TEXT NOT NULL DEFAULT 'nuevo',
                manual_override INTEGER NOT NULL DEFAULT 0,
                seen_count INTEGER NOT NULL DEFAULT 1,
                notes TEXT NOT NULL DEFAULT '',
                first_seen_at TEXT NOT NULL,
                last_seen_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS block_rules (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL CHECK(kind IN ('company', 'keyword', 'domain')),
                pattern TEXT NOT NULL,
                reason TEXT,
                created_at TEXT NOT NULL,
                UNIQUE(kind, pattern)
            );

            CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs(status);
            CREATE INDEX IF NOT EXISTS idx_jobs_quality ON jobs(quality_score DESC);
            CREATE INDEX IF NOT EXISTS idx_jobs_slop ON jobs(slop_score DESC);
            CREATE INDEX IF NOT EXISTS idx_jobs_site ON jobs(site);
            CREATE INDEX IF NOT EXISTS idx_jobs_run ON jobs(search_run_id);
            CREATE INDEX IF NOT EXISTS idx_jobs_last_seen ON jobs(last_seen_at DESC);
            CREATE INDEX IF NOT EXISTS idx_jobs_direct ON jobs(has_direct_url);
            ",
        )?;
        Ok(())
    }

    pub fn ingest_values(
        &self,
        items: &[Value],
        label: &str,
        query: Option<&str>,
        location: Option<&str>,
        source_file: Option<&str>,
    ) -> Result<IngestResult> {
        let mut conn = self.connect()?;
        let rules = list_block_rules_conn(&conn)?;
        let now = Utc::now().to_rfc3339();

        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO search_runs (label, query, location, portals_json, source_file, created_at)
             VALUES (?1, ?2, ?3, '[]', ?4, ?5)",
            params![label, query, location, source_file, now],
        )?;
        let run_id = tx.last_insert_rowid();

        let mut total_raw: i64 = 0;
        let mut inserted: i64 = 0;
        let mut updated: i64 = 0;
        let mut quarantined: i64 = 0;
        let mut portals_seen: BTreeSet<String> = BTreeSet::new();
        let mut clean_for_review: Vec<ReviewCandidate> = Vec::new();

        for val in items {
            let Some(job) = normalize_job(val) else {
                continue;
            };
            total_raw += 1;
            portals_seen.insert(job.site.clone());

            let existing: Option<(i64, String, i32, i32, String, Option<String>)> = tx
                .query_row(
                    "SELECT id, portals_json, manual_override, seen_count, status, job_url_direct
                     FROM jobs WHERE fingerprint = ?1",
                    params![job.fingerprint],
                    |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                            row.get(5)?,
                        ))
                    },
                )
                .optional()?;

            if let Some((id, portals_json, manual_override, seen_count, cur_status, cur_direct)) =
                existing
            {
                let mut portals: BTreeSet<String> =
                    serde_json::from_str(&portals_json).unwrap_or_default();
                portals.insert(job.site.clone());
                let new_portals_json = serde_json::to_string(&portals.into_iter().collect::<Vec<_>>())?;

                let eval = evaluate_slop(&job, &rules, seen_count);
                let new_status = if manual_override != 0 {
                    cur_status.clone()
                } else if eval.auto_quarantine {
                    "slop_auto".to_string()
                } else {
                    cur_status.clone()
                };
                if new_status == "slop_auto" && cur_status != "slop_auto" {
                    quarantined += 1;
                }

                let best_direct = job.job_url_direct.clone().or(cur_direct);
                let has_direct = best_direct.is_some() && job.has_direct_url;
                let reasons_json = serde_json::to_string(&eval.reasons)?;

                tx.execute(
                    "UPDATE jobs SET
                        search_run_id = ?1,
                        portals_json = ?2,
                        job_url = COALESCE(?3, job_url),
                        job_url_direct = COALESCE(?4, job_url_direct),
                        has_direct_url = MAX(has_direct_url, ?5),
                        direct_ats = COALESCE(?6, direct_ats),
                        salary_min = COALESCE(?7, salary_min),
                        salary_max = COALESCE(?8, salary_max),
                        salary_currency = COALESCE(?9, salary_currency),
                        salary_interval = COALESCE(?10, salary_interval),
                        salary_text = COALESCE(?11, salary_text),
                        description = CASE WHEN length(COALESCE(?12, '')) > length(COALESCE(description, '')) THEN ?12 ELSE description END,
                        quality_score = CASE WHEN manual_override = 0 THEN ?13 ELSE quality_score END,
                        slop_score = CASE WHEN manual_override = 0 THEN ?14 ELSE slop_score END,
                        slop_reasons_json = CASE WHEN manual_override = 0 THEN ?15 ELSE slop_reasons_json END,
                        status = ?16,
                        seen_count = seen_count + 1,
                        last_seen_at = ?17,
                        updated_at = ?17
                     WHERE id = ?18",
                    params![
                        run_id,
                        new_portals_json,
                        job.job_url,
                        best_direct,
                        if has_direct { 1 } else { 0 },
                        job.direct_ats,
                        job.salary_min,
                        job.salary_max,
                        job.salary_currency,
                        job.salary_interval,
                        job.salary_text,
                        job.description,
                        eval.quality_score,
                        eval.slop_score,
                        reasons_json,
                        new_status,
                        now,
                        id
                    ],
                )?;
                updated += 1;
            } else {
                let eval = evaluate_slop(&job, &rules, 0);
                let status = if eval.auto_quarantine {
                    quarantined += 1;
                    "slop_auto"
                } else {
                    "nuevo"
                };
                let portals_json = serde_json::to_string(&vec![job.site.clone()])?;
                let reasons_json = serde_json::to_string(&eval.reasons)?;

                tx.execute(
                    "INSERT INTO jobs (
                        fingerprint, search_run_id, title, company, company_url,
                        location, country, is_remote, job_type, site, portals_json,
                        job_url, job_url_direct, has_direct_url, direct_ats,
                        salary_min, salary_max, salary_currency, salary_interval, salary_text,
                        date_posted, description, raw_json,
                        quality_score, slop_score, slop_reasons_json,
                        status, manual_override, seen_count, notes,
                        first_seen_at, last_seen_at, updated_at
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5,
                        ?6, ?7, ?8, ?9, ?10, ?11,
                        ?12, ?13, ?14, ?15,
                        ?16, ?17, ?18, ?19, ?20,
                        ?21, ?22, ?23,
                        ?24, ?25, ?26,
                        ?27, 0, 1, '',
                        ?28, ?28, ?28
                    )",
                    params![
                        job.fingerprint,
                        run_id,
                        job.title,
                        job.company,
                        job.company_url,
                        job.location,
                        job.country,
                        job.is_remote.map(|b| if b { 1 } else { 0 }),
                        job.job_type,
                        job.site,
                        portals_json,
                        job.job_url,
                        job.job_url_direct,
                        if job.has_direct_url { 1 } else { 0 },
                        job.direct_ats,
                        job.salary_min,
                        job.salary_max,
                        job.salary_currency,
                        job.salary_interval,
                        job.salary_text,
                        job.date_posted,
                        job.description,
                        job.raw_json,
                        eval.quality_score,
                        eval.slop_score,
                        reasons_json,
                        status,
                        now
                    ],
                )?;
                let new_id = tx.last_insert_rowid();
                inserted += 1;

                if status == "nuevo" && clean_for_review.len() < 40 {
                    clean_for_review.push(ReviewCandidate {
                        id: new_id,
                        title: job.title,
                        company: job.company,
                        location: job.location,
                        is_remote: job.is_remote,
                        site: job.site,
                        has_direct_url: job.has_direct_url,
                        direct_ats: job.direct_ats,
                        salary_text: job.salary_text,
                        date_posted: job.date_posted,
                        quality_score: eval.quality_score,
                        slop_score: eval.slop_score,
                        slop_reasons: eval.reasons,
                        description_excerpt: excerpt(job.description.as_deref(), 260),
                    });
                }
            }
        }

        let portals_run_json = serde_json::to_string(&portals_seen.into_iter().collect::<Vec<_>>())?;
        tx.execute(
            "UPDATE search_runs
             SET portals_json = ?1, total_raw = ?2, inserted = ?3, updated = ?4, quarantined = ?5
             WHERE id = ?6",
            params![portals_run_json, total_raw, inserted, updated, quarantined, run_id],
        )?;
        tx.commit()?;

        Ok(IngestResult {
            run_id,
            label: label.to_string(),
            total_raw,
            inserted,
            updated,
            quarantined,
            clean_for_review,
        })
    }

    pub fn list_jobs(&self, filter: &JobFilter) -> Result<PaginatedJobs> {
        let conn = self.connect()?;
        let page = filter.page.unwrap_or(1).max(1);
        let page_size = filter.page_size.unwrap_or(25).clamp(5, 100);
        let offset = (page - 1) * page_size;

        let mut where_clauses: Vec<String> = Vec::new();
        let mut bind_values: Vec<SqlValue> = Vec::new();

        if let Some(ref status) = filter.status {
            let s = status.trim();
            if !s.is_empty() && s != "all" {
                if s == "inbox" {
                    where_clauses.push("j.status = 'nuevo'".to_string());
                } else if is_valid_status(s) {
                    where_clauses.push("j.status = ?".to_string());
                    bind_values.push(SqlValue::Text(s.to_string()));
                }
            }
        }

        if let Some(ref q) = filter.q {
            let trimmed = q.trim();
            if !trimmed.is_empty() {
                let like = format!("%{}%", trimmed);
                where_clauses.push(
                    "(j.title LIKE ? OR j.company LIKE ? OR COALESCE(j.location,'') LIKE ? OR COALESCE(j.ai_summary,'') LIKE ? OR COALESCE(j.description,'') LIKE ? OR COALESCE(j.notes,'') LIKE ?)"
                        .to_string(),
                );
                for _ in 0..6 {
                    bind_values.push(SqlValue::Text(like.clone()));
                }
            }
        }

        if let Some(ref site) = filter.site {
            let s = site.trim().to_lowercase();
            if !s.is_empty() && s != "all" {
                where_clauses.push("(j.site = ? OR j.portals_json LIKE ?)".to_string());
                bind_values.push(SqlValue::Text(s.clone()));
                bind_values.push(SqlValue::Text(format!("%\"{}%", s)));
            }
        }

        if let Some(run_id) = filter.run_id {
            where_clauses.push("j.search_run_id = ?".to_string());
            bind_values.push(SqlValue::Integer(run_id));
        }

        if let Some(ref remote) = filter.remote {
            match remote.as_str() {
                "remote" | "true" | "1" => where_clauses.push("j.is_remote = 1".to_string()),
                "onsite" | "false" | "0" => {
                    where_clauses.push("(j.is_remote = 0 OR j.is_remote IS NULL)".to_string())
                }
                _ => {}
            }
        }

        if filter.direct_only == Some(true) {
            where_clauses.push("j.has_direct_url = 1".to_string());
        }

        if filter.has_salary == Some(true) {
            where_clauses
                .push("(j.salary_text IS NOT NULL AND j.salary_text != '')".to_string());
        }

        if let Some(min_q) = filter.min_quality {
            where_clauses.push("j.quality_score >= ?".to_string());
            bind_values.push(SqlValue::Integer(min_q as i64));
        }

        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        let order_sql = match filter.sort.as_deref() {
            Some("recent") => "ORDER BY COALESCE(j.date_posted, j.last_seen_at) DESC, j.id DESC",
            Some("slop") => "ORDER BY j.slop_score DESC, j.last_seen_at DESC",
            Some("salary") => "ORDER BY COALESCE(j.salary_max, j.salary_min, 0) DESC, j.quality_score DESC",
            _ => "ORDER BY j.quality_score DESC, j.has_direct_url DESC, j.last_seen_at DESC, j.id DESC",
        };

        let count_sql = format!("SELECT COUNT(*) FROM jobs j {}", where_sql);
        let total: i64 = conn.query_row(&count_sql, params_from_iter(bind_values.iter()), |r| {
            r.get(0)
        })?;

        let list_sql = format!(
            "SELECT
                j.id, j.fingerprint, j.search_run_id, r.label,
                j.title, j.company, j.company_url, j.location, j.country,
                j.is_remote, j.job_type, j.site, j.portals_json,
                j.job_url, j.job_url_direct, j.has_direct_url, j.direct_ats,
                j.salary_min, j.salary_max, j.salary_currency, j.salary_interval, j.salary_text,
                j.date_posted, j.ai_summary, j.quality_score, j.slop_score,
                j.slop_reasons_json, j.status, j.manual_override, j.seen_count,
                j.notes, j.first_seen_at, j.last_seen_at, j.updated_at
             FROM jobs j
             LEFT JOIN search_runs r ON r.id = j.search_run_id
             {}
             {}
             LIMIT ? OFFSET ?",
            where_sql, order_sql
        );

        let mut list_binds = bind_values;
        list_binds.push(SqlValue::Integer(page_size));
        list_binds.push(SqlValue::Integer(offset));

        let mut stmt = conn.prepare(&list_sql)?;
        let rows = stmt.query_map(params_from_iter(list_binds.iter()), map_job_summary)?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }

        let total_pages = if total == 0 {
            1
        } else {
            (total + page_size - 1) / page_size
        };

        Ok(PaginatedJobs {
            items,
            total,
            page,
            page_size,
            total_pages,
        })
    }

    pub fn get_job_detail(&self, id: i64) -> Result<Option<JobDetail>> {
        let conn = self.connect()?;
        let row = conn
            .query_row(
                "SELECT
                    j.id, j.fingerprint, j.search_run_id, r.label,
                    j.title, j.company, j.company_url, j.location, j.country,
                    j.is_remote, j.job_type, j.site, j.portals_json,
                    j.job_url, j.job_url_direct, j.has_direct_url, j.direct_ats,
                    j.salary_min, j.salary_max, j.salary_currency, j.salary_interval, j.salary_text,
                    j.date_posted, j.ai_summary, j.quality_score, j.slop_score,
                    j.slop_reasons_json, j.status, j.manual_override, j.seen_count,
                    j.notes, j.first_seen_at, j.last_seen_at, j.updated_at,
                    j.description, j.raw_json
                 FROM jobs j
                 LEFT JOIN search_runs r ON r.id = j.search_run_id
                 WHERE j.id = ?1",
                params![id],
                |r| {
                    let summary = map_job_summary(r)?;
                    let description: Option<String> = r.get(34)?;
                    let raw_str: Option<String> = r.get(35)?;
                    let raw_json = raw_str.and_then(|s| serde_json::from_str(&s).ok());
                    Ok(JobDetail {
                        summary,
                        description,
                        raw_json,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn update_job(&self, id: i64, req: &UpdateJobRequest) -> Result<Option<JobDetail>> {
        let conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        if let Some(ref st) = req.status {
            if !is_valid_status(st) {
                return Err(anyhow!("Estado inválido: {}", st));
            }
            conn.execute(
                "UPDATE jobs SET status = ?1, manual_override = 1, updated_at = ?2 WHERE id = ?3",
                params![st, now, id],
            )?;
        }
        if let Some(ref notes) = req.notes {
            conn.execute(
                "UPDATE jobs SET notes = ?1, updated_at = ?2 WHERE id = ?3",
                params![notes, now, id],
            )?;
        }
        self.get_job_detail(id)
    }

    pub fn bulk_update_status(&self, req: &BulkStatusRequest) -> Result<usize> {
        if !is_valid_status(&req.status) {
            return Err(anyhow!("Estado inválido: {}", req.status));
        }
        let mut conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        let tx = conn.transaction()?;
        let mut changed = 0usize;
        for id in &req.ids {
            changed += tx.execute(
                "UPDATE jobs SET status = ?1, manual_override = 1, updated_at = ?2 WHERE id = ?3",
                params![req.status, now, id],
            )?;
        }
        tx.commit()?;
        Ok(changed)
    }

    pub fn get_unreviewed_jobs(&self, limit: i64, run_id: Option<i64>) -> Result<Vec<ReviewCandidate>> {
        let conn = self.connect()?;
        let limit = limit.clamp(1, 100);
        let sql = if run_id.is_some() {
            "SELECT id, title, company, location, is_remote, site, has_direct_url, direct_ats,
                    salary_text, date_posted, quality_score, slop_score, slop_reasons_json, description
             FROM jobs
             WHERE ai_summary IS NULL AND status IN ('nuevo', 'slop_auto') AND search_run_id = ?1
             ORDER BY id DESC LIMIT ?2"
        } else {
            "SELECT id, title, company, location, is_remote, site, has_direct_url, direct_ats,
                    salary_text, date_posted, quality_score, slop_score, slop_reasons_json, description
             FROM jobs
             WHERE ai_summary IS NULL AND status IN ('nuevo', 'slop_auto')
             ORDER BY id DESC LIMIT ?1"
        };

        let mut stmt = conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| -> rusqlite::Result<ReviewCandidate> {
            let is_remote: Option<i64> = r.get(4)?;
            let reasons_raw: String = r.get(12)?;
            let desc: Option<String> = r.get(13)?;
            Ok(ReviewCandidate {
                id: r.get(0)?,
                title: r.get(1)?,
                company: r.get(2)?,
                location: r.get(3)?,
                is_remote: is_remote.map(|v| v != 0),
                site: r.get(5)?,
                has_direct_url: r.get::<_, i64>(6)? != 0,
                direct_ats: r.get(7)?,
                salary_text: r.get(8)?,
                date_posted: r.get(9)?,
                quality_score: r.get(10)?,
                slop_score: r.get(11)?,
                slop_reasons: serde_json::from_str(&reasons_raw).unwrap_or_default(),
                description_excerpt: excerpt(desc.as_deref(), 500),
            })
        };

        let mut out = Vec::new();
        if let Some(rid) = run_id {
            for row in stmt.query_map(params![rid, limit], mapper)? {
                out.push(row?);
            }
        } else {
            for row in stmt.query_map(params![limit], mapper)? {
                out.push(row?);
            }
        }
        Ok(out)
    }

    pub fn annotate_jobs(&self, updates: &[AnnotationUpdate]) -> Result<usize> {
        let mut conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        let tx = conn.transaction()?;
        let mut count = 0usize;

        for upd in updates {
            let existing: Option<(i32, String, i32, i32, String)> = tx
                .query_row(
                    "SELECT manual_override, status, quality_score, slop_score, slop_reasons_json
                     FROM jobs WHERE id = ?1",
                    params![upd.id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;

            let Some((manual_override, cur_status, cur_q, cur_s, cur_reasons)) = existing else {
                continue;
            };

            let new_q = upd.quality_score.unwrap_or(cur_q).clamp(0, 100);
            let new_s = upd.slop_score.unwrap_or(cur_s).clamp(0, 100);
            let new_reasons_json = if let Some(ref reasons) = upd.slop_reasons {
                serde_json::to_string(reasons)?
            } else {
                cur_reasons
            };

            let new_status = if manual_override != 0 {
                cur_status
            } else if upd.mark_slop == Some(true) || new_s >= 50 {
                "slop_auto".to_string()
            } else if upd.mark_slop == Some(false) && cur_status == "slop_auto" {
                "nuevo".to_string()
            } else {
                cur_status
            };

            tx.execute(
                "UPDATE jobs SET
                    ai_summary = COALESCE(?1, ai_summary),
                    quality_score = ?2,
                    slop_score = ?3,
                    slop_reasons_json = ?4,
                    status = ?5,
                    updated_at = ?6
                 WHERE id = ?7",
                params![
                    upd.ai_summary,
                    new_q,
                    new_s,
                    new_reasons_json,
                    new_status,
                    now,
                    upd.id
                ],
            )?;
            count += 1;
        }

        tx.commit()?;
        Ok(count)
    }

    pub fn list_block_rules(&self) -> Result<Vec<BlockRule>> {
        let conn = self.connect()?;
        list_block_rules_conn(&conn)
    }

    pub fn add_block_rule(&self, req: &CreateBlockRuleRequest) -> Result<(BlockRule, usize)> {
        let kind = req.kind.trim().to_lowercase();
        if !matches!(kind.as_str(), "company" | "keyword" | "domain") {
            return Err(anyhow!("kind debe ser company, keyword o domain"));
        }
        let pattern = req.pattern.trim().to_string();
        if pattern.is_empty() {
            return Err(anyhow!("pattern no puede estar vacío"));
        }

        let mut conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        let tx = conn.transaction()?;

        tx.execute(
            "INSERT OR IGNORE INTO block_rules (kind, pattern, reason, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![kind, pattern, req.reason, now],
        )?;

        let rule: BlockRule = tx.query_row(
            "SELECT id, kind, pattern, reason, created_at
             FROM block_rules WHERE kind = ?1 AND pattern = ?2",
            params![kind, pattern],
            |r| {
                Ok(BlockRule {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    pattern: r.get(2)?,
                    reason: r.get(3)?,
                    created_at: r.get(4)?,
                })
            },
        )?;

        // Retroactively quarantine matching 'nuevo' jobs
        let like = format!("%{}%", pattern);
        let reason_tag = format!("Bloqueado ({}): {}", kind, pattern);
        let sql_match = match kind.as_str() {
            "company" => "SELECT id, slop_reasons_json FROM jobs WHERE status = 'nuevo' AND lower(company) LIKE lower(?1)",
            "keyword" => "SELECT id, slop_reasons_json FROM jobs WHERE status = 'nuevo' AND (lower(title) LIKE lower(?1) OR lower(COALESCE(description,'')) LIKE lower(?1))",
            _ => "SELECT id, slop_reasons_json FROM jobs WHERE status = 'nuevo' AND (lower(COALESCE(job_url_direct,'')) LIKE lower(?1) OR lower(COALESCE(job_url,'')) LIKE lower(?1))",
        };

        let mut to_quarantine: Vec<(i64, Vec<String>)> = Vec::new();
        {
            let mut stmt = tx.prepare(sql_match)?;
            let rows = stmt.query_map(params![like], |r| {
                let id: i64 = r.get(0)?;
                let reasons_str: String = r.get(1)?;
                let mut reasons: Vec<String> = serde_json::from_str(&reasons_str).unwrap_or_default();
                if !reasons.contains(&reason_tag) {
                    reasons.push(reason_tag.clone());
                }
                Ok((id, reasons))
            })?;
            for row in rows {
                to_quarantine.push(row?);
            }
        }

        let affected = to_quarantine.len();
        for (job_id, reasons) in to_quarantine {
            let r_json = serde_json::to_string(&reasons)?;
            tx.execute(
                "UPDATE jobs SET status = 'slop_auto', slop_score = 100, quality_score = 0,
                 slop_reasons_json = ?1, updated_at = ?2 WHERE id = ?3",
                params![r_json, now, job_id],
            )?;
        }

        tx.commit()?;
        Ok((rule, affected))
    }

    pub fn delete_block_rule(&self, id: i64) -> Result<bool> {
        let conn = self.connect()?;
        let n = conn.execute("DELETE FROM block_rules WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    pub fn list_runs(&self, limit: i64) -> Result<Vec<SearchRun>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, label, query, location, portals_json, source_file,
                    total_raw, inserted, updated, quarantined, created_at
             FROM search_runs ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit.clamp(1, 200)], |r| {
            let p_str: String = r.get(4)?;
            Ok(SearchRun {
                id: r.get(0)?,
                label: r.get(1)?,
                query: r.get(2)?,
                location: r.get(3)?,
                portals: serde_json::from_str(&p_str).unwrap_or_default(),
                source_file: r.get(5)?,
                total_raw: r.get(6)?,
                inserted: r.get(7)?,
                updated: r.get(8)?,
                quarantined: r.get(9)?,
                created_at: r.get(10)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_run(&self, id: i64) -> Result<bool> {
        let conn = self.connect()?;
        let n = conn.execute("DELETE FROM search_runs WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    pub fn get_stats(&self) -> Result<StatsResponse> {
        let conn = self.connect()?;
        let counts = conn.query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN status = 'nuevo' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'guardado' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'aplicado' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'slop_auto' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'descartado' THEN 1 ELSE 0 END), 0),
                COUNT(*),
                COALESCE(SUM(CASE WHEN has_direct_url = 1 AND status NOT IN ('slop_auto','descartado') THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN salary_text IS NOT NULL AND salary_text != '' AND status NOT IN ('slop_auto','descartado') THEN 1 ELSE 0 END), 0)
             FROM jobs",
            [],
            |r| {
                Ok(StatusCounts {
                    nuevo: r.get(0)?,
                    guardado: r.get(1)?,
                    aplicado: r.get(2)?,
                    slop_auto: r.get(3)?,
                    descartado: r.get(4)?,
                    total: r.get(5)?,
                    with_direct_url: r.get(6)?,
                    with_salary: r.get(7)?,
                })
            },
        )?;

        let mut stmt = conn.prepare(
            "SELECT site, COUNT(*) as c FROM jobs GROUP BY site ORDER BY c DESC LIMIT 20",
        )?;
        let portals = stmt
            .query_map([], |r| {
                Ok(PortalCount {
                    site: r.get(0)?,
                    count: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let blocklist_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM block_rules", [], |r| r.get(0))?;
        let recent_runs = self.list_runs(25)?;

        Ok(StatsResponse {
            counts,
            portals,
            recent_runs,
            blocklist_count,
        })
    }
}

fn list_block_rules_conn(conn: &Connection) -> Result<Vec<BlockRule>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, pattern, reason, created_at FROM block_rules ORDER BY id DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(BlockRule {
            id: r.get(0)?,
            kind: r.get(1)?,
            pattern: r.get(2)?,
            reason: r.get(3)?,
            created_at: r.get(4)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

fn map_job_summary(r: &rusqlite::Row<'_>) -> rusqlite::Result<JobSummary> {
    let is_remote: Option<i64> = r.get(9)?;
    let portals_raw: String = r.get(12)?;
    let reasons_raw: String = r.get(26)?;
    Ok(JobSummary {
        id: r.get(0)?,
        fingerprint: r.get(1)?,
        search_run_id: r.get(2)?,
        run_label: r.get(3)?,
        title: r.get(4)?,
        company: r.get(5)?,
        company_url: r.get(6)?,
        location: r.get(7)?,
        country: r.get(8)?,
        is_remote: is_remote.map(|v| v != 0),
        job_type: r.get(10)?,
        site: r.get(11)?,
        portals: serde_json::from_str(&portals_raw).unwrap_or_default(),
        job_url: r.get(13)?,
        job_url_direct: r.get(14)?,
        has_direct_url: r.get::<_, i64>(15)? != 0,
        direct_ats: r.get(16)?,
        salary_min: r.get(17)?,
        salary_max: r.get(18)?,
        salary_currency: r.get(19)?,
        salary_interval: r.get(20)?,
        salary_text: r.get(21)?,
        date_posted: r.get(22)?,
        ai_summary: r.get(23)?,
        quality_score: r.get(24)?,
        slop_score: r.get(25)?,
        slop_reasons: serde_json::from_str(&reasons_raw).unwrap_or_default(),
        status: r.get(27)?,
        manual_override: r.get::<_, i64>(28)? != 0,
        seen_count: r.get(29)?,
        notes: r.get(30)?,
        first_seen_at: r.get(31)?,
        last_seen_at: r.get(32)?,
        updated_at: r.get(33)?,
    })
}
