import { AnimatePresence, motion } from "framer-motion";
import { Menu, Search } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Toaster, toast } from "sonner";
import {
  bulkUpdateStatus,
  createBlockRule,
  expandSearchTerms,
  fetchCountries,
  fetchFacets,
  fetchJobDetail,
  fetchJobs,
  fetchProfiles,
  fetchSettings,
  fetchStats,
  patchJob,
  pollScrapeStatus,
  startLiveScrape,
  translateJob,
  updateSettings,
} from "./api";
import { CommandPalette } from "./components/CommandPalette";
import { ExploreView } from "./components/ExploreView";
import { InterviewView } from "./components/InterviewView";
import { JobDrawer } from "./components/JobDrawer";
import { ProfilesCvView } from "./components/ProfilesCvView";
import { SettingsView } from "./components/SettingsView";
import { Sidebar } from "./components/Sidebar";
import type {
  AppSection,
  AppSettings,
  CountryInfo,
  FacetsResponse,
  JobDetail,
  JobStatus,
  PaginatedJobs,
  ProfileRecord,
  ScrapeResponse,
  ScrapeTaskStatus,
  SortOption,
  StatsResponse,
  StatusFilter,
  WorkModeFilter,
} from "./types";

function detectBrowserCountrySlug(): string {
  try {
    const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || "";
    const map: Record<string, string> = {
      "America/Bogota": "colombia",
      "America/Lima": "peru",
      "America/Mexico_City": "mexico",
      "America/Monterrey": "mexico",
      "America/Guadalajara": "mexico",
      "America/Argentina/Buenos_Aires": "argentina",
      "America/Santiago": "chile",
      "America/Sao_Paulo": "brazil",
      "America/Guayaquil": "ecuador",
      "America/Montevideo": "uruguay",
      "America/Costa_Rica": "costa rica",
      "America/Panama": "panama",
      "America/Caracas": "venezuela",
      "Europe/Madrid": "spain",
      "Europe/London": "uk",
      "Europe/Berlin": "germany",
      "Europe/Paris": "france",
      "Europe/Lisbon": "portugal",
      "Australia/Sydney": "australia",
      "Australia/Melbourne": "australia",
      "Australia/Brisbane": "australia",
      "Australia/Perth": "australia",
      "America/Toronto": "canada",
      "America/Vancouver": "canada",
      "America/New_York": "usa",
      "America/Los_Angeles": "usa",
      "America/Chicago": "usa",
    };
    return map[tz] ?? "";
  } catch {
    return "";
  }
}

export function App() {
  const [theme, setTheme] = useState<"light" | "dark">(() => {
    const saved = localStorage.getItem("pala-theme");
    if (saved === "dark" || saved === "light") return saved;
    return "light";
  });

  const [section, setSection] = useState<AppSection>("explore");
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [cmdkOpen, setCmdkOpen] = useState(false);

  const [countries, setCountries] = useState<CountryInfo[]>([]);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [profiles, setProfiles] = useState<ProfileRecord[]>([]);
  const [activeProfileId, setActiveProfileId] = useState<number | null>(null);
  const [pendingJobForCv, setPendingJobForCv] = useState<JobDetail | null>(null);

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

  // Neutral, zero-hardcode Explore filter state
  const [status, setStatus] = useState<StatusFilter>("nuevo");
  const [q, setQ] = useState("");
  const [debouncedQ, setDebouncedQ] = useState("");
  const [country, setCountry] = useState("all");
  const [city, setCity] = useState("");
  const [accessibleOnly, setAccessibleOnly] = useState(true);
  const [includeIntlRemote, setIncludeIntlRemote] = useState(true);
  const [relatedTerms, setRelatedTerms] = useState<string[]>([]);
  const [expandingTerms, setExpandingTerms] = useState(false);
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

  // Live scraping state (default 14 days = 336h so non-software careers get rich coverage)
  const [scrapeSites, setScrapeSites] = useState<string[]>(["indeed", "linkedin"]);
  const [scrapeHoursOld, setScrapeHoursOld] = useState<number>(336);
  const [scrapeResultsWanted, setScrapeResultsWanted] = useState<number>(15);
  const [scrapeFetchDesc, setScrapeFetchDesc] = useState<boolean>(false);
  const [activeTask, setActiveTask] = useState<ScrapeTaskStatus | null>(null);
  const [lastScrapeResult, setLastScrapeResult] = useState<ScrapeResponse | null>(null);
  const [refreshTick, setRefreshTick] = useState(0);

  // Selection & drawer state
  const [selectedIds, setSelectedIds] = useState<number[]>([]);
  const [focusedIndex, setFocusedIndex] = useState<number>(-1);
  const [drawerJob, setDrawerJob] = useState<JobDetail | null>(null);
  const [drawerLoading, setDrawerLoading] = useState(false);
  const [translating, setTranslating] = useState(false);

  const searchInputRef = useRef<HTMLInputElement | null>(null);
  const reqSeqRef = useRef(0);

  const activeProfile = useMemo(
    () => profiles.find((p) => p.id === activeProfileId) ?? null,
    [profiles, activeProfileId]
  );

  useEffect(() => {
    const safeTheme = theme === "light" ? "light" : "dark";
    document.documentElement.dataset.theme = safeTheme;
    localStorage.setItem("pala-theme", safeTheme);
  }, [theme]);

  const refreshProfiles = useCallback(async () => {
    try {
      const res = await fetchProfiles();
      setProfiles(res.profiles);
    } catch {
      // ignore initial error
    }
  }, []);

  useEffect(() => {
    void Promise.all([fetchCountries(), fetchSettings(), fetchProfiles()])
      .then(async ([cRes, sRes, pRes]) => {
        setCountries(cRes.countries);
        setProfiles(pRes.profiles);
        if (!sRes.home_country) {
          const detected = detectBrowserCountrySlug();
          if (detected) {
            try {
              const saved = await updateSettings({ home_country: detected });
              setSettings(saved);
              return;
            } catch {
              // fallback below
            }
          }
        }
        setSettings(sRes);
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    const id = window.setTimeout(() => {
      setDebouncedQ(q);
      setPage(1);
    }, 180);
    return () => window.clearTimeout(id);
  }, [q]);

  const loadExplore = useCallback(async () => {
    const seq = ++reqSeqRef.current;
    setLoading(true);
    const homeCountry = settings?.home_country ?? "";
    const params = {
      q: debouncedQ,
      status,
      country,
      city,
      accessible_for:
        country === "all" && accessibleOnly && homeCountry ? homeCountry : undefined,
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
        fetchFacets(params),
        fetchJobs(params),
      ]);
      // Discard out-of-order stale responses
      if (seq !== reqSeqRef.current) return;
      setStats(statsRes);
      setFacets(facetsRes);
      setData(jobsRes);
      setSelectedIds([]);
      setFocusedIndex(jobsRes.items.length > 0 ? 0 : -1);
    } catch (err) {
      if (seq === reqSeqRef.current) {
        toast.error(err instanceof Error ? err.message : "Error cargando ofertas");
      }
    } finally {
      if (seq === reqSeqRef.current) {
        setLoading(false);
      }
    }
  }, [
    debouncedQ,
    status,
    country,
    city,
    accessibleOnly,
    settings?.home_country,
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
    refreshTick,
  ]);

  useEffect(() => {
    void loadExplore();
  }, [loadExplore]);

  // Poll live scrape task
  useEffect(() => {
    if (!activeTask || activeTask.phase === "done" || activeTask.phase === "error") {
      return;
    }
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
            setRefreshTick((t) => t + 1);
            toast.success(
              `Corrida #${next.result.run_id}: ${next.result.inserted} nuevas · ${next.result.updated} actualizadas · ${next.result.quarantined} en cuarentena`
            );
          } else {
            setRefreshTick((t) => t + 1);
          }
        } else if (next.phase === "error") {
          setActiveTask(null);
          toast.error(next.error || next.message || "Error consultando portales");
        } else {
          setActiveTask(next);
        }
      } catch {
        if (!cancelled) {
          setActiveTask(null);
          toast.error("Se perdió la conexión con el scraping");
        }
      }
    }, 450);

    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [activeTask, loadExplore]);

  const handleTriggerScrape = useCallback(
    async (
      overrideTerm?: string,
      overrideCountry?: string,
      overrideCity?: string,
      overrideMode?: WorkModeFilter
    ) => {
      const term = (overrideTerm ?? q).trim();
      if (!term || activeTask) return;
      const effCountry =
        overrideCountry ??
        (country !== "all" ? country : settings?.home_country || "all");
      const effCity = overrideCity ?? city;
      const effMode = overrideMode ?? workMode;

      setLastScrapeResult(null);
      try {
        const task = await startLiveScrape({
          search_term: term,
          country: effCountry !== "all" ? effCountry : undefined,
          location: effCity.trim() || undefined,
          work_mode: effMode,
          job_type: jobType !== "all" ? jobType : undefined,
          site_name: scrapeSites,
          is_remote: effMode === "remoto",
          hours_old: scrapeHoursOld > 0 ? scrapeHoursOld : undefined,
          results_wanted: scrapeResultsWanted,
          fetch_description: scrapeFetchDesc,
          include_international_remote: includeIntlRemote && !effCity.trim(),
        });
        setActiveTask(task);
      } catch (err) {
        toast.error(err instanceof Error ? err.message : "No se pudo iniciar la búsqueda");
      }
    },
    [
      q,
      activeTask,
      country,
      settings?.home_country,
      city,
      workMode,
      jobType,
      scrapeSites,
      scrapeHoursOld,
      scrapeResultsWanted,
      scrapeFetchDesc,
      includeIntlRemote,
    ]
  );

  const handleExpandRelated = useCallback(async () => {
    const term = q.trim();
    if (!term || expandingTerms) return;
    setExpandingTerms(true);
    try {
      const ctrySlug = country !== "all" ? country : settings?.home_country || "";
      const ctryLabel = countries.find((c) => c.slug === ctrySlug)?.label;
      const res = await expandSearchTerms({ query: term, country: ctryLabel });
      const unique = Array.from(
        new Set(
          [...res.related_terms, res.international_en]
            .map((s) => s.trim())
            .filter((s) => s && s.toLowerCase() !== term.toLowerCase())
        )
      ).slice(0, 5);
      setRelatedTerms(unique);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "No se pudieron sugerir relacionados");
    } finally {
      setExpandingTerms(false);
    }
  }, [q, expandingTerms, country, settings?.home_country, countries]);

  const handleActivateProfile = useCallback(
    (p: ProfileRecord, runScrapeNow = false) => {
      setActiveProfileId(p.id);
      const nextCountry = p.preferred_country ? p.preferred_country : "all";
      const nextCity = p.preferred_city ?? "";
      const nextMode = (p.preferred_work_mode || "all") as WorkModeFilter;
      setCountry(nextCountry);
      setCity(nextCity);
      setWorkMode(nextMode);
      setRunId(null);
      setPage(1);
      setSection("explore");
      if (runScrapeNow && p.search_queries.length > 0) {
        void handleTriggerScrape(p.search_queries[0], nextCountry, nextCity, nextMode);
      } else {
        toast.success(`Perfil activo: ${p.name}`);
      }
    },
    [handleTriggerScrape]
  );

  const openDetail = useCallback(async (id: number) => {
    setDrawerLoading(true);
    try {
      const detail = await fetchJobDetail(id);
      setDrawerJob(detail);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "No se pudo abrir la oferta");
    } finally {
      setDrawerLoading(false);
    }
  }, []);

  const handleTranslateJob = useCallback(
    async (id: number) => {
      if (!settings?.has_api_key) {
        toast.error("Configura tu GEMINI_API_KEY en Ajustes e IA para traducir.");
        setSection("settings");
        setDrawerJob(null);
        return;
      }
      setTranslating(true);
      try {
        const updated = await translateJob(id);
        setDrawerJob(updated);
        await loadExplore();
      } catch (err) {
        toast.error(err instanceof Error ? err.message : "Error traduciendo oferta");
      } finally {
        setTranslating(false);
      }
    },
    [settings?.has_api_key, loadExplore]
  );

  const handleQuickStatus = useCallback(
    async (id: number, nextStatus: JobStatus) => {
      try {
        const updated = await patchJob(id, { status: nextStatus });
        if (drawerJob?.id === id) setDrawerJob(updated);
        const labels: Record<JobStatus, string> = {
          nuevo: "Restaurada a bandeja",
          guardado: "Guardada",
          aplicado: "Marcada como aplicada",
          slop_auto: "Enviada a cuarentena",
          descartado: "Descartada como slop",
        };
        toast.success(labels[nextStatus]);
        await loadExplore();
      } catch (err) {
        toast.error(err instanceof Error ? err.message : "Error actualizando oferta");
      }
    },
    [drawerJob?.id, loadExplore]
  );

  const handleSaveNotes = useCallback(async (id: number, notes: string) => {
    try {
      const updated = await patchJob(id, { notes });
      setDrawerJob(updated);
      toast.success("Notas guardadas");
    } catch {
      toast.error("Error guardando notas");
    }
  }, []);

  const handleBlockCompany = useCallback(
    async (co: string) => {
      try {
        const res = await createBlockRule({
          kind: "company",
          pattern: co,
          reason: "Bloqueada desde revisión",
        });
        setDrawerJob(null);
        toast.success(
          `Empresa "${co}" bloqueada (${res.retroactively_quarantined} ofertas en cuarentena)`
        );
        await loadExplore();
      } catch {
        toast.error("Error bloqueando empresa");
      }
    },
    [loadExplore]
  );

  const handleBulkStatus = useCallback(
    async (nextStatus: JobStatus) => {
      if (selectedIds.length === 0) return;
      try {
        const res = await bulkUpdateStatus(selectedIds, nextStatus);
        toast.success(`${res.updated} ofertas actualizadas`);
        await loadExplore();
      } catch {
        toast.error("Error en acción masiva");
      }
    },
    [selectedIds, loadExplore]
  );

  // Global keyboard shortcuts (Ctrl+K, /, j, k, s, x, o, Esc)
  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCmdkOpen((v) => !v);
        return;
      }

      if (e.key === "Escape") {
        if (cmdkOpen) setCmdkOpen(false);
        else if (drawerJob) setDrawerJob(null);
        return;
      }

      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || cmdkOpen) {
        return;
      }

      if (section !== "explore") return;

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
  }, [cmdkOpen, drawerJob, section, data.items, focusedIndex, openDetail, handleQuickStatus]);

  function resetFilters() {
    setQ("");
    setDebouncedQ("");
    setCountry("all");
    setCity("");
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

  return (
    <>
      <Toaster position="bottom-right" theme={theme} richColors={false} />

      <div className="workspace-shell">
        {/* Mobile Header */}
        <div className="mobile-bar">
        <button
          type="button"
          className="btn btn-icon btn-ghost"
          onClick={() => setMobileMenuOpen(true)}
          aria-label="Abrir menú"
        >
          <Menu size={18} />
        </button>
        <span className="wordmark" style={{ fontSize: 22 }}>
          pala
        </span>
        <button
          type="button"
          className="btn btn-icon btn-ghost"
          onClick={() => setCmdkOpen(true)}
          aria-label="Abrir búsqueda rápida"
        >
          <Search size={17} />
        </button>
      </div>

      <Sidebar
        section={section}
        mobileOpen={mobileMenuOpen}
        stats={stats}
        settings={settings}
        profiles={profiles}
        activeProfileId={activeProfileId}
        theme={theme}
        onSelectSection={setSection}
        onSelectProfile={(id) => {
          if (id === null) {
            setActiveProfileId(null);
          } else {
            const p = profiles.find((x) => x.id === id);
            if (p) handleActivateProfile(p, false);
          }
        }}
        onOpenCmdk={() => setCmdkOpen(true)}
        onToggleTheme={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}
        onCloseMobile={() => setMobileMenuOpen(false)}
      />

      <main className="canvas">
        <AnimatePresence mode="wait">
          <motion.div
            key={section}
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.16 }}
          >
            {section === "explore" && (
              <ExploreView
                searchInputRef={searchInputRef}
                countries={countries}
                stats={stats}
                facets={facets}
                data={data}
                loading={loading}
                activeProfile={activeProfile}
                status={status}
                q={q}
                country={country}
                city={city}
                homeCountry={settings?.home_country ?? ""}
                accessibleOnly={accessibleOnly}
                includeIntlRemote={includeIntlRemote}
                hasGeminiKey={Boolean(settings?.has_api_key)}
                relatedTerms={relatedTerms}
                expandingTerms={expandingTerms}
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
                scrapeSites={scrapeSites}
                scrapeHoursOld={scrapeHoursOld}
                scrapeResultsWanted={scrapeResultsWanted}
                scrapeFetchDesc={scrapeFetchDesc}
                activeTask={activeTask}
                lastScrapeResult={lastScrapeResult}
                selectedIds={selectedIds}
                focusedIndex={focusedIndex}
                onStatusChange={(s) => {
                  setStatus(s);
                  setPage(1);
                }}
                onQueryChange={setQ}
                onCountryChange={(c) => {
                  setCountry(c);
                  setCity("");
                  setPage(1);
                }}
                onCityChange={(c) => {
                  setCity(c);
                  setPage(1);
                }}
                onAccessibleOnlyToggle={() => {
                  setAccessibleOnly((v) => !v);
                  setPage(1);
                }}
                onIncludeIntlRemoteToggle={() => setIncludeIntlRemote((v) => !v)}
                onExpandRelated={() => void handleExpandRelated()}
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
                onMinQualityChange={(m) => {
                  setMinQuality(m);
                  setPage(1);
                }}
                onSortChange={(s) => {
                  setSort(s);
                  setPage(1);
                }}
                onPageChange={setPage}
                onPageSizeChange={(ps) => {
                  setPageSize(ps);
                  setPage(1);
                }}
                onScrapeSitesChange={setScrapeSites}
                onScrapeHoursOldChange={setScrapeHoursOld}
                onScrapeResultsWantedChange={setScrapeResultsWanted}
                onScrapeFetchDescToggle={() => setScrapeFetchDesc((v) => !v)}
                onTriggerScrape={(term) => void handleTriggerScrape(term)}
                onDismissLastScrape={() => setLastScrapeResult(null)}
                onResetFilters={resetFilters}
                onRefresh={() => void loadExplore()}
                onToggleSelect={(id) =>
                  setSelectedIds((prev) =>
                    prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
                  )
                }
                onToggleSelectAll={() =>
                  setSelectedIds(
                    selectedIds.length === data.items.length
                      ? []
                      : data.items.map((x) => x.id)
                  )
                }
                onClearSelection={() => setSelectedIds([])}
                onBulkStatus={(s) => void handleBulkStatus(s)}
                onOpenDetail={(id) => void openDetail(id)}
                onQuickStatus={(id, s) => void handleQuickStatus(id, s)}
              />
            )}

            {section === "interview" && (
              <InterviewView
                hasGeminiKey={Boolean(settings?.has_api_key)}
                onGoToSettings={() => setSection("settings")}
                onSynthesized={async () => {
                  await refreshProfiles();
                  setSection("profiles");
                }}
              />
            )}

            {section === "profiles" && (
              <ProfilesCvView
                profiles={profiles}
                hasGeminiKey={Boolean(settings?.has_api_key)}
                pendingJobForCv={pendingJobForCv}
                onClearPendingJob={() => setPendingJobForCv(null)}
                onRefreshProfiles={refreshProfiles}
                onSearchWithProfile={(p) => handleActivateProfile(p, true)}
                onGoToSettings={() => setSection("settings")}
              />
            )}

            {section === "settings" && (
              <SettingsView
                settings={settings}
                countries={countries}
                runs={stats?.recent_runs ?? []}
                onSettingsUpdated={setSettings}
                onBlocklistChanged={loadExplore}
              />
            )}
          </motion.div>
        </AnimatePresence>
      </main>
      </div>

      <JobDrawer
        job={drawerJob}
        loading={drawerLoading}
        hasGeminiKey={Boolean(settings?.has_api_key)}
        autoTranslate={Boolean(settings?.auto_translate)}
        translating={translating}
        onClose={() => setDrawerJob(null)}
        onTranslate={handleTranslateJob}
        onUpdateStatus={(id, s) => void handleQuickStatus(id, s)}
        onSaveNotes={(id, n) => void handleSaveNotes(id, n)}
        onBlockCompany={(co) => void handleBlockCompany(co)}
        onGenerateCvForJob={(job) => {
          setPendingJobForCv(job);
          setDrawerJob(null);
          setSection("profiles");
        }}
      />

      <CommandPalette
        open={cmdkOpen}
        onClose={() => setCmdkOpen(false)}
        countries={countries}
        cities={facets?.cities ?? []}
        profiles={profiles}
        theme={theme}
        onNavigate={setSection}
        onPickCountry={(slug) => {
          setCountry(slug);
          setCity("");
          setPage(1);
        }}
        onPickCity={(c) => {
          setCity(c);
          setPage(1);
        }}
        onActivateProfile={(p) => handleActivateProfile(p, false)}
        onToggleTheme={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}
      />
    </>
  );
}
