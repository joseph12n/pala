use crate::countries::{
    canonical_country, extract_canonical_city, fold_text, infer_country_from_location,
};
use crate::db_career::init_career_tables;
use crate::models::{
    is_valid_status, is_valid_work_mode, AnnotationUpdate, BlockRule, BulkStatusRequest,
    CreateBlockRuleRequest, FacetItem, FacetsResponse, IngestResult, JobDetail, JobFilter,
    JobSummary, PaginatedJobs, PortalCount, ReviewCandidate, SearchRun, StatsResponse,
    StatusCounts, UpdateJobRequest,
};
use crate::slop::{
    build_search_norm, classify_work_mode, detect_direct_ats, detect_language, evaluate_slop,
    excerpt, is_aggregator_url, normalize_job,
};
use anyhow::{anyhow, Context, Result};
use chrono::{Duration, Utc};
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

    pub(crate) fn open_conn(&self) -> Result<Connection> {
        self.connect()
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
                title_es TEXT,
                company TEXT NOT NULL,
                company_url TEXT,
                company_industry TEXT,
                company_rating REAL,
                location TEXT,
                city TEXT,
                country TEXT,
                is_remote INTEGER,
                work_mode TEXT NOT NULL DEFAULT 'no_especificado',
                language TEXT NOT NULL DEFAULT 'unknown',
                job_type TEXT,
                job_level TEXT,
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
                description_es TEXT,
                raw_json TEXT,
                ai_summary TEXT,
                quality_score INTEGER NOT NULL DEFAULT 70,
                slop_score INTEGER NOT NULL DEFAULT 0,
                slop_reasons_json TEXT NOT NULL DEFAULT '[]',
                status TEXT NOT NULL DEFAULT 'nuevo',
                manual_override INTEGER NOT NULL DEFAULT 0,
                seen_count INTEGER NOT NULL DEFAULT 1,
                notes TEXT NOT NULL DEFAULT '',
                matched_queries_json TEXT NOT NULL DEFAULT '[]',
                search_norm TEXT NOT NULL DEFAULT '',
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
            ",
        )?;

        // Safe additive migrations for existing databases
        ensure_column(&conn, "jobs", "title_es", "TEXT")?;
        ensure_column(&conn, "jobs", "company_industry", "TEXT")?;
        ensure_column(&conn, "jobs", "company_rating", "REAL")?;
        ensure_column(&conn, "jobs", "city", "TEXT")?;
        ensure_column(
            &conn,
            "jobs",
            "work_mode",
            "TEXT NOT NULL DEFAULT 'no_especificado'",
        )?;
        ensure_column(&conn, "jobs", "language", "TEXT NOT NULL DEFAULT 'unknown'")?;
        ensure_column(&conn, "jobs", "job_level", "TEXT")?;
        ensure_column(&conn, "jobs", "description_es", "TEXT")?;
        ensure_column(&conn, "jobs", "matched_queries_json", "TEXT NOT NULL DEFAULT '[]'")?;
        ensure_column(&conn, "jobs", "search_norm", "TEXT NOT NULL DEFAULT ''")?;

        init_career_tables(&conn)?;

        conn.execute_batch(
            "
            CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs(status);
            CREATE INDEX IF NOT EXISTS idx_jobs_quality ON jobs(quality_score DESC);
            CREATE INDEX IF NOT EXISTS idx_jobs_slop ON jobs(slop_score DESC);
            CREATE INDEX IF NOT EXISTS idx_jobs_site ON jobs(site);
            CREATE INDEX IF NOT EXISTS idx_jobs_run ON jobs(search_run_id);
            CREATE INDEX IF NOT EXISTS idx_jobs_last_seen ON jobs(last_seen_at DESC);
            CREATE INDEX IF NOT EXISTS idx_jobs_direct ON jobs(has_direct_url);
            CREATE INDEX IF NOT EXISTS idx_jobs_country ON jobs(country);
            CREATE INDEX IF NOT EXISTS idx_jobs_city ON jobs(city);
            CREATE INDEX IF NOT EXISTS idx_jobs_work_mode ON jobs(work_mode);
            CREATE INDEX IF NOT EXISTS idx_jobs_job_type ON jobs(job_type);
            ",
        )?;

        backfill_existing_rows(&conn)?;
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
        self.ingest_values_with_country(items, label, query, location, None, source_file)
    }

    pub fn ingest_values_with_country(
        &self,
        items: &[Value],
        label: &str,
        query: Option<&str>,
        location: Option<&str>,
        context_country: Option<&str>,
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
            let Some(job) = normalize_job(val, context_country) else {
                continue;
            };
            total_raw += 1;
            portals_seen.insert(job.site.clone());

            let existing: Option<(i64, String, String, i32, i32, String, Option<String>)> = tx
                .query_row(
                    "SELECT id, portals_json, matched_queries_json, manual_override, seen_count, status, job_url_direct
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
                            row.get(6)?,
                        ))
                    },
                )
                .optional()?;

            if let Some((
                id,
                portals_json,
                matched_q_json,
                manual_override,
                seen_count,
                cur_status,
                cur_direct,
            )) = existing
            {
                let mut portals: BTreeSet<String> =
                    serde_json::from_str(&portals_json).unwrap_or_default();
                portals.insert(job.site.clone());
                let new_portals_json =
                    serde_json::to_string(&portals.into_iter().collect::<Vec<_>>())?;

                let mut matched_qs: BTreeSet<String> =
                    serde_json::from_str(&matched_q_json).unwrap_or_default();
                if let Some(q_str) = query.map(|s| s.trim()).filter(|s| !s.is_empty()) {
                    matched_qs.insert(q_str.to_string());
                }
                let matched_q_vec: Vec<String> = matched_qs.into_iter().collect();
                let new_matched_q_json = serde_json::to_string(&matched_q_vec)?;
                let matched_q_joined = matched_q_vec.join(" ");
                let enriched_norm =
                    build_search_norm(&[Some(&job.search_norm), Some(&matched_q_joined)]);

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
                let has_direct = best_direct
                    .as_deref()
                    .map(|u| !is_aggregator_url(u))
                    .unwrap_or(false);
                let reasons_json = serde_json::to_string(&eval.reasons)?;

                tx.execute(
                    "UPDATE jobs SET
                        search_run_id = ?1,
                        portals_json = ?2,
                        matched_queries_json = ?3,
                        location = COALESCE(?4, location),
                        city = COALESCE(?5, city),
                        country = COALESCE(?6, country),
                        is_remote = COALESCE(?7, is_remote),
                        work_mode = CASE WHEN ?8 != 'no_especificado' THEN ?8 ELSE work_mode END,
                        language = CASE WHEN ?9 != 'unknown' THEN ?9 ELSE language END,
                        job_type = COALESCE(?10, job_type),
                        job_level = COALESCE(?11, job_level),
                        company_industry = COALESCE(?12, company_industry),
                        company_rating = COALESCE(?13, company_rating),
                        job_url = COALESCE(?14, job_url),
                        job_url_direct = COALESCE(?15, job_url_direct),
                        has_direct_url = MAX(has_direct_url, ?16),
                        direct_ats = COALESCE(?17, direct_ats),
                        salary_min = COALESCE(?18, salary_min),
                        salary_max = COALESCE(?19, salary_max),
                        salary_currency = COALESCE(?20, salary_currency),
                        salary_interval = COALESCE(?21, salary_interval),
                        salary_text = COALESCE(?22, salary_text),
                        description = CASE WHEN length(COALESCE(?23, '')) > length(COALESCE(description, '')) THEN ?23 ELSE description END,
                        search_norm = CASE WHEN length(?24) > length(search_norm) THEN ?24 ELSE search_norm || ' ' || ?25 END,
                        quality_score = CASE WHEN manual_override = 0 THEN ?26 ELSE quality_score END,
                        slop_score = CASE WHEN manual_override = 0 THEN ?27 ELSE slop_score END,
                        slop_reasons_json = CASE WHEN manual_override = 0 THEN ?28 ELSE slop_reasons_json END,
                        status = ?29,
                        seen_count = seen_count + 1,
                        last_seen_at = ?30,
                        updated_at = ?30
                     WHERE id = ?31",
                    params![
                        run_id,
                        new_portals_json,
                        new_matched_q_json,
                        job.location,
                        job.city,
                        job.country,
                        job.is_remote.map(|b| if b { 1 } else { 0 }),
                        job.work_mode,
                        job.language,
                        job.job_type,
                        job.job_level,
                        job.company_industry,
                        job.company_rating,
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
                        enriched_norm,
                        fold_text(&matched_q_joined),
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
                let matched_q_vec: Vec<String> = query
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| vec![s.to_string()])
                    .unwrap_or_default();
                let matched_q_json = serde_json::to_string(&matched_q_vec)?;
                let matched_q_joined = matched_q_vec.join(" ");
                let enriched_norm =
                    build_search_norm(&[Some(&job.search_norm), Some(&matched_q_joined)]);
                let reasons_json = serde_json::to_string(&eval.reasons)?;

                tx.execute(
                    "INSERT INTO jobs (
                        fingerprint, search_run_id, title, company, company_url,
                        company_industry, company_rating,
                        location, city, country, is_remote, work_mode, language, job_type, job_level,
                        site, portals_json,
                        job_url, job_url_direct, has_direct_url, direct_ats,
                        salary_min, salary_max, salary_currency, salary_interval, salary_text,
                        date_posted, description, raw_json,
                        quality_score, slop_score, slop_reasons_json,
                        status, manual_override, seen_count, notes, matched_queries_json, search_norm,
                        first_seen_at, last_seen_at, updated_at
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5,
                        ?6, ?7,
                        ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                        ?16, ?17,
                        ?18, ?19, ?20, ?21,
                        ?22, ?23, ?24, ?25, ?26,
                        ?27, ?28, ?29,
                        ?30, ?31, ?32,
                        ?33, 0, 1, '', ?34, ?35,
                        ?36, ?36, ?36
                    )",
                    params![
                        job.fingerprint,
                        run_id,
                        job.title,
                        job.company,
                        job.company_url,
                        job.company_industry,
                        job.company_rating,
                        job.location,
                        job.city,
                        job.country,
                        job.is_remote.map(|b| if b { 1 } else { 0 }),
                        job.work_mode,
                        job.language,
                        job.job_type,
                        job.job_level,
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
                        matched_q_json,
                        enriched_norm,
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
                        city: job.city,
                        country: job.country,
                        is_remote: job.is_remote,
                        work_mode: job.work_mode,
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

        let portals_run_json =
            serde_json::to_string(&portals_seen.into_iter().collect::<Vec<_>>())?;
        tx.execute(
            "UPDATE search_runs
             SET portals_json = ?1, total_raw = ?2, inserted = ?3, updated = ?4, quarantined = ?5
             WHERE id = ?6",
            params![
                portals_run_json,
                total_raw,
                inserted,
                updated,
                quarantined,
                run_id
            ],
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

        let (where_sql, bind_values) = build_where_clause(filter, None);

        let order_sql = match filter.sort.as_deref() {
            Some("recent") => "ORDER BY COALESCE(j.date_posted, j.last_seen_at) DESC, j.id DESC",
            Some("slop") => "ORDER BY j.slop_score DESC, j.last_seen_at DESC",
            Some("salary") => {
                "ORDER BY COALESCE(j.salary_max, j.salary_min, 0) DESC, j.quality_score DESC"
            }
            _ => {
                "ORDER BY j.quality_score DESC, j.has_direct_url DESC, j.last_seen_at DESC, j.id DESC"
            }
        };

        let count_sql = format!("SELECT COUNT(*) FROM jobs j {}", where_sql);
        let total: i64 =
            conn.query_row(&count_sql, params_from_iter(bind_values.iter()), |r| {
                r.get(0)
            })?;

        let list_sql = format!(
            "SELECT
                j.id, j.fingerprint, j.search_run_id, r.label,
                j.title, j.title_es, j.company, j.company_url, j.company_industry, j.company_rating,
                j.location, j.city, j.country, j.is_remote, j.work_mode, j.language, j.job_type, j.job_level,
                j.site, j.portals_json,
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

    /// Returns dynamically correlated facet counts for every filter dimension.
    /// Locations correlate directly with the selected country; each dimension omits itself
    /// so users can freely switch options while seeing exact counts for the active search.
    pub fn get_facets(&self, filter: &JobFilter) -> Result<FacetsResponse> {
        let conn = self.connect()?;

        let countries = query_facet_col(&conn, filter, Some("country"), "j.country", 65)?;
        let cities = query_facet_col(&conn, filter, Some("city"), "j.city", 80)?;
        let locations = query_facet_col(&conn, filter, Some("location"), "j.location", 80)?;
        let work_modes = query_facet_col(&conn, filter, Some("work_mode"), "j.work_mode", 10)?;
        let job_types = query_facet_col(&conn, filter, Some("job_type"), "j.job_type", 20)?;
        let portals = query_facet_col(&conn, filter, Some("site"), "j.site", 20)?;
        let companies = query_facet_col(&conn, filter, Some("company"), "j.company", 50)?;
        let ats_list = query_facet_col(&conn, filter, Some("direct_ats"), "j.direct_ats", 30)?;
        let currencies =
            query_facet_col(&conn, filter, Some("currency"), "j.salary_currency", 15)?;

        Ok(FacetsResponse {
            countries,
            cities,
            locations,
            work_modes,
            job_types,
            portals,
            companies,
            ats_list,
            currencies,
        })
    }

    pub fn get_job_detail(&self, id: i64) -> Result<Option<JobDetail>> {
        let conn = self.connect()?;
        let row = conn
            .query_row(
                "SELECT
                    j.id, j.fingerprint, j.search_run_id, r.label,
                    j.title, j.title_es, j.company, j.company_url, j.company_industry, j.company_rating,
                    j.location, j.city, j.country, j.is_remote, j.work_mode, j.language, j.job_type, j.job_level,
                    j.site, j.portals_json,
                    j.job_url, j.job_url_direct, j.has_direct_url, j.direct_ats,
                    j.salary_min, j.salary_max, j.salary_currency, j.salary_interval, j.salary_text,
                    j.date_posted, j.ai_summary, j.quality_score, j.slop_score,
                    j.slop_reasons_json, j.status, j.manual_override, j.seen_count,
                    j.notes, j.first_seen_at, j.last_seen_at, j.updated_at,
                    j.description, j.description_es, j.raw_json
                 FROM jobs j
                 LEFT JOIN search_runs r ON r.id = j.search_run_id
                 WHERE j.id = ?1",
                params![id],
                |r| {
                    let summary = map_job_summary(r)?;
                    let description: Option<String> = r.get(41)?;
                    let description_es: Option<String> = r.get(42)?;
                    let raw_str: Option<String> = r.get(43)?;
                    let raw_json = raw_str.and_then(|s| serde_json::from_str(&s).ok());
                    Ok(JobDetail {
                        summary,
                        description,
                        description_es,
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
            refresh_search_norm_for_id(&conn, id)?;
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

    pub fn get_unreviewed_jobs(
        &self,
        limit: i64,
        run_id: Option<i64>,
    ) -> Result<Vec<ReviewCandidate>> {
        let conn = self.connect()?;
        let limit = limit.clamp(1, 100);
        let sql = if run_id.is_some() {
            "SELECT id, title, company, location, city, country, is_remote, work_mode, site, has_direct_url, direct_ats,
                    salary_text, date_posted, quality_score, slop_score, slop_reasons_json, description
             FROM jobs
             WHERE ai_summary IS NULL AND status IN ('nuevo', 'slop_auto') AND search_run_id = ?1
             ORDER BY id DESC LIMIT ?2"
        } else {
            "SELECT id, title, company, location, city, country, is_remote, work_mode, site, has_direct_url, direct_ats,
                    salary_text, date_posted, quality_score, slop_score, slop_reasons_json, description
             FROM jobs
             WHERE ai_summary IS NULL AND status IN ('nuevo', 'slop_auto')
             ORDER BY id DESC LIMIT ?1"
        };

        let mut stmt = conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| -> rusqlite::Result<ReviewCandidate> {
            let is_remote: Option<i64> = r.get(6)?;
            let reasons_raw: String = r.get(15)?;
            let desc: Option<String> = r.get(16)?;
            Ok(ReviewCandidate {
                id: r.get(0)?,
                title: r.get(1)?,
                company: r.get(2)?,
                location: r.get(3)?,
                city: r.get(4)?,
                country: r.get(5)?,
                is_remote: is_remote.map(|v| v != 0),
                work_mode: r.get(7)?,
                site: r.get(8)?,
                has_direct_url: r.get::<_, i64>(9)? != 0,
                direct_ats: r.get(10)?,
                salary_text: r.get(11)?,
                date_posted: r.get(12)?,
                quality_score: r.get(13)?,
                slop_score: r.get(14)?,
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
        let mut touched_ids = Vec::new();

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
            touched_ids.push(upd.id);
            count += 1;
        }

        tx.commit()?;
        for id in touched_ids {
            let _ = refresh_search_norm_for_id(&conn, id);
        }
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

        let folded_pat = format!("%{}%", fold_text(&pattern));
        let reason_tag = format!("Bloqueado ({}): {}", kind, pattern);
        let sql_match = match kind.as_str() {
            "company" => "SELECT id, company, slop_reasons_json FROM jobs WHERE status = 'nuevo'",
            "keyword" => "SELECT id, search_norm, slop_reasons_json FROM jobs WHERE status = 'nuevo'",
            _ => "SELECT id, COALESCE(job_url_direct,'') || ' ' || COALESCE(job_url,''), slop_reasons_json FROM jobs WHERE status = 'nuevo'",
        };

        let pat_clean = fold_text(&pattern);
        let mut to_quarantine: Vec<(i64, Vec<String>)> = Vec::new();
        {
            let mut stmt = tx.prepare(sql_match)?;
            let rows = stmt.query_map([], |r| {
                let id: i64 = r.get(0)?;
                let haystack: String = r.get(1)?;
                let reasons_str: String = r.get(2)?;
                Ok((id, haystack, reasons_str))
            })?;
            for row in rows {
                let (id, haystack, reasons_str) = row?;
                let _ = &folded_pat;
                if fold_text(&haystack).contains(&pat_clean) {
                    let mut reasons: Vec<String> =
                        serde_json::from_str(&reasons_str).unwrap_or_default();
                    if !reasons.contains(&reason_tag) {
                        reasons.push(reason_tag.clone());
                    }
                    to_quarantine.push((id, reasons));
                }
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

    pub fn delete_run(&self, id: i64, delete_jobs: bool) -> Result<bool> {
        let mut conn = self.connect()?;
        let tx = conn.transaction()?;
        if delete_jobs {
            tx.execute(
                "DELETE FROM jobs WHERE search_run_id = ?1 AND status NOT IN ('guardado', 'aplicado')",
                params![id],
            )?;
        }
        let n = tx.execute("DELETE FROM search_runs WHERE id = ?1", params![id])?;
        tx.commit()?;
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
        let recent_runs = self.list_runs(30)?;

        Ok(StatsResponse {
            counts,
            portals,
            recent_runs,
            blocklist_count,
        })
    }
}

fn ensure_column(conn: &Connection, table: &str, col: &str, definition: &str) -> Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
    let existing: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if !existing.iter().any(|c| c == col) {
        conn.execute(
            &format!("ALTER TABLE {} ADD COLUMN {} {}", table, col, definition),
            [],
        )?;
    }
    Ok(())
}

fn backfill_existing_rows(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare(
        "SELECT j.id, j.title, j.company, j.location, j.country, j.is_remote, j.site, j.job_url_direct,
                j.job_type, j.job_level, j.company_industry, j.salary_text, j.ai_summary, j.description, j.notes,
                j.matched_queries_json, r.query
         FROM jobs j
         LEFT JOIN search_runs r ON r.id = j.search_run_id
         WHERE j.search_norm = '' OR j.work_mode = '' OR j.language = 'unknown'
            OR (j.city IS NULL AND j.location IS NOT NULL)
            OR (j.matched_queries_json = '[]' AND r.query IS NOT NULL AND trim(r.query) != '')",
    )?;
    let rows: Vec<_> = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<i64>>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, Option<String>>(7)?,
                r.get::<_, Option<String>>(8)?,
                r.get::<_, Option<String>>(9)?,
                r.get::<_, Option<String>>(10)?,
                r.get::<_, Option<String>>(11)?,
                r.get::<_, Option<String>>(12)?,
                r.get::<_, Option<String>>(13)?,
                r.get::<_, String>(14)?,
                r.get::<_, String>(15)?,
                r.get::<_, Option<String>>(16)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    for (
        id,
        title,
        company,
        location,
        country,
        is_remote_int,
        site,
        job_url_direct,
        job_type,
        job_level,
        company_industry,
        salary_text,
        ai_summary,
        description,
        notes,
        matched_q_json,
        run_query,
    ) in rows
    {
        let mut matched_qs: BTreeSet<String> =
            serde_json::from_str(&matched_q_json).unwrap_or_default();
        if let Some(rq) = run_query.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            matched_qs.insert(rq.to_string());
        }
        let matched_vec: Vec<String> = matched_qs.into_iter().collect();
        let new_matched_json = serde_json::to_string(&matched_vec)?;
        let matched_joined = matched_vec.join(" ");

        let norm_country = country
            .as_deref()
            .and_then(canonical_country)
            .or_else(|| infer_country_from_location(location.as_deref(), true))
            .or(country);
        let city = extract_canonical_city(location.as_deref());
        let language = detect_language(&title, description.as_deref());
        let (is_remote, work_mode) = classify_work_mode(
            &site,
            is_remote_int.map(|v| v != 0),
            &title,
            location.as_deref(),
            description.as_deref(),
        );
        let direct_ats = job_url_direct
            .as_deref()
            .and_then(detect_direct_ats)
            .or_else(|| {
                if job_url_direct
                    .as_deref()
                    .map(|u| !is_aggregator_url(u))
                    .unwrap_or(false)
                {
                    Some("Portal Empresa".to_string())
                } else {
                    None
                }
            });
        let search_norm = build_search_norm(&[
            Some(&title),
            Some(&company),
            city.as_deref(),
            location.as_deref(),
            norm_country.as_deref(),
            Some(&work_mode),
            job_type.as_deref(),
            job_level.as_deref(),
            company_industry.as_deref(),
            Some(&site),
            direct_ats.as_deref(),
            salary_text.as_deref(),
            ai_summary.as_deref(),
            description.as_deref(),
            Some(&notes),
            Some(&matched_joined),
        ]);
        conn.execute(
            "UPDATE jobs SET country = ?1, city = ?2, is_remote = ?3, work_mode = ?4,
             language = ?5, direct_ats = COALESCE(?6, direct_ats),
             matched_queries_json = ?7, search_norm = ?8 WHERE id = ?9",
            params![
                norm_country,
                city,
                is_remote.map(|b| if b { 1 } else { 0 }),
                work_mode,
                language,
                direct_ats,
                new_matched_json,
                search_norm,
                id
            ],
        )?;
    }
    Ok(())
}

fn refresh_search_norm_for_id(conn: &Connection, id: i64) -> Result<()> {
    let row = conn
        .query_row(
            "SELECT title, company, location, country, work_mode, job_type, job_level,
                    company_industry, site, direct_ats, salary_text, ai_summary, description, notes
             FROM jobs WHERE id = ?1",
            params![id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    r.get::<_, Option<String>>(11)?,
                    r.get::<_, Option<String>>(12)?,
                    r.get::<_, String>(13)?,
                ))
            },
        )
        .optional()?;
    if let Some((
        title,
        company,
        location,
        country,
        work_mode,
        job_type,
        job_level,
        company_industry,
        site,
        direct_ats,
        salary_text,
        ai_summary,
        description,
        notes,
    )) = row
    {
        let search_norm = build_search_norm(&[
            Some(&title),
            Some(&company),
            location.as_deref(),
            country.as_deref(),
            Some(&work_mode),
            job_type.as_deref(),
            job_level.as_deref(),
            company_industry.as_deref(),
            Some(&site),
            direct_ats.as_deref(),
            salary_text.as_deref(),
            ai_summary.as_deref(),
            description.as_deref(),
            Some(&notes),
        ]);
        conn.execute(
            "UPDATE jobs SET search_norm = ?1 WHERE id = ?2",
            params![search_norm, id],
        )?;
    }
    Ok(())
}

fn query_facet_col(
    conn: &Connection,
    filter: &JobFilter,
    omit_dim: Option<&str>,
    col: &str,
    limit: i64,
) -> Result<Vec<FacetItem>> {
    let (where_sql, mut binds) = build_where_clause(filter, omit_dim);
    let non_null_cond = format!("({} IS NOT NULL AND trim({}) != '')", col, col);
    let full_where = if where_sql.is_empty() {
        format!("WHERE {}", non_null_cond)
    } else {
        format!("{} AND {}", where_sql, non_null_cond)
    };
    let sql = format!(
        "SELECT {} as val, COUNT(*) as c FROM jobs j {} GROUP BY {} ORDER BY c DESC, val ASC LIMIT ?",
        col, full_where, col
    );
    binds.push(SqlValue::Integer(limit));
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(params_from_iter(binds.iter()), |r| {
            Ok(FacetItem {
                value: r.get(0)?,
                count: r.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn build_where_clause(filter: &JobFilter, omit_dim: Option<&str>) -> (String, Vec<SqlValue>) {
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
        let folded = fold_text(q);
        let tokens: Vec<&str> = folded.split_whitespace().filter(|t| !t.is_empty()).collect();
        for tok in tokens {
            where_clauses.push("j.search_norm LIKE ?".to_string());
            bind_values.push(SqlValue::Text(format!("%{}%", tok)));
        }
    }

    if omit_dim != Some("country") {
        if let Some(ref country) = filter.country {
            let trimmed = country.trim();
            if !trimmed.is_empty() && trimmed != "all" && trimmed != "global" {
                let canon = canonical_country(trimmed).unwrap_or_else(|| trimmed.to_string());
                where_clauses.push("lower(COALESCE(j.country,'')) = lower(?)".to_string());
                bind_values.push(SqlValue::Text(canon));
            }
        }
    }

    // Smart geographic eligibility: all offers in user's home country + genuinely remote offers
    // from any other country (excluding foreign onsite/hybrid and strict foreign residency traps).
    let explicit_country_active = filter
        .country
        .as_deref()
        .map(|s| {
            let t = s.trim();
            !t.is_empty() && t != "all" && t != "global"
        })
        .unwrap_or(false);

    if !explicit_country_active {
        if let Some(ref home) = filter.accessible_for {
            let trimmed = home.trim();
            if !trimmed.is_empty() && trimmed != "all" && trimmed != "global" {
                let canon = canonical_country(trimmed).unwrap_or_else(|| trimmed.to_string());
                where_clauses.push(
                    "(lower(COALESCE(j.country,'')) = lower(?) OR (j.work_mode = 'remoto' AND lower(j.slop_reasons_json) NOT LIKE '%falso remoto%' AND j.search_norm NOT LIKE '%us citizens only%' AND j.search_norm NOT LIKE '%must reside in the us%' AND j.search_norm NOT LIKE '%security clearance required%'))"
                        .to_string(),
                );
                bind_values.push(SqlValue::Text(canon));
            }
        }
    }

    if omit_dim != Some("city") {
        if let Some(ref city) = filter.city {
            let trimmed = city.trim();
            if !trimmed.is_empty() && trimmed != "all" {
                let canon_city = extract_canonical_city(Some(trimmed))
                    .unwrap_or_else(|| trimmed.to_string());
                let folded_city = fold_text(&canon_city);
                where_clauses.push(
                    "(lower(COALESCE(j.city,'')) = lower(?) OR lower(COALESCE(j.location,'')) LIKE lower(?) OR j.search_norm LIKE ?)"
                        .to_string(),
                );
                bind_values.push(SqlValue::Text(canon_city));
                bind_values.push(SqlValue::Text(format!("%{}%", trimmed)));
                bind_values.push(SqlValue::Text(format!("%{}%", folded_city)));
            }
        }
    }

    if omit_dim != Some("location") {
        if let Some(ref loc) = filter.location {
            let trimmed = loc.trim();
            if !trimmed.is_empty() && trimmed != "all" {
                let folded_loc = fold_text(trimmed);
                where_clauses.push(
                    "(lower(COALESCE(j.location,'')) LIKE lower(?) OR j.search_norm LIKE ?)"
                        .to_string(),
                );
                bind_values.push(SqlValue::Text(format!("%{}%", trimmed)));
                bind_values.push(SqlValue::Text(format!("%{}%", folded_loc)));
            }
        }
    }

    if omit_dim != Some("work_mode") {
        let effective_mode = filter
            .work_mode
            .as_deref()
            .filter(|m| !m.is_empty() && *m != "all")
            .or_else(|| match filter.remote.as_deref() {
                Some("remote") | Some("true") | Some("1") => Some("remoto"),
                Some("onsite") | Some("false") | Some("0") => Some("presencial"),
                _ => None,
            });
        if let Some(mode) = effective_mode {
            if is_valid_work_mode(mode) {
                where_clauses.push("j.work_mode = ?".to_string());
                bind_values.push(SqlValue::Text(mode.to_string()));
            }
        }
    }

    if omit_dim != Some("job_type") {
        if let Some(ref jt) = filter.job_type {
            let s = jt.trim().to_lowercase();
            if !s.is_empty() && s != "all" {
                where_clauses.push("lower(COALESCE(j.job_type,'')) = ?".to_string());
                bind_values.push(SqlValue::Text(s));
            }
        }
    }

    if omit_dim != Some("company") {
        if let Some(ref company) = filter.company {
            let c = company.trim();
            if !c.is_empty() && c != "all" {
                where_clauses.push("lower(j.company) LIKE lower(?)".to_string());
                bind_values.push(SqlValue::Text(format!("%{}%", c)));
            }
        }
    }

    if omit_dim != Some("site") {
        if let Some(ref site) = filter.site {
            let s = site.trim().to_lowercase();
            if !s.is_empty() && s != "all" {
                where_clauses.push("(j.site = ? OR j.portals_json LIKE ?)".to_string());
                bind_values.push(SqlValue::Text(s.clone()));
                bind_values.push(SqlValue::Text(format!("%\"{}%", s)));
            }
        }
    }

    if omit_dim != Some("direct_ats") {
        if let Some(ref ats) = filter.direct_ats {
            let a = ats.trim();
            if !a.is_empty() && a != "all" {
                where_clauses.push("lower(COALESCE(j.direct_ats,'')) = lower(?)".to_string());
                bind_values.push(SqlValue::Text(a.to_string()));
            }
        }
    }

    if omit_dim != Some("currency") {
        if let Some(ref curr) = filter.currency {
            let c = curr.trim().to_uppercase();
            if !c.is_empty() && c != "ALL" {
                where_clauses.push("upper(COALESCE(j.salary_currency,'')) = ?".to_string());
                bind_values.push(SqlValue::Text(c));
            }
        }
    }

    if let Some(run_id) = filter.run_id {
        where_clauses.push("j.search_run_id = ?".to_string());
        bind_values.push(SqlValue::Integer(run_id));
    }

    if filter.direct_only == Some(true) {
        where_clauses.push("j.has_direct_url = 1".to_string());
    }

    if filter.has_salary == Some(true) {
        where_clauses.push("(j.salary_text IS NOT NULL AND j.salary_text != '')".to_string());
    }

    if let Some(min_sal) = filter.min_salary {
        if min_sal > 0.0 {
            where_clauses.push("COALESCE(j.salary_max, j.salary_min, 0) >= ?".to_string());
            bind_values.push(SqlValue::Real(min_sal));
        }
    }

    if let Some(max_days) = filter.max_age_days {
        if max_days > 0 {
            let cutoff = (Utc::now() - Duration::days(max_days))
                .format("%Y-%m-%d")
                .to_string();
            where_clauses
                .push("substr(COALESCE(j.date_posted, j.last_seen_at), 1, 10) >= ?".to_string());
            bind_values.push(SqlValue::Text(cutoff));
        }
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
    (where_sql, bind_values)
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
    let is_remote: Option<i64> = r.get(13)?;
    let portals_raw: String = r.get(19)?;
    let reasons_raw: String = r.get(33)?;
    Ok(JobSummary {
        id: r.get(0)?,
        fingerprint: r.get(1)?,
        search_run_id: r.get(2)?,
        run_label: r.get(3)?,
        title: r.get(4)?,
        title_es: r.get(5)?,
        company: r.get(6)?,
        company_url: r.get(7)?,
        company_industry: r.get(8)?,
        company_rating: r.get(9)?,
        location: r.get(10)?,
        city: r.get(11)?,
        country: r.get(12)?,
        is_remote: is_remote.map(|v| v != 0),
        work_mode: r.get(14)?,
        language: r.get(15)?,
        job_type: r.get(16)?,
        job_level: r.get(17)?,
        site: r.get(18)?,
        portals: serde_json::from_str(&portals_raw).unwrap_or_default(),
        job_url: r.get(20)?,
        job_url_direct: r.get(21)?,
        has_direct_url: r.get::<_, i64>(22)? != 0,
        direct_ats: r.get(23)?,
        salary_min: r.get(24)?,
        salary_max: r.get(25)?,
        salary_currency: r.get(26)?,
        salary_interval: r.get(27)?,
        salary_text: r.get(28)?,
        date_posted: r.get(29)?,
        ai_summary: r.get(30)?,
        quality_score: r.get(31)?,
        slop_score: r.get(32)?,
        slop_reasons: serde_json::from_str(&reasons_raw).unwrap_or_default(),
        status: r.get(34)?,
        manual_override: r.get::<_, i64>(35)? != 0,
        seen_count: r.get(36)?,
        notes: r.get(37)?,
        first_seen_at: r.get(38)?,
        last_seen_at: r.get(39)?,
        updated_at: r.get(40)?,
    })
}
