import { Plus, Trash2, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { BlockRule } from "../types";

interface BlocklistModalProps {
  open: boolean;
  rules: BlockRule[];
  onClose: () => void;
  onAdd: (rule: {
    kind: "company" | "keyword" | "domain";
    pattern: string;
    reason?: string;
  }) => Promise<void>;
  onDelete: (id: number) => Promise<void>;
}

export function BlocklistModal({
  open,
  rules,
  onClose,
  onAdd,
  onDelete,
}: BlocklistModalProps) {
  const [kind, setKind] = useState<"company" | "keyword" | "domain">("company");
  const [pattern, setPattern] = useState("");
  const [reason, setReason] = useState("");
  const [submitting, setSubmitting] = useState(false);

  if (!open) return null;

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!pattern.trim()) return;
    setSubmitting(true);
    try {
      await onAdd({
        kind,
        pattern: pattern.trim(),
        reason: reason.trim() || undefined,
      });
      setPattern("");
      setReason("");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="modal-backdrop" onClick={onClose} role="dialog" aria-modal="true">
      <div className="modal-card" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <div>
            <h2 style={{ margin: 0, fontSize: 15.5, fontWeight: 700 }}>
              Blocklist anti-slop persistente
            </h2>
            <p style={{ margin: "2px 0 0", fontSize: 12, color: "var(--ink-secondary)" }}>
              Cada regla se aplica a las ofertas actuales en bandeja y a futuras búsquedas.
            </p>
          </div>
          <button
            type="button"
            className="btn btn-icon btn-ghost"
            onClick={onClose}
            aria-label="Cerrar"
          >
            <X size={16} />
          </button>
        </div>

        <div className="modal-body">
          <form onSubmit={handleSubmit} className="filter-row">
            <select
              className="select"
              style={{ minWidth: 118 }}
              value={kind}
              onChange={(e) =>
                setKind(e.target.value as "company" | "keyword" | "domain")
              }
            >
              <option value="company">Empresa</option>
              <option value="keyword">Palabra clave</option>
              <option value="domain">Dominio URL</option>
            </select>
            <input
              type="text"
              className="input"
              style={{ flex: "1 1 160px" }}
              placeholder={
                kind === "company"
                  ? "Ej: BairesDev"
                  : kind === "keyword"
                    ? "Ej: unpaid internship"
                    : "Ej: lensa.com"
              }
              value={pattern}
              onChange={(e) => setPattern(e.target.value)}
            />
            <input
              type="text"
              className="input"
              style={{ flex: "1 1 130px" }}
              placeholder="Motivo (opcional)"
              value={reason}
              onChange={(e) => setReason(e.target.value)}
            />
            <button
              type="submit"
              className="btn btn-primary"
              disabled={submitting || !pattern.trim()}
            >
              <Plus size={14} />
              <span>Agregar</span>
            </button>
          </form>

          {rules.length === 0 ? (
            <div className="callout" style={{ color: "var(--ink-secondary)" }}>
              Todavía no tienes reglas manuales. Las heurísticas base (agencias masivas,
              reposteos y falso remoto) siguen activas automáticamente.
            </div>
          ) : (
            <div className="rule-list">
              {rules.map((r) => (
                <div key={r.id} className="rule-item">
                  <div style={{ minWidth: 0 }}>
                    <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                      <span className="chip mono">{r.kind}</span>
                      <strong style={{ fontSize: 13 }}>{r.pattern}</strong>
                    </div>
                    {r.reason && (
                      <div
                        style={{
                          fontSize: 12,
                          color: "var(--ink-secondary)",
                          marginTop: 2,
                        }}
                      >
                        {r.reason}
                      </div>
                    )}
                  </div>
                  <button
                    type="button"
                    className="btn btn-sm btn-ghost"
                    onClick={() => onDelete(r.id)}
                    aria-label={`Eliminar regla ${r.pattern}`}
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
