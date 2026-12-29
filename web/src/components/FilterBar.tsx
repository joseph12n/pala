import {
  DollarSign,
  Link2,
  Loader2,
  MapPin,
  Radar,
  RotateCcw,
  Search,
  SlidersHorizontal,
  X,
} from "lucide-react";
import { useMemo, useState, type FormEvent, type RefObject } from "react";
import type {
  CountryInfo,
  FacetsResponse,
  SearchRun,
  SortOption,
  StatsResponse,
  StatusFilter,
  WorkModeFilter,
} from "../types";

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

const WORK_MODE_LABELS: Record<string, string> = {
  remoto: "Remoto",
  hibrido: "Híbrido",
  presencial: "Presencial",
  no_especificado: "Sin especificar",
};

interface FilterBarProps {
  searchInputRef: RefObject<HTMLInputElement | null>;
  stats: StatsResponse | null;
  facets: FacetsResponse | null;
  countries: CountryInfo[];
  status: StatusFilter;
  q: string;
  country: string;
  location: string;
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
  runs: SearchRun[];
  // Live scraping config
  scrapeSites: string[];
  scrapeHoursOld: number;
  scrapeResultsWanted: number;
  scrapeFetchDesc: boolean;
  scraping: boolean;
  onScrapeSitesChange: (sites: string[]) => void;
  onScrapeHoursOldChange: (h: number) => void;
  onScrapeResultsWantedChange: (n: number) => void;
  onScrapeFetchDescToggle: () => void;
  onTriggerScrape: () => void;
  // Filter setters
  onStatusChange: (s: StatusFilter) => void;
  onQueryChange: (q: string) => void;
  onCountryChange: (c: string) => void;
  onLocationChange: (loc: string) => void;
  onWorkModeChange: (m: WorkModeFilter) => void;
  onJobTypeChange: (jt: string) => void;
  onCompanyChange: (c: string) => void;
  onSiteChange: (site: string) => void;
  onDirectAtsChange: (ats: string) => void;
  onCurrencyChange: (curr: string) => void;
  onRunChange: (runId: number | null) => void;
  onDirectOnlyToggle: () => void;
  onHasSalaryToggle: () => void;
  onMaxAgeDaysChange: (d: number | null) => void;
  onMinQualityChange: (q: number | null) => void;
  onSortChange: (sort: SortOption) => void;
  onResetFilters: () => void;
}

export function FilterBar({
  searchInputRef,
  stats,
  facets,
  countries,
  status,
  q,
  country,
  location,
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
  runs,
  scrapeSites,
  scrapeHoursOld,
  scrapeResultsWanted,
  scrapeFetchDesc,
  scraping,
  onScrapeSitesChange,
  onScrapeHoursOldChange,
  onScrapeResultsWantedChange,
  onScrapeFetchDescToggle,
  onTriggerScrape,
  onStatusChange,
  onQueryChange,
  onCountryChange,
  onLocationChange,
  onWorkModeChange,
  onJobTypeChange,
  onCompanyChange,
  onSiteChange,
  onDirectAtsChange,
  onCurrencyChange,
  onRunChange,
  onDirectOnlyToggle,
  onHasSalaryToggle,
  onMaxAgeDaysChange,
  onMinQualityChange,
  onSortChange,
  onResetFilters,
}: FilterBarProps) {
  const [advancedOpen, setAdvancedOpen] = useState(false);

  const c = stats?.counts;
  const tabs: { key: StatusFilter; label: string; count: number; isSlop?: boolean }[] = [
    { key: "nuevo", label: "Bandeja", count: c?.nuevo ?? 0 },
    { key: "guardado", label: "Guardadas", count: c?.guardado ?? 0 },
    { key: "aplicado", label: "Aplicadas", count: c?.aplicado ?? 0 },
    { key: "slop_auto", label: "Cuarentena Slop", count: c?.slop_auto ?? 0, isSlop: true },
    { key: "descartado", label: "Descartadas", count: c?.descartado ?? 0 },
    { key: "all", label: "Todas", count: c?.total ?? 0 },
  ];

  // Group all 62 JobSpy countries by region and attach live DB counts when present
  const groupedCountries = useMemo(() => {
    const countMap = new Map<string, number>();
    for (const item of facets?.countries ?? []) {
      countMap.set(item.value.toLowerCase(), item.count);
    }
    const regions = new Map<string, { slug: string; label: string; dbCount: number }[]>();
    for (const info of countries) {
      const dbCount =
        countMap.get(info.label.toLowerCase()) ??
        countMap.get(info.slug.toLowerCase()) ??
        (info.slug === "usa" ? countMap.get("usa") ?? 0 : 0) ??
        (info.slug === "uk" ? countMap.get("uk") ?? 0 : 0) ??
        0;
      const list = regions.get(info.region) ?? [];
      list.push({ slug: info.slug, label: info.label, dbCount });
      regions.set(info.region, list);
    }
    return Array.from(regions.entries());
  }, [countries, facets?.countries]);

  const workModeCounts = useMemo(() => {
    const map = new Map<string, number>();
    for (const item of facets?.work_modes ?? []) {
      map.set(item.value, item.count);
    }
    return map;
  }, [facets?.work_modes]);

  const advancedCount = [
    company !== "",
    directAts !== "all",
    currency !== "all",
    runId !== null,
    minQuality !== null && minQuality > 0,
    scrapeFetchDesc,
  ].filter(Boolean).length;

  const activeChips: { label: string; onRemove: () => void }[] = [];
  if (q.trim()) activeChips.push({ label: `Texto: "${q.trim()}"`, onRemove: () => onQueryChange("") });
  if (country !== "all") {
    const label = countries.find((x) => x.slug === country)?.label ?? country;
    activeChips.push({ label: `País: ${label}`, onRemove: () => onCountryChange("all") });
  }
  if (location.trim()) {
    activeChips.push({ label: `Ubicación: ${location.trim()}`, onRemove: () => onLocationChange("") });
  }
  if (workMode !== "all") {
    activeChips.push({
      label: `Modalidad: ${WORK_MODE_LABELS[workMode] ?? workMode}`,
      onRemove: () => onWorkModeChange("all"),
    });
  }
  if (jobType !== "all") {
    activeChips.push({ label: `Contrato: ${jobType}`, onRemove: () => onJobTypeChange("all") });
  }
  if (company.trim()) {
    activeChips.push({ label: `Empresa: ${company.trim()}`, onRemove: () => onCompanyChange("") });
  }
  if (site !== "all") {
    activeChips.push({ label: `Portal: ${site}`, onRemove: () => onSiteChange("all") });
  }
  if (directAts !== "all") {
    activeChips.push({ label: `ATS: ${directAts}`, onRemove: () => onDirectAtsChange("all") });
  }
  if (currency !== "all") {
    activeChips.push({ label: `Moneda: ${currency}`, onRemove: () => onCurrencyChange("all") });
  }
  if (runId !== null) {
    const runLbl = runs.find((r) => r.id === runId)?.label ?? `#${runId}`;
    activeChips.push({ label: `Corrida: ${runLbl}`, onRemove: () => onRunChange(null) });
  }
  if (directOnly) {
    activeChips.push({ label: "Solo enlace directo", onRemove: onDirectOnlyToggle });
  }
  if (hasSalary) {
    activeChips.push({ label: "Con salario", onRemove: onHasSalaryToggle });
  }
  if (maxAgeDays && maxAgeDays > 0) {
    activeChips.push({ label: `Últimos ${maxAgeDays}d`, onRemove: () => onMaxAgeDaysChange(null) });
  }
  if (minQuality && minQuality > 0) {
    activeChips.push({ label: `Score ≥ ${minQuality}`, onRemove: () => onMinQualityChange(null) });
  }

  function handleFormSubmit(e: FormEvent) {
    e.preventDefault();
    if (!q.trim() || scraping) return;
    onTriggerScrape();
  }

  function toggleBoard(id: string) {
    if (scrapeSites.includes(id)) {
      if (scrapeSites.length > 1) {
        onScrapeSitesChange(scrapeSites.filter((s) => s !== id));
      }
    } else {
      onScrapeSitesChange([...scrapeSites, id]);
    }
  }

  return (
    <>
      <nav className="status-rail" aria-label="Estado de vacantes">
        <div className="status-tabs" role="tablist">
          {tabs.map((tab) => (
            <button
              key={tab.key}
              type="button"
              role="tab"
              aria-selected={status === tab.key}
              className={`tab-btn ${status === tab.key ? "active" : ""} ${
                tab.isSlop ? "tab-slop" : ""
              }`}
              onClick={() => onStatusChange(tab.key)}
            >
              <span>{tab.label}</span>
              <span className="tab-count">{tab.count}</span>
            </button>
          ))}
        </div>

        <div className="kbd-hint" aria-hidden="true">
          <span>
            <kbd>/</kbd> buscar
          </span>
          <span>
            <kbd>j</kbd>/<kbd>k</kbd> navegar
          </span>
          <span>
            <kbd>s</kbd> guardar
          </span>
          <span>
            <kbd>x</kbd> slop
          </span>
          <span>
            <kbd>o</kbd> abrir
          </span>
        </div>
      </nav>

      <section className="filter-card" aria-label="Buscador global y filtros correlacionados">
        {/* Row 1: Unified global search bar (instant local filter + Enter / CTA scrapes live) */}
        <form className="filter-row" onSubmit={handleFormSubmit}>
          <div className="search-wrap" style={{ flex: "2 1 280px" }}>
            <Search size={14} className="search-icon" />
            <input
              ref={searchInputRef}
              type="text"
              className="input input-search"
              placeholder="Buscar cualquier cargo, skill, empresa o tema (Enter para buscar en portales)..."
              value={q}
              onChange={(e) => onQueryChange(e.target.value)}
            />
            {q && (
              <button
                type="button"
                className="search-clear"
                onClick={() => onQueryChange("")}
                aria-label="Limpiar búsqueda"
              >
                <X size={13} />
              </button>
            )}
          </div>

          <select
            className="select"
            style={{ minWidth: 168 }}
            value={country}
            onChange={(e) => onCountryChange(e.target.value)}
            aria-label="Filtrar y buscar por país"
          >
            <option value="all">Global / Todos los países</option>
            {groupedCountries.map(([region, items]) => (
              <optgroup key={region} label={region}>
                {items.map((item) => (
                  <option key={item.slug} value={item.slug}>
                    {item.label}
                    {item.dbCount > 0 ? ` (${item.dbCount})` : ""}
                  </option>
                ))}
              </optgroup>
            ))}
          </select>

          <div className="search-wrap" style={{ flex: "1 1 160px", minWidth: 150 }}>
            <MapPin size={13} className="search-icon" />
            <input
              type="text"
              list="pala-locations-list"
              className="input input-search"
              placeholder="Ciudad / ubicación..."
              value={location}
              onChange={(e) => onLocationChange(e.target.value)}
              aria-label="Filtrar o buscar por ciudad o ubicación"
            />
            {location && (
              <button
                type="button"
                className="search-clear"
                onClick={() => onLocationChange("")}
                aria-label="Limpiar ubicación"
              >
                <X size={13} />
              </button>
            )}
            <datalist id="pala-locations-list">
              {(facets?.locations ?? []).map((loc) => (
                <option key={loc.value} value={loc.value}>
                  {loc.value} ({loc.count})
                </option>
              ))}
            </datalist>
          </div>

          <select
            className="select"
            style={{ minWidth: 148 }}
            value={workMode}
            onChange={(e) => onWorkModeChange(e.target.value as WorkModeFilter)}
            aria-label="Filtrar por modalidad"
          >
            <option value="all">Cualquier modalidad</option>
            <option value="remoto">
              Remoto ({workModeCounts.get("remoto") ?? 0})
            </option>
            <option value="hibrido">
              Híbrido ({workModeCounts.get("hibrido") ?? 0})
            </option>
            <option value="presencial">
              Presencial ({workModeCounts.get("presencial") ?? 0})
            </option>
            <option value="no_especificado">
              Sin especificar ({workModeCounts.get("no_especificado") ?? 0})
            </option>
          </select>

          <button
            type="submit"
            className="btn btn-primary"
            style={{ height: 34, padding: "0 14px" }}
            disabled={scraping || !q.trim()}
            title="Lanza scraping en vivo en los portales seleccionados con tu consulta, país, ubicación y modalidad"
          >
            {scraping ? (
              <>
                <Loader2
                  size={14}
                  style={{ animation: "spin 0.9s linear infinite" }}
                />
                <span>Buscando...</span>
              </>
            ) : (
              <>
                <Radar size={14} />
                <span>Buscar en portales</span>
              </>
            )}
          </button>
        </form>

        {/* Row 2: Correlated database filters & quick toggles */}
        <div className="filter-row">
          <select
            className="select"
            value={site}
            onChange={(e) => onSiteChange(e.target.value)}
            aria-label="Filtrar por portal"
          >
            <option value="all">Todos los portales</option>
            {(facets?.portals ?? []).map((p) => (
              <option key={p.value} value={p.value}>
                {p.value} ({p.count})
              </option>
            ))}
          </select>

          <select
            className="select"
            value={jobType}
            onChange={(e) => onJobTypeChange(e.target.value)}
            aria-label="Filtrar por tipo de contrato"
          >
            <option value="all">Tipo de contrato</option>
            {(facets?.job_types ?? []).map((jt) => (
              <option key={jt.value} value={jt.value}>
                {jt.value} ({jt.count})
              </option>
            ))}
          </select>

          <select
            className="select"
            style={{ minWidth: 125 }}
            value={maxAgeDays ?? ""}
            onChange={(e) =>
              onMaxAgeDaysChange(e.target.value ? Number(e.target.value) : null)
            }
            aria-label="Filtrar por frescura de publicación"
          >
            <option value="">Cualquier fecha</option>
            <option value="1">Últimas 24h</option>
            <option value="3">Últimos 3 días</option>
            <option value="7">Últimos 7 días</option>
            <option value="14">Últimos 14 días</option>
            <option value="30">Últimos 30 días</option>
          </select>

          <select
            className="select"
            value={sort}
            onChange={(e) => onSortChange(e.target.value as SortOption)}
            aria-label="Ordenar resultados"
          >
            <option value="quality">Orden: Mayor calidad</option>
            <option value="recent">Orden: Más recientes</option>
            <option value="salary">Orden: Mayor salario</option>
            <option value="slop">Orden: Mayor riesgo slop</option>
          </select>

          <button
            type="button"
            className={`toggle-pill ${directOnly ? "active" : ""}`}
            onClick={onDirectOnlyToggle}
          >
            <Link2 size={13} />
            <span>Solo enlace directo</span>
          </button>

          <button
            type="button"
            className={`toggle-pill ${hasSalary ? "active" : ""}`}
            onClick={onHasSalaryToggle}
          >
            <DollarSign size={13} />
            <span>Con salario</span>
          </button>

          <button
            type="button"
            className={`toggle-pill ${advancedOpen || advancedCount > 0 ? "active" : ""}`}
            aria-expanded={advancedOpen}
            onClick={() => setAdvancedOpen((v) => !v)}
            style={{ marginLeft: "auto" }}
          >
            <SlidersHorizontal size={13} />
            <span>
              Portales y correlaciones
              {advancedCount > 0 ? ` (${advancedCount})` : ""}
            </span>
          </button>
        </div>

        {/* Row 3: Collapsible portal configuration + deep correlations */}
        {advancedOpen && (
          <div className="advanced-drawer">
            <div className="filter-row">
              <span className="section-label" style={{ marginRight: 2 }}>
                Portales al scrapear:
              </span>
              {ALL_BOARDS.map((b) => {
                const active = scrapeSites.includes(b.id);
                return (
                  <button
                    key={b.id}
                    type="button"
                    className={`toggle-pill ${active ? "active" : ""}`}
                    style={{ height: 28, padding: "0 9px", fontSize: 12 }}
                    onClick={() => toggleBoard(b.id)}
                    disabled={scraping}
                  >
                    {b.label}
                  </button>
                );
              })}

              <select
                className="select"
                style={{ height: 28, minWidth: 105, fontSize: 12 }}
                value={scrapeHoursOld}
                onChange={(e) => onScrapeHoursOldChange(Number(e.target.value))}
                disabled={scraping}
                aria-label="Ventana de horas al scrapear"
              >
                <option value={24}>Scrape: 24h</option>
                <option value={72}>Scrape: 72h</option>
                <option value={168}>Scrape: 7 días</option>
                <option value={336}>Scrape: 14 días</option>
                <option value={720}>Scrape: 30 días</option>
                <option value={0}>Scrape: Todo</option>
              </select>

              <select
                className="select"
                style={{ height: 28, minWidth: 104, fontSize: 12 }}
                value={scrapeResultsWanted}
                onChange={(e) => onScrapeResultsWantedChange(Number(e.target.value))}
                disabled={scraping}
                aria-label="Ofertas por portal al scrapear"
              >
                <option value={10}>10 / portal</option>
                <option value={15}>15 / portal</option>
                <option value={25}>25 / portal</option>
                <option value={40}>40 / portal</option>
              </select>

              <button
                type="button"
                className={`toggle-pill ${scrapeFetchDesc ? "active" : ""}`}
                style={{ height: 28, padding: "0 9px", fontSize: 12 }}
                onClick={onScrapeFetchDescToggle}
                disabled={scraping}
                title="Extrae la descripción completa de cada vacante en LinkedIn/Glassdoor (tarda más)"
              >
                Descripciones completas
              </button>
            </div>

            <div className="filter-row">
              <span className="section-label" style={{ marginRight: 2 }}>
                Correlaciones:
              </span>

              <select
                className="select"
                value={company}
                onChange={(e) => onCompanyChange(e.target.value)}
                aria-label="Filtrar por empresa"
              >
                <option value="">Todas las empresas</option>
                {(facets?.companies ?? []).map((co) => (
                  <option key={co.value} value={co.value}>
                    {co.value} ({co.count})
                  </option>
                ))}
              </select>

              <select
                className="select"
                value={directAts}
                onChange={(e) => onDirectAtsChange(e.target.value)}
                aria-label="Filtrar por ATS directo"
              >
                <option value="all">Todos los ATS / destinos</option>
                {(facets?.ats_list ?? []).map((a) => (
                  <option key={a.value} value={a.value}>
                    {a.value} ({a.count})
                  </option>
                ))}
              </select>

              <select
                className="select"
                style={{ minWidth: 112 }}
                value={currency}
                onChange={(e) => onCurrencyChange(e.target.value)}
                aria-label="Filtrar por moneda"
              >
                <option value="all">Moneda</option>
                {(facets?.currencies ?? []).map((cur) => (
                  <option key={cur.value} value={cur.value}>
                    {cur.value} ({cur.count})
                  </option>
                ))}
              </select>

              <select
                className="select"
                value={runId ? String(runId) : ""}
                onChange={(e) =>
                  onRunChange(e.target.value ? Number(e.target.value) : null)
                }
                aria-label="Filtrar por corrida de búsqueda"
              >
                <option value="">Todas las corridas</option>
                {runs.map((r) => (
                  <option key={r.id} value={r.id}>
                    #{r.id} · {r.label} ({r.inserted})
                  </option>
                ))}
              </select>

              <select
                className="select"
                style={{ minWidth: 120 }}
                value={minQuality ?? ""}
                onChange={(e) =>
                  onMinQualityChange(e.target.value ? Number(e.target.value) : null)
                }
                aria-label="Filtrar por score mínimo de calidad"
              >
                <option value="">Score mínimo</option>
                <option value="50">Score ≥ 50</option>
                <option value="70">Score ≥ 70</option>
                <option value="85">Score ≥ 85</option>
              </select>
            </div>
          </div>
        )}

        {/* Row 4: Active filter / correlation chips */}
        {activeChips.length > 0 && (
          <div className="active-chips-bar">
            {activeChips.map((chip) => (
              <span key={chip.label} className="active-chip">
                <span>{chip.label}</span>
                <button
                  type="button"
                  onClick={chip.onRemove}
                  aria-label={`Quitar filtro ${chip.label}`}
                >
                  <X size={11} />
                </button>
              </span>
            ))}
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              onClick={onResetFilters}
            >
              <RotateCcw size={12} />
              <span>Limpiar todo</span>
            </button>
          </div>
        )}
      </section>
    </>
  );
}
