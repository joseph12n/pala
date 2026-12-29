import { Globe, Loader2, Radar, X } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import type { ScrapeRequest, ScrapeResponse } from "../types";

interface ScrapePanelProps {
  open: boolean;
  initialTerm?: string;
  scraping: boolean;
  lastResult: ScrapeResponse | null;
  onClose: () => void;
  onSubmit: (req: ScrapeRequest) => Promise<void>;
}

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

const COUNTRIES = [
  { id: "usa", label: "USA / Global (Indeed)" },
  { id: "colombia", label: "Colombia" },
  { id: "mexico", label: "México" },
  { id: "spain", label: "España" },
  { id: "argentina", label: "Argentina" },
  { id: "chile", label: "Chile" },
  { id: "peru", label: "Perú" },
  { id: "brazil", label: "Brasil" },
  { id: "uk", label: "Reino Unido" },
  { id: "canada", label: "Canadá" },
  { id: "germany", label: "Alemania" },
  { id: "australia", label: "Australia" },
];

export function ScrapePanel({
  open,
  initialTerm,
  scraping,
  lastResult,
  onClose,
  onSubmit,
}: ScrapePanelProps) {
  const [searchTerm, setSearchTerm] = useState(initialTerm ?? "");
  const [location, setLocation] = useState("");
  const [countryIndeed, setCountryIndeed] = useState("colombia");
  const [sites, setSites] = useState<string[]>(["indeed", "linkedin"]);
  const [isRemote, setIsRemote] = useState(true);
  const [hoursOld, setHoursOld] = useState<number>(72);
  const [resultsWanted, setResultsWanted] = useState<number>(15);
  const [fetchDescription, setFetchDescription] = useState(false);

  useEffect(() => {
    if (initialTerm && initialTerm.trim()) {
      setSearchTerm(initialTerm.trim());
    }
  }, [initialTerm]);

  if (!open) return null;

  function toggleSite(id: string) {
    setSites((prev) => {
      if (prev.includes(id)) {
        return prev.length > 1 ? prev.filter((s) => s !== id) : prev;
      }
      return [...prev, id];
    });
  }

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!searchTerm.trim() || scraping) return;
    await onSubmit({
      search_term: searchTerm.trim(),
      location: location.trim() || undefined,
      country_indeed: countryIndeed,
      site_name: sites,
      is_remote: isRemote,
      hours_old: hoursOld > 0 ? hoursOld : undefined,
      results_wanted: resultsWanted,
      fetch_description: fetchDescription,
    });
  }

  return (
    <section
      className="filter-card"
      style={{ borderColor: "var(--accent-border)" }}
      aria-label="Buscador en vivo en portales con JobSpy"
    >
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 10,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <Radar size={15} style={{ color: "var(--accent)" }} />
          <strong style={{ fontSize: 13.5 }}>
            Scrapear portales en vivo (JobSpy MCP)
          </strong>
          <span style={{ fontSize: 12, color: "var(--ink-muted)" }}>
            Extrae ofertas reales, deduplica y filtra slop directo en SQLite
          </span>
        </div>
        <button
          type="button"
          className="btn btn-icon btn-ghost btn-sm"
          onClick={onClose}
          aria-label="Cerrar panel de scraping"
        >
          <X size={14} />
        </button>
      </div>

      <form onSubmit={handleSubmit} style={{ display: "flex", flexDirection: "column", gap: 10 }}>
        <div className="filter-row">
          <input
            type="text"
            className="input"
            style={{ flex: "2 1 220px" }}
            placeholder="Cargo o palabras clave (ej. java, rust backend, rpa, product manager)..."
            value={searchTerm}
            onChange={(e) => setSearchTerm(e.target.value)}
            disabled={scraping}
            required
          />

          <input
            type="text"
            className="input"
            style={{ flex: "1 1 150px" }}
            placeholder="Ubicación (ej. Colombia, Remote...)"
            value={location}
            onChange={(e) => setLocation(e.target.value)}
            disabled={scraping}
          />

          <select
            className="select"
            value={countryIndeed}
            onChange={(e) => setCountryIndeed(e.target.value)}
            disabled={scraping}
            aria-label="País para Indeed y Glassdoor"
          >
            {COUNTRIES.map((c) => (
              <option key={c.id} value={c.id}>
                {c.label}
              </option>
            ))}
          </select>

          <select
            className="select"
            style={{ minWidth: 112 }}
            value={hoursOld}
            onChange={(e) => setHoursOld(Number(e.target.value))}
            disabled={scraping}
            aria-label="Antigüedad máxima"
          >
            <option value={24}>Últimas 24h</option>
            <option value={72}>Últimas 72h</option>
            <option value={168}>Últimos 7 días</option>
            <option value={336}>Últimos 14 días</option>
            <option value={720}>Últimos 30 días</option>
            <option value={0}>Sin límite</option>
          </select>

          <select
            className="select"
            style={{ minWidth: 104 }}
            value={resultsWanted}
            onChange={(e) => setResultsWanted(Number(e.target.value))}
            disabled={scraping}
            aria-label="Resultados por portal"
          >
            <option value={10}>10 / portal</option>
            <option value={15}>15 / portal</option>
            <option value={25}>25 / portal</option>
            <option value={40}>40 / portal</option>
          </select>

          <button
            type="submit"
            className="btn btn-primary"
            style={{ height: 34, padding: "0 14px" }}
            disabled={scraping || !searchTerm.trim()}
          >
            {scraping ? (
              <>
                <Loader2
                  size={14}
                  style={{ animation: "spin 0.9s linear infinite" }}
                />
                <span>Scrapeando...</span>
              </>
            ) : (
              <>
                <Radar size={14} />
                <span>Scrapear ahora</span>
              </>
            )}
          </button>
        </div>

        <div className="filter-row">
          <span className="section-label" style={{ marginRight: 2 }}>
            Portales:
          </span>
          {ALL_BOARDS.map((b) => {
            const active = sites.includes(b.id);
            return (
              <button
                key={b.id}
                type="button"
                className={`toggle-pill ${active ? "active" : ""}`}
                style={{ height: 28, padding: "0 9px", fontSize: 12 }}
                onClick={() => toggleSite(b.id)}
                disabled={scraping}
              >
                {b.label}
              </button>
            );
          })}

          <span className="brand-divider" style={{ margin: "0 4px" }} />

          <button
            type="button"
            className={`toggle-pill ${isRemote ? "active" : ""}`}
            style={{ height: 28, padding: "0 9px", fontSize: 12 }}
            onClick={() => setIsRemote((v) => !v)}
            disabled={scraping}
          >
            <Globe size={12} />
            <span>Solo remoto</span>
          </button>

          <button
            type="button"
            className={`toggle-pill ${fetchDescription ? "active" : ""}`}
            style={{ height: 28, padding: "0 9px", fontSize: 12 }}
            onClick={() => setFetchDescription((v) => !v)}
            disabled={scraping}
            title="Descarga la descripción completa de cada página en LinkedIn/Glassdoor (tarda más)"
          >
            <span>Descripciones completas</span>
          </button>
        </div>
      </form>

      {lastResult && (
        <div
          className="callout"
          style={{
            padding: "8px 12px",
            fontSize: 12.5,
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 10,
            flexWrap: "wrap",
          }}
        >
          <span>
            Última corrida <strong className="mono">#{lastResult.run_id}</strong> (
            {lastResult.label}):{" "}
            <strong className="mono">{lastResult.total_raw}</strong> scrapeadas ·{" "}
            <strong className="mono">{lastResult.inserted}</strong> nuevas ·{" "}
            <strong className="mono">{lastResult.updated}</strong> duplicadas ·{" "}
            <strong className="mono">{lastResult.quarantined}</strong> en cuarentena.
          </span>
          {lastResult.errors && Object.keys(lastResult.errors).length > 0 && (
            <span style={{ color: "var(--danger)", fontSize: 12 }}>
              Algunos portales fallaron:{" "}
              {Object.entries(lastResult.errors)
                .map(([k, v]) => `${k}: ${v}`)
                .join(" | ")}
            </span>
          )}
        </div>
      )}
    </section>
  );
}
