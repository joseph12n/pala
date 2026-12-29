use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSummary {
    pub id: i64,
    pub fingerprint: String,
    pub search_run_id: Option<i64>,
    pub run_label: Option<String>,
    pub title: String,
    pub company: String,
    pub company_url: Option<String>,
    pub location: Option<String>,
    pub country: Option<String>,
    pub is_remote: Option<bool>,
    pub job_type: Option<String>,
    pub site: String,
    pub portals: Vec<String>,
    pub job_url: Option<String>,
    pub job_url_direct: Option<String>,
    pub has_direct_url: bool,
    pub direct_ats: Option<String>,
    pub salary_min: Option<f64>,
    pub salary_max: Option<f64>,
    pub salary_currency: Option<String>,
    pub salary_interval: Option<String>,
    pub salary_text: Option<String>,
    pub date_posted: Option<String>,
    pub ai_summary: Option<String>,
    pub quality_score: i32,
    pub slop_score: i32,
    pub slop_reasons: Vec<String>,
    pub status: String,
    pub manual_override: bool,
    pub seen_count: i32,
    pub notes: String,
    pub first_seen_at: String,
    pub last_seen_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobDetail {
    #[serde(flatten)]
    pub summary: JobSummary,
    pub description: Option<String>,
    pub raw_json: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRun {
    pub id: i64,
    pub label: String,
    pub query: Option<String>,
    pub location: Option<String>,
    pub portals: Vec<String>,
    pub source_file: Option<String>,
    pub total_raw: i64,
    pub inserted: i64,
    pub updated: i64,
    pub quarantined: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockRule {
    pub id: i64,
    pub kind: String,
    pub pattern: String,
    pub reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusCounts {
    pub nuevo: i64,
    pub guardado: i64,
    pub aplicado: i64,
    pub slop_auto: i64,
    pub descartado: i64,
    pub total: i64,
    pub with_direct_url: i64,
    pub with_salary: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortalCount {
    pub site: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsResponse {
    pub counts: StatusCounts,
    pub portals: Vec<PortalCount>,
    pub recent_runs: Vec<SearchRun>,
    pub blocklist_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedJobs {
    pub items: Vec<JobSummary>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct JobFilter {
    pub q: Option<String>,
    pub status: Option<String>,
    pub site: Option<String>,
    pub run_id: Option<i64>,
    pub remote: Option<String>,
    pub direct_only: Option<bool>,
    pub has_salary: Option<bool>,
    pub min_quality: Option<i32>,
    pub sort: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateJobRequest {
    pub status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BulkStatusRequest {
    pub ids: Vec<i64>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateBlockRuleRequest {
    pub kind: String,
    pub pattern: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnotationUpdate {
    pub id: i64,
    pub ai_summary: Option<String>,
    pub quality_score: Option<i32>,
    pub slop_score: Option<i32>,
    pub slop_reasons: Option<Vec<String>>,
    pub mark_slop: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct IngestResult {
    pub run_id: i64,
    pub label: String,
    pub total_raw: i64,
    pub inserted: i64,
    pub updated: i64,
    pub quarantined: i64,
    pub clean_for_review: Vec<ReviewCandidate>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewCandidate {
    pub id: i64,
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub is_remote: Option<bool>,
    pub site: String,
    pub has_direct_url: bool,
    pub direct_ats: Option<String>,
    pub salary_text: Option<String>,
    pub date_posted: Option<String>,
    pub quality_score: i32,
    pub slop_score: i32,
    pub slop_reasons: Vec<String>,
    pub description_excerpt: String,
}

pub fn is_valid_status(status: &str) -> bool {
    matches!(
        status,
        "nuevo" | "guardado" | "aplicado" | "slop_auto" | "descartado"
    )
}
