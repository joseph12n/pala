import { AnimatePresence, motion } from "framer-motion";
import {
  AlertTriangle,
  Bookmark,
  CheckCircle2,
  ExternalLink,
  FileText,
  Languages,
  Loader2,
  RotateCcw,
  Save,
  ShieldBan,
  Trash2,
  X,
} from "lucide-react";
import { useEffect, useState } from "react";
import ReactMarkdown from "react-markdown";
import type { JobDetail, JobStatus } from "../types";

interface JobDrawerProps {
  job: JobDetail | null;
  loading: boolean;
  hasGeminiKey: boolean;
  autoTranslate: boolean;
  translating: boolean;
  onClose: () => void;
  onTranslate: (id: number) => Promise<void>;
  onUpdateStatus: (id: number, status: JobStatus) => void;
  onSaveNotes: (id: number, notes: string) => void;
  onBlockCompany: (company: string) => void;
  onGenerateCvForJob: (job: JobDetail) => void;
}

export function JobDrawer({
  job,
  loading,
  hasGeminiKey,
  autoTranslate,
  translating,
  onClose,
  onTranslate,
  onUpdateStatus,
  onSaveNotes,
  onBlockCompany,
  onGenerateCvForJob,
}: JobDrawerProps) {
  const [notes, setNotes] = useState("");
  const [langView, setLangView] = useState<"es" | "orig">("es");
  const [showRaw, setShowRaw] = useState(false);

  useEffect(() => {
    setNotes(job?.notes ?? "");
    setShowRaw(false);
    setLangView(job?.description_es ? "es" : "orig");
  }, [job?.id, job?.notes, job?.description_es]);

  // Auto-translate English offers once when opened if configured
  useEffect(() => {
    if (!job) return;
    if (
      autoTranslate &&
      hasGeminiKey &&
      job.language === "en" &&
      !job.description_es &&
      !translating &&
      job.description &&
      job.description.trim().length > 20
    ) {
      void onTranslate(job.id);
    }
  }, [job, autoTranslate, hasGeminiKey, translating, onTranslate]);

  const isOpen = Boolean(job || loading);
  const showingTranslated = Boolean(job?.description_es && langView === "es");
  const activeDescription = showingTranslated
    ? job?.description_es
    : job?.description;
  const activeTitle = showingTranslated && job?.title_es ? job.title_es : job?.title;

  const modeLabel =
    job?.work_mode === "remoto"
      ? "Remoto"
      : job?.work_mode === "hibrido"
        ? "Híbrido"
        : job?.work_mode === "presencial"
          ? "Presencial"
          : "Sin especificar";

  return (
    <AnimatePresence>
      {isOpen && (
        <motion.div
          className="sheet-backdrop"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.16 }}
          onClick={onClose}
          role="dialog"
          aria-modal="true"
        >
          <motion.aside
            className="sheet-panel"
            initial={{ x: 40, opacity: 0.8 }}
            animate={{ x: 0, opacity: 1 }}
            exit={{ x: 40, opacity: 0 }}
            transition={{ type: "spring", damping: 32, stiffness: 360 }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="sheet-header">
              <div style={{ minWidth: 0 }}>
                <h2
                  style={{
                    margin: 0,
                    fontSize: 19,
                    fontWeight: 600,
                    letterSpacing: "-0.02em",
                    lineHeight: 1.3,
                  }}
                >
                  {loading && !job ? "Cargando oferta..." : activeTitle}
                </h2>
                {job && (
                  <div className="feed-meta-line" style={{ marginTop: 6 }}>
                    <strong style={{ color: "var(--ink)" }}>{job.company}</strong>
                    {job.city && <span>· {job.city}</span>}
                    {job.country && <span>· {job.country}</span>}
                    <span>· {modeLabel}</span>
                    {job.salary_text && (
                      <span className="mono" style={{ color: "var(--ochre)" }}>
                        · {job.salary_text}
                      </span>
                    )}
                  </div>
                )}
              </div>
              <button
                type="button"
                className="btn btn-icon btn-ghost"
                onClick={onClose}
                aria-label="Cerrar detalle"
              >
                <X size={17} />
              </button>
            </div>

            {job && (
              <>
                <div className="sheet-body">
                  {/* Primary CTAs */}
                  <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                    {job.job_url_direct && (
                      <a
                        href={job.job_url_direct}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="btn btn-primary"
                      >
                        <span>
                          Abrir oferta directa ({job.direct_ats ?? "Empresa"})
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
                    <button
                      type="button"
                      className="btn btn-sage"
                      onClick={() => onGenerateCvForJob(job)}
                    >
                      <FileText size={13} />
                      <span>Adaptar CV ATS a esta oferta</span>
                    </button>
                  </div>

                  {/* AI Summary */}
                  {job.ai_summary && (
                    <div
                      style={{
                        padding: "13px 16px",
                        borderRadius: "var(--radius-sm)",
                        background: "var(--surface-tint)",
                        fontSize: 13.5,
                        lineHeight: 1.6,
                      }}
                    >
                      <div
                        style={{
                          fontSize: 11,
                          fontWeight: 600,
                          textTransform: "uppercase",
                          letterSpacing: "0.06em",
                          color: "var(--ink-3)",
                          marginBottom: 4,
                        }}
                      >
                        Resumen
                      </div>
                      {job.ai_summary}
                    </div>
                  )}

                  {/* Slop Warnings */}
                  {job.slop_reasons.length > 0 && (
                    <div
                      style={{
                        padding: "12px 15px",
                        borderRadius: "var(--radius-sm)",
                        background: "var(--terra-bg)",
                        border: "1px solid var(--terra-line)",
                        color: "var(--terra)",
                        fontSize: 13,
                      }}
                    >
                      <div style={{ fontWeight: 600, marginBottom: 5 }}>
                        Alertas anti-slop ({job.slop_score}/100)
                      </div>
                      <ul style={{ margin: 0, paddingLeft: 18 }}>
                        {job.slop_reasons.map((r) => (
                          <li key={r}>
                            <AlertTriangle
                              size={12}
                              style={{ verticalAlign: "-1px", marginRight: 5 }}
                            />
                            {r}
                          </li>
                        ))}
                      </ul>
                    </div>
                  )}

                  {/* Key metadata grid */}
                  <div
                    style={{
                      display: "grid",
                      gridTemplateColumns: "repeat(3, minmax(0, 1fr))",
                      gap: 12,
                      paddingBottom: 14,
                      borderBottom: "1px solid var(--line)",
                      fontSize: 12.5,
                    }}
                  >
                    <div>
                      <div style={{ color: "var(--ink-3)", fontSize: 11 }}>Calidad</div>
                      <div className="mono" style={{ fontWeight: 600, marginTop: 2 }}>
                        {job.quality_score}/100
                      </div>
                    </div>
                    <div>
                      <div style={{ color: "var(--ink-3)", fontSize: 11 }}>Portales</div>
                      <div className="mono" style={{ marginTop: 2 }}>
                        {(job.portals.length ? job.portals : [job.site]).join(", ")}
                      </div>
                    </div>
                    <div>
                      <div style={{ color: "var(--ink-3)", fontSize: 11 }}>Publicada</div>
                      <div className="mono" style={{ marginTop: 2 }}>
                        {job.date_posted?.slice(0, 10) ?? job.last_seen_at.slice(0, 10)}
                      </div>
                    </div>
                  </div>

                  {/* Description + Automatic Translation Controls */}
                  <div>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        justifyContent: "space-between",
                        gap: 10,
                        marginBottom: 10,
                        flexWrap: "wrap",
                      }}
                    >
                      <span
                        style={{
                          fontSize: 11.5,
                          fontWeight: 600,
                          textTransform: "uppercase",
                          letterSpacing: "0.06em",
                          color: "var(--ink-3)",
                        }}
                      >
                        Descripción{" "}
                        {job.language === "en" ? "· Detectado inglés" : ""}
                      </span>

                      <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        {translating ? (
                          <span className="quiet-badge sage">
                            <Loader2
                              size={11}
                              style={{ animation: "spin 0.9s linear infinite" }}
                            />
                            Traduciendo al español...
                          </span>
                        ) : job.description_es ? (
                          <div className="segmented">
                            <button
                              type="button"
                              className={`segmented-btn ${langView === "es" ? "active" : ""}`}
                              style={{ height: 24, fontSize: 11.5 }}
                              onClick={() => setLangView("es")}
                            >
                              Español (IA)
                            </button>
                            <button
                              type="button"
                              className={`segmented-btn ${langView === "orig" ? "active" : ""}`}
                              style={{ height: 24, fontSize: 11.5 }}
                              onClick={() => setLangView("orig")}
                            >
                              Original
                            </button>
                          </div>
                        ) : job.description ? (
                          <button
                            type="button"
                            className="btn btn-sm"
                            onClick={() => void onTranslate(job.id)}
                          >
                            <Languages size={13} />
                            <span>Traducir al español</span>
                          </button>
                        ) : null}
                      </div>
                    </div>

                    <div className="prose">
                      {activeDescription?.trim() ? (
                        <ReactMarkdown>{activeDescription.trim()}</ReactMarkdown>
                      ) : (
                        <p style={{ color: "var(--ink-3)" }}>
                          El portal no entregó descripción en el preview. Abre el enlace directo
                          o activa &quot;Descripciones completas&quot; al scrapear.
                        </p>
                      )}
                    </div>
                  </div>

                  {/* Personal Notes */}
                  <div className="field-group">
                    <span className="field-label">Notas personales</span>
                    <textarea
                      className="textarea"
                      rows={3}
                      placeholder="Contacto, etapa de proceso, impresiones..."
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

                  {job.raw_json && (
                    <div>
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        onClick={() => setShowRaw((v) => !v)}
                      >
                        {showRaw ? "Ocultar JSON crudo" : "Ver datos crudos del portal"}
                      </button>
                      {showRaw && (
                        <pre
                          className="mono"
                          style={{
                            marginTop: 8,
                            padding: 12,
                            borderRadius: "var(--radius-sm)",
                            background: "var(--surface-tint)",
                            fontSize: 11.5,
                            overflowX: "auto",
                            maxHeight: 260,
                          }}
                        >
                          {JSON.stringify(job.raw_json, null, 2)}
                        </pre>
                      )}
                    </div>
                  )}
                </div>

                <div className="sheet-footer">
                  <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                    <button
                      type="button"
                      className={`btn btn-sm ${job.status === "guardado" ? "btn-primary" : ""}`}
                      onClick={() => onUpdateStatus(job.id, "guardado")}
                    >
                      <Bookmark size={13} />
                      <span>Guardar</span>
                    </button>
                    <button
                      type="button"
                      className={`btn btn-sm ${job.status === "aplicado" ? "btn-sage" : ""}`}
                      onClick={() => onUpdateStatus(job.id, "aplicado")}
                    >
                      <CheckCircle2 size={13} />
                      <span>Aplicada</span>
                    </button>
                    {job.status === "slop_auto" || job.status === "descartado" ? (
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
                    className="btn btn-sm btn-ghost"
                    style={{ color: "var(--terra)" }}
                    onClick={() => onBlockCompany(job.company)}
                  >
                    <ShieldBan size={13} />
                    <span>Bloquear empresa</span>
                  </button>
                </div>
              </>
            )}
          </motion.aside>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
