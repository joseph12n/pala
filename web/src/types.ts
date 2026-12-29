export type JobStatus =
  | "nuevo"
  | "guardado"
  | "aplicado"
  | "slop_auto"
  | "descartado";

export type StatusFilter = JobStatus | "all";
export type SortOption = "quality" | "recent" | "salary" | "slop";
export type RemoteFilter = "all" | "remote" | "onsite";

export interface JobSummary {
  id: number;
  fingerprint: string;
  search_run_id: number | null;
  run_label: string | null;
  title: string;
  company: string;
  company_url: string | null;
  location: string | null;
  country: string | null;
  is_remote: boolean | null;
  job_type: string | null;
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
  site?: string;
  run_id?: number | null;
  remote?: RemoteFilter;
  direct_only?: boolean;
  has_salary?: boolean;
  sort?: SortOption;
  page?: number;
  page_size?: number;
}

export interface ScrapeRequest {
  search_term: string;
  location?: string;
  country_indeed?: string;
  site_name: string[];
  is_remote?: boolean;
  hours_old?: number;
  results_wanted?: number;
  fetch_description?: boolean;
  label?: string;
}

export interface ScrapeResponse {
  run_id: number;
  label: string;
  total_raw: number;
  inserted: number;
  updated: number;
  quarantined: number;
  search_id?: string | null;
  warnings?: Record<string, string[]> | null;
  errors?: Record<string, string> | null;
}
