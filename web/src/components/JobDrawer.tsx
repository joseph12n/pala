import {
  AlertTriangle,
  Bookmark,
  CheckCircle2,
  ExternalLink,
  RotateCcw,
  Save,
  ShieldBan,
  Trash2,
  X,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import type { JobDetail, JobStatus } from "../types";

function renderInlineBold(text: string): ReactNode[] {
  const parts = text.split(/(\*\*[^*]+\*\*)/g);
  return parts.map((part, i) => {
    if (part.startsWith("**") && part.endsWith("**") && part.length > 4) {
      return <strong key={i}>{part.slice(2, -2)}</strong>;
    }
    return part;
  });
}

function MarkdownDescription({ text }: { text: string }) {
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  const blocks: ReactNode[] = [];
  let listItems: string[] = [];

  const flushList = (key: string) => {
    if (listItems.length === 0) return;
    blocks.push(
      <ul key={key} style={{ margin: "6px 0 10px", paddingLeft: 18 }}>
        {listItems.map((item, idx) => (
          <li key={idx} style={{ marginBottom: 4 }}>
            {renderInlineBold(item)}
          </li>
        ))}
      </ul>
    );
    listItems = [];
  };

  lines.forEach((rawLine, idx) => {
    const line = rawLine.trim();
    if (!line) {
      flushList(`ul-${idx}`);
      return;
    }
    const bulletMatch = line.match(/^[-*•]\s+(.*)$/);
    if (bulletMatch) {
      listItems.push(bulletMatch[1]);
      return;
    }
    flushList(`ul-pre-${idx}`);
    const headingMatch = line.match(/^#{1,4}\s+(.*)$/);
    if (headingMatch) {
      blocks.push(
        <h4
          key={`h-${idx}`}
          style={{
            margin: "12px 0 4px",
            fontSize: 13.5,
            fontWeight: 700,
            color: "var(--ink)",
          }}
        >
          {renderInlineBold(headingMatch[1].replace(/^[*_]+|[*_]+$/g, ""))}
        </h4>
      );
      return;
    }
    blocks.push(
      <p key={`p-${idx}`} style={{ margin: "0 0 8px" }}>
        {renderInlineBold(line)}
      </p>
    );
  });
  flushList("ul-end");

  return <div>{blocks}</div>;
}

interface JobDrawerProps {
  job: JobDetail | null;
  loading: boolean;
  onClose: () => void;
  onUpdateStatus: (id: number, status: JobStatus) => void;
  onSaveNotes: (id: number, notes: string) => void;
  onBlockCompany: (company: string) => void;
}

export function JobDrawer({
  job,
  loading,
  onClose,
  onUpdateStatus,
  onSaveNotes,
  onBlockCompany,
}: JobDrawerProps) {
  const [notes, setNotes] = useState("");
  const [showRaw, setShowRaw] = useState(false);

  useEffect(() => {
    setNotes(job?.notes ?? "");
    setShowRaw(false);
  }, [job?.id, job?.notes]);

  if (!job && !loading) return null;

  return (
    <div className="backdrop" onClick={onClose} role="dialog" aria-modal="true">
      <aside className="drawer" onClick={(e) => e.stopPropagation()}>
        <div className="drawer-header">
          <div style={{ minWidth: 0 }}>
            <h2 className="drawer-title">
              {loading && !job ? "Cargando oferta..." : job?.title}
            </h2>
            {job && (
              <div className="drawer-subtitle">
                <strong style={{ color: "var(--ink)" }}>{job.company}</strong>
                {job.location && <span>· {job.location}</span>}
                <span className="mono">· ID #{job.id}</span>
              </div>
            )}
          </div>
          <button
            type="button"
            className="btn btn-icon btn-ghost"
            onClick={onClose}
            aria-label="Cerrar panel"
          >
            <X size={16} />
          </button>
        </div>

        {job && (
          <>
            <div className="drawer-body">
              <div className="filter-row">
                {job.job_url_direct && (
                  <a
                    href={job.job_url_direct}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="btn btn-primary"
                  >
                    <span>
                      Abrir enlace directo ({job.direct_ats ?? "Empresa"})
                    </span>
                    <ExternalLink size={13} />
                  </a>
                )}
                {job.job_url && job.job_url !== job.job_url_direct && (
                  <a
                    href={job.job_url}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="btn"
                  >
                    <span>Ver en {job.site}</span>
                    <ExternalLink size={13} />
                  </a>
                )}
              </div>

              {job.ai_summary && (
                <div className="drawer-section">
                  <span className="section-label">Resumen IA</span>
                  <div className="callout">{job.ai_summary}</div>
                </div>
              )}

              {job.slop_reasons.length > 0 && (
                <div className="drawer-section">
                  <span className="section-label">
                    Alertas detectadas (Slop {job.slop_score}/100)
                  </span>
                  <div className="callout callout-danger">
                    <ul style={{ margin: 0, paddingLeft: 18 }}>
                      {job.slop_reasons.map((r) => (
                        <li key={r} style={{ marginBottom: 3 }}>
                          <AlertTriangle
                            size={12}
                            style={{ verticalAlign: "-1px", marginRight: 5 }}
                          />
                          {r}
                        </li>
                      ))}
                    </ul>
                  </div>
                </div>
              )}

              <div className="drawer-section">
                <span className="section-label">Metadatos scrapeados</span>
                <div className="meta-grid">
                  <div className="meta-cell">
                    <div className="meta-cell-k">Calidad / Slop</div>
                    <div className="meta-cell-v mono">
                      {job.quality_score}/100 · slop {job.slop_score}/100
                    </div>
                  </div>
                  <div className="meta-cell">
                    <div className="meta-cell-k">Salario</div>
                    <div className="meta-cell-v mono">
                      {job.salary_text ?? "No declarado"}
                    </div>
                  </div>
                  <div className="meta-cell">
                    <div className="meta-cell-k">País / Ubicación</div>
                    <div className="meta-cell-v">
                      {job.country ?? "N/D"}
                      {job.location ? ` · ${job.location}` : ""}
                    </div>
                  </div>
                  <div className="meta-cell">
                    <div className="meta-cell-k">Modalidad / Tipo</div>
                    <div className="meta-cell-v">
                      {job.work_mode === "remoto"
                        ? "Remoto"
                        : job.work_mode === "hibrido"
                          ? "Híbrido"
                          : job.work_mode === "presencial"
                            ? "Presencial"
                            : "Sin especificar"}
                      {job.job_type ? ` · ${job.job_type}` : ""}
                      {job.job_level ? ` · ${job.job_level}` : ""}
                    </div>
                  </div>
                  <div className="meta-cell">
                    <div className="meta-cell-k">Portales detectados</div>
                    <div className="meta-cell-v mono">
                      {(job.portals.length ? job.portals : [job.site]).join(", ")}
                    </div>
                  </div>
                  <div className="meta-cell">
                    <div className="meta-cell-k">Publicación / Vistas</div>
                    <div className="meta-cell-v mono">
                      {job.date_posted?.slice(0, 10) ?? "N/D"} · {job.seen_count}×
                    </div>
                  </div>
                  <div className="meta-cell">
                    <div className="meta-cell-k">Corrida</div>
                    <div className="meta-cell-v">
                      {job.run_label ?? "Sin corrida"}
                    </div>
                  </div>
                </div>
              </div>

              <div className="drawer-section">
                <span className="section-label">Notas personales</span>
                <textarea
                  className="notes-textarea"
                  placeholder="Anota contacto, fecha de entrevista, feedback o motivo de descarte..."
                  value={notes}
                  onChange={(e) => setNotes(e.target.value)}
                />
                <div>
                  <button
                    type="button"
                    className="btn btn-sm"
                    disabled={notes === job.notes}
                    onClick={() => onSaveNotes(job.id, notes)}
                  >
                    <Save size={12} />
                    <span>Guardar notas</span>
                  </button>
                </div>
              </div>

              <div className="drawer-section">
                <span className="section-label">Descripción completa</span>
                <div className="description-box">
                  {job.description?.trim() ? (
                    <MarkdownDescription text={job.description.trim()} />
                  ) : (
                    "No se scrapeó descripción para esta oferta."
                  )}
                </div>
              </div>

              {job.raw_json && (
                <div className="drawer-section">
                  <button
                    type="button"
                    className="btn btn-sm btn-ghost"
                    style={{ alignSelf: "flex-start" }}
                    onClick={() => setShowRaw((v) => !v)}
                  >
                    {showRaw ? "Ocultar JSON crudo" : "Inspeccionar JSON crudo scrapeado"}
                  </button>
                  {showRaw && (
                    <pre className="description-box mono" style={{ fontSize: 11.5 }}>
                      {JSON.stringify(job.raw_json, null, 2)}
                    </pre>
                  )}
                </div>
              )}
            </div>

            <div className="drawer-footer">
              <div className="action-pair" style={{ flexWrap: "wrap" }}>
                <button
                  type="button"
                  className={`btn btn-sm ${job.status === "guardado" ? "btn-amber" : ""}`}
                  onClick={() => onUpdateStatus(job.id, "guardado")}
                >
                  <Bookmark size={13} />
                  <span>Guardar</span>
                </button>
                <button
                  type="button"
                  className={`btn btn-sm ${job.status === "aplicado" ? "btn-primary" : ""}`}
                  onClick={() => onUpdateStatus(job.id, "aplicado")}
                >
                  <CheckCircle2 size={13} />
                  <span>Aplicada</span>
                </button>
                {(job.status === "slop_auto" || job.status === "descartado") ? (
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => onUpdateStatus(job.id, "nuevo")}
                  >
                    <RotateCcw size={13} />
                    <span>Restaurar</span>
                  </button>
                ) : (
                  <button
                    type="button"
                    className="btn btn-sm btn-danger"
                    onClick={() => onUpdateStatus(job.id, "descartado")}
                  >
                    <Trash2 size={13} />
                    <span>Descartar slop</span>
                  </button>
                )}
              </div>

              <button
                type="button"
                className="btn btn-sm btn-danger"
                onClick={() => onBlockCompany(job.company)}
                title="Bloquea esta empresa para esta y futuras búsquedas"
              >
                <ShieldBan size={13} />
                <span>Bloquear empresa</span>
              </button>
            </div>
          </>
        )}
      </aside>
    </div>
  );
}
