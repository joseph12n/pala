import { Moon, Radar, RefreshCw, ShieldBan, Sun } from "lucide-react";
import type { StatsResponse } from "../types";

interface TopBarProps {
  stats: StatsResponse | null;
  loading: boolean;
  scrapeOpen: boolean;
  theme: "light" | "dark";
  onToggleTheme: () => void;
  onRefresh: () => void;
  onOpenBlocklist: () => void;
  onToggleScrape: () => void;
}

export function TopBar({
  stats,
  loading,
  scrapeOpen,
  theme,
  onToggleTheme,
  onRefresh,
  onOpenBlocklist,
  onToggleScrape,
}: TopBarProps) {
  const counts = stats?.counts;
  return (
    <header className="topbar">
      <div className="container topbar-inner">
        <div className="brand-group">
          <div className="brand-mark">
            <span className="brand-badge">P</span>
            <span>pala</span>
          </div>
          <span className="brand-divider" />
          <div className="telemetry-strip">
            <span className="telemetry-item">
              Bandeja <strong>{counts?.nuevo ?? 0}</strong>
            </span>
            <span className="telemetry-item accent">
              Link directo <strong>{counts?.with_direct_url ?? 0}</strong>
            </span>
            <span className="telemetry-item">
              Con salario <strong>{counts?.with_salary ?? 0}</strong>
            </span>
            <span className="telemetry-item danger">
              Cuarentena <strong>{counts?.slop_auto ?? 0}</strong>
            </span>
          </div>
        </div>

        <div className="topbar-actions">
          <button
            type="button"
            className={`btn ${scrapeOpen ? "" : "btn-primary"}`}
            onClick={onToggleScrape}
            title="Lanzar una búsqueda en vivo en portales usando JobSpy MCP"
          >
            <Radar size={14} />
            <span>Buscar en portales</span>
          </button>

          <button
            type="button"
            className="btn"
            onClick={onOpenBlocklist}
            title="Gestionar empresas, palabras clave o dominios bloqueados"
          >
            <ShieldBan size={14} />
            <span>Blocklist</span>
            <span className="mono" style={{ opacity: 0.7 }}>
              ({stats?.blocklist_count ?? 0})
            </span>
          </button>

          <button
            type="button"
            className="btn"
            onClick={onRefresh}
            disabled={loading}
            title="Recargar ofertas desde SQLite"
          >
            <RefreshCw
              size={14}
              style={
                loading
                  ? { animation: "spin 0.9s linear infinite" }
                  : undefined
              }
            />
            <span>Actualizar</span>
          </button>

          <button
            type="button"
            className="btn btn-icon"
            onClick={onToggleTheme}
            aria-label="Cambiar tema claro u oscuro"
            title={theme === "dark" ? "Cambiar a modo claro" : "Cambiar a modo oscuro"}
          >
            {theme === "dark" ? <Sun size={15} /> : <Moon size={15} />}
          </button>
        </div>
      </div>
    </header>
  );
}
