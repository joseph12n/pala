export type AppSection = "explore" | "interview" | "profiles" | "settings";

export type JobStatus =
  | "nuevo"
  | "guardado"
  | "aplicado"
  | "slop_auto"
  | "descartado";

export type StatusFilter = JobStatus | "all";
export type SortOption = "quality" | "recent" | "salary" | "slop";
export type WorkMode = "remoto" | "hibrido" | "presencial" | "no_especificado";
export type WorkModeFilter = WorkMode | "all";

export interface CountryInfo {
  slug: string;
  label: string;
  region: string;
  cities?: string[];
}

export interface FacetItem {
  value: string;
  count: number;
}

export interface FacetsResponse {
  countries: FacetItem[];
  cities: FacetItem[];
  locations: FacetItem[];
  work_modes: FacetItem[];
  job_types: FacetItem[];
  portals: FacetItem[];
  companies: FacetItem[];
  ats_list: FacetItem[];
  currencies: FacetItem[];
}

export interface JobSummary {
  id: number;
  fingerprint: string;
  search_run_id: number | null;
  run_label: string | null;
  title: string;
  title_es: string | null;
  company: string;
  company_url: string | null;
  company_industry: string | null;
  company_rating: number | null;
  location: string | null;
  city: string | null;
  country: string | null;
  is_remote: boolean | null;
  work_mode: WorkMode;
  language: string;
  job_type: string | null;
  job_level: string | null;
  site: string;
  portals: string[];
  job_url: string | null;
  job_url_direct: string | null;
  has_direct_url: boolean;
  direct_ats: string | null;
  salary_min: number | null;
  salary_max: number | null;
  salary_currency: string | null;
  salary_interval: string | null;
  salary_text: string | null;
  date_posted: string | null;
  ai_summary: string | null;
  quality_score: number;
  slop_score: number;
  slop_reasons: string[];
  status: JobStatus;
  manual_override: boolean;
  seen_count: number;
  notes: string;
  first_seen_at: string;
  last_seen_at: string;
  updated_at: string;
}

export interface JobDetail extends JobSummary {
  description: string | null;
  description_es: string | null;
  raw_json: Record<string, unknown> | null;
}

export interface SearchRun {
  id: number;
  label: string;
  query: string | null;
  location: string | null;
  portals: string[];
  source_file: string | null;
  total_raw: number;
  inserted: number;
  updated: number;
  quarantined: number;
  created_at: string;
}

export interface BlockRule {
  id: number;
  kind: "company" | "keyword" | "domain";
  pattern: string;
  reason: string | null;
  created_at: string;
}

export interface StatusCounts {
  nuevo: number;
  guardado: number;
  aplicado: number;
  slop_auto: number;
  descartado: number;
  total: number;
  with_direct_url: number;
  with_salary: number;
}

export interface PortalCount {
  site: string;
  count: number;
}

export interface StatsResponse {
  counts: StatusCounts;
  portals: PortalCount[];
  recent_runs: SearchRun[];
  blocklist_count: number;
}

export interface PaginatedJobs {
  items: JobSummary[];
  total: number;
  page: number;
  page_size: number;
  total_pages: number;
}

export interface JobQueryParams {
  q?: string;
  status?: StatusFilter;
  country?: string;
  city?: string;
  location?: string;
  accessible_for?: string;
  work_mode?: WorkModeFilter;
  job_type?: string;
  company?: string;
  site?: string;
  direct_ats?: string;
  currency?: string;
  run_id?: number | null;
  direct_only?: boolean;
  has_salary?: boolean;
  min_salary?: number | null;
  max_age_days?: number | null;
  min_quality?: number | null;
  sort?: SortOption;
  page?: number;
  page_size?: number;
}

export interface ScrapeRequest {
  search_term: string;
  country?: string;
  location?: string;
  work_mode?: WorkModeFilter;
  job_type?: string;
  site_name: string[];
  is_remote?: boolean;
  hours_old?: number;
  results_wanted?: number;
  fetch_description?: boolean;
  include_international_remote?: boolean;
  international_hubs?: string[];
  label?: string;
}

export interface ScrapeResponse {
  run_id: number;
  label: string;
  total_raw: number;
  inserted: number;
  updated: number;
  quarantined: number;
  resolved_country?: string | null;
  resolved_location?: string | null;
  search_id?: string | null;
  warnings?: Record<string, string[]> | null;
  errors?: Record<string, string> | null;
}

export interface ScrapeTaskStatus {
  task_id: string;
  phase:
    | "starting"
    | "connecting"
    | "scraping"
    | "normalizing"
    | "saving"
    | "done"
    | "error";
  message: string;
  query: string;
  country: string | null;
  location: string | null;
  portals: string[];
  started_at_ms: number;
  elapsed_ms: number;
  result: ScrapeResponse | null;
  error: string | null;
}

// --- Career Platform Types ---

export interface AppSettings {
  has_api_key: boolean;
  api_key_preview: string | null;
  env_override: boolean;
  gemini_model: string;
  auto_translate: boolean;
  home_country: string;
}

export interface CandidateExperience {
  role: string;
  company: string;
  period: string;
  location?: string;
  highlights: string[];
}

export interface CandidateProject {
  name: string;
  role?: string;
  link?: string;
  description: string;
  stack?: string[];
}

export interface CandidateEducation {
  degree: string;
  institution: string;
  period: string;
}

export interface PortfolioLink {
  label: string;
  url: string;
}

export interface CandidateData {
  full_name: string;
  headline: string;
  email: string;
  phone: string;
  location: string;
  country: string;
  city: string;
  portfolio_links: PortfolioLink[];
  summary: string;
  experience: CandidateExperience[];
  projects: CandidateProject[];
  education: CandidateEducation[];
  certifications: string[];
  languages: string[];
  skills: string[];
}

export interface SkillEvaluation {
  conceptual_score?: number;
  validated_paradigms?: { topic: string; level: string; evidence: string }[];
  strengths?: string[];
  growth_areas?: string[];
  portfolio_recommendations?: string[];
}

export interface CandidateRecord {
  data: CandidateData;
  evaluation: SkillEvaluation;
  updated_at: string;
}

export interface ProfileRecord {
  id: number;
  name: string;
  tagline: string;
  summary: string;
  target_roles: string[];
  search_queries: string[];
  preferred_country: string;
  preferred_city: string;
  preferred_work_mode: WorkModeFilter;
  core_skills: string[];
  paradigms: string[];
  is_primary: boolean;
  created_at: string;
  updated_at: string;
}

export interface InterviewMessage {
  role: "user" | "assistant";
  content: string;
  stage?: string;
  is_voice?: boolean;
}

export interface InterviewSession {
  id: number;
  title: string;
  stage: string;
  progress_pct: number;
  messages: InterviewMessage[];
  quick_replies: string[];
  ready_to_synthesize: boolean;
  synthesized: boolean;
  created_at: string;
  updated_at: string;
}

export interface StructuredCv {
  full_name?: string;
  headline?: string;
  contact_line?: string;
  links?: PortfolioLink[];
  summary?: string;
  core_competencies?: string[];
  experience?: {
    role: string;
    company: string;
    period: string;
    location?: string;
    bullets: string[];
  }[];
  projects?: {
    name: string;
    context?: string;
    link?: string;
    bullets: string[];
  }[];
  education?: CandidateEducation[];
  certifications?: string[];
  languages?: string[];
}

export interface GeneratedCvRecord {
  id: number;
  profile_id: number | null;
  profile_name: string | null;
  job_id: number | null;
  job_title: string | null;
  job_company: string | null;
  title: string;
  language: string;
  ats_score: number;
  matched_keywords: string[];
  missing_keywords: string[];
  tailoring_notes: string[];
  structured_cv: StructuredCv;
  cv_markdown: string;
  created_at: string;
}
