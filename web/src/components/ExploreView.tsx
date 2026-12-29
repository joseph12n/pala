import * as Popover from "@radix-ui/react-popover";
import {
  AlertTriangle,
  Bookmark,
  CheckCircle2,
  ExternalLink,
  Languages,
  Loader2,
  Radar,
  RefreshCw,
  RotateCcw,
  Search,
  SlidersHorizontal,
  Sparkles,
  Trash2,
  X,
} from "lucide-react";
import { type FormEvent, type RefObject } from "react";
import type {
  CountryInfo,
  FacetsResponse,
  JobStatus,
  PaginatedJobs,
  ProfileRecord,
  ScrapeResponse,
  ScrapeTaskStatus,
  SortOption,
  StatsResponse,
  StatusFilter,
  WorkMode,
  WorkModeFilter,
} from "../types";
import { CityPicker, CountryPicker } from "./LocationPickers";
import { Pagination } from "./Pagination";
import { ScrapeProgress } from "./ScrapeProgress";
import { SkeletonRows } from "./SkeletonRows";

const ALL_BOARDS = [
  { id: "indeed", label: "Indeed" },
  { id: "linkedin", label: "LinkedIn" },
  { id: "glassdoor", label: "Glassdoor" },
  { id: "zip_recruiter", label: "ZipRecruiter" },
  { id: "seek", label: "SEEK" },
  { id: "naukri", label: "Naukri" },
  { id: "hellowork", label: "HelloWork" },
  { id: "bayt", label: "Bayt" },
  { id: "bdjobs", label: "BDJobs" },
];

const MODE_LABELS: Record<WorkMode, string> = {
  remoto: "Remoto",
  hibrido: "Híbrido",
  presencial: "Presencial",
  no_especificado: "Modalidad N/D",
};

interface ExploreViewProps {
  searchInputRef: RefObject<HTMLInputElement | null>;
  countries: CountryInfo[];
  stats: StatsResponse | null;
  facets: FacetsResponse | null;
  data: PaginatedJobs;
  loading: boolean;
  activeProfile: ProfileRecord | null;
  // Filters
  status: StatusFilter;
  q: string;
  country: string;
  city: string;
  homeCountry: string;
  accessibleOnly: boolean;
  includeIntlRemote: boolean;
  hasGeminiKey: boolean;
  relatedTerms: string[];
  expandingTerms: boolean;
  workMode: WorkModeFilter;
  jobType: string;
  company: string;
  site: string;
  directAts: string;
  currency: string;
  runId: number | null;
  directOnly: boolean;
  hasSalary: boolean;
  maxAgeDays: number | null;
  minQuality: number | null;
  sort: SortOption;
  // Scrape
  scrapeSites: string[];
  scrapeHoursOld: number;
  scrapeResultsWanted: number;
  scrapeFetchDesc: boolean;
  activeTask: ScrapeTaskStatus | null;
  lastScrapeResult: ScrapeResponse | null;
  // Selection
  selectedIds: number[];
  focusedIndex: number;
  // Handlers
  onStatusChange: (s: StatusFilter) => void;
  onQueryChange: (q: string) => void;
  onCountryChange: (c: string) => void;
  onCityChange: (c: string) => void;
  onAccessibleOnlyToggle: () => void;
  onIncludeIntlRemoteToggle: () => void;
  onExpandRelated: () => void;
  onWorkModeChange: (m: WorkModeFilter) => void;
  onJobTypeChange: (jt: string) => void;
  onCompanyChange: (co: string) => void;
  onSiteChange: (s: string) => void;
  onDirectAtsChange: (ats: string) => void;
  onCurrencyChange: (cur: string) => void;
  onRunChange: (id: number | null) => void;
  onDirectOnlyToggle: () => void;
  onHasSalaryToggle: () => void;
  onMaxAgeDaysChange: (d: number | null) => void;
  onMinQualityChange: (m: number | null) => void;
  onSortChange: (s: SortOption) => void;
  onPageChange: (p: number) => void;
  onPageSizeChange: (ps: number) => void;
  onScrapeSitesChange: (sites: string[]) => void;
  onScrapeHoursOldChange: (h: number) => void;
  onScrapeResultsWantedChange: (n: number) => void;
  onScrapeFetchDescToggle: () => void;
  onTriggerScrape: (overrideTerm?: string) => void;
  onDismissLastScrape: () => void;
  onResetFilters: () => void;
  onRefresh: () => void;
  onToggleSelect: (id: number) => void;
  onToggleSelectAll: () => void;
  onClearSelection: () => void;
  onBulkStatus: (s: JobStatus) => void;
  onOpenDetail: (id: number) => void;
  onQuickStatus: (id: number, s: JobStatus) => void;
}

export function ExploreView(props: ExploreViewProps) {
  const {
    searchInputRef,
    countries,
    stats,
    facets,
    data,
    loading,
    activeProfile,
    status,
    q,
    country,
    city,
    homeCountry,
    accessibleOnly,
    includeIntlRemote,
    hasGeminiKey,
    relatedTerms,
    expandingTerms,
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
    scrapeSites,
    scrapeHoursOld,
    scrapeResultsWanted,
    scrapeFetchDesc,
    activeTask,
    lastScrapeResult,
    selectedIds,
    focusedIndex,
  } = props;

  const isScraping = activeTask !== null;
  const counts = stats?.counts;
  const runs = stats?.recent_runs ?? [];

  const statusTabs: { key: StatusFilter; label: string; count: number; slop?: boolean }[] = [
    { key: "nuevo", label: "Bandeja", count: counts?.nuevo ?? 0 },
    { key: "guardado", label: "Guardadas", count: counts?.guardado ?? 0 },
    { key: "aplicado", label: "Aplicadas", count: counts?.aplicado ?? 0 },
    { key: "slop_auto", label: "Cuarentena", count: counts?.slop_auto ?? 0, slop: true },
    { key: "descartado", label: "Descartadas", count: counts?.descartado ?? 0 },
    { key: "all", label: "Todas", count: counts?.total ?? 0 },
  ];

  const extraFilterCount = [
    site !== "all",
    jobType !== "all",
    company !== "",
    directAts !== "all",
    currency !== "all",
    runId !== null,
    directOnly,
    hasSalary,
    maxAgeDays !== null,
    minQuality !== null,
  ].filter(Boolean).length;

  const activeTags: { label: string; onRemove: () => void }[] = [];
  if (q.trim()) activeTags.push({ label: `"${q.trim()}"`, onRemove: () => props.onQueryChange("") });
  if (country !== "all") {
    const lbl = countries.find((c) => c.slug === country)?.label ?? country;
    activeTags.push({ label: `País: ${lbl}`, onRemove: () => props.onCountryChange("all") });
  }
  if (city.trim()) activeTags.push({ label: `Ciudad: ${city.trim()}`, onRemove: () => props.onCityChange("") });
  if (workMode !== "all") {
    activeTags.push({
      label: `Modalidad: ${MODE_LABELS[workMode]}`,
      onRemove: () => props.onWorkModeChange("all"),
    });
  }
  if (site !== "all") activeTags.push({ label: `Portal: ${site}`, onRemove: () => props.onSiteChange("all") });
  if (jobType !== "all") activeTags.push({ label: `Contrato: ${jobType}`, onRemove: () => props.onJobTypeChange("all") });
  if (company.trim()) activeTags.push({ label: `Empresa: ${company.trim()}`, onRemove: () => props.onCompanyChange("") });
  if (directAts !== "all") activeTags.push({ label: `ATS: ${directAts}`, onRemove: () => props.onDirectAtsChange("all") });
  if (currency !== "all") activeTags.push({ label: `Moneda: ${currency}`, onRemove: () => props.onCurrencyChange("all") });
  if (runId !== null) {
    const lbl = runs.find((r) => r.id === runId)?.label ?? `#${runId}`;
    activeTags.push({ label: `Corrida: ${lbl}`, onRemove: () => props.onRunChange(null) });
  }
  if (directOnly) activeTags.push({ label: "Solo enlace directo", onRemove: props.onDirectOnlyToggle });
  if (hasSalary) activeTags.push({ label: "Con salario", onRemove: props.onHasSalaryToggle });
  if (maxAgeDays) activeTags.push({ label: `≤ ${maxAgeDays}d`, onRemove: () => props.onMaxAgeDaysChange(null) });
  if (minQuality) activeTags.push({ label: `Score ≥ ${minQuality}`, onRemove: () => props.onMinQualityChange(null) });

  const effectiveCountrySlug = country !== "all" ? country : homeCountry;
  const effectiveCountryInfo = countries.find((c) => c.slug === effectiveCountrySlug);
  const homeCountryLabel =
    countries.find((c) => c.slug === homeCountry)?.label ?? homeCountry;

  function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!q.trim() || isScraping) return;
    props.onTriggerScrape();
  }

  function toggleBoard(id: string) {
    if (scrapeSites.includes(id)) {
      if (scrapeSites.length > 1) {
        props.onScrapeSitesChange(scrapeSites.filter((s) => s !== id));
      }
    } else {
      props.onScrapeSitesChange([...scrapeSites, id]);
    }
  }

  return (
    <div className="canvas-inner">
      {/* Editorial Header */}
      <div className="page-header">
        <div>
          <h1 className="page-title">Explorar ofertas</h1>
          <p className="page-subtitle">
            Mostrando <strong className="mono">{data.total}</strong> con los filtros actuales ·{" "}
            {counts?.nuevo ?? 0} en bandeja · {counts?.with_direct_url ?? 0} enlace directo ·{" "}
            {counts?.with_salary ?? 0} con salario
          </p>
        </div>

        <button
          type="button"
          className="btn btn-sm btn-ghost"
          onClick={props.onRefresh}
          disabled={loading}
        >
          <RefreshCw
            size={13}
            style={loading ? { animation: "spin 0.9s linear infinite" } : undefined}
          />
          <span>Actualizar</span>
        </button>
      </div>

      {/* Active Profile Context Banner */}
      {activeProfile && (
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 12,
            flexWrap: "wrap",
            padding: "11px 16px",
            borderRadius: "var(--radius-md)",
            background: "var(--surface)",
            border: "1px solid var(--line-strong)",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 9, flexWrap: "wrap" }}>
            <Sparkles size={14} style={{ color: "var(--sage)" }} />
            <strong>{activeProfile.name}</strong>
            <span style={{ color: "var(--ink-2)", fontSize: 13 }}>
              {activeProfile.tagline}
            </span>
          </div>
          {activeProfile.search_queries.length > 0 && (
            <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
              {activeProfile.search_queries.slice(0, 3).map((sq) => (
                <button
                  key={sq}
                  type="button"
                  className="btn btn-sm"
                  disabled={isScraping}
                  onClick={() => props.onTriggerScrape(sq)}
                >
                  <Radar size={12} />
                  <span>Buscar &quot;{sq}&quot;</span>
                </button>
              ))}
            </div>
          )}
        </div>
      )}

      {/* Floating Unified Search Command Bar */}
      <form className="search-command" onSubmit={handleSubmit}>
        <div className="search-command-row">
          <div className="search-field" style={{ flex: "1 1 320px" }}>
            <Search size={15} style={{ color: "var(--ink-3)", flexShrink: 0 }} />
            <input
              ref={searchInputRef}
              type="text"
              placeholder="Buscar cualquier rol, área, empresa o tecnología (Enter para consultar portales)..."
              value={q}
              onChange={(e) => props.onQueryChange(e.target.value)}
            />
            {q && (
              <button
                type="button"
                className="btn btn-ghost btn-icon"
                style={{ width: 24, height: 24 }}
                onClick={() => props.onQueryChange("")}
                aria-label="Limpiar consulta"
              >
                <X size={13} />
              </button>
            )}
          </div>

          {hasGeminiKey && q.trim().length >= 2 && (
            <button
              type="button"
              className="btn"
              style={{ height: 38 }}
              disabled={expandingTerms || isScraping}
              onClick={props.onExpandRelated}
              title="Sugerir cargos y términos relacionados con Gemini"
            >
              {expandingTerms ? (
                <Loader2 size={13} style={{ animation: "spin 0.9s linear infinite" }} />
              ) : (
                <Sparkles size={13} />
              )}
              <span>Relacionados</span>
            </button>
          )}

          <button
            type="submit"
            className="btn btn-primary"
            style={{ height: 38, padding: "0 16px" }}
            disabled={isScraping || !q.trim()}
          >
            {isScraping ? (
              <>
                <Loader2 size={14} style={{ animation: "spin 0.9s linear infinite" }} />
                <span>Buscando...</span>
              </>
            ) : (
              <>
                <Radar size={14} />
                <span>Buscar en portales</span>
              </>
            )}
          </button>
        </div>

        <div className="search-command-row">
          <CountryPicker
            countries={countries}
            dbCounts={facets?.countries ?? []}
            value={country}
            onChange={props.onCountryChange}
          />

          <CityPicker
            cities={facets?.cities ?? []}
            suggestedCities={effectiveCountryInfo?.cities ?? []}
            countryLabel={effectiveCountryInfo?.label}
            value={city}
            onChange={props.onCityChange}
          />

          <div className="segmented" role="group" aria-label="Modalidad">
            {(
              [
                ["all", "Todas"],
                ["remoto", "Remoto"],
                ["hibrido", "Híbrido"],
                ["presencial", "Presencial"],
              ] as [WorkModeFilter, string][]
            ).map(([val, lbl]) => (
              <button
                key={val}
                type="button"
                className={`segmented-btn ${workMode === val ? "active" : ""}`}
                onClick={() => props.onWorkModeChange(val)}
              >
                {lbl}
              </button>
            ))}
          </div>

          {homeCountry && country === "all" && (
            <button
              type="button"
              className={`quiet-badge ${accessibleOnly ? "sage" : ""}`}
              style={{ height: 34, padding: "0 11px", fontSize: 12.5 }}
              onClick={props.onAccessibleOnlyToggle}
              title={`Muestra ofertas locales en ${homeCountryLabel} + ofertas remotas accesibles de cualquier país (oculta presenciales en el extranjero)`}
            >
              {accessibleOnly ? "✓ " : ""}Accesibles desde {homeCountryLabel}
            </button>
          )}

          <button
            type="button"
            className={`quiet-badge ${includeIntlRemote ? "sage" : ""}`}
            style={{ height: 34, padding: "0 11px", fontSize: 12.5 }}
            onClick={props.onIncludeIntlRemoteToggle}
            title="Al buscar en portales, además de tu país busca vacantes remotas en España, UK, Brasil y EE. UU."
          >
            {includeIntlRemote ? "✓ " : ""}+ Remoto internacional
          </button>
        </div>

        {relatedTerms.length > 0 && (
          <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap", padding: "2px 4px" }}>
            <span style={{ fontSize: 11.5, color: "var(--ink-3)" }}>Relacionados:</span>
            {relatedTerms.map((term) => (
              <button
                key={term}
                type="button"
                className="quiet-badge"
                onClick={() => {
                  props.onQueryChange(term);
                  props.onTriggerScrape(term);
                }}
              >
                {term}
              </button>
            ))}
          </div>
        )}
      </form>

      {/* Status Tabs + Popover for Deep Filters & Portals */}
      <div className="toolbar-strip">
        <div className="status-tabs" role="tablist">
          {statusTabs.map((t) => (
            <button
              key={t.key}
              type="button"
              role="tab"
              aria-selected={status === t.key}
              className={`tab-pill ${status === t.key ? "active" : ""} ${
                t.slop ? "slop" : ""
              }`}
              onClick={() => props.onStatusChange(t.key)}
            >
              <span>{t.label}</span>
              <span className="tab-pill-num">{t.count}</span>
            </button>
          ))}
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <select
            className="select"
            style={{ height: 32, fontSize: 12.5, border: "1px solid var(--line)" }}
            value={sort}
            onChange={(e) => props.onSortChange(e.target.value as SortOption)}
            aria-label="Ordenar por"
          >
            <option value="quality">Mejores arriba</option>
            <option value="recent">Más recientes</option>
            <option value="salary">Mayor salario</option>
            <option value="slop">Mayor riesgo slop</option>
          </select>

          <Popover.Root>
            <Popover.Trigger asChild>
              <button type="button" className="btn btn-sm">
                <SlidersHorizontal size={13} />
                <span>
                  Filtros y portales
                  {extraFilterCount > 0 ? ` (${extraFilterCount})` : ""}
                </span>
              </button>
            </Popover.Trigger>
            <Popover.Portal>
              <Popover.Content
                className="popover-panel popover-panel-wide"
                align="end"
                sideOffset={8}
              >
                <div className="field-group">
                  <span className="field-label">Portales al consultar en vivo</span>
                  <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                    {ALL_BOARDS.map((b) => {
                      const active = scrapeSites.includes(b.id);
                      return (
                        <button
                          key={b.id}
                          type="button"
                          className={`quiet-badge ${active ? "sage" : ""}`}
                          style={{ padding: "5px 10px", fontSize: 12 }}
                          onClick={() => toggleBoard(b.id)}
                        >
                          {active ? "✓ " : ""}
                          {b.label}
                        </button>
                      );
                    })}
                  </div>
                  <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginTop: 6 }}>
                    <select
                      className="select"
                      style={{ height: 31, fontSize: 12.5 }}
                      value={scrapeHoursOld}
                      onChange={(e) => props.onScrapeHoursOldChange(Number(e.target.value))}
                    >
                      <option value={24}>Ventana: 24h</option>
                      <option value={72}>Ventana: 72h</option>
                      <option value={168}>Ventana: 7 días</option>
                      <option value={336}>Ventana: 14 días</option>
                      <option value={720}>Ventana: 30 días</option>
                      <option value={0}>Sin límite</option>
                    </select>
                    <select
                      className="select"
                      style={{ height: 31, fontSize: 12.5 }}
                      value={scrapeResultsWanted}
                      onChange={(e) =>
                        props.onScrapeResultsWantedChange(Number(e.target.value))
                      }
                    >
                      <option value={10}>10 / portal</option>
                      <option value={15}>15 / portal</option>
                      <option value={25}>25 / portal</option>
                      <option value={40}>40 / portal</option>
                    </select>
                    <button
                      type="button"
                      className={`quiet-badge ${scrapeFetchDesc ? "sage" : ""}`}
                      style={{ padding: "5px 10px" }}
                      onClick={props.onScrapeFetchDescToggle}
                    >
                      {scrapeFetchDesc ? "✓ " : ""}Descripciones completas
                    </button>
                  </div>
                </div>

                <div
                  style={{
                    borderTop: "1px solid var(--line)",
                    paddingTop: 12,
                    display: "grid",
                    gridTemplateColumns: "repeat(2, minmax(0, 1fr))",
                    gap: 10,
                  }}
                >
                  <div className="field-group">
                    <span className="field-label">Portal</span>
                    <select
                      className="select"
                      style={{ height: 32, fontSize: 12.5 }}
                      value={site}
                      onChange={(e) => props.onSiteChange(e.target.value)}
                    >
                      <option value="all">Todos</option>
                      {(facets?.portals ?? []).map((p) => (
                        <option key={p.value} value={p.value}>
                          {p.value} ({p.count})
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="field-group">
                    <span className="field-label">Tipo de contrato</span>
                    <select
                      className="select"
                      style={{ height: 32, fontSize: 12.5 }}
                      value={jobType}
                      onChange={(e) => props.onJobTypeChange(e.target.value)}
                    >
                      <option value="all">Todos</option>
                      {(facets?.job_types ?? []).map((jt) => (
                        <option key={jt.value} value={jt.value}>
                          {jt.value} ({jt.count})
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="field-group">
                    <span className="field-label">Empresa</span>
                    <select
                      className="select"
                      style={{ height: 32, fontSize: 12.5 }}
                      value={company}
                      onChange={(e) => props.onCompanyChange(e.target.value)}
                    >
                      <option value="">Todas</option>
                      {(facets?.companies ?? []).map((co) => (
                        <option key={co.value} value={co.value}>
                          {co.value} ({co.count})
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="field-group">
                    <span className="field-label">ATS / Destino directo</span>
                    <select
                      className="select"
                      style={{ height: 32, fontSize: 12.5 }}
                      value={directAts}
                      onChange={(e) => props.onDirectAtsChange(e.target.value)}
                    >
                      <option value="all">Todos</option>
                      {(facets?.ats_list ?? []).map((a) => (
                        <option key={a.value} value={a.value}>
                          {a.value} ({a.count})
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="field-group">
                    <span className="field-label">Corrida de búsqueda</span>
                    <select
                      className="select"
                      style={{ height: 32, fontSize: 12.5 }}
                      value={runId ? String(runId) : ""}
                      onChange={(e) =>
                        props.onRunChange(e.target.value ? Number(e.target.value) : null)
                      }
                    >
                      <option value="">Todas</option>
                      {runs.map((r) => (
                        <option key={r.id} value={r.id}>
                          #{r.id} · {r.label} ({r.inserted})
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="field-group">
                    <span className="field-label">Frescura y calidad</span>
                    <div style={{ display: "flex", gap: 6 }}>
                      <select
                        className="select"
                        style={{ height: 32, fontSize: 12.5, flex: 1 }}
                        value={maxAgeDays ?? ""}
                        onChange={(e) =>
                          props.onMaxAgeDaysChange(
                            e.target.value ? Number(e.target.value) : null
                          )
                        }
                      >
                        <option value="">Fecha</option>
                        <option value="1">24h</option>
                        <option value="3">3d</option>
                        <option value="7">7d</option>
                        <option value="14">14d</option>
                        <option value="30">30d</option>
                      </select>
                      <select
                        className="select"
                        style={{ height: 32, fontSize: 12.5, flex: 1 }}
                        value={minQuality ?? ""}
                        onChange={(e) =>
                          props.onMinQualityChange(
                            e.target.value ? Number(e.target.value) : null
                          )
                        }
                      >
                        <option value="">Score</option>
                        <option value="50">≥ 50</option>
                        <option value="70">≥ 70</option>
                        <option value="85">≥ 85</option>
                      </select>
                    </div>
                  </div>
                </div>

                <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                  <button
                    type="button"
                    className={`quiet-badge ${directOnly ? "sage" : ""}`}
                    style={{ padding: "6px 11px" }}
                    onClick={props.onDirectOnlyToggle}
                  >
                    {directOnly ? "✓ " : ""}Solo enlace directo real
                  </button>
                  <button
                    type="button"
                    className={`quiet-badge ${hasSalary ? "ochre" : ""}`}
                    style={{ padding: "6px 11px" }}
                    onClick={props.onHasSalaryToggle}
                  >
                    {hasSalary ? "✓ " : ""}Solo con salario
                  </button>
                </div>
              </Popover.Content>
            </Popover.Portal>
          </Popover.Root>
        </div>
      </div>

      {/* Active filter tags */}
      {activeTags.length > 0 && (
        <div className="active-filters-strip">
          {activeTags.map((tag) => (
            <span key={tag.label} className="filter-tag">
              <span>{tag.label}</span>
              <button type="button" onClick={tag.onRemove} aria-label={`Quitar ${tag.label}`}>
                <X size={12} />
              </button>
            </span>
          ))}
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            onClick={props.onResetFilters}
          >
            <RotateCcw size={12} />
            <span>Limpiar todo</span>
          </button>
        </div>
      )}

      {/* Live scrape progress */}
      {activeTask && <ScrapeProgress task={activeTask} />}

      {/* Last scrape summary / Single-run isolation indicator */}
      {runId !== null && !activeTask && (
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 10,
            flexWrap: "wrap",
            padding: "10px 14px",
            borderRadius: "var(--radius-sm)",
            background: "var(--sage-bg)",
            color: "var(--sage)",
            fontSize: 13,
          }}
        >
          <span>
            Viendo solo la búsqueda{" "}
            <strong>
              #{runId} · {runs.find((r) => r.id === runId)?.label ?? "Reciente"}
            </strong>{" "}
            (<strong className="mono">{data.total}</strong> ofertas visibles
            {lastScrapeResult && lastScrapeResult.run_id === runId
              ? ` · ${lastScrapeResult.inserted} nuevas, ${lastScrapeResult.updated} actualizadas`
              : ""}
            ).
          </span>
          <button
            type="button"
            className="btn btn-sm"
            onClick={() => {
              props.onRunChange(null);
              props.onDismissLastScrape();
            }}
          >
            Ver todas las ofertas ({counts?.nuevo ?? 0})
          </button>
        </div>
      )}

      {/* Bulk actions bar */}
      {selectedIds.length > 0 && (
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 10,
            padding: "10px 14px",
            borderRadius: "var(--radius-sm)",
            background: "var(--surface)",
            border: "1px solid var(--line-strong)",
            flexWrap: "wrap",
          }}
        >
          <span className="mono" style={{ fontSize: 13 }}>
            {selectedIds.length} seleccionadas
          </span>
          <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
            <button
              type="button"
              className="btn btn-sm"
              onClick={() => props.onBulkStatus("guardado")}
            >
              <Bookmark size={12} /> Guardar
            </button>
            <button
              type="button"
              className="btn btn-sm"
              onClick={() => props.onBulkStatus("aplicado")}
            >
              <CheckCircle2 size={12} /> Aplicadas
            </button>
            <button
              type="button"
              className="btn btn-sm"
              onClick={() => props.onBulkStatus("nuevo")}
            >
              <RotateCcw size={12} /> Restaurar
            </button>
            <button
              type="button"
              className="btn btn-sm btn-danger"
              onClick={() => props.onBulkStatus("descartado")}
            >
              <Trash2 size={12} /> Descartar slop
            </button>
            <button
              type="button"
              className="btn btn-sm btn-ghost"
              onClick={props.onClearSelection}
            >
              Limpiar
            </button>
          </div>
        </div>
      )}

      {/* Editorial Feed */}
      {isScraping || (loading && data.items.length === 0) ? (
        <SkeletonRows count={6} />
      ) : data.items.length === 0 ? (
        <div style={{ padding: "64px 20px", textAlign: "center" }}>
          <h3 className="serif" style={{ margin: 0, fontSize: 26 }}>
            {q.trim()
              ? `Sin resultados guardados para "${q.trim()}"`
              : "Sin ofertas en esta vista"}
          </h3>
          <p
            style={{
              margin: "8px auto 18px",
              maxWidth: 460,
              color: "var(--ink-2)",
              fontSize: 13.5,
            }}
          >
            {q.trim()
              ? "Presiona Enter o busca ahora en vivo en los portales seleccionados con tu filtro de país, ciudad y modalidad."
              : "Escribe cualquier rol o área arriba (p. ej. diseño, arquitectura cloud, ventas), elige país o ciudad como Medellín y consulta los portales en vivo."}
          </p>
          <div style={{ display: "flex", justifyContent: "center", gap: 8 }}>
            {q.trim() && (
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => props.onTriggerScrape()}
              >
                <Radar size={14} />
                <span>Buscar &quot;{q.trim()}&quot; en portales</span>
              </button>
            )}
            {activeTags.length > 0 && (
              <button type="button" className="btn" onClick={props.onResetFilters}>
                <RotateCcw size={13} />
                <span>Limpiar filtros</span>
              </button>
            )}
          </div>
        </div>
      ) : (
        <div className="feed-list">
          {data.items.map((job, idx) => {
            const bestUrl = job.job_url_direct || job.job_url;
            const scoreCls =
              job.quality_score >= 72
                ? "high"
                : job.quality_score < 48
                  ? "low"
                  : "";
            const isSlopState =
              job.status === "slop_auto" || job.status === "descartado";

            return (
              <article
                key={job.id}
                className={`feed-row ${idx === focusedIndex ? "focused" : ""}`}
                tabIndex={0}
                onClick={() => props.onOpenDetail(job.id)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    props.onOpenDetail(job.id);
                  }
                }}
              >
                <div
                  style={{ paddingTop: 4 }}
                  onClick={(e) => e.stopPropagation()}
                  onKeyDown={(e) => e.stopPropagation()}
                >
                  <input
                    type="checkbox"
                    checked={selectedIds.includes(job.id)}
                    onChange={() => props.onToggleSelect(job.id)}
                    aria-label={`Seleccionar ${job.title}`}
                    style={{ width: 15, height: 15, accentColor: "var(--ink)" }}
                  />
                </div>

                <div
                  className={`score-pill ${scoreCls}`}
                  title={`Calidad ${job.quality_score}/100 · Slop ${job.slop_score}/100`}
                >
                  {job.quality_score}
                </div>

                <div style={{ minWidth: 0 }}>
                  <h3 className="feed-title">
                    {job.title_es ? job.title_es : job.title}
                  </h3>

                  <div className="feed-meta-line">
                    <button
                      type="button"
                      className="meta-link"
                      style={{ fontWeight: 600, color: "var(--ink)" }}
                      onClick={(e) => {
                        e.stopPropagation();
                        props.onCompanyChange(job.company);
                      }}
                    >
                      {job.company}
                    </button>

                    {(job.city || job.location) && (
                      <>
                        <span>·</span>
                        <button
                          type="button"
                          className="meta-link"
                          onClick={(e) => {
                            e.stopPropagation();
                            if (job.city) props.onCityChange(job.city);
                          }}
                        >
                          {job.city ?? job.location}
                        </button>
                      </>
                    )}

                    {job.country && (
                      <>
                        <span>·</span>
                        <span>{job.country}</span>
                      </>
                    )}

                    <span>·</span>
                    <button
                      type="button"
                      className="meta-link"
                      onClick={(e) => {
                        e.stopPropagation();
                        props.onWorkModeChange(job.work_mode);
                      }}
                    >
                      {MODE_LABELS[job.work_mode]}
                    </button>

                    {job.salary_text && (
                      <>
                        <span>·</span>
                        <span className="mono" style={{ color: "var(--ochre)", fontWeight: 500 }}>
                          {job.salary_text}
                        </span>
                      </>
                    )}
                  </div>

                  {job.ai_summary && (
                    <p className="feed-summary">{job.ai_summary}</p>
                  )}

                  <div
                    className="feed-subtle-tags"
                    onClick={(e) => e.stopPropagation()}
                    onKeyDown={(e) => e.stopPropagation()}
                  >
                    {job.has_direct_url && (
                      <button
                        type="button"
                        className="quiet-badge sage"
                        onClick={() =>
                          job.direct_ats && props.onDirectAtsChange(job.direct_ats)
                        }
                      >
                        {job.direct_ats ?? "Enlace directo"}
                      </button>
                    )}

                    {job.language === "en" && !job.title_es && (
                      <span className="quiet-badge">
                        <Languages size={11} /> EN
                      </span>
                    )}

                    <span className="mono">
                      {(job.portals.length ? job.portals : [job.site]).join(" / ")} ·{" "}
                      {(job.date_posted ?? job.last_seen_at).slice(0, 10)}
                    </span>

                    {job.slop_reasons.slice(0, 2).map((r) => (
                      <span key={r} className="quiet-badge terra">
                        <AlertTriangle size={11} /> {r}
                      </span>
                    ))}
                  </div>
                </div>

                <div
                  className="feed-actions"
                  onClick={(e) => e.stopPropagation()}
                  onKeyDown={(e) => e.stopPropagation()}
                >
                  {bestUrl ? (
                    <a
                      href={bestUrl}
                      target="_blank"
                      rel="noopener noreferrer"
                      className={`btn btn-sm ${job.has_direct_url ? "btn-primary" : ""}`}
                    >
                      <span>{job.has_direct_url ? "Oferta directa" : "Ver portal"}</span>
                      <ExternalLink size={12} />
                    </a>
                  ) : null}

                  <div className="row-tools">
                    {job.status !== "guardado" && (
                      <button
                        type="button"
                        className="btn btn-sm btn-ghost"
                        title="Guardar (S)"
                        onClick={() => props.onQuickStatus(job.id, "guardado")}
                      >
                        <Bookmark size={13} />
                      </button>
                    )}
                    {job.status !== "aplicado" && (
                      <button
                        type="button"
                        className="btn btn-sm btn-ghost"
                        title="Marcar como aplicada"
                        onClick={() => props.onQuickStatus(job.id, "aplicado")}
                      >
                        <CheckCircle2 size={13} />
                      </button>
                    )}
                    {isSlopState ? (
                      <button
                        type="button"
                        className="btn btn-sm"
                        onClick={() => props.onQuickStatus(job.id, "nuevo")}
                      >
                        <RotateCcw size={12} /> Restaurar
                      </button>
                    ) : (
                      <button
                        type="button"
                        className="btn btn-sm btn-ghost"
                        style={{ color: "var(--terra)" }}
                        title="Descartar como slop (X)"
                        onClick={() => props.onQuickStatus(job.id, "descartado")}
                      >
                        <Trash2 size={13} />
                      </button>
                    )}
                  </div>
                </div>
              </article>
            );
          })}
        </div>
      )}

      {data.total > 0 && (
        <Pagination
          page={data.page}
          pageSize={data.page_size}
          total={data.total}
          totalPages={data.total_pages}
          onPageChange={props.onPageChange}
          onPageSizeChange={props.onPageSizeChange}
        />
      )}
    </div>
  );
}
