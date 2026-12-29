import {
  CheckCircle2,
  ExternalLink,
  KeyRound,
  Loader2,
  Plus,
  ShieldBan,
  Trash2,
} from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { toast } from "sonner";
import {
  createBlockRule,
  deleteBlockRule,
  deleteRun,
  fetchBlocklist,
  testGeminiConnection,
  updateSettings,
} from "../api";
import type { AppSettings, BlockRule, CountryInfo, SearchRun } from "../types";

interface SettingsViewProps {
  settings: AppSettings | null;
  countries: CountryInfo[];
  runs: SearchRun[];
  onSettingsUpdated: (s: AppSettings) => void;
  onBlocklistChanged: () => Promise<void>;
}

export function SettingsView({
  settings,
  countries,
  runs,
  onSettingsUpdated,
  onBlocklistChanged,
}: SettingsViewProps) {
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [model, setModel] = useState(settings?.gemini_model ?? "gemini-3.5-flash-lite");
  const [autoTranslate, setAutoTranslate] = useState(settings?.auto_translate ?? true);
  const [homeCountry, setHomeCountry] = useState(settings?.home_country ?? "");
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);

  // Blocklist state
  const [rules, setRules] = useState<BlockRule[]>([]);
  const [kind, setKind] = useState<"company" | "keyword" | "domain">("company");
  const [pattern, setPattern] = useState("");
  const [reason, setReason] = useState("");

  useEffect(() => {
    if (settings) {
      setModel(settings.gemini_model);
      setAutoTranslate(settings.auto_translate);
      setHomeCountry(settings.home_country ?? "");
    }
  }, [settings]);

  useEffect(() => {
    void fetchBlocklist()
      .then((res) => setRules(res.rules))
      .catch(() => {});
  }, []);

  async function handleSaveSettings(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    try {
      const updated = await updateSettings({
        gemini_api_key: apiKeyInput.trim() || undefined,
        gemini_model: model,
        auto_translate: autoTranslate,
        home_country: homeCountry,
      });
      onSettingsUpdated(updated);
      setApiKeyInput("");
      toast.success("Configuración guardada localmente en SQLite");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error guardando ajustes");
    } finally {
      setSaving(false);
    }
  }

  async function handleTestConnection() {
    setTesting(true);
    try {
      const res = await testGeminiConnection();
      toast.success(`Gemini ${res.model} respondió en ${res.latency_ms}ms`);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error conectando con Gemini");
    } finally {
      setTesting(false);
    }
  }

  async function handleAddRule(e: FormEvent) {
    e.preventDefault();
    if (!pattern.trim()) return;
    try {
      const res = await createBlockRule({
        kind,
        pattern: pattern.trim(),
        reason: reason.trim() || undefined,
      });
      setPattern("");
      setReason("");
      const list = await fetchBlocklist();
      setRules(list.rules);
      toast.success(
        `Regla agregada (${res.retroactively_quarantined} ofertas enviadas a cuarentena)`
      );
      await onBlocklistChanged();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error agregando regla");
    }
  }

  return (
    <div className="canvas-narrow">
      <div className="page-header">
        <div>
          <h1 className="page-title">Ajustes e Inteligencia Artificial</h1>
          <p className="page-subtitle">
            Conecta tu clave personal de Gemini Studio (guardada solo en tu SQLite local, nunca en Git)
            y administra tus reglas anti-slop.
          </p>
        </div>
      </div>

      {/* Gemini Studio API Card */}
      <form className="editorial-card" onSubmit={handleSaveSettings}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 10 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <KeyRound size={16} />
            <strong style={{ fontSize: 15 }}>Gemini Studio API</strong>
          </div>
          <a
            href="https://aistudio.google.com/apikey"
            target="_blank"
            rel="noopener noreferrer"
            className="btn btn-sm btn-ghost"
          >
            <span>Obtener API key en Google AI Studio</span>
            <ExternalLink size={12} />
          </a>
        </div>

        {settings?.has_api_key && (
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              padding: "9px 12px",
              borderRadius: "var(--radius-sm)",
              background: "var(--sage-bg)",
              color: "var(--sage)",
              fontSize: 13,
            }}
          >
            <span style={{ display: "inline-flex", alignItems: "center", gap: 7 }}>
              <CheckCircle2 size={14} />
              Clave configurada: <strong className="mono">{settings.api_key_preview}</strong>
              {settings.env_override && " (desde variable de entorno GEMINI_API_KEY)"}
            </span>
            {!settings.env_override && (
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                style={{ color: "var(--terra)" }}
                onClick={async () => {
                  const u = await updateSettings({ clear_api_key: true });
                  onSettingsUpdated(u);
                  toast.success("Clave eliminada de SQLite");
                }}
              >
                Quitar clave
              </button>
            )}
          </div>
        )}

        <div className="two-col">
          <div className="field-group">
            <span className="field-label">
              {settings?.has_api_key ? "Reemplazar GEMINI_API_KEY" : "GEMINI_API_KEY"}
            </span>
            <input
              type="password"
              className="input mono"
              placeholder="Pega tu clave de Google AI Studio..."
              value={apiKeyInput}
              onChange={(e) => setApiKeyInput(e.target.value)}
            />
          </div>

          <div className="field-group">
            <span className="field-label">Modelo Gemini</span>
            <select
              className="select"
              value={model}
              onChange={(e) => setModel(e.target.value)}
            >
              <option value="gemini-3.5-flash-lite">gemini-3.5-flash-lite (Recomendado)</option>
              <option value="gemini-3.5-flash">gemini-3.5-flash</option>
              <option value="gemini-flash-latest">gemini-flash-latest</option>
              <option value="gemini-3.1-pro-preview">gemini-3.1-pro-preview</option>
              <option value="gemini-pro-latest">gemini-pro-latest</option>
            </select>
          </div>
        </div>

        <div className="field-group">
          <span className="field-label">
            Tu país base de residencia (para priorizar ofertas locales y remotas accesibles)
          </span>
          <select
            className="select"
            value={homeCountry}
            onChange={(e) => setHomeCountry(e.target.value)}
          >
            <option value="">Sin país fijo (Global)</option>
            {countries.map((c) => (
              <option key={c.slug} value={c.slug}>
                {c.label} · {c.region}
              </option>
            ))}
          </select>
        </div>

        <label
          style={{
            display: "flex",
            alignItems: "center",
            gap: 9,
            fontSize: 13.5,
            cursor: "pointer",
          }}
        >
          <input
            type="checkbox"
            checked={autoTranslate}
            onChange={(e) => setAutoTranslate(e.target.checked)}
            style={{ width: 15, height: 15, accentColor: "var(--ink)" }}
          />
          <span>
            Traducir automáticamente al español las ofertas en inglés al abrir su detalle (se guarda en caché SQLite).
          </span>
        </label>

        <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
          <button type="submit" className="btn btn-primary" disabled={saving}>
            {saving ? "Guardando..." : "Guardar configuración"}
          </button>
          <button
            type="button"
            className="btn"
            disabled={testing || (!settings?.has_api_key && !apiKeyInput.trim())}
            onClick={() => void handleTestConnection()}
          >
            {testing ? (
              <>
                <Loader2 size={13} style={{ animation: "spin 0.9s linear infinite" }} />
                <span>Probando...</span>
              </>
            ) : (
              <span>Probar conexión</span>
            )}
          </button>
        </div>
      </form>

      {/* Blocklist Manager */}
      <div className="editorial-card">
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <ShieldBan size={16} />
          <strong style={{ fontSize: 15 }}>Blocklist anti-slop persistente ({rules.length})</strong>
        </div>
        <p style={{ margin: 0, fontSize: 13, color: "var(--ink-2)" }}>
          Cada empresa, palabra clave o dominio bloqueado envía a cuarentena retroactiva las ofertas
          actuales y oculta automáticamente futuras publicaciones.
        </p>

        <form
          onSubmit={handleAddRule}
          style={{ display: "flex", gap: 8, flexWrap: "wrap" }}
        >
          <select
            className="select"
            value={kind}
            onChange={(e) => setKind(e.target.value as "company" | "keyword" | "domain")}
          >
            <option value="company">Empresa</option>
            <option value="keyword">Palabra clave</option>
            <option value="domain">Dominio URL</option>
          </select>
          <input
            className="input"
            style={{ flex: "1 1 180px" }}
            placeholder="Patrón a bloquear..."
            value={pattern}
            onChange={(e) => setPattern(e.target.value)}
          />
          <input
            className="input"
            style={{ flex: "1 1 140px" }}
            placeholder="Motivo (opcional)"
            value={reason}
            onChange={(e) => setReason(e.target.value)}
          />
          <button type="submit" className="btn btn-primary" disabled={!pattern.trim()}>
            <Plus size={14} /> Agregar
          </button>
        </form>

        {rules.length > 0 && (
          <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            {rules.map((r) => (
              <div
                key={r.id}
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                  padding: "8px 10px",
                  borderRadius: "var(--radius-sm)",
                  background: "var(--surface-tint)",
                }}
              >
                <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                  <span className="quiet-badge mono">{r.kind}</span>
                  <strong>{r.pattern}</strong>
                  {r.reason && (
                    <span style={{ fontSize: 12.5, color: "var(--ink-2)" }}>— {r.reason}</span>
                  )}
                </div>
                <button
                  type="button"
                  className="btn btn-ghost btn-icon btn-sm"
                  onClick={async () => {
                    await deleteBlockRule(r.id);
                    setRules((prev) => prev.filter((x) => x.id !== r.id));
                    await onBlocklistChanged();
                    toast.success("Regla eliminada");
                  }}
                  aria-label={`Eliminar ${r.pattern}`}
                >
                  <Trash2 size={13} />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Recent Runs */}
      {runs.length > 0 && (
        <div className="editorial-card">
          <strong style={{ fontSize: 15 }}>Corridas recientes ({runs.length})</strong>
          <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            {runs.slice(0, 12).map((r) => (
              <div
                key={r.id}
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  gap: 10,
                  flexWrap: "wrap",
                  fontSize: 13,
                  padding: "6px 0",
                  borderBottom: "1px solid var(--line)",
                }}
              >
                <span>
                  <span className="mono" style={{ color: "var(--ink-3)" }}>
                    #{r.id}
                  </span>{" "}
                  <strong>{r.label}</strong>
                </span>
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <span className="mono" style={{ fontSize: 12, color: "var(--ink-2)" }}>
                    {r.inserted} nuevas · {r.updated} dup · {r.quarantined} slop ·{" "}
                    {r.created_at.slice(0, 10)}
                  </span>
                  <button
                    type="button"
                    className="btn btn-ghost btn-icon btn-sm"
                    title="Eliminar corrida y sus ofertas no guardadas"
                    onClick={async () => {
                      await deleteRun(r.id, true);
                      await onBlocklistChanged();
                      toast.success(`Corrida #${r.id} eliminada`);
                    }}
                  >
                    <Trash2 size={12} />
                  </button>
                </span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
