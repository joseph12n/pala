import { Command } from "cmdk";
import {
  Compass,
  FileText,
  Globe,
  MapPin,
  MessageSquare,
  Moon,
  Search,
  Settings,
  Sparkles,
  Sun,
} from "lucide-react";
import type {
  AppSection,
  CountryInfo,
  FacetItem,
  ProfileRecord,
} from "../types";

interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
  countries: CountryInfo[];
  cities: FacetItem[];
  profiles: ProfileRecord[];
  theme: "light" | "dark";
  onNavigate: (s: AppSection) => void;
  onPickCountry: (slug: string) => void;
  onPickCity: (city: string) => void;
  onActivateProfile: (p: ProfileRecord) => void;
  onToggleTheme: () => void;
}

export function CommandPalette({
  open,
  onClose,
  countries,
  cities,
  profiles,
  theme,
  onNavigate,
  onPickCountry,
  onPickCity,
  onActivateProfile,
  onToggleTheme,
}: CommandPaletteProps) {
  if (!open) return null;

  return (
    <div
      className="cmdk-backdrop"
      role="presentation"
      onClick={onClose}
      onKeyDown={(e) => {
        if (e.key === "Escape") onClose();
      }}
    >
      <div
        className="cmdk-dialog"
        role="dialog"
        aria-modal="true"
        aria-label="Paleta de comandos de pala"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === "Escape") onClose();
          e.stopPropagation();
        }}
      >
        <Command label="Paleta de comandos de pala">
          <div className="cmdk-input-wrap">
            <Search size={15} style={{ color: "var(--ink-3)" }} />
            <Command.Input
              autoFocus
              placeholder="Ir a una sección, elegir país, ciudad o perfil..."
            />
            <kbd>Esc</kbd>
          </div>
          <Command.List>
            <Command.Empty>Sin coincidencias.</Command.Empty>

            <Command.Group heading="Navegación">
              <Command.Item
                onSelect={() => {
                  onNavigate("explore");
                  onClose();
                }}
              >
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <Compass size={14} /> Explorar ofertas
                </span>
              </Command.Item>
              <Command.Item
                onSelect={() => {
                  onNavigate("interview");
                  onClose();
                }}
              >
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <MessageSquare size={14} /> Entrevista IA (texto o voz)
                </span>
              </Command.Item>
              <Command.Item
                onSelect={() => {
                  onNavigate("profiles");
                  onClose();
                }}
              >
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <FileText size={14} /> Perfiles y Hoja de Vida ATS
                </span>
              </Command.Item>
              <Command.Item
                onSelect={() => {
                  onNavigate("settings");
                  onClose();
                }}
              >
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <Settings size={14} /> Ajustes, Gemini API y Blocklist
                </span>
              </Command.Item>
              <Command.Item
                onSelect={() => {
                  onToggleTheme();
                  onClose();
                }}
              >
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
                  Cambiar a tema {theme === "dark" ? "claro" : "oscuro"}
                </span>
              </Command.Item>
            </Command.Group>

            {profiles.length > 0 && (
              <Command.Group heading="Aplicar perfil">
                {profiles.map((p) => (
                  <Command.Item
                    key={p.id}
                    onSelect={() => {
                      onActivateProfile(p);
                      onClose();
                    }}
                  >
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                      <Sparkles size={14} /> {p.name}
                    </span>
                    <span className="mono" style={{ fontSize: 11, color: "var(--ink-3)" }}>
                      {p.preferred_city || p.preferred_country || "Global"}
                    </span>
                  </Command.Item>
                ))}
              </Command.Group>
            )}

            {cities.length > 0 && (
              <Command.Group heading="Filtrar por ciudad">
                {cities.slice(0, 14).map((c) => (
                  <Command.Item
                    key={c.value}
                    onSelect={() => {
                      onNavigate("explore");
                      onPickCity(c.value);
                      onClose();
                    }}
                  >
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                      <MapPin size={14} /> {c.value}
                    </span>
                    <span className="mono" style={{ fontSize: 11, color: "var(--ink-3)" }}>
                      {c.count}
                    </span>
                  </Command.Item>
                ))}
              </Command.Group>
            )}

            <Command.Group heading="Países (JobSpy)">
              <Command.Item
                onSelect={() => {
                  onNavigate("explore");
                  onPickCountry("all");
                  onClose();
                }}
              >
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <Globe size={14} /> Global / Todos los países
                </span>
              </Command.Item>
              {countries.map((c) => (
                <Command.Item
                  key={c.slug}
                  value={`${c.label} ${c.slug} ${c.region}`}
                  onSelect={() => {
                    onNavigate("explore");
                    onPickCountry(c.slug);
                    onClose();
                  }}
                >
                  <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                    <Globe size={13} /> {c.label}
                  </span>
                  <span style={{ fontSize: 11.5, color: "var(--ink-3)" }}>{c.region}</span>
                </Command.Item>
              ))}
            </Command.Group>
          </Command.List>
        </Command>
      </div>
    </div>
  );
}
