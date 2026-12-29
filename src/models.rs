use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSummary {
    pub id: i64,
    pub fingerprint: String,
    pub search_run_id: Option<i64>,
    pub run_label: Option<String>,
    pub title: String,
    pub title_es: Option<String>,
    pub company: String,
    pub company_url: Option<String>,
    pub company_industry: Option<String>,
    pub company_rating: Option<f64>,
    pub location: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub is_remote: Option<bool>,
    pub work_mode: String,
    pub language: String,
    pub job_type: Option<String>,
    pub job_level: Option<String>,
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
    pub description_es: Option<String>,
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
pub struct FacetItem {
    pub value: String,
    pub count: i64,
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
pub struct FacetsResponse {
    pub countries: Vec<FacetItem>,
    pub cities: Vec<FacetItem>,
    pub locations: Vec<FacetItem>,
    pub work_modes: Vec<FacetItem>,
    pub job_types: Vec<FacetItem>,
    pub portals: Vec<FacetItem>,
    pub companies: Vec<FacetItem>,
    pub ats_list: Vec<FacetItem>,
    pub currencies: Vec<FacetItem>,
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
    pub country: Option<String>,
    pub city: Option<String>,
    pub location: Option<String>,
    pub accessible_for: Option<String>,
    pub work_mode: Option<String>,
    pub remote: Option<String>,
    pub job_type: Option<String>,
    pub company: Option<String>,
    pub site: Option<String>,
    pub direct_ats: Option<String>,
    pub currency: Option<String>,
    pub run_id: Option<i64>,
    pub direct_only: Option<bool>,
    pub has_salary: Option<bool>,
    pub min_salary: Option<f64>,
    pub max_age_days: Option<i64>,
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
    pub city: Option<String>,
    pub country: Option<String>,
    pub is_remote: Option<bool>,
    pub work_mode: String,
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

// --- Career Platform Models (Settings, Candidate Base, Profiles, Interviews, ATS CVs) ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettingsPublic {
    pub has_api_key: bool,
    pub api_key_preview: Option<String>,
    pub env_override: bool,
    pub gemini_model: String,
    pub auto_translate: bool,
    pub home_country: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSettingsRequest {
    pub gemini_api_key: Option<String>,
    pub clear_api_key: Option<bool>,
    pub gemini_model: Option<String>,
    pub auto_translate: Option<bool>,
    pub home_country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateRecord {
    pub data: Value,
    pub evaluation: Value,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileRecord {
    pub id: i64,
    pub name: String,
    pub tagline: String,
    pub summary: String,
    pub target_roles: Vec<String>,
    pub search_queries: Vec<String>,
    pub preferred_country: String,
    pub preferred_city: String,
    pub preferred_work_mode: String,
    pub core_skills: Vec<String>,
    pub paradigms: Vec<String>,
    pub is_primary: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertProfileRequest {
    pub name: String,
    pub tagline: Option<String>,
    pub summary: Option<String>,
    pub target_roles: Option<Vec<String>>,
    pub search_queries: Option<Vec<String>>,
    pub preferred_country: Option<String>,
    pub preferred_city: Option<String>,
    pub preferred_work_mode: Option<String>,
    pub core_skills: Option<Vec<String>>,
    pub paradigms: Option<Vec<String>>,
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterviewSessionRecord {
    pub id: i64,
    pub title: String,
    pub stage: String,
    pub progress_pct: i32,
    pub messages: Vec<Value>,
    pub quick_replies: Vec<String>,
    pub ready_to_synthesize: bool,
    pub synthesized: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedCvRecord {
    pub id: i64,
    pub profile_id: Option<i64>,
    pub profile_name: Option<String>,
    pub job_id: Option<i64>,
    pub job_title: Option<String>,
    pub job_company: Option<String>,
    pub title: String,
    pub language: String,
    pub ats_score: i32,
    pub matched_keywords: Vec<String>,
    pub missing_keywords: Vec<String>,
    pub tailoring_notes: Vec<String>,
    pub structured_cv: Value,
    pub cv_markdown: String,
    pub created_at: String,
}

pub fn is_valid_status(status: &str) -> bool {
    matches!(
        status,
        "nuevo" | "guardado" | "aplicado" | "slop_auto" | "descartado"
    )
}

pub fn is_valid_work_mode(mode: &str) -> bool {
    matches!(
        mode,
        "remoto" | "hibrido" | "presencial" | "no_especificado"
    )
}
