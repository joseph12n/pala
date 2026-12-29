import { DollarSign, Link2, RotateCcw, Search, X } from "lucide-react";
import type { RefObject } from "react";
import type {
  PortalCount,
  RemoteFilter,
  SearchRun,
  SortOption,
  StatsResponse,
  StatusFilter,
} from "../types";

interface FilterBarProps {
  searchInputRef: RefObject<HTMLInputElement | null>;
  stats: StatsResponse | null;
  status: StatusFilter;
  q: string;
  site: string;
  runId: number | null;
  remote: RemoteFilter;
  directOnly: boolean;
  hasSalary: boolean;
  sort: SortOption;
  portals: PortalCount[];
  runs: SearchRun[];
  onStatusChange: (s: StatusFilter) => void;
  onQueryChange: (q: string) => void;
  onSiteChange: (site: string) => void;
  onRunChange: (runId: number | null) => void;
  onRemoteChange: (r: RemoteFilter) => void;
  onDirectOnlyToggle: () => void;
  onHasSalaryToggle: () => void;
  onSortChange: (sort: SortOption) => void;
  onResetFilters: () => void;
}

export function FilterBar({
  searchInputRef,
  stats,
  status,
  q,
  site,
  runId,
  remote,
  directOnly,
  hasSalary,
  sort,
  portals,
  runs,
  onStatusChange,
  onQueryChange,
  onSiteChange,
  onRunChange,
  onRemoteChange,
  onDirectOnlyToggle,
  onHasSalaryToggle,
  onSortChange,
  onResetFilters,
}: FilterBarProps) {
  const c = stats?.counts;
  const tabs: { key: StatusFilter; label: string; count: number; isSlop?: boolean }[] = [
    { key: "nuevo", label: "Bandeja", count: c?.nuevo ?? 0 },
    { key: "guardado", label: "Guardadas", count: c?.guardado ?? 0 },
    { key: "aplicado", label: "Aplicadas", count: c?.aplicado ?? 0 },
    { key: "slop_auto", label: "Cuarentena Slop", count: c?.slop_auto ?? 0, isSlop: true },
    { key: "descartado", label: "Descartadas", count: c?.descartado ?? 0 },
    { key: "all", label: "Todas", count: c?.total ?? 0 },
  ];

  const hasActiveFilters =
    q.trim() !== "" ||
    site !== "all" ||
    runId !== null ||
    remote !== "all" ||
    directOnly ||
    hasSalary;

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

      <section className="filter-card" aria-label="Filtros de búsqueda">
        <div className="filter-row">
          <div className="search-wrap">
            <Search size={14} className="search-icon" />
            <input
              ref={searchInputRef}
              type="text"
              className="input input-search"
              placeholder="Filtrar ofertas guardadas en SQLite (cargo, empresa, stack, notas)..."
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
            value={site}
            onChange={(e) => onSiteChange(e.target.value)}
            aria-label="Filtrar por portal"
          >
            <option value="all">Todos los portales</option>
            {portals.map((p) => (
              <option key={p.site} value={p.site}>
                {p.site} ({p.count})
              </option>
            ))}
          </select>

          <select
            className="select"
            value={remote}
            onChange={(e) => onRemoteChange(e.target.value as RemoteFilter)}
            aria-label="Filtrar por modalidad"
          >
            <option value="all">Cualquier modalidad</option>
            <option value="remote">Solo remoto</option>
            <option value="onsite">Presencial / Híbrido</option>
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
        </div>

        <div className="filter-row">
          <button
            type="button"
            className={`toggle-pill ${directOnly ? "active" : ""}`}
            onClick={onDirectOnlyToggle}
          >
            <Link2 size={13} />
            <span>Solo enlace directo real</span>
          </button>

          <button
            type="button"
            className={`toggle-pill ${hasSalary ? "active" : ""}`}
            onClick={onHasSalaryToggle}
          >
            <DollarSign size={13} />
            <span>Solo con salario declarado</span>
          </button>

          {hasActiveFilters && (
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              onClick={onResetFilters}
            >
              <RotateCcw size={13} />
              <span>Limpiar filtros</span>
            </button>
          )}
        </div>
      </section>
    </>
  );
}
