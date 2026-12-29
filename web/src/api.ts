import type {
  AppSettings,
  BlockRule,
  CandidateData,
  CandidateRecord,
  CountryInfo,
  FacetsResponse,
  GeneratedCvRecord,
  InterviewSession,
  JobDetail,
  JobQueryParams,
  JobStatus,
  PaginatedJobs,
  ProfileRecord,
  ScrapeRequest,
  ScrapeTaskStatus,
  StatsResponse,
} from "./types";

function buildSafeApiUrl(path: string): string {
  if (
    !path.startsWith("/api/") ||
    path.includes("..") ||
    path.includes("\\") ||
    path.startsWith("//")
  ) {
    throw new Error("Ruta de API no permitida.");
  }
  const resolved = new URL(path, window.location.origin);
  if (
    resolved.origin !== window.location.origin ||
    !resolved.pathname.startsWith("/api/")
  ) {
    throw new Error("Origen de API no permitido.");
  }
  return `${resolved.pathname}${resolved.search}`;
}

function safeIntId(id: number): string {
  if (!Number.isSafeInteger(id) || id <= 0) {
    throw new Error("Identificador inválido.");
  }
  return String(id);
}

function safeTaskId(taskId: string): string {
  if (!/^[a-zA-Z0-9_-]{1,128}$/.test(taskId)) {
    throw new Error("Identificador de tarea inválido.");
  }
  return taskId;
}

async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const safeUrl = buildSafeApiUrl(url);
  const headers = new Headers(init?.headers);
  if (!headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }
  const res = await fetch(safeUrl, {
    ...init,
    headers,
  });
  if (!res.ok) {
    let msg = `Error HTTP ${res.status}`;
    try {
      const body = (await res.json()) as { error?: string };
      if (body.error) msg = body.error;
    } catch {
      // ignore non-json error body
    }
    throw new Error(msg);
  }
  return (await res.json()) as T;
}

function buildFilterSearchParams(params: JobQueryParams): URLSearchParams {
  const sp = new URLSearchParams();
  if (params.q?.trim()) sp.set("q", params.q.trim());
  if (params.status) sp.set("status", params.status);
  if (params.country && params.country !== "all") sp.set("country", params.country);
  if (params.city?.trim()) sp.set("city", params.city.trim());
  if (params.location?.trim()) sp.set("location", params.location.trim());
  if (params.accessible_for && params.accessible_for !== "all") {
    sp.set("accessible_for", params.accessible_for);
  }
  if (params.work_mode && params.work_mode !== "all") sp.set("work_mode", params.work_mode);
  if (params.job_type && params.job_type !== "all") sp.set("job_type", params.job_type);
  if (params.company?.trim()) sp.set("company", params.company.trim());
  if (params.site && params.site !== "all") sp.set("site", params.site);
  if (params.direct_ats && params.direct_ats !== "all") sp.set("direct_ats", params.direct_ats);
  if (params.currency && params.currency !== "all") sp.set("currency", params.currency);
  if (params.run_id) sp.set("run_id", String(params.run_id));
  if (params.direct_only) sp.set("direct_only", "true");
  if (params.has_salary) sp.set("has_salary", "true");
  if (params.min_salary && params.min_salary > 0) sp.set("min_salary", String(params.min_salary));
  if (params.max_age_days && params.max_age_days > 0) {
    sp.set("max_age_days", String(params.max_age_days));
  }
  if (params.min_quality && params.min_quality > 0) {
    sp.set("min_quality", String(params.min_quality));
  }
  if (params.sort) sp.set("sort", params.sort);
  if (params.page) sp.set("page", String(params.page));
  if (params.page_size) sp.set("page_size", String(params.page_size));
  return sp;
}

// --- Jobs & Search ---
export function fetchCountries(): Promise<{ countries: CountryInfo[] }> {
  return request("/api/countries");
}
export function fetchStats(): Promise<StatsResponse> {
  return request("/api/stats");
}
export function fetchFacets(params: JobQueryParams): Promise<FacetsResponse> {
  return request(`/api/facets?${buildFilterSearchParams(params).toString()}`);
}
export function fetchJobs(params: JobQueryParams): Promise<PaginatedJobs> {
  return request(`/api/jobs?${buildFilterSearchParams(params).toString()}`);
}
export function fetchJobDetail(id: number): Promise<JobDetail> {
  return request(`/api/jobs/${safeIntId(id)}`);
}
export function translateJob(id: number): Promise<JobDetail> {
  return request(`/api/jobs/${safeIntId(id)}/translate`, { method: "POST" });
}
export function patchJob(
  id: number,
  body: { status?: JobStatus; notes?: string }
): Promise<JobDetail> {
  return request(`/api/jobs/${safeIntId(id)}`, { method: "PATCH", body: JSON.stringify(body) });
}
export function bulkUpdateStatus(
  ids: number[],
  status: JobStatus
): Promise<{ updated: number }> {
  return request("/api/jobs/bulk-status", {
    method: "POST",
    body: JSON.stringify({ ids, status }),
  });
}
export function startLiveScrape(body: ScrapeRequest): Promise<ScrapeTaskStatus> {
  return request("/api/scrape/start", { method: "POST", body: JSON.stringify(body) });
}
export function pollScrapeStatus(taskId: string): Promise<ScrapeTaskStatus> {
  return request(`/api/scrape/status/${safeTaskId(taskId)}`);
}

// --- Blocklist & Settings ---
export function fetchBlocklist(): Promise<{ rules: BlockRule[] }> {
  return request("/api/blocklist");
}
export function createBlockRule(body: {
  kind: "company" | "keyword" | "domain";
  pattern: string;
  reason?: string;
}): Promise<{ rule: BlockRule; retroactively_quarantined: number }> {
  return request("/api/blocklist", { method: "POST", body: JSON.stringify(body) });
}
export function deleteBlockRule(id: number): Promise<{ deleted: boolean }> {
  return request(`/api/blocklist/${safeIntId(id)}`, { method: "DELETE" });
}
export function fetchSettings(): Promise<AppSettings> {
  return request("/api/settings");
}
export function updateSettings(body: {
  gemini_api_key?: string;
  clear_api_key?: boolean;
  gemini_model?: string;
  auto_translate?: boolean;
  home_country?: string;
}): Promise<AppSettings> {
  return request("/api/settings", { method: "PUT", body: JSON.stringify(body) });
}
export function expandSearchTerms(body: {
  query: string;
  country?: string;
}): Promise<{
  primary_local: string;
  related_terms: string[];
  international_en: string;
}> {
  return request("/api/search/expand", { method: "POST", body: JSON.stringify(body) });
}
export function deleteRun(id: number, deleteJobs = true): Promise<{ deleted: boolean }> {
  return request(`/api/runs/${safeIntId(id)}?delete_jobs=${deleteJobs ? "true" : "false"}`, {
    method: "DELETE",
  });
}
export function testGeminiConnection(): Promise<{
  ok: boolean;
  model: string;
  latency_ms: number;
}> {
  return request("/api/settings/test-gemini", { method: "POST" });
}

// --- Candidate Base & Profiles ---
export function fetchCandidate(): Promise<CandidateRecord> {
  return request("/api/candidate");
}
export function saveCandidate(data: CandidateData): Promise<CandidateRecord> {
  return request("/api/candidate", { method: "PUT", body: JSON.stringify({ data }) });
}
export function importCvDocument(body: {
  text?: string;
  file_base64?: string;
  mime_type?: string;
  create_suggested_profiles?: boolean;
}): Promise<{ candidate: CandidateRecord; created_profiles: ProfileRecord[] }> {
  return request("/api/candidate/import-cv", {
    method: "POST",
    body: JSON.stringify(body),
  });
}
export function fetchProfiles(): Promise<{ profiles: ProfileRecord[] }> {
  return request("/api/profiles");
}
export function createProfile(
  body: Partial<ProfileRecord> & { name: string }
): Promise<ProfileRecord> {
  return request("/api/profiles", { method: "POST", body: JSON.stringify(body) });
}
export function updateProfile(
  id: number,
  body: Partial<ProfileRecord> & { name: string }
): Promise<ProfileRecord> {
  return request(`/api/profiles/${safeIntId(id)}`, { method: "PUT", body: JSON.stringify(body) });
}
export function deleteProfile(id: number): Promise<{ deleted: boolean }> {
  return request(`/api/profiles/${safeIntId(id)}`, { method: "DELETE" });
}

// --- Interviews ---
export function fetchInterviews(): Promise<{ interviews: InterviewSession[] }> {
  return request("/api/interviews");
}
export function startInterview(body: {
  title?: string;
  focus_area?: string;
}): Promise<InterviewSession> {
  return request("/api/interviews", { method: "POST", body: JSON.stringify(body) });
}
export function sendInterviewTurn(
  id: number,
  body: { text?: string; audio_base64?: string; audio_mime?: string }
): Promise<InterviewSession> {
  return request(`/api/interviews/${safeIntId(id)}/turn`, {
    method: "POST",
    body: JSON.stringify(body),
  });
}
export function synthesizeInterview(id: number): Promise<{
  candidate: CandidateRecord;
  profiles: ProfileRecord[];
}> {
  return request(`/api/interviews/${safeIntId(id)}/synthesize`, { method: "POST" });
}
export function deleteInterview(id: number): Promise<{ deleted: boolean }> {
  return request(`/api/interviews/${safeIntId(id)}`, { method: "DELETE" });
}

// --- Generated ATS CVs ---
export function fetchCvs(): Promise<{ cvs: GeneratedCvRecord[] }> {
  return request("/api/cvs");
}
export function generateAtsCv(body: {
  profile_id?: number;
  job_id?: number;
  language?: "es" | "en";
}): Promise<GeneratedCvRecord> {
  return request("/api/cvs/generate", { method: "POST", body: JSON.stringify(body) });
}
export function deleteCv(id: number): Promise<{ deleted: boolean }> {
  return request(`/api/cvs/${safeIntId(id)}`, { method: "DELETE" });
}
