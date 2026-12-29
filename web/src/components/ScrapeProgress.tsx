import { Check, Loader2, Radar } from "lucide-react";
import type { ScrapeTaskStatus } from "../types";

interface ScrapeProgressProps {
  task: ScrapeTaskStatus;
}

const PHASES: { key: ScrapeTaskStatus["phase"]; label: string }[] = [
  { key: "connecting", label: "Conectar JobSpy" },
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
      className="progress-banner"
      role="status"
      aria-live="polite"
      aria-label="Progreso de búsqueda en portales"
    >
      <div className="progress-bar-track">
        <div className="progress-bar-fill" />
      </div>

      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
          flexWrap: "wrap",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 9, fontWeight: 600 }}>
          <Radar size={15} style={{ color: "var(--sage)" }} />
          <span>{task.message}</span>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <span className="quiet-badge mono">
            <Loader2 size={11} style={{ animation: "spin 0.9s linear infinite" }} />
            {secs}s
          </span>
          {task.portals.map((p) => (
            <span key={p} className="quiet-badge sage mono">
              {p}
            </span>
          ))}
        </div>
      </div>

      <div
        style={{
          display: "flex",
          alignItems: "center",
          gap: 10,
          flexWrap: "wrap",
          fontSize: 12,
          color: "var(--ink-3)",
        }}
      >
        {PHASES.map((step, idx) => {
          const isDone = idx < currentIdx;
          const isActive = idx === currentIdx;
          return (
            <span
              key={step.key}
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: 5,
                color: isActive
                  ? "var(--ink)"
                  : isDone
                    ? "var(--sage)"
                    : "var(--ink-3)",
                fontWeight: isActive ? 600 : 400,
              }}
            >
              {isDone ? (
                <Check size={12} />
              ) : isActive ? (
                <Loader2 size={11} style={{ animation: "spin 0.9s linear infinite" }} />
              ) : (
                <span className="mono">{idx + 1}.</span>
              )}
              <span>{step.label}</span>
            </span>
          );
        })}

        <span style={{ marginLeft: "auto" }}>
          <strong style={{ color: "var(--ink)" }}>{task.query}</strong>
          {task.country ? ` · ${task.country}` : " · Global"}
          {task.location ? ` · ${task.location}` : ""}
        </span>
      </div>
    </section>
  );
}
