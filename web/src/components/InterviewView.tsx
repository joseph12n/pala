import {
  Loader2,
  Mic,
  Plus,
  Send,
  Sparkles,
  Square,
  Trash2,
  Volume2,
  VolumeX,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import ReactMarkdown from "react-markdown";
import { toast } from "sonner";
import {
  deleteInterview,
  fetchInterviews,
  sendInterviewTurn,
  startInterview,
  synthesizeInterview,
} from "../api";
import type { InterviewSession } from "../types";

interface InterviewViewProps {
  hasGeminiKey: boolean;
  onGoToSettings: () => void;
  onSynthesized: () => Promise<void>;
}

const STAGE_LABELS: Record<string, string> = {
  contexto: "1. Contexto",
  experiencia: "2. Experiencia",
  paradigmas_1: "3. Paradigmas I",
  paradigmas_2: "4. Paradigmas II",
  cierre: "5. Síntesis",
};

export function InterviewView({
  hasGeminiKey,
  onGoToSettings,
  onSynthesized,
}: InterviewViewProps) {
  const [sessions, setSessions] = useState<InterviewSession[]>([]);
  const [active, setActive] = useState<InterviewSession | null>(null);
  const [focusArea, setFocusArea] = useState("");
  const [draft, setDraft] = useState("");
  const [busy, setBusy] = useState(false);
  const [synthesizing, setSynthesizing] = useState(false);
  const [speakReplies, setSpeakReplies] = useState(false);

  // Voice recording state
  const [recording, setRecording] = useState(false);
  const [recordSecs, setRecordSecs] = useState(0);
  const mediaRecRef = useRef<MediaRecorder | null>(null);
  const chunksRef = useRef<Blob[]>([]);
  const recTimerRef = useRef<number | null>(null);
  const endRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    void fetchInterviews()
      .then((res) => {
        setSessions(res.interviews);
        if (res.interviews.length > 0) setActive(res.interviews[0]);
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [active?.messages.length]);

  function speakText(text: string) {
    if (!speakReplies || typeof window === "undefined" || !("speechSynthesis" in window)) {
      return;
    }
    try {
      window.speechSynthesis.cancel();
      const plain = text.replace(/[#*_`]/g, "").trim();
      const utter = new SpeechSynthesisUtterance(plain);
      utter.lang = "es-ES";
      utter.rate = 1.03;
      window.speechSynthesis.speak(utter);
    } catch {
      // ignore tts errors
    }
  }

  async function handleStart() {
    if (!hasGeminiKey) {
      toast.error("Configura tu GEMINI_API_KEY en Ajustes e IA primero.");
      onGoToSettings();
      return;
    }
    setBusy(true);
    try {
      const created = await startInterview({
        focus_area: focusArea.trim() || undefined,
      });
      setSessions((prev) => [created, ...prev]);
      setActive(created);
      setFocusArea("");
      const firstMsg = created.messages[created.messages.length - 1];
      if (firstMsg?.role === "assistant") speakText(firstMsg.content);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "No se pudo iniciar la entrevista");
    } finally {
      setBusy(false);
    }
  }

  async function handleSendText(overrideText?: string) {
    const content = (overrideText ?? draft).trim();
    if (!active || !content || busy) return;
    setDraft("");
    setBusy(true);
    try {
      const updated = await sendInterviewTurn(active.id, { text: content });
      setActive(updated);
      setSessions((prev) => prev.map((s) => (s.id === updated.id ? updated : s)));
      const last = updated.messages[updated.messages.length - 1];
      if (last?.role === "assistant") speakText(last.content);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error enviando respuesta");
      setDraft(content);
    } finally {
      setBusy(false);
    }
  }

  async function toggleRecording() {
    if (!active) return;
    if (recording) {
      mediaRecRef.current?.stop();
      setRecording(false);
      if (recTimerRef.current) window.clearInterval(recTimerRef.current);
      return;
    }

    if (!navigator.mediaDevices?.getUserMedia) {
      toast.error("Tu navegador no soporta grabación de micrófono.");
      return;
    }

    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const mime = MediaRecorder.isTypeSupported("audio/webm;codecs=opus")
        ? "audio/webm;codecs=opus"
        : MediaRecorder.isTypeSupported("audio/webm")
          ? "audio/webm"
          : "audio/mp4";
      const rec = new MediaRecorder(stream, { mimeType: mime });
      chunksRef.current = [];

      rec.ondataavailable = (ev) => {
        if (ev.data.size > 0) chunksRef.current.push(ev.data);
      };

      rec.onstop = async () => {
        stream.getTracks().forEach((t) => t.stop());
        const blob = new Blob(chunksRef.current, { type: mime });
        if (blob.size < 400) {
          toast.error("Audio muy corto, intenta hablar unos segundos más.");
          return;
        }
        setBusy(true);
        try {
          const base64 = await blobToBase64(blob);
          const cleanMime = mime.split(";")[0];
          const updated = await sendInterviewTurn(active.id, {
            audio_base64: base64,
            audio_mime: cleanMime,
          });
          setActive(updated);
          setSessions((prev) => prev.map((s) => (s.id === updated.id ? updated : s)));
          const last = updated.messages[updated.messages.length - 1];
          if (last?.role === "assistant") speakText(last.content);
        } catch (err) {
          toast.error(err instanceof Error ? err.message : "Error procesando audio");
        } finally {
          setBusy(false);
        }
      };

      mediaRecRef.current = rec;
      rec.start();
      setRecording(true);
      setRecordSecs(0);
      recTimerRef.current = window.setInterval(() => {
        setRecordSecs((s) => s + 1);
      }, 1000);
    } catch {
      toast.error("No se concedió permiso al micrófono.");
    }
  }

  async function handleSynthesize() {
    if (!active || synthesizing) return;
    setSynthesizing(true);
    try {
      const res = await synthesizeInterview(active.id);
      toast.success(
        `Perfil sintetizado: ${res.profiles.length} perfiles creados y evaluación lista.`
      );
      await onSynthesized();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error sintetizando perfiles");
    } finally {
      setSynthesizing(false);
    }
  }

  async function handleDeleteSession(id: number) {
    try {
      await deleteInterview(id);
      const next = sessions.filter((s) => s.id !== id);
      setSessions(next);
      if (active?.id === id) setActive(next[0] ?? null);
      toast.success("Entrevista eliminada");
    } catch {
      toast.error("No se pudo eliminar la sesión");
    }
  }

  return (
    <div className="canvas-narrow">
      <div className="page-header">
        <div>
          <h1 className="page-title">Entrevista de perfil</h1>
          <p className="page-subtitle">
            Conversación corta de 5–10 minutos por texto o voz para evaluar criterio y paradigmas reales
            (sin pruebas de código) y generar múltiples perfiles + CV ATS.
          </p>
        </div>

        <button
          type="button"
          className="btn btn-sm btn-ghost"
          onClick={() => {
            setSpeakReplies((v) => !v);
            if (speakReplies && "speechSynthesis" in window) {
              window.speechSynthesis.cancel();
            }
          }}
        >
          {speakReplies ? <Volume2 size={14} /> : <VolumeX size={14} />}
          <span>{speakReplies ? "Voz IA activa" : "Solo texto"}</span>
        </button>
      </div>

      {!hasGeminiKey && (
        <div
          className="editorial-card"
          style={{
            background: "var(--ochre-bg)",
            borderColor: "var(--ochre-line)",
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "space-between",
            flexWrap: "wrap",
          }}
        >
          <div style={{ maxWidth: 520 }}>
            <strong>Conecta tu API key de Gemini Studio</strong>
            <p style={{ margin: "3px 0 0", fontSize: 13, color: "var(--ink-2)" }}>
              Para conversar por texto o voz, evaluar paradigmas y sintetizar perfiles ATS necesitas
              pegar tu clave gratuita de Google AI Studio.
            </p>
          </div>
          <button type="button" className="btn btn-primary" onClick={onGoToSettings}>
            Configurar Gemini API
          </button>
        </div>
      )}

      {/* Session launcher / switcher */}
      <div className="editorial-card" style={{ padding: "14px 16px" }}>
        <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
          <input
            type="text"
            className="input"
            style={{ flex: "1 1 240px" }}
            placeholder="Enfoque opcional (ej. Diseño UX + Producto, Cloud AWS y Agentes, o déjalo vacío)..."
            value={focusArea}
            onChange={(e) => setFocusArea(e.target.value)}
            disabled={busy}
          />
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => void handleStart()}
            disabled={busy}
          >
            {busy && !active ? (
              <Loader2 size={14} style={{ animation: "spin 0.9s linear infinite" }} />
            ) : (
              <Plus size={14} />
            )}
            <span>Nueva entrevista</span>
          </button>
        </div>

        {sessions.length > 0 && (
          <div style={{ display: "flex", gap: 6, flexWrap: "wrap", marginTop: 4 }}>
            {sessions.map((s) => (
              <div
                key={s.id}
                style={{ display: "inline-flex", alignItems: "center", gap: 2 }}
              >
                <button
                  type="button"
                  className={`tab-pill ${active?.id === s.id ? "active" : ""}`}
                  style={{ fontSize: 12, padding: "4px 10px" }}
                  onClick={() => setActive(s)}
                >
                  <span>{s.title}</span>
                  <span className="mono" style={{ opacity: 0.7 }}>
                    {s.progress_pct}%
                  </span>
                </button>
                <button
                  type="button"
                  className="btn btn-ghost btn-icon"
                  style={{ width: 24, height: 24 }}
                  onClick={() => void handleDeleteSession(s.id)}
                  aria-label="Eliminar entrevista"
                >
                  <Trash2 size={11} />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Active Interview Conversation */}
      {active ? (
        <>
          {/* Progress header */}
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              gap: 12,
              flexWrap: "wrap",
              padding: "0 4px",
            }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <span className="quiet-badge sage">
                {STAGE_LABELS[active.stage] ?? active.stage}
              </span>
              <span className="mono" style={{ fontSize: 12, color: "var(--ink-3)" }}>
                Avance {active.progress_pct}%
              </span>
            </div>

            {active.messages.length >= 3 && (
              <button
                type="button"
                className={`btn btn-sm ${active.ready_to_synthesize ? "btn-primary" : "btn-sage"}`}
                onClick={() => void handleSynthesize()}
                disabled={synthesizing || busy}
              >
                {synthesizing ? (
                  <>
                    <Loader2 size={13} style={{ animation: "spin 0.9s linear infinite" }} />
                    <span>Sintetizando perfiles y evaluación...</span>
                  </>
                ) : (
                  <>
                    <Sparkles size={13} />
                    <span>
                      {active.synthesized
                        ? "Volver a sintetizar perfiles"
                        : "Generar perfiles y evaluación ahora"}
                    </span>
                  </>
                )}
              </button>
            )}
          </div>

          <div className="chat-stream">
            {active.messages.map((m, idx) => (
              <div key={idx} className={`chat-bubble ${m.role}`}>
                {m.is_voice && (
                  <div
                    style={{
                      fontSize: 11,
                      opacity: 0.72,
                      marginBottom: 4,
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 4,
                    }}
                  >
                    <Mic size={11} /> Nota de voz transcrita
                  </div>
                )}
                <div className={m.role === "assistant" ? "prose" : undefined}>
                  {m.role === "assistant" ? (
                    <ReactMarkdown>{m.content}</ReactMarkdown>
                  ) : (
                    m.content
                  )}
                </div>
              </div>
            ))}
            {busy && (
              <div className="chat-bubble assistant" style={{ opacity: 0.75 }}>
                <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <Loader2 size={14} style={{ animation: "spin 0.9s linear infinite" }} />
                  Analizando tu respuesta...
                </span>
              </div>
            )}
            <div ref={endRef} />
          </div>

          {active.quick_replies.length > 0 && !busy && (
            <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
              {active.quick_replies.map((qr) => (
                <button
                  key={qr}
                  type="button"
                  className="btn btn-sm"
                  style={{ height: "auto", padding: "6px 11px", whiteSpace: "normal", textAlign: "left" }}
                  onClick={() => void handleSendText(qr)}
                >
                  {qr}
                </button>
              ))}
            </div>
          )}

          {/* Text + Voice Composer */}
          <div className="composer-bar">
            <button
              type="button"
              className={`btn btn-icon ${recording ? "mic-recording" : ""}`}
              onClick={() => void toggleRecording()}
              disabled={busy}
              title={
                recording
                  ? "Detener y enviar audio a Gemini"
                  : "Grabar respuesta por voz (Gemini escucha tu audio)"
              }
            >
              {recording ? <Square size={14} /> : <Mic size={15} />}
            </button>

            {recording ? (
              <div
                style={{
                  flex: 1,
                  padding: "8px 6px",
                  display: "flex",
                  alignItems: "center",
                  gap: 10,
                  color: "var(--terra)",
                  fontWeight: 500,
                }}
              >
                <span className="mono">
                  Grabando {String(Math.floor(recordSecs / 60)).padStart(2, "0")}:
                  {String(recordSecs % 60).padStart(2, "0")}
                </span>
                <span style={{ fontSize: 12.5, color: "var(--ink-2)" }}>
                  Habla con naturalidad y pulsa el botón cuadrado para enviar.
                </span>
              </div>
            ) : (
              <textarea
                placeholder="Responde con naturalidad (Enter para enviar, Shift+Enter nueva línea, o usa el micrófono)..."
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
                disabled={busy}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && !e.shiftKey) {
                    e.preventDefault();
                    void handleSendText();
                  }
                }}
              />
            )}

            {!recording && (
              <button
                type="button"
                className="btn btn-primary btn-icon"
                disabled={busy || !draft.trim()}
                onClick={() => void handleSendText()}
                aria-label="Enviar mensaje"
              >
                <Send size={14} />
              </button>
            )}
          </div>
        </>
      ) : (
        <div
          className="editorial-card"
          style={{ padding: "40px 28px", textAlign: "center", alignItems: "center" }}
        >
          <h3 className="serif" style={{ margin: 0, fontSize: 26 }}>
            Descubre tus perfiles reales en 5 minutos
          </h3>
          <p style={{ maxWidth: 480, color: "var(--ink-2)", margin: 0 }}>
            En lugar de exámenes de código obsoletos, conversaremos sobre tus proyectos, tu criterio
            en arquitectura/herramientas/portafolio y las ciudades o modalidades que buscas.
          </p>
        </div>
      )}
    </div>
  );
}

function blobToBase64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onloadend = () => {
      const result = String(reader.result ?? "");
      const idx = result.indexOf(",");
      resolve(idx >= 0 ? result.slice(idx + 1) : result);
    };
    reader.onerror = reject;
    reader.readAsDataURL(blob);
  });
}
