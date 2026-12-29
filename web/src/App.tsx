import {
  Bookmark,
  CheckCircle2,
  Radar,
  RotateCcw,
  Trash2,
  X,
} from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  bulkUpdateStatus,
  createBlockRule,
  deleteBlockRule,
  fetchBlocklist,
  fetchCountries,
  fetchFacets,
  fetchJobDetail,
  fetchJobs,
  fetchStats,
  patchJob,
  pollScrapeStatus,
  startLiveScrape,
} from "./api";
import { BlocklistModal } from "./components/BlocklistModal";
import { FilterBar } from "./components/FilterBar";
import { JobDrawer } from "./components/JobDrawer";
import { JobRow } from "./components/JobRow";
import { Pagination } from "./components/Pagination";
import { ScrapeProgress } from "./components/ScrapeProgress";
import { SkeletonRows } from "./components/SkeletonRows";
import { TopBar } from "./components/TopBar";
import type {
  BlockRule,
  CountryInfo,
  FacetsResponse,
  JobDetail,
  JobStatus,
  PaginatedJobs,
  ScrapeResponse,
  ScrapeTaskStatus,
  SortOption,
  StatsResponse,
  StatusFilter,
  WorkMode,
  WorkModeFilter,
} from "./types";

export function App() {
  const [theme, setTheme] = useState<"light" | "dark">(() => {
    const saved = localStorage.getItem("pala-theme");
    if (saved === "dark" || saved === "light") return saved;
    return window.matchMedia("(prefers-color-scheme: dark)").matches
      ? "dark"
      : "light";
  });

  const [countries, setCountries] = useState<CountryInfo[]>([]);
  const [stats, setStats] = useState<StatsResponse | null>(null);
  const [facets, setFacets] = useState<FacetsResponse | null>(null);
  const [data, setData] = useState<PaginatedJobs>({
    items: [],
    total: 0,
    page: 1,
    page_size: 25,
    total_pages: 1,
  });
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // Zero hardcoded searches or countries — everything starts neutral/global
  const [status, setStatus] = useState<StatusFilter>("nuevo");
  const [q, setQ] = useState("");
  const [debouncedQ, setDebouncedQ] = useState("");
  const [country, setCountry] = useState("all");
  const [location, setLocation] = useState("");
  const [debouncedLocation, setDebouncedLocation] = useState("");
  const [workMode, setWorkMode] = useState<WorkModeFilter>("all");
  const [jobType, setJobType] = useState("all");
  const [company, setCompany] = useState("");
  const [site, setSite] = useState("all");
  const [directAts, setDirectAts] = useState("all");
  const [currency, setCurrency] = useState("all");
  const [runId, setRunId] = useState<number | null>(null);
  const [directOnly, setDirectOnly] = useState(false);
  const [hasSalary, setHasSalary] = useState(false);
  const [maxAgeDays, setMaxAgeDays] = useState<number | null>(null);
  const [minQuality, setMinQuality] = useState<number | null>(null);
  const [sort, setSort] = useState<SortOption>("quality");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(25);

  // Live scraping preferences
  const [scrapeSites, setScrapeSites] = useState<string[]>(["indeed", "linkedin"]);
  const [scrapeHoursOld, setScrapeHoursOld] = useState<number>(72);
  const [scrapeResultsWanted, setScrapeResultsWanted] = useState<number>(15);
  const [scrapeFetchDesc, setScrapeFetchDesc] = useState<boolean>(false);
  const [activeTask, setActiveTask] = useState<ScrapeTaskStatus | null>(null);
  const [lastScrapeResult, setLastScrapeResult] = useState<ScrapeResponse | null>(null);

  // Interaction state
  const [selectedIds, setSelectedIds] = useState<number[]>([]);
  const [focusedIndex, setFocusedIndex] = useState<number>(-1);
  const [drawerJob, setDrawerJob] = useState<JobDetail | null>(null);
  const [drawerLoading, setDrawerLoading] = useState(false);
  const [blocklistOpen, setBlocklistOpen] = useState(false);
  const [blockRules, setBlockRules] = useState<BlockRule[]>([]);
  const [toast, setToast] = useState<string | null>(null);

  const searchInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("pala-theme", theme);
  }, [theme]);

  useEffect(() => {
    void fetchCountries()
      .then((res) => setCountries(res.countries))
      .catch(() => {});
  }, []);

  useEffect(() => {
    const id = window.setTimeout(() => {
      setDebouncedQ(q);
      setPage(1);
    }, 200);
    return () => window.clearTimeout(id);
  }, [q]);

  useEffect(() => {
    const id = window.setTimeout(() => {
      setDebouncedLocation(location);
      setPage(1);
    }, 200);
    return () => window.clearTimeout(id);
  }, [location]);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
  }, []);

  useEffect(() => {
    if (!toast) return;
    const id = window.setTimeout(() => setToast(null), 3200);
    return () => window.clearTimeout(id);
  }, [toast]);

  const loadAll = useCallback(async () => {
    setLoading(true);
    setError(null);
    const queryParams = {
      q: debouncedQ,
      status,
      country,
      location: debouncedLocation,
      work_mode: workMode,
      job_type: jobType,
      company,
      site,
      direct_ats: directAts,
      currency,
      run_id: runId,
      direct_only: directOnly,
      has_salary: hasSalary,
      max_age_days: maxAgeDays,
      min_quality: minQuality,
      sort,
      page,
      page_size: pageSize,
    };
    try {
      const [statsRes, facetsRes, jobsRes] = await Promise.all([
        fetchStats(),
        fetchFacets(queryParams),
        fetchJobs(queryParams),
      ]);
      setStats(statsRes);
      setFacets(facetsRes);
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
    country,
    debouncedLocation,
    workMode,
    jobType,
    company,
    site,
    directAts,
    currency,
    runId,
    directOnly,
    hasSalary,
    maxAgeDays,
    minQuality,
    sort,
    page,
    pageSize,
  ]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  // Poll active scrape task every 450ms for live animated progress
  useEffect(() => {
    if (!activeTask) return;
    if (activeTask.phase === "done" || activeTask.phase === "error") return;

    let cancelled = false;
    const timer = window.setInterval(async () => {
      try {
        const next = await pollScrapeStatus(activeTask.task_id);
        if (cancelled) return;
        if (next.phase === "done") {
          setActiveTask(null);
          if (next.result) {
            setLastScrapeResult(next.result);
            setStatus("nuevo");
            setRunId(next.result.run_id);
            setQ("");
            setDebouncedQ("");
            setPage(1);
            showToast(
              `Corrida #${next.result.run_id}: ${next.result.inserted} nuevas · ${next.result.updated} duplicadas · ${next.result.quarantined} en cuarentena`
            );
          }
          await loadAll();
        } else if (next.phase === "error") {
          setActiveTask(null);
          const msg = next.error || next.message || "Error consultando portales";
          setError(msg);
          showToast(msg);
        } else {
          setActiveTask(next);
        }
      } catch (err) {
        if (!cancelled) {
          setActiveTask(null);
          setError(err instanceof Error ? err.message : "Se perdió conexión con la búsqueda");
        }
      }
    }, 450);

    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [activeTask, loadAll, showToast]);

  const handleTriggerScrape = useCallback(async () => {
    const term = q.trim();
    if (!term || activeTask) return;
    setError(null);
    setLastScrapeResult(null);
    try {
      const task = await startLiveScrape({
        search_term: term,
        country: country !== "all" ? country : undefined,
        location: location.trim() || undefined,
        work_mode: workMode,
        job_type: jobType !== "all" ? jobType : undefined,
        site_name: scrapeSites,
        is_remote: workMode === "remoto",
        hours_old: scrapeHoursOld > 0 ? scrapeHoursOld : undefined,
        results_wanted: scrapeResultsWanted,
        fetch_description: scrapeFetchDesc,
      });
      setActiveTask(task);
    } catch (err) {
      const msg = err instanceof Error ? err.message : "No se pudo iniciar la búsqueda";
      setError(msg);
      showToast(msg);
    }
  }, [
    q,
    activeTask,
    country,
    location,
    workMode,
    jobType,
    scrapeSites,
    scrapeHoursOld,
    scrapeResultsWanted,
    scrapeFetchDesc,
    showToast,
  ]);

  const openDetail = useCallback(
    async (id: number) => {
      setDrawerLoading(true);
      try {
        const detail = await fetchJobDetail(id);
        setDrawerJob(detail);
      } catch (err) {
        showToast(err instanceof Error ? err.message : "No se pudo abrir la oferta");
      } finally {
        setDrawerLoading(false);
      }
    },
    [showToast]
  );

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
    async (targetCompany: string) => {
      try {
        const res = await createBlockRule({
          kind: "company",
          pattern: targetCompany,
          reason: "Bloqueada desde revisión de ofertas",
        });
        setDrawerJob(null);
        showToast(
          `Empresa "${targetCompany}" bloqueada (${res.retroactively_quarantined} ofertas en cuarentena)`
        );
        await loadAll();
      } catch (err) {
        showToast(err instanceof Error ? err.message : "Error bloqueando empresa");
      }
    },
    [loadAll, showToast]
  );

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
    setCountry("all");
    setLocation("");
    setDebouncedLocation("");
    setWorkMode("all");
    setJobType("all");
    setCompany("");
    setSite("all");
    setDirectAts("all");
    setCurrency("all");
    setRunId(null);
    setDirectOnly(false);
    setHasSalary(false);
    setMaxAgeDays(null);
    setMinQuality(null);
    setSort("quality");
    setPage(1);
  }

  const isScraping = activeTask !== null;

  return (
    <div className="app-shell">
      <TopBar
        stats={stats}
        loading={loading || isScraping}
        theme={theme}
        onToggleTheme={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}
        onRefresh={() => void loadAll()}
        onOpenBlocklist={() => void openBlocklist()}
      />

      <main className="container main-content">
        <FilterBar
          searchInputRef={searchInputRef}
          stats={stats}
          facets={facets}
          countries={countries}
          status={status}
          q={q}
          country={country}
          location={location}
          workMode={workMode}
          jobType={jobType}
          company={company}
          site={site}
          directAts={directAts}
          currency={currency}
          runId={runId}
          directOnly={directOnly}
          hasSalary={hasSalary}
          maxAgeDays={maxAgeDays}
          minQuality={minQuality}
          sort={sort}
          runs={stats?.recent_runs ?? []}
          scrapeSites={scrapeSites}
          scrapeHoursOld={scrapeHoursOld}
          scrapeResultsWanted={scrapeResultsWanted}
          scrapeFetchDesc={scrapeFetchDesc}
          scraping={isScraping}
          onScrapeSitesChange={setScrapeSites}
          onScrapeHoursOldChange={setScrapeHoursOld}
          onScrapeResultsWantedChange={setScrapeResultsWanted}
          onScrapeFetchDescToggle={() => setScrapeFetchDesc((v) => !v)}
          onTriggerScrape={() => void handleTriggerScrape()}
          onStatusChange={(s) => {
            setStatus(s);
            setPage(1);
          }}
          onQueryChange={setQ}
          onCountryChange={(c) => {
            setCountry(c);
            setLocation("");
            setDebouncedLocation("");
            setPage(1);
          }}
          onLocationChange={setLocation}
          onWorkModeChange={(m) => {
            setWorkMode(m);
            setPage(1);
          }}
          onJobTypeChange={(jt) => {
            setJobType(jt);
            setPage(1);
          }}
          onCompanyChange={(co) => {
            setCompany(co);
            setPage(1);
          }}
          onSiteChange={(v) => {
            setSite(v);
            setPage(1);
          }}
          onDirectAtsChange={(v) => {
            setDirectAts(v);
            setPage(1);
          }}
          onCurrencyChange={(v) => {
            setCurrency(v);
            setPage(1);
          }}
          onRunChange={(v) => {
            setRunId(v);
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
          onMaxAgeDaysChange={(d) => {
            setMaxAgeDays(d);
            setPage(1);
          }}
          onMinQualityChange={(mq) => {
            setMinQuality(mq);
            setPage(1);
          }}
          onSortChange={(v) => {
            setSort(v);
            setPage(1);
          }}
          onResetFilters={resetFilters}
        />

        {activeTask && <ScrapeProgress task={activeTask} />}

        {lastScrapeResult && !activeTask && (
          <div
            className="callout"
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              gap: 10,
              flexWrap: "wrap",
              borderColor: "var(--accent-border)",
            }}
          >
            <span>
              Última búsqueda <strong className="mono">#{lastScrapeResult.run_id}</strong> (
              <strong>{lastScrapeResult.label}</strong>):{" "}
              <strong className="mono">{lastScrapeResult.total_raw}</strong> scrapeadas ·{" "}
              <strong className="mono">{lastScrapeResult.inserted}</strong> nuevas ·{" "}
              <strong className="mono">{lastScrapeResult.updated}</strong> duplicadas ·{" "}
              <strong className="mono">{lastScrapeResult.quarantined}</strong> en cuarentena.
              {lastScrapeResult.errors &&
                Object.keys(lastScrapeResult.errors).length > 0 && (
                  <span style={{ color: "var(--danger)", marginLeft: 8 }}>
                    Portales con error:{" "}
                    {Object.entries(lastScrapeResult.errors)
                      .map(([k, v]) => `${k} (${v})`)
                      .join(", ")}
                  </span>
                )}
            </span>
            <button
              type="button"
              className="btn btn-icon btn-ghost btn-sm"
              onClick={() => setLastScrapeResult(null)}
              aria-label="Cerrar resumen"
            >
              <X size={13} />
            </button>
          </div>
        )}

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
            <strong>Error:</strong> {error}
          </div>
        )}

        <section className="list-frame" aria-label="Listado de ofertas">
          {(loading || isScraping) && <div className="loading-strip" />}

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
            <div>Oferta · País · Modalidad · Señales</div>
            <div>Fecha · Portal</div>
            <div style={{ textAlign: "right" }}>Enlace · Triage</div>
          </div>

          {isScraping || (loading && data.items.length === 0) ? (
            <SkeletonRows count={6} />
          ) : data.items.length === 0 ? (
            <div className="empty-state">
              <p className="empty-title">
                {q.trim()
                  ? `Sin coincidencias guardadas para "${q.trim()}"`
                  : "No hay ofertas para los filtros seleccionados"}
              </p>
              <p className="empty-desc">
                {q.trim()
                  ? "Presiona Enter o el botón inferior para buscar en vivo en los portales con los filtros de país, ubicación y modalidad que elegiste."
                  : "Escribe cualquier rol, habilidad o área en el buscador superior y presiona \"Buscar en portales\", o ajusta los filtros activos."}
              </p>
              <div className="filter-row" style={{ justifyContent: "center", marginTop: 6 }}>
                {q.trim() && (
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => void handleTriggerScrape()}
                  >
                    <Radar size={14} />
                    <span>
                      Buscar &quot;{q.trim()}&quot; en portales ahora
                    </span>
                  </button>
                )}
                <button
                  type="button"
                  className="btn"
                  onClick={resetFilters}
                >
                  <RotateCcw size={13} />
                  <span>Limpiar filtros</span>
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
                onCorrelateCompany={(co) => {
                  setCompany(co);
                  setPage(1);
                }}
                onCorrelateLocation={(loc) => {
                  setLocation(loc);
                  setDebouncedLocation(loc);
                  setPage(1);
                }}
                onCorrelateWorkMode={(m: WorkMode) => {
                  setWorkMode(m);
                  setPage(1);
                }}
                onCorrelateAts={(ats) => {
                  setDirectAts(ats);
                  setPage(1);
                }}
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
        onBlockCompany={(co) => void handleBlockCompanyFromDrawer(co)}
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
