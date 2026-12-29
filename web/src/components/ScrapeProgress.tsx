import { Check, Loader2, Radar } from "lucide-react";
import type { ScrapeTaskStatus } from "../types";

interface ScrapeProgressProps {
  task: ScrapeTaskStatus;
}

const PHASES: { key: ScrapeTaskStatus["phase"]; label: string }[] = [
  { key: "connecting", label: "Conectar JobSpy MCP" },
  { key: "scraping", label: "Consultar portales" },
  { key: "normalizing", label: "Normalizar y anti-slop" },
  { key: "saving", label: "Guardar en SQLite" },
];

function phaseIndex(phase: ScrapeTaskStatus["phase"]): number {
  switch (phase) {
    case "starting":
    case "connecting":
      return 0;
    case "scraping":
      return 1;
    case "normalizing":
      return 2;
    case "saving":
      return 3;
    case "done":
      return 4;
    default:
      return 0;
  }
}

export function ScrapeProgress({ task }: ScrapeProgressProps) {
  const currentIdx = phaseIndex(task.phase);
  const secs = (task.elapsed_ms / 1000).toFixed(1);

  return (
    <section
      className="progress-card"
      role="status"
      aria-live="polite"
      aria-label="Progreso de búsqueda en portales"
    >
      <div className="progress-rail">
        <div className="progress-rail-bar" />
      </div>

      <div className="progress-top">
        <div className="progress-title-row">
          <span className="live-dot" />
          <Radar size={15} style={{ color: "var(--accent)" }} />
          <span>{task.message}</span>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <span className="chip mono">
            <Loader2
              size={11}
              style={{ animation: "spin 0.9s linear infinite" }}
            />
            {secs}s
          </span>
          {task.portals.map((p) => (
            <span key={p} className="chip chip-direct mono">
              {p}
            </span>
          ))}
        </div>
      </div>

      <div className="progress-steps">
        {PHASES.map((step, idx) => {
          const isDone = idx < currentIdx;
          const isActive = idx === currentIdx;
          return (
            <span
              key={step.key}
              className={`step-pill ${isActive ? "active" : isDone ? "done" : ""}`}
            >
              {isDone ? (
                <Check size={11} />
              ) : isActive ? (
                <Loader2
                  size={11}
                  style={{ animation: "spin 0.9s linear infinite" }}
                />
              ) : (
                <span className="mono">{idx + 1}.</span>
              )}
              <span>{step.label}</span>
            </span>
          );
        })}

        <span style={{ marginLeft: "auto", fontSize: 11.5 }}>
          Consulta: <strong style={{ color: "var(--ink)" }}>{task.query}</strong>
          {task.country ? ` · ${task.country}` : " · Global"}
          {task.location ? ` · ${task.location}` : ""}
        </span>
      </div>
    </section>
  );
}
