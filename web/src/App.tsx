import {
  Bookmark,
  CheckCircle2,
  Radar,
  RotateCcw,
  Trash2,
} from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  bulkUpdateStatus,
  createBlockRule,
  deleteBlockRule,
  fetchBlocklist,
  fetchJobDetail,
  fetchJobs,
  fetchStats,
  patchJob,
  triggerLiveScrape,
} from "./api";
import { BlocklistModal } from "./components/BlocklistModal";
import { FilterBar } from "./components/FilterBar";
import { JobDrawer } from "./components/JobDrawer";
import { JobRow } from "./components/JobRow";
import { Pagination } from "./components/Pagination";
import { ScrapePanel } from "./components/ScrapePanel";
import { TopBar } from "./components/TopBar";
import type {
  BlockRule,
  JobDetail,
  JobStatus,
  PaginatedJobs,
  RemoteFilter,
  ScrapeRequest,
  ScrapeResponse,
  SortOption,
  StatsResponse,
  StatusFilter,
} from "./types";

export function App() {
  const [theme, setTheme] = useState<"light" | "dark">(() => {
    const saved = localStorage.getItem("pala-theme");
    if (saved === "dark" || saved === "light") return saved;
    return window.matchMedia("(prefers-color-scheme: dark)").matches
      ? "dark"
      : "light";
  });

  const [stats, setStats] = useState<StatsResponse | null>(null);
  const [data, setData] = useState<PaginatedJobs>({
    items: [],
    total: 0,
    page: 1,
    page_size: 25,
    total_pages: 1,
  });
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // Filters
  const [status, setStatus] = useState<StatusFilter>("nuevo");
  const [q, setQ] = useState("");
  const [debouncedQ, setDebouncedQ] = useState("");
  const [site, setSite] = useState("all");
  const [runId, setRunId] = useState<number | null>(null);
  const [remote, setRemote] = useState<RemoteFilter>("all");
  const [directOnly, setDirectOnly] = useState(false);
  const [hasSalary, setHasSalary] = useState(false);
  const [sort, setSort] = useState<SortOption>("quality");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(25);

  // Interaction state
  const [selectedIds, setSelectedIds] = useState<number[]>([]);
  const [focusedIndex, setFocusedIndex] = useState<number>(-1);
  const [drawerJob, setDrawerJob] = useState<JobDetail | null>(null);
  const [drawerLoading, setDrawerLoading] = useState(false);
  const [blocklistOpen, setBlocklistOpen] = useState(false);
  const [blockRules, setBlockRules] = useState<BlockRule[]>([]);
  const [scrapeOpen, setScrapeOpen] = useState(true);
  const [scraping, setScraping] = useState(false);
  const [lastScrape, setLastScrape] = useState<ScrapeResponse | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const searchInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("pala-theme", theme);
  }, [theme]);

  useEffect(() => {
    const id = window.setTimeout(() => {
      setDebouncedQ(q);
      setPage(1);
    }, 220);
    return () => window.clearTimeout(id);
  }, [q]);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
  }, []);

  useEffect(() => {
    if (!toast) return;
    const id = window.setTimeout(() => setToast(null), 2800);
    return () => window.clearTimeout(id);
  }, [toast]);

  const loadAll = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [statsRes, jobsRes] = await Promise.all([
        fetchStats(),
        fetchJobs({
          q: debouncedQ,
          status,
          site,
          run_id: runId,
          remote,
          direct_only: directOnly,
          has_salary: hasSalary,
          sort,
          page,
          page_size: pageSize,
        }),
      ]);
      setStats(statsRes);
      setData(jobsRes);
      setSelectedIds([]);
      setFocusedIndex(jobsRes.items.length > 0 ? 0 : -1);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Error cargando datos");
    } finally {
      setLoading(false);
    }
  }, [
    debouncedQ,
    status,
    site,
    runId,
    remote,
    directOnly,
    hasSalary,
    sort,
    page,
    pageSize,
  ]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  const openDetail = useCallback(async (id: number) => {
    setDrawerLoading(true);
    try {
      const detail = await fetchJobDetail(id);
      setDrawerJob(detail);
    } catch (err) {
      showToast(err instanceof Error ? err.message : "No se pudo abrir la oferta");
    } finally {
      setDrawerLoading(false);
    }
  }, [showToast]);

  const handleQuickStatus = useCallback(
    async (id: number, nextStatus: JobStatus) => {
      try {
        const updated = await patchJob(id, { status: nextStatus });
        if (drawerJob?.id === id) {
          setDrawerJob(updated);
        }
        const labels: Record<JobStatus, string> = {
          nuevo: "Restaurada a bandeja",
          guardado: "Guardada en favoritos",
          aplicado: "Marcada como aplicada",
          slop_auto: "Enviada a cuarentena",
          descartado: "Descartada como slop",
        };
        showToast(labels[nextStatus]);
        await loadAll();
      } catch (err) {
        showToast(err instanceof Error ? err.message : "Error actualizando estado");
      }
    },
    [drawerJob?.id, loadAll, showToast]
  );

  const handleSaveNotes = useCallback(
    async (id: number, notes: string) => {
      try {
        const updated = await patchJob(id, { notes });
        setDrawerJob(updated);
        showToast("Notas guardadas en SQLite");
      } catch (err) {
        showToast(err instanceof Error ? err.message : "Error guardando notas");
      }
    },
    [showToast]
  );

  const handleBulkStatus = useCallback(
    async (nextStatus: JobStatus) => {
      if (selectedIds.length === 0) return;
      try {
        const res = await bulkUpdateStatus(selectedIds, nextStatus);
        showToast(`${res.updated} ofertas actualizadas`);
        await loadAll();
      } catch (err) {
        showToast(err instanceof Error ? err.message : "Error en acción masiva");
      }
    },
    [selectedIds, loadAll, showToast]
  );

  const handleLiveScrape = useCallback(
    async (req: ScrapeRequest) => {
      setScraping(true);
      setError(null);
      try {
        const res = await triggerLiveScrape(req);
        setLastScrape(res);
        setStatus("nuevo");
        setRunId(res.run_id);
        setQ("");
        setDebouncedQ("");
        setPage(1);
        showToast(
          `Corrida #${res.run_id}: ${res.inserted} nuevas · ${res.updated} duplicadas · ${res.quarantined} en cuarentena`
        );
        await loadAll();
      } catch (err) {
        const msg = err instanceof Error ? err.message : "Error ejecutando JobSpy";
        setError(msg);
        showToast(msg);
      } finally {
        setScraping(false);
      }
    },
    [loadAll, showToast]
  );

  const openBlocklist = useCallback(async () => {
    setBlocklistOpen(true);
    try {
      const res = await fetchBlocklist();
      setBlockRules(res.rules);
    } catch (err) {
      showToast(err instanceof Error ? err.message : "Error cargando blocklist");
    }
  }, [showToast]);

  const handleAddBlockRule = useCallback(
    async (rule: {
      kind: "company" | "keyword" | "domain";
      pattern: string;
      reason?: string;
    }) => {
      const res = await createBlockRule(rule);
      const list = await fetchBlocklist();
      setBlockRules(list.rules);
      showToast(
        `Regla agregada (${res.retroactively_quarantined} ofertas enviadas a cuarentena)`
      );
      await loadAll();
    },
    [loadAll, showToast]
  );

  const handleDeleteBlockRule = useCallback(
    async (id: number) => {
      await deleteBlockRule(id);
      const list = await fetchBlocklist();
      setBlockRules(list.rules);
      showToast("Regla eliminada");
      await loadAll();
    },
    [loadAll, showToast]
  );

  const handleBlockCompanyFromDrawer = useCallback(
    async (company: string) => {
      try {
        const res = await createBlockRule({
          kind: "company",
          pattern: company,
          reason: "Bloqueada desde revisión de ofertas",
        });
        setDrawerJob(null);
        showToast(
          `Empresa "${company}" bloqueada (${res.retroactively_quarantined} ofertas en cuarentena)`
        );
        await loadAll();
      } catch (err) {
        showToast(err instanceof Error ? err.message : "Error bloqueando empresa");
      }
    },
    [loadAll, showToast]
  );

  // Keyboard shortcuts for fast triage
  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      const tag = (e.target as HTMLElement | null)?.tagName;
      const inInput =
        tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";

      if (e.key === "Escape") {
        if (blocklistOpen) setBlocklistOpen(false);
        else if (drawerJob) setDrawerJob(null);
        return;
      }

      if (inInput || blocklistOpen) return;

      if (e.key === "/") {
        e.preventDefault();
        searchInputRef.current?.focus();
        return;
      }

      if (data.items.length === 0) return;

      if (e.key === "j") {
        e.preventDefault();
        setFocusedIndex((i) => Math.min(data.items.length - 1, Math.max(0, i + 1)));
      } else if (e.key === "k") {
        e.preventDefault();
        setFocusedIndex((i) => Math.max(0, i - 1));
      } else if (e.key === "Enter" && focusedIndex >= 0 && !drawerJob) {
        e.preventDefault();
        void openDetail(data.items[focusedIndex].id);
      } else if (e.key === "s" && focusedIndex >= 0) {
        e.preventDefault();
        void handleQuickStatus(data.items[focusedIndex].id, "guardado");
      } else if (e.key === "x" && focusedIndex >= 0) {
        e.preventDefault();
        void handleQuickStatus(data.items[focusedIndex].id, "descartado");
      } else if (e.key === "o" && focusedIndex >= 0) {
        const job = data.items[focusedIndex];
        const url = job.job_url_direct || job.job_url;
        if (url) window.open(url, "_blank", "noopener,noreferrer");
      }
    }

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [
    blocklistOpen,
    data.items,
    drawerJob,
    focusedIndex,
    handleQuickStatus,
    openDetail,
  ]);

  const allOnPageSelected =
    data.items.length > 0 &&
    data.items.every((item) => selectedIds.includes(item.id));

  function toggleSelectAll() {
    if (allOnPageSelected) {
      setSelectedIds([]);
    } else {
      setSelectedIds(data.items.map((item) => item.id));
    }
  }

  function toggleSelectOne(id: number) {
    setSelectedIds((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  }

  function resetFilters() {
    setQ("");
    setDebouncedQ("");
    setSite("all");
    setRunId(null);
    setRemote("all");
    setDirectOnly(false);
    setHasSalary(false);
    setSort("quality");
    setPage(1);
  }

  return (
    <div className="app-shell">
      <TopBar
        stats={stats}
        loading={loading}
        scrapeOpen={scrapeOpen}
        theme={theme}
        onToggleTheme={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}
        onRefresh={() => void loadAll()}
        onOpenBlocklist={() => void openBlocklist()}
        onToggleScrape={() => setScrapeOpen((v) => !v)}
      />

      <main className="container main-content">
        <ScrapePanel
          open={scrapeOpen}
          initialTerm={q}
          scraping={scraping}
          lastResult={lastScrape}
          onClose={() => setScrapeOpen(false)}
          onSubmit={handleLiveScrape}
        />

        <FilterBar
          searchInputRef={searchInputRef}
          stats={stats}
          status={status}
          q={q}
          site={site}
          runId={runId}
          remote={remote}
          directOnly={directOnly}
          hasSalary={hasSalary}
          sort={sort}
          portals={stats?.portals ?? []}
          runs={stats?.recent_runs ?? []}
          onStatusChange={(s) => {
            setStatus(s);
            setPage(1);
          }}
          onQueryChange={setQ}
          onSiteChange={(v) => {
            setSite(v);
            setPage(1);
          }}
          onRunChange={(v) => {
            setRunId(v);
            setPage(1);
          }}
          onRemoteChange={(v) => {
            setRemote(v);
            setPage(1);
          }}
          onDirectOnlyToggle={() => {
            setDirectOnly((v) => !v);
            setPage(1);
          }}
          onHasSalaryToggle={() => {
            setHasSalary((v) => !v);
            setPage(1);
          }}
          onSortChange={(v) => {
            setSort(v);
            setPage(1);
          }}
          onResetFilters={resetFilters}
        />

        {selectedIds.length > 0 && (
          <div className="bulk-bar">
            <div className="bulk-info">
              <span className="mono">{selectedIds.length}</span>
              <span>ofertas seleccionadas</span>
            </div>
            <div className="bulk-actions">
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => void handleBulkStatus("guardado")}
              >
                <Bookmark size={13} />
                <span>Guardar</span>
              </button>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => void handleBulkStatus("aplicado")}
              >
                <CheckCircle2 size={13} />
                <span>Aplicadas</span>
              </button>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => void handleBulkStatus("nuevo")}
              >
                <RotateCcw size={13} />
                <span>Restaurar</span>
              </button>
              <button
                type="button"
                className="btn btn-sm btn-danger"
                onClick={() => void handleBulkStatus("descartado")}
              >
                <Trash2 size={13} />
                <span>Descartar slop</span>
              </button>
              <button
                type="button"
                className="btn btn-sm btn-ghost"
                onClick={() => setSelectedIds([])}
              >
                Limpiar
              </button>
            </div>
          </div>
        )}

        {error && (
          <div className="callout callout-danger">
            <strong>Error de conexión con la API local:</strong> {error}
          </div>
        )}

        <section className="list-frame" aria-label="Listado de ofertas">
          <div className="list-header">
            <div className="row-check">
              <input
                type="checkbox"
                className="checkbox"
                checked={allOnPageSelected}
                onChange={toggleSelectAll}
                aria-label="Seleccionar todas en esta página"
              />
            </div>
            <div>Score</div>
            <div>Oferta · Resumen · Señales</div>
            <div>Fecha · Portal</div>
            <div style={{ textAlign: "right" }}>Enlace · Triage</div>
          </div>

          {loading && data.items.length === 0 ? (
            <div className="empty-state">
              <p className="empty-title">Cargando ofertas desde SQLite...</p>
            </div>
          ) : data.items.length === 0 ? (
            <div className="empty-state">
              <p className="empty-title">
                No hay ofertas en esta vista todavía
              </p>
              <p className="empty-desc">
                {q.trim()
                  ? `No hay ofertas guardadas que coincidan con "${q.trim()}". Puedes scrapear portales en vivo ahora mismo con JobSpy.`
                  : "Usa el panel superior \"Buscar en portales\" para scrapear en vivo o lanza una búsqueda intensiva desde Antigravity con la skill job-hunter."}
              </p>
              <div className="filter-row" style={{ justifyContent: "center", marginTop: 4 }}>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => setScrapeOpen(true)}
                >
                  <Radar size={14} />
                  <span>
                    {q.trim()
                      ? `Abrir buscador en portales para "${q.trim()}"`
                      : "Abrir buscador en portales (JobSpy)"}
                  </span>
                </button>
              </div>
            </div>
          ) : (
            data.items.map((job, idx) => (
              <JobRow
                key={job.id}
                job={job}
                selected={selectedIds.includes(job.id)}
                focused={idx === focusedIndex}
                onToggleSelect={toggleSelectOne}
                onOpenDetail={(id) => void openDetail(id)}
                onQuickStatus={(id, st) => void handleQuickStatus(id, st)}
              />
            ))
          )}

          <Pagination
            page={data.page}
            pageSize={data.page_size}
            total={data.total}
            totalPages={data.total_pages}
            onPageChange={setPage}
            onPageSizeChange={(size) => {
              setPageSize(size);
              setPage(1);
            }}
          />
        </section>
      </main>

      <JobDrawer
        job={drawerJob}
        loading={drawerLoading}
        onClose={() => setDrawerJob(null)}
        onUpdateStatus={(id, st) => void handleQuickStatus(id, st)}
        onSaveNotes={(id, notes) => void handleSaveNotes(id, notes)}
        onBlockCompany={(company) => void handleBlockCompanyFromDrawer(company)}
      />

      <BlocklistModal
        open={blocklistOpen}
        rules={blockRules}
        onClose={() => setBlocklistOpen(false)}
        onAdd={handleAddBlockRule}
        onDelete={handleDeleteBlockRule}
      />

      {toast && (
        <div className="toast" role="status" aria-live="polite">
          {toast}
        </div>
      )}
    </div>
  );
}
