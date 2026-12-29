import type {
  BlockRule,
  CountryInfo,
  FacetsResponse,
  JobDetail,
  JobQueryParams,
  JobStatus,
  PaginatedJobs,
  ScrapeRequest,
  ScrapeTaskStatus,
  StatsResponse,
} from "./types";

async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    headers: {
      "Content-Type": "application/json",
      ...(init?.headers ?? {}),
    },
    ...init,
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
  if (params.q && params.q.trim()) sp.set("q", params.q.trim());
  if (params.status) sp.set("status", params.status);
  if (params.country && params.country !== "all") sp.set("country", params.country);
  if (params.location && params.location.trim()) sp.set("location", params.location.trim());
  if (params.work_mode && params.work_mode !== "all") sp.set("work_mode", params.work_mode);
  if (params.job_type && params.job_type !== "all") sp.set("job_type", params.job_type);
  if (params.company && params.company.trim()) sp.set("company", params.company.trim());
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

export function fetchCountries(): Promise<{ countries: CountryInfo[] }> {
  return request<{ countries: CountryInfo[] }>("/api/countries");
}

export function fetchStats(): Promise<StatsResponse> {
  return request<StatsResponse>("/api/stats");
}

export function fetchFacets(params: JobQueryParams): Promise<FacetsResponse> {
  const sp = buildFilterSearchParams(params);
  return request<FacetsResponse>(`/api/facets?${sp.toString()}`);
}

export function fetchJobs(params: JobQueryParams): Promise<PaginatedJobs> {
  const sp = buildFilterSearchParams(params);
  return request<PaginatedJobs>(`/api/jobs?${sp.toString()}`);
}

export function fetchJobDetail(id: number): Promise<JobDetail> {
  return request<JobDetail>(`/api/jobs/${id}`);
}

export function patchJob(
  id: number,
  body: { status?: JobStatus; notes?: string }
): Promise<JobDetail> {
  return request<JobDetail>(`/api/jobs/${id}`, {
    method: "PATCH",
    body: JSON.stringify(body),
  });
}

export function bulkUpdateStatus(
  ids: number[],
  status: JobStatus
): Promise<{ updated: number }> {
  return request<{ updated: number }>("/api/jobs/bulk-status", {
    method: "POST",
    body: JSON.stringify({ ids, status }),
  });
}

export function fetchBlocklist(): Promise<{ rules: BlockRule[] }> {
  return request<{ rules: BlockRule[] }>("/api/blocklist");
}

export function createBlockRule(body: {
  kind: "company" | "keyword" | "domain";
  pattern: string;
  reason?: string;
}): Promise<{ rule: BlockRule; retroactively_quarantined: number }> {
  return request("/api/blocklist", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

export function deleteBlockRule(id: number): Promise<{ deleted: boolean }> {
  return request(`/api/blocklist/${id}`, {
    method: "DELETE",
  });
}

export function startLiveScrape(body: ScrapeRequest): Promise<ScrapeTaskStatus> {
  return request<ScrapeTaskStatus>("/api/scrape/start", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

export function pollScrapeStatus(taskId: string): Promise<ScrapeTaskStatus> {
  return request<ScrapeTaskStatus>(`/api/scrape/status/${encodeURIComponent(taskId)}`);
}
