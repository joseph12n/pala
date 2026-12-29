import {
  AlertTriangle,
  Bookmark,
  Building2,
  Calendar,
  CheckCircle2,
  ExternalLink,
  Globe,
  Link2,
  MapPin,
  RotateCcw,
  Trash2,
} from "lucide-react";
import type { JobStatus, JobSummary, WorkMode } from "../types";

interface JobRowProps {
  job: JobSummary;
  selected: boolean;
  focused: boolean;
  onToggleSelect: (id: number) => void;
  onOpenDetail: (id: number) => void;
  onQuickStatus: (id: number, status: JobStatus) => void;
  onCorrelateCompany: (company: string) => void;
  onCorrelateLocation: (location: string) => void;
  onCorrelateWorkMode: (mode: WorkMode) => void;
  onCorrelateAts: (ats: string) => void;
}

const MODE_META: Record<WorkMode, { label: string; className: string }> = {
  remoto: { label: "Remoto", className: "chip chip-remote chip-clickable" },
  hibrido: { label: "Híbrido", className: "chip chip-status-guardado chip-clickable" },
  presencial: { label: "Presencial", className: "chip chip-clickable" },
  no_especificado: { label: "Modalidad N/D", className: "chip chip-clickable" },
};

export function JobRow({
  job,
  selected,
  focused,
  onToggleSelect,
  onOpenDetail,
  onQuickStatus,
  onCorrelateCompany,
  onCorrelateLocation,
  onCorrelateWorkMode,
  onCorrelateAts,
}: JobRowProps) {
  const bestUrl = job.job_url_direct || job.job_url;
  const scoreTier =
    job.quality_score >= 70
      ? "score-high"
      : job.quality_score >= 45
        ? "score-mid"
        : "score-low";

  const isQuarantinedOrDiscarded =
    job.status === "slop_auto" || job.status === "descartado";

  const modeInfo = MODE_META[job.work_mode] ?? MODE_META.no_especificado;

  return (
    <article
      className={`job-row ${focused ? "focused" : ""}`}
      onClick={() => onOpenDetail(job.id)}
      role="row"
    >
      <div
        className="row-check"
        onClick={(e) => {
          e.stopPropagation();
        }}
      >
        <input
          type="checkbox"
          className="checkbox"
          checked={selected}
          onChange={() => onToggleSelect(job.id)}
          aria-label={`Seleccionar ${job.title}`}
        />
      </div>

      <div
        className={`score-box ${scoreTier}`}
        title={`Calidad: ${job.quality_score}/100 · Riesgo slop: ${job.slop_score}/100`}
      >
        <span className="score-val">{job.quality_score}</span>
        <span className="score-lbl">score</span>
      </div>

      <div className="job-main">
        <div className="job-title-line">
          <h3 className="job-title">{job.title}</h3>
          {job.status === "guardado" && (
            <span className="chip chip-status-guardado">Guardada</span>
          )}
          {job.status === "aplicado" && (
            <span className="chip chip-status-aplicado">Aplicada</span>
          )}
        </div>

        <div className="job-company-line">
          <button
            type="button"
            className="facet-link company-name"
            title={`Filtrar todas las ofertas de ${job.company}`}
            onClick={(e) => {
              e.stopPropagation();
              onCorrelateCompany(job.company);
            }}
          >
            {job.company}
          </button>

          {job.country && (
            <>
              <span className="dot-sep">·</span>
              <span className="mono" style={{ fontSize: 11.5 }}>
                {job.country}
              </span>
            </>
          )}

          {job.location && (
            <>
              <span className="dot-sep">·</span>
              <button
                type="button"
                className="facet-link"
                title={`Filtrar por ubicación: ${job.location}`}
                onClick={(e) => {
                  e.stopPropagation();
                  onCorrelateLocation(job.location!);
                }}
              >
                <MapPin size={12} />
                {job.location}
              </button>
            </>
          )}

          {job.seen_count > 1 && (
            <>
              <span className="dot-sep">·</span>
              <span className="mono" style={{ fontSize: 11.5 }}>
                vista {job.seen_count}×
              </span>
            </>
          )}
        </div>

        {job.ai_summary && (
          <p className="job-summary-text">{job.ai_summary}</p>
        )}

        <div
          className="tag-strip"
          onClick={(e) => {
            e.stopPropagation();
          }}
        >
          {job.has_direct_url ? (
            <button
              type="button"
              className="chip chip-direct chip-clickable"
              title={`Filtrar por ATS: ${job.direct_ats ?? "Enlace directo"}`}
              onClick={() =>
                job.direct_ats && onCorrelateAts(job.direct_ats)
              }
            >
              <Link2 size={11} />
              {job.direct_ats ?? "Enlace directo"}
            </button>
          ) : (
            <span className="chip">Portal agregador</span>
          )}

          <button
            type="button"
            className={modeInfo.className}
            title={`Filtrar por modalidad: ${modeInfo.label}`}
            onClick={() => onCorrelateWorkMode(job.work_mode)}
          >
            {job.work_mode === "remoto" ? (
              <Globe size={11} />
            ) : (
              <Building2 size={11} />
            )}
            {modeInfo.label}
          </button>

          {job.salary_text && (
            <span className="chip chip-salary">{job.salary_text}</span>
          )}

          {job.job_type && <span className="chip">{job.job_type}</span>}

          {job.slop_reasons.slice(0, 2).map((reason) => (
            <span key={reason} className="chip chip-slop" title={reason}>
              <AlertTriangle size={11} />
              {reason}
            </span>
          ))}
          {job.slop_reasons.length > 2 && (
            <span className="chip chip-slop">
              +{job.slop_reasons.length - 2} alertas
            </span>
          )}
        </div>
      </div>

      <div className="job-meta-col">
        <div className="meta-line">
          <Calendar size={12} />
          <span className="mono">
            {job.date_posted ? job.date_posted.slice(0, 10) : job.last_seen_at.slice(0, 10)}
          </span>
        </div>
        <div className="tag-strip" style={{ marginTop: 0 }}>
          {(job.portals.length > 0 ? job.portals : [job.site]).map((p) => (
            <span key={p} className="chip mono" style={{ fontSize: 10.5 }}>
              {p}
            </span>
          ))}
        </div>
        {job.run_label && (
          <div className="meta-line" style={{ fontSize: 11.5, opacity: 0.8 }} title={job.run_label}>
            {job.run_label}
          </div>
        )}
      </div>

      <div
        className="job-actions-col"
        onClick={(e) => {
          e.stopPropagation();
        }}
      >
        {bestUrl ? (
          <a
            href={bestUrl}
            target="_blank"
            rel="noopener noreferrer"
            className={`btn btn-sm ${job.has_direct_url ? "btn-primary" : ""}`}
            title={
              job.has_direct_url
                ? "Abrir enlace directo en la empresa/ATS"
                : "Abrir publicación en el portal"
            }
          >
            <span>{job.has_direct_url ? "Oferta directa" : "Ver en portal"}</span>
            <ExternalLink size={12} />
          </a>
        ) : (
          <span className="chip chip-slop">Sin enlace</span>
        )}

        <div className="action-pair">
          {job.status !== "guardado" && (
            <button
              type="button"
              className="btn btn-sm"
              title="Guardar en favoritos (S)"
              onClick={() => onQuickStatus(job.id, "guardado")}
            >
              <Bookmark size={12} />
            </button>
          )}
          {job.status !== "aplicado" && (
            <button
              type="button"
              className="btn btn-sm"
              title="Marcar como aplicada"
              onClick={() => onQuickStatus(job.id, "aplicado")}
            >
              <CheckCircle2 size={12} />
            </button>
          )}
          {isQuarantinedOrDiscarded ? (
            <button
              type="button"
              className="btn btn-sm"
              title="Restaurar a Bandeja"
              onClick={() => onQuickStatus(job.id, "nuevo")}
            >
              <RotateCcw size={12} />
              <span>Restaurar</span>
            </button>
          ) : (
            <button
              type="button"
              className="btn btn-sm btn-danger"
              title="Descartar como slop (X)"
              onClick={() => onQuickStatus(job.id, "descartado")}
            >
              <Trash2 size={12} />
              <span>Slop</span>
            </button>
          )}
        </div>
      </div>
    </article>
  );
}
