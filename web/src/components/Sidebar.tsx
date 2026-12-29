import {
  Compass,
  FileText,
  MessageSquare,
  Moon,
  Search,
  Settings,
  Sparkles,
  Sun,
  X,
} from "lucide-react";
import type { AppSection, AppSettings, ProfileRecord, StatsResponse } from "../types";

interface SidebarProps {
  section: AppSection;
  mobileOpen: boolean;
  stats: StatsResponse | null;
  settings: AppSettings | null;
  profiles: ProfileRecord[];
  activeProfileId: number | null;
  theme: "light" | "dark";
  onSelectSection: (s: AppSection) => void;
  onSelectProfile: (id: number | null) => void;
  onOpenCmdk: () => void;
  onToggleTheme: () => void;
  onCloseMobile: () => void;
}

export function Sidebar({
  section,
  mobileOpen,
  stats,
  settings,
  profiles,
  activeProfileId,
  theme,
  onSelectSection,
  onSelectProfile,
  onOpenCmdk,
  onToggleTheme,
  onCloseMobile,
}: SidebarProps) {
  const navItems: {
    id: AppSection;
    label: string;
    icon: typeof Compass;
    badge?: string | number;
  }[] = [
    {
      id: "explore",
      label: "Explorar",
      icon: Compass,
      badge: stats?.counts.nuevo ?? 0,
    },
    {
      id: "interview",
      label: "Entrevista IA",
      icon: MessageSquare,
    },
    {
      id: "profiles",
      label: "Perfiles y CV ATS",
      icon: FileText,
      badge: profiles.length > 0 ? profiles.length : undefined,
    },
    {
      id: "settings",
      label: "Ajustes e IA",
      icon: Settings,
    },
  ];

  return (
    <aside className={`sidebar ${mobileOpen ? "mobile-open" : ""}`}>
      <div className="sidebar-brand">
        <div className="wordmark">
          <span>pala</span>
          <span className="wordmark-sub">career</span>
        </div>
        {mobileOpen && (
          <button
            type="button"
            className="btn btn-icon btn-ghost btn-sm"
            onClick={onCloseMobile}
            aria-label="Cerrar menú"
          >
            <X size={16} />
          </button>
        )}
      </div>

      <button type="button" className="cmd-trigger" onClick={onOpenCmdk}>
        <span style={{ display: "inline-flex", alignItems: "center", gap: 7 }}>
          <Search size={13} />
          <span>Ir rápido...</span>
        </span>
        <kbd>Ctrl K</kbd>
      </button>

      <nav className="nav-group" aria-label="Navegación principal">
        <span className="nav-section-label">Espacio</span>
        {navItems.map((item) => {
          const Icon = item.icon;
          return (
            <button
              key={item.id}
              type="button"
              className={`nav-item ${section === item.id ? "active" : ""}`}
              onClick={() => {
                onSelectSection(item.id);
                onCloseMobile();
              }}
            >
              <span className="nav-item-left">
                <Icon size={16} />
                <span>{item.label}</span>
              </span>
              {item.badge !== undefined && (
                <span className="nav-badge">{item.badge}</span>
              )}
            </button>
          );
        })}
      </nav>

      <div className="nav-group">
        <span className="nav-section-label">Perfiles activos</span>
        <button
          type="button"
          className={`nav-item ${activeProfileId === null ? "active" : ""}`}
          style={{ height: 32, fontSize: 12.5 }}
          onClick={() => onSelectProfile(null)}
        >
          <span className="nav-item-left">
            <Sparkles size={13} />
            <span>Libre / Global</span>
          </span>
        </button>
        {profiles.map((p) => (
          <button
            key={p.id}
            type="button"
            className={`nav-item ${activeProfileId === p.id ? "active" : ""}`}
            style={{ height: 32, fontSize: 12.5 }}
            onClick={() => {
              onSelectProfile(p.id);
              onSelectSection("explore");
              onCloseMobile();
            }}
            title={p.tagline || p.name}
          >
            <span
              className="nav-item-left"
              style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}
            >
              <span
                className={`status-dot ${p.is_primary ? "ok" : "warn"}`}
                style={{ opacity: 0.7 }}
              />
              <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
                {p.name}
              </span>
            </span>
          </button>
        ))}
        {profiles.length === 0 && (
          <div style={{ padding: "4px 10px", fontSize: 12, color: "var(--ink-3)" }}>
            Haz una entrevista corta o importa tu CV para crear perfiles.
          </div>
        )}
      </div>

      <div className="sidebar-footer">
        <button
          type="button"
          className="ai-status-pill"
          onClick={() => {
            onSelectSection("settings");
            onCloseMobile();
          }}
        >
          <span style={{ display: "inline-flex", alignItems: "center", gap: 7 }}>
            <span className={`status-dot ${settings?.has_api_key ? "ok" : "warn"}`} />
            <span>
              {settings?.has_api_key ? "Gemini conectado" : "Configurar Gemini"}
            </span>
          </span>
          <span className="mono" style={{ fontSize: 10.5, color: "var(--ink-3)" }}>
            {settings?.gemini_model?.replace("gemini-", "") ?? "2.5-flash"}
          </span>
        </button>

        <button
          type="button"
          className="btn btn-ghost btn-sm"
          style={{ justifyContent: "flex-start" }}
          onClick={onToggleTheme}
        >
          {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
          <span>{theme === "dark" ? "Tema claro (papel)" : "Tema oscuro (mate)"}</span>
        </button>
      </div>
    </aside>
  );
}
