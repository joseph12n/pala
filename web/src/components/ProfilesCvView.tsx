import {
  Award,
  Copy,
  FileText,
  Loader2,
  Plus,
  Printer,
  Radar,
  Save,
  Sparkles,
  Trash2,
  Upload,
} from "lucide-react";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import {
  createProfile,
  deleteCv,
  deleteProfile,
  fetchCandidate,
  fetchCvs,
  generateAtsCv,
  importCvDocument,
  saveCandidate,
} from "../api";
import type {
  CandidateData,
  CandidateRecord,
  GeneratedCvRecord,
  JobDetail,
  ProfileRecord,
  WorkModeFilter,
} from "../types";

interface ProfilesCvViewProps {
  profiles: ProfileRecord[];
  hasGeminiKey: boolean;
  pendingJobForCv: JobDetail | null;
  onClearPendingJob: () => void;
  onRefreshProfiles: () => Promise<void>;
  onSearchWithProfile: (p: ProfileRecord) => void;
  onGoToSettings: () => void;
}

type SubTab = "profiles" | "base" | "cv";

export function ProfilesCvView({
  profiles,
  hasGeminiKey,
  pendingJobForCv,
  onClearPendingJob,
  onRefreshProfiles,
  onSearchWithProfile,
  onGoToSettings,
}: ProfilesCvViewProps) {
  const [tab, setTab] = useState<SubTab>(pendingJobForCv ? "cv" : "profiles");
  const [candidate, setCandidate] = useState<CandidateRecord | null>(null);
  const [cvs, setCvs] = useState<GeneratedCvRecord[]>([]);
  const [activeCv, setActiveCv] = useState<GeneratedCvRecord | null>(null);

  // Import CV state
  const [pasteCvText, setPasteCvText] = useState("");
  const [importing, setImporting] = useState(false);

  // New profile quick form
  const [showNewProfile, setShowNewProfile] = useState(false);
  const [newName, setNewName] = useState("");
  const [newTagline, setNewTagline] = useState("");
  const [newQueries, setNewQueries] = useState("");
  const [newCountry, setNewCountry] = useState("");
  const [newCity, setNewCity] = useState("");
  const [newWorkMode, setNewWorkMode] = useState<WorkModeFilter>("all");
  const [newSkills, setNewSkills] = useState("");

  // CV Generator state
  const [selectedProfileId, setSelectedProfileId] = useState<number | "">("");
  const [cvLang, setCvLang] = useState<"es" | "en">("es");
  const [generatingCv, setGeneratingCv] = useState(false);
  const [savingBase, setSavingBase] = useState(false);

  useEffect(() => {
    void Promise.all([fetchCandidate(), fetchCvs()])
      .then(([cand, cvRes]) => {
        setCandidate(cand);
        setCvs(cvRes.cvs);
        if (cvRes.cvs.length > 0) setActiveCv(cvRes.cvs[0]);
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    if (pendingJobForCv) {
      setTab("cv");
    }
  }, [pendingJobForCv]);

  useEffect(() => {
    if (selectedProfileId === "" && profiles.length > 0) {
      setSelectedProfileId(profiles[0].id);
    }
  }, [profiles, selectedProfileId]);

  async function handleFileUpload(file: File) {
    if (!hasGeminiKey) {
      toast.error("Configura tu GEMINI_API_KEY en Ajustes e IA para leer PDFs con IA.");
      onGoToSettings();
      return;
    }
    setImporting(true);
    try {
      const isText =
        file.type.startsWith("text/") ||
        file.name.endsWith(".md") ||
        file.name.endsWith(".txt");
      let res;
      if (isText) {
        const txt = await file.text();
        res = await importCvDocument({
          text: txt,
          create_suggested_profiles: true,
        });
      } else {
        const base64 = await fileToBase64(file);
        res = await importCvDocument({
          file_base64: base64,
          mime_type: file.type || "application/pdf",
          create_suggested_profiles: true,
        });
      }
      setCandidate(res.candidate);
      await onRefreshProfiles();
      toast.success(
        `CV importado en formato ATS (${res.created_profiles.length} perfiles sugeridos creados).`
      );
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error importando documento");
    } finally {
      setImporting(false);
    }
  }

  async function handlePasteImport() {
    if (!pasteCvText.trim()) return;
    if (!hasGeminiKey) {
      toast.error("Configura tu GEMINI_API_KEY en Ajustes e IA primero.");
      onGoToSettings();
      return;
    }
    setImporting(true);
    try {
      const res = await importCvDocument({
        text: pasteCvText.trim(),
        create_suggested_profiles: true,
      });
      setCandidate(res.candidate);
      setPasteCvText("");
      await onRefreshProfiles();
      toast.success(
        `Hoja de vida estructurada (${res.created_profiles.length} perfiles sugeridos).`
      );
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error procesando texto");
    } finally {
      setImporting(false);
    }
  }

  async function handleSaveBase() {
    if (!candidate) return;
    setSavingBase(true);
    try {
      const saved = await saveCandidate(candidate.data);
      setCandidate(saved);
      toast.success("Base maestra ATS guardada");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error guardando datos");
    } finally {
      setSavingBase(false);
    }
  }

  async function handleCreateProfile() {
    if (!newName.trim()) return;
    try {
      await createProfile({
        name: newName.trim(),
        tagline: newTagline.trim(),
        search_queries: splitCsv(newQueries),
        preferred_country: newCountry.trim().toLowerCase(),
        preferred_city: newCity.trim(),
        preferred_work_mode: newWorkMode,
        core_skills: splitCsv(newSkills),
        is_primary: profiles.length === 0,
      });
      setNewName("");
      setNewTagline("");
      setNewQueries("");
      setNewCountry("");
      setNewCity("");
      setNewSkills("");
      setShowNewProfile(false);
      await onRefreshProfiles();
      toast.success("Perfil creado");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error creando perfil");
    }
  }

  async function handleGenerateCv(overrideProfileId?: number) {
    if (!hasGeminiKey) {
      toast.error("Configura tu GEMINI_API_KEY en Ajustes e IA para generar CVs ATS.");
      onGoToSettings();
      return;
    }
    setGeneratingCv(true);
    try {
      const pid =
        overrideProfileId ??
        (selectedProfileId !== "" ? Number(selectedProfileId) : undefined);
      const created = await generateAtsCv({
        profile_id: pid,
        job_id: pendingJobForCv?.id,
        language: cvLang,
      });
      setCvs((prev) => [created, ...prev]);
      setActiveCv(created);
      setTab("cv");
      toast.success(`CV ATS generado (Match ${created.ats_score}/100)`);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error generando CV ATS");
    } finally {
      setGeneratingCv(false);
    }
  }

  function updateField<K extends keyof CandidateData>(key: K, value: CandidateData[K]) {
    if (!candidate) return;
    setCandidate({
      ...candidate,
      data: { ...candidate.data, [key]: value },
    });
  }

  return (
    <div className="canvas-inner">
      <div className="page-header no-print">
        <div>
          <h1 className="page-title">Perfiles y Hoja de Vida ATS</h1>
          <p className="page-subtitle">
            Múltiples perfiles accionables, lectura automática de tu CV actual y generación ATS
            sin pasar por Canva.
          </p>
        </div>

        <div className="segmented" role="tablist" aria-label="Secciones de perfiles y CV">
          <button
            type="button"
            role="tab"
            aria-selected={tab === "profiles"}
            className={`segmented-btn ${tab === "profiles" ? "active" : ""}`}
            onClick={() => setTab("profiles")}
          >
            Mis perfiles ({profiles.length})
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "base"}
            className={`segmented-btn ${tab === "base" ? "active" : ""}`}
            onClick={() => setTab("base")}
          >
            Base maestra y evaluación
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "cv"}
            className={`segmented-btn ${tab === "cv" ? "active" : ""}`}
            onClick={() => setTab("cv")}
          >
            Generador CV ATS ({cvs.length})
          </button>
        </div>
      </div>

      {/* TAB 1: MULTIPLE PROFILES */}
      {tab === "profiles" && (
        <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <span style={{ color: "var(--ink-2)", fontSize: 13.5 }}>
              Cada perfil puede tener búsquedas, país/ciudad, modalidad y su propia hoja de vida ATS.
            </span>
            <button
              type="button"
              className="btn btn-primary btn-sm"
              onClick={() => setShowNewProfile((v) => !v)}
            >
              <Plus size={13} />
              <span>Nuevo perfil manual</span>
            </button>
          </div>

          {showNewProfile && (
            <div className="editorial-card">
              <strong style={{ fontSize: 14.5 }}>Crear perfil profesional</strong>
              <div className="two-col">
                <div className="field-group">
                  <span className="field-label">Nombre del perfil</span>
                  <input
                    className="input"
                    placeholder="Ej. Arquitecto Cloud & Agentes IA"
                    value={newName}
                    onChange={(e) => setNewName(e.target.value)}
                  />
                </div>
                <div className="field-group">
                  <span className="field-label">Enfoque breve</span>
                  <input
                    className="input"
                    placeholder="Ej. AWS, automatización y diseño de sistemas"
                    value={newTagline}
                    onChange={(e) => setNewTagline(e.target.value)}
                  />
                </div>
                <div className="field-group">
                  <span className="field-label">Búsquedas sugeridas (separadas por coma)</span>
                  <input
                    className="input"
                    placeholder="Ej. solutions architect, ai engineer, cloud backend"
                    value={newQueries}
                    onChange={(e) => setNewQueries(e.target.value)}
                  />
                </div>
                <div className="field-group">
                  <span className="field-label">Habilidades clave (coma)</span>
                  <input
                    className="input"
                    placeholder="Ej. AWS, Rust, TypeScript, Diseño de sistemas"
                    value={newSkills}
                    onChange={(e) => setNewSkills(e.target.value)}
                  />
                </div>
                <div className="field-group">
                  <span className="field-label">País preferido (slug ej. colombia, spain o vacío)</span>
                  <input
                    className="input"
                    placeholder="colombia"
                    value={newCountry}
                    onChange={(e) => setNewCountry(e.target.value)}
                  />
                </div>
                <div className="field-group">
                  <span className="field-label">Ciudad preferida y modalidad</span>
                  <div style={{ display: "flex", gap: 8 }}>
                    <input
                      className="input"
                      style={{ flex: 1 }}
                      placeholder="Ej. Medellín"
                      value={newCity}
                      onChange={(e) => setNewCity(e.target.value)}
                    />
                    <select
                      className="select"
                      value={newWorkMode}
                      onChange={(e) => setNewWorkMode(e.target.value as WorkModeFilter)}
                    >
                      <option value="all">Cualquiera</option>
                      <option value="remoto">Remoto</option>
                      <option value="hibrido">Híbrido</option>
                      <option value="presencial">Presencial</option>
                    </select>
                  </div>
                </div>
              </div>
              <div style={{ display: "flex", gap: 8 }}>
                <button type="button" className="btn btn-primary" onClick={() => void handleCreateProfile()}>
                  Guardar perfil
                </button>
                <button type="button" className="btn btn-ghost" onClick={() => setShowNewProfile(false)}>
                  Cancelar
                </button>
              </div>
            </div>
          )}

          {profiles.length === 0 ? (
            <div className="editorial-card" style={{ padding: "44px 28px", textAlign: "center", alignItems: "center" }}>
              <h3 className="serif" style={{ margin: 0, fontSize: 26 }}>
                Todavía no tienes perfiles configurados
              </h3>
              <p style={{ maxWidth: 480, color: "var(--ink-2)", margin: 0 }}>
                Completa una <strong>Entrevista IA</strong> corta de 5 minutos, importa tu CV actual en
                la pestaña <strong>Base maestra</strong> o crea un perfil manual arriba.
              </p>
            </div>
          ) : (
            <div className="two-col">
              {profiles.map((p) => (
                <article key={p.id} className="editorial-card">
                  <div style={{ display: "flex", justifyContent: "space-between", gap: 10 }}>
                    <div>
                      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                        <strong style={{ fontSize: 16 }}>{p.name}</strong>
                        {p.is_primary && <span className="quiet-badge sage">Principal</span>}
                      </div>
                      {p.tagline && (
                        <div style={{ fontSize: 13, color: "var(--ink-2)", marginTop: 2 }}>
                          {p.tagline}
                        </div>
                      )}
                    </div>
                    <button
                      type="button"
                      className="btn btn-ghost btn-icon btn-sm"
                      onClick={async () => {
                        await deleteProfile(p.id);
                        await onRefreshProfiles();
                        toast.success("Perfil eliminado");
                      }}
                      aria-label="Eliminar perfil"
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>

                  {p.summary && (
                    <p style={{ margin: 0, fontSize: 13, color: "var(--ink-2)" }}>{p.summary}</p>
                  )}

                  <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                    {(p.preferred_city || p.preferred_country) && (
                      <span className="quiet-badge">
                        {[p.preferred_city, p.preferred_country].filter(Boolean).join(", ")}
                      </span>
                    )}
                    {p.preferred_work_mode !== "all" && (
                      <span className="quiet-badge">{p.preferred_work_mode}</span>
                    )}
                    {p.core_skills.slice(0, 6).map((sk) => (
                      <span key={sk} className="quiet-badge">
                        {sk}
                      </span>
                    ))}
                  </div>

                  {p.paradigms.length > 0 && (
                    <div style={{ fontSize: 12, color: "var(--ink-3)" }}>
                      <strong>Paradigmas:</strong> {p.paradigms.join(" · ")}
                    </div>
                  )}

                  <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginTop: "auto" }}>
                    <button
                      type="button"
                      className="btn btn-primary btn-sm"
                      onClick={() => onSearchWithProfile(p)}
                    >
                      <Radar size={13} />
                      <span>Buscar ofertas</span>
                    </button>
                    <button
                      type="button"
                      className="btn btn-sm"
                      onClick={() => {
                        setSelectedProfileId(p.id);
                        void handleGenerateCv(p.id);
                      }}
                    >
                      <FileText size={13} />
                      <span>Generar CV ATS</span>
                    </button>
                  </div>
                </article>
              ))}
            </div>
          )}
        </div>
      )}

      {/* TAB 2: MASTER CANDIDATE BASE + CV IMPORT + PARADIGM EVALUATION */}
      {tab === "base" && candidate && (
        <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
          {/* Import PDF/Markdown/Text CV */}
          <div className="editorial-card">
            <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 10 }}>
              <div>
                <strong style={{ fontSize: 15 }}>Importar hoja de vida actual (PDF, Markdown o texto)</strong>
                <p style={{ margin: "2px 0 0", fontSize: 13, color: "var(--ink-2)" }}>
                  Gemini lee tu documento completo, extrae tu perfil maestro en formato ATS y sugiere
                  perfiles accionables sin inventar información.
                </p>
              </div>
              <label className="btn btn-primary" style={{ cursor: "pointer" }}>
                {importing ? (
                  <Loader2 size={14} style={{ animation: "spin 0.9s linear infinite" }} />
                ) : (
                  <Upload size={14} />
                )}
                <span>{importing ? "Leyendo CV..." : "Subir PDF / TXT / MD"}</span>
                <input
                  type="file"
                  accept=".pdf,.txt,.md,application/pdf,text/plain,text/markdown"
                  style={{ display: "none" }}
                  disabled={importing}
                  onChange={(e) => {
                    const f = e.target.files?.[0];
                    if (f) void handleFileUpload(f);
                    e.target.value = "";
                  }}
                />
              </label>
            </div>

            <div style={{ display: "flex", gap: 8, alignItems: "flex-end", flexWrap: "wrap" }}>
              <textarea
                className="textarea"
                style={{ flex: "1 1 320px" }}
                rows={3}
                placeholder="O pega aquí el texto de tu CV / LinkedIn para estructurarlo automáticamente..."
                value={pasteCvText}
                onChange={(e) => setPasteCvText(e.target.value)}
              />
              <button
                type="button"
                className="btn"
                disabled={importing || !pasteCvText.trim()}
                onClick={() => void handlePasteImport()}
              >
                <Sparkles size={13} />
                <span>Estructurar texto</span>
              </button>
            </div>
          </div>

          {/* Conceptual Paradigm Evaluation (from Interview) */}
          {candidate.evaluation &&
            (candidate.evaluation.conceptual_score !== undefined ||
              (candidate.evaluation.validated_paradigms?.length ?? 0) > 0) && (
              <div className="editorial-card">
                <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    <Award size={16} style={{ color: "var(--sage)" }} />
                    <strong style={{ fontSize: 15 }}>
                      Evaluación conceptual de criterio y paradigmas
                    </strong>
                  </div>
                  {candidate.evaluation.conceptual_score !== undefined && (
                    <span className="quiet-badge sage mono">
                      Índice de criterio: {candidate.evaluation.conceptual_score}/100
                    </span>
                  )}
                </div>

                {(candidate.evaluation.validated_paradigms?.length ?? 0) > 0 && (
                  <div className="two-col">
                    {candidate.evaluation.validated_paradigms!.map((vp) => (
                      <div
                        key={vp.topic}
                        style={{
                          padding: 12,
                          borderRadius: "var(--radius-sm)",
                          background: "var(--surface-tint)",
                        }}
                      >
                        <div style={{ display: "flex", justifyContent: "space-between", gap: 8 }}>
                          <strong>{vp.topic}</strong>
                          <span className="quiet-badge sage">{vp.level}</span>
                        </div>
                        <p style={{ margin: "6px 0 0", fontSize: 12.5, color: "var(--ink-2)" }}>
                          {vp.evidence}
                        </p>
                      </div>
                    ))}
                  </div>
                )}

                {(candidate.evaluation.portfolio_recommendations?.length ?? 0) > 0 && (
                  <div style={{ fontSize: 13, color: "var(--ink-2)" }}>
                    <strong>Recomendaciones para portafolio / evidencia:</strong>
                    <ul style={{ margin: "4px 0 0", paddingLeft: 18 }}>
                      {candidate.evaluation.portfolio_recommendations!.map((r) => (
                        <li key={r}>{r}</li>
                      ))}
                    </ul>
                  </div>
                )}
              </div>
            )}

          {/* Editable Master Form */}
          <div className="editorial-card">
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
              <strong style={{ fontSize: 15 }}>Datos base del candidato</strong>
              <button
                type="button"
                className="btn btn-primary btn-sm"
                disabled={savingBase}
                onClick={() => void handleSaveBase()}
              >
                <Save size={13} />
                <span>{savingBase ? "Guardando..." : "Guardar base"}</span>
              </button>
            </div>

            <div className="two-col">
              <div className="field-group">
                <span className="field-label">Nombre completo</span>
                <input
                  className="input"
                  value={candidate.data.full_name ?? ""}
                  onChange={(e) => updateField("full_name", e.target.value)}
                />
              </div>
              <div className="field-group">
                <span className="field-label">Titular profesional</span>
                <input
                  className="input"
                  value={candidate.data.headline ?? ""}
                  onChange={(e) => updateField("headline", e.target.value)}
                />
              </div>
              <div className="field-group">
                <span className="field-label">Correo</span>
                <input
                  className="input"
                  value={candidate.data.email ?? ""}
                  onChange={(e) => updateField("email", e.target.value)}
                />
              </div>
              <div className="field-group">
                <span className="field-label">Teléfono</span>
                <input
                  className="input"
                  value={candidate.data.phone ?? ""}
                  onChange={(e) => updateField("phone", e.target.value)}
                />
              </div>
              <div className="field-group">
                <span className="field-label">Ciudad</span>
                <input
                  className="input"
                  placeholder="Ej. Medellín"
                  value={candidate.data.city ?? ""}
                  onChange={(e) => updateField("city", e.target.value)}
                />
              </div>
              <div className="field-group">
                <span className="field-label">País</span>
                <input
                  className="input"
                  placeholder="Ej. Colombia"
                  value={candidate.data.country ?? ""}
                  onChange={(e) => updateField("country", e.target.value)}
                />
              </div>
            </div>

            <div className="field-group">
              <span className="field-label">Resumen profesional</span>
              <textarea
                className="textarea"
                rows={3}
                value={candidate.data.summary ?? ""}
                onChange={(e) => updateField("summary", e.target.value)}
              />
            </div>

            <div className="two-col">
              <div className="field-group">
                <span className="field-label">Habilidades (separadas por coma)</span>
                <input
                  className="input"
                  value={(candidate.data.skills ?? []).join(", ")}
                  onChange={(e) => updateField("skills", splitCsv(e.target.value))}
                />
              </div>
              <div className="field-group">
                <span className="field-label">Idiomas (separados por coma)</span>
                <input
                  className="input"
                  value={(candidate.data.languages ?? []).join(", ")}
                  onChange={(e) => updateField("languages", splitCsv(e.target.value))}
                />
              </div>
            </div>

            {(candidate.data.experience?.length ?? 0) > 0 && (
              <div style={{ fontSize: 13, color: "var(--ink-2)" }}>
                <strong>Experiencia estructurada ({candidate.data.experience.length} roles):</strong>
                <ul style={{ margin: "6px 0 0", paddingLeft: 18 }}>
                  {candidate.data.experience.map((ex, i) => (
                    <li key={i}>
                      <strong>{ex.role}</strong> · {ex.company} ({ex.period})
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        </div>
      )}

      {/* TAB 3: ATS CV GENERATOR & PRINT-READY PREVIEW */}
      {tab === "cv" && (
        <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
          <div className="editorial-card no-print">
            <div style={{ display: "flex", gap: 10, flexWrap: "wrap", alignItems: "flex-end" }}>
              <div className="field-group" style={{ flex: "1 1 200px" }}>
                <span className="field-label">Perfil objetivo</span>
                <select
                  className="select"
                  value={selectedProfileId}
                  onChange={(e) =>
                    setSelectedProfileId(e.target.value ? Number(e.target.value) : "")
                  }
                >
                  <option value="">Perfil general / Base maestra</option>
                  {profiles.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </div>

              <div className="field-group" style={{ minWidth: 130 }}>
                <span className="field-label">Idioma del CV</span>
                <select
                  className="select"
                  value={cvLang}
                  onChange={(e) => setCvLang(e.target.value as "es" | "en")}
                >
                  <option value="es">Español</option>
                  <option value="en">English</option>
                </select>
              </div>

              <button
                type="button"
                className="btn btn-primary"
                disabled={generatingCv}
                onClick={() => void handleGenerateCv()}
              >
                {generatingCv ? (
                  <>
                    <Loader2 size={14} style={{ animation: "spin 0.9s linear infinite" }} />
                    <span>Generando CV ATS...</span>
                  </>
                ) : (
                  <>
                    <Sparkles size={14} />
                    <span>
                      {pendingJobForCv ? "Generar CV para esta oferta" : "Generar CV ATS"}
                    </span>
                  </>
                )}
              </button>
            </div>

            {pendingJobForCv && (
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 10,
                  padding: "9px 12px",
                  borderRadius: "var(--radius-sm)",
                  background: "var(--sage-bg)",
                  color: "var(--sage)",
                  fontSize: 13,
                }}
              >
                <span>
                  Adaptando a oferta: <strong>{pendingJobForCv.title}</strong> en{" "}
                  <strong>{pendingJobForCv.company}</strong>
                </span>
                <button
                  type="button"
                  className="btn btn-ghost btn-sm"
                  onClick={onClearPendingJob}
                >
                  Quitar oferta
                </button>
              </div>
            )}

            {cvs.length > 0 && (
              <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                {cvs.map((cv) => (
                  <div key={cv.id} style={{ display: "inline-flex", alignItems: "center", gap: 2 }}>
                    <button
                      type="button"
                      className={`tab-pill ${activeCv?.id === cv.id ? "active" : ""}`}
                      style={{ fontSize: 12, padding: "4px 10px" }}
                      onClick={() => setActiveCv(cv)}
                    >
                      <span>{cv.title}</span>
                      <span className="mono">{cv.ats_score}</span>
                    </button>
                    <button
                      type="button"
                      className="btn btn-ghost btn-icon"
                      style={{ width: 24, height: 24 }}
                      onClick={async () => {
                        await deleteCv(cv.id);
                        const next = cvs.filter((x) => x.id !== cv.id);
                        setCvs(next);
                        if (activeCv?.id === cv.id) setActiveCv(next[0] ?? null);
                      }}
                      aria-label="Eliminar CV"
                    >
                      <Trash2 size={11} />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>

          {activeCv && (
            <>
              {/* ATS Score & Export Toolbar */}
              <div
                className="editorial-card no-print"
                style={{
                  flexDirection: "row",
                  alignItems: "center",
                  justifyContent: "space-between",
                  flexWrap: "wrap",
                  padding: "14px 18px",
                }}
              >
                <div style={{ display: "flex", gap: 10, alignItems: "center", flexWrap: "wrap" }}>
                  <span className="quiet-badge sage mono">
                    ATS Score: {activeCv.ats_score}/100
                  </span>
                  {activeCv.matched_keywords.slice(0, 6).map((kw) => (
                    <span key={kw} className="quiet-badge">
                      ✓ {kw}
                    </span>
                  ))}
                  {activeCv.missing_keywords.slice(0, 3).map((kw) => (
                    <span key={kw} className="quiet-badge ochre">
                      + {kw}
                    </span>
                  ))}
                </div>

                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => {
                      void navigator.clipboard.writeText(activeCv.cv_markdown);
                      toast.success("CV copiado en Markdown");
                    }}
                  >
                    <Copy size={13} />
                    <span>Copiar Markdown</span>
                  </button>
                  <button
                    type="button"
                    className="btn btn-primary btn-sm"
                    onClick={() => window.print()}
                  >
                    <Printer size={13} />
                    <span>Exportar PDF (ATS)</span>
                  </button>
                </div>
              </div>

              {/* Clean Single-Column Print-Ready ATS Sheet */}
              <article className="ats-sheet">
                <h1>{activeCv.structured_cv.full_name || "Candidato"}</h1>
                {activeCv.structured_cv.headline && (
                  <div style={{ fontSize: 14, color: "#444", marginTop: 2 }}>
                    {activeCv.structured_cv.headline}
                  </div>
                )}
                {activeCv.structured_cv.contact_line && (
                  <div style={{ fontSize: 12, color: "#555", marginTop: 5 }}>
                    {activeCv.structured_cv.contact_line}
                    {(activeCv.structured_cv.links?.length ?? 0) > 0 &&
                      " · " +
                        activeCv.structured_cv
                          .links!.map((l) => `${l.label}: ${l.url}`)
                          .join(" · ")}
                  </div>
                )}

                {activeCv.structured_cv.summary && (
                  <>
                    <h2>{activeCv.language === "en" ? "Professional Summary" : "Resumen Profesional"}</h2>
                    <p style={{ margin: 0 }}>{activeCv.structured_cv.summary}</p>
                  </>
                )}

                {(activeCv.structured_cv.core_competencies?.length ?? 0) > 0 && (
                  <>
                    <h2>{activeCv.language === "en" ? "Core Competencies" : "Competencias Clave"}</h2>
                    <p style={{ margin: 0 }}>
                      {activeCv.structured_cv.core_competencies!.join(" · ")}
                    </p>
                  </>
                )}

                {(activeCv.structured_cv.experience?.length ?? 0) > 0 && (
                  <>
                    <h2>{activeCv.language === "en" ? "Experience" : "Experiencia"}</h2>
                    {activeCv.structured_cv.experience!.map((exp, i) => (
                      <div key={i} style={{ marginBottom: 10 }}>
                        <div style={{ display: "flex", justifyContent: "space-between", fontWeight: 700 }}>
                          <span>
                            {exp.role} — {exp.company}
                          </span>
                          <span style={{ fontWeight: 500, color: "#444" }}>{exp.period}</span>
                        </div>
                        {exp.location && (
                          <div style={{ fontSize: 12, color: "#555" }}>{exp.location}</div>
                        )}
                        <ul>
                          {exp.bullets.map((b, j) => (
                            <li key={j}>{b}</li>
                          ))}
                        </ul>
                      </div>
                    ))}
                  </>
                )}

                {(activeCv.structured_cv.projects?.length ?? 0) > 0 && (
                  <>
                    <h2>{activeCv.language === "en" ? "Selected Projects" : "Proyectos y Portafolio"}</h2>
                    {activeCv.structured_cv.projects!.map((pr, i) => (
                      <div key={i} style={{ marginBottom: 8 }}>
                        <div style={{ fontWeight: 700 }}>
                          {pr.name}
                          {pr.link ? ` (${pr.link})` : ""}
                        </div>
                        <ul>
                          {pr.bullets.map((b, j) => (
                            <li key={j}>{b}</li>
                          ))}
                        </ul>
                      </div>
                    ))}
                  </>
                )}

                {(activeCv.structured_cv.education?.length ?? 0) > 0 && (
                  <>
                    <h2>{activeCv.language === "en" ? "Education" : "Educación"}</h2>
                    {activeCv.structured_cv.education!.map((ed, i) => (
                      <div
                        key={i}
                        style={{ display: "flex", justifyContent: "space-between", marginBottom: 4 }}
                      >
                        <span>
                          <strong>{ed.degree}</strong> — {ed.institution}
                        </span>
                        <span style={{ color: "#444" }}>{ed.period}</span>
                      </div>
                    ))}
                  </>
                )}

                {((activeCv.structured_cv.certifications?.length ?? 0) > 0 ||
                  (activeCv.structured_cv.languages?.length ?? 0) > 0) && (
                  <>
                    <h2>
                      {activeCv.language === "en"
                        ? "Certifications & Languages"
                        : "Certificaciones e Idiomas"}
                    </h2>
                    <p style={{ margin: 0 }}>
                      {[
                        ...(activeCv.structured_cv.certifications ?? []),
                        ...(activeCv.structured_cv.languages ?? []),
                      ].join(" · ")}
                    </p>
                  </>
                )}
              </article>
            </>
          )}
        </div>
      )}
    </div>
  );
}

function splitCsv(raw: string): string[] {
  return raw
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);
}

function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onloadend = () => {
      const result = String(reader.result ?? "");
      const idx = result.indexOf(",");
      resolve(idx >= 0 ? result.slice(idx + 1) : result);
    };
    reader.onerror = reject;
    reader.readAsDataURL(file);
  });
}
