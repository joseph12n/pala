import type {
  BlockRule,
  JobDetail,
  JobQueryParams,
  JobStatus,
  PaginatedJobs,
  ScrapeRequest,
  ScrapeResponse,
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

export function fetchStats(): Promise<StatsResponse> {
  return request<StatsResponse>("/api/stats");
}

export function fetchJobs(params: JobQueryParams): Promise<PaginatedJobs> {
  const sp = new URLSearchParams();
  if (params.q && params.q.trim()) sp.set("q", params.q.trim());
  if (params.status) sp.set("status", params.status);
  if (params.site && params.site !== "all") sp.set("site", params.site);
  if (params.run_id) sp.set("run_id", String(params.run_id));
  if (params.remote && params.remote !== "all") sp.set("remote", params.remote);
  if (params.direct_only) sp.set("direct_only", "true");
  if (params.has_salary) sp.set("has_salary", "true");
  if (params.sort) sp.set("sort", params.sort);
  if (params.page) sp.set("page", String(params.page));
  if (params.page_size) sp.set("page_size", String(params.page_size));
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

export function triggerLiveScrape(body: ScrapeRequest): Promise<ScrapeResponse> {
  return request<ScrapeResponse>("/api/scrape", {
    method: "POST",
    body: JSON.stringify(body),
  });
}
