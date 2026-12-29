use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Instant;

pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";

#[derive(Debug, Clone)]
pub struct GeminiClient {
    http: Client,
    api_key: String,
    model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String, // "user" | "assistant"
    pub content: String,
    pub is_voice: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationOutput {
    pub title_es: String,
    pub description_es: String,
    pub ai_summary_es: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterviewTurnOutput {
    pub transcript: Option<String>,
    pub assistant_reply: String,
    pub stage: String,
    pub progress_pct: i32,
    pub quick_replies: Vec<String>,
    pub ready_to_synthesize: bool,
}

impl GeminiClient {
    pub fn new(api_key: String, model: Option<String>) -> Result<Self> {
        let key = api_key.trim().to_string();
        if key.is_empty() {
            return Err(anyhow!(
                "No hay GEMINI_API_KEY configurada. Agrégala en Ajustes e IA para usar funciones de Gemini Studio."
            ));
        }
        let m = model
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_string());
        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(90))
            .build()?;
        Ok(Self {
            http,
            api_key: key,
            model: m,
        })
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    async fn generate_raw(
        &self,
        system_instruction: &str,
        contents: Value,
        expect_json: bool,
        temperature: f32,
    ) -> Result<String> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let mut gen_cfg = json!({
            "temperature": temperature,
        });
        if expect_json {
            gen_cfg["responseMimeType"] = json!("application/json");
        }

        let body = json!({
            "systemInstruction": {
                "parts": [{ "text": system_instruction }]
            },
            "contents": contents,
            "generationConfig": gen_cfg
        });

        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("No se pudo conectar con Gemini Studio API")?;

        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            let err_msg = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| {
                    v.get("error")
                        .and_then(|e| e.get("message"))
                        .and_then(|m| m.as_str())
                        .map(|s| s.to_string())
                })
                .unwrap_or_else(|| format!("HTTP {}: {}", status.as_u16(), &text[..text.len().min(240)]));
            return Err(anyhow!("Gemini API error: {}", err_msg));
        }

        let val: Value = serde_json::from_str(&text)
            .context("Respuesta inválida de Gemini API")?;
        let out = val
            .get("candidates")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|cand| cand.get("content"))
            .and_then(|cnt| cnt.get("parts"))
            .and_then(|parts| parts.as_array())
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();

        if out.trim().is_empty() {
            return Err(anyhow!("Gemini devolvió una respuesta vacía"));
        }
        Ok(out)
    }

    pub async fn test_connection(&self) -> Result<(u128, String)> {
        let start = Instant::now();
        let reply = self
            .generate_raw(
                "Responde únicamente con JSON: {\"ok\": true}",
                json!([{ "role": "user", "parts": [{ "text": "ping" }] }]),
                true,
                0.0,
            )
            .await?;
        let ms = start.elapsed().as_millis();
        Ok((ms, reply))
    }

    pub async fn translate_job_to_spanish(
        &self,
        title: &str,
        company: &str,
        description: &str,
    ) -> Result<TranslationOutput> {
        let sys = "Eres un traductor técnico y analista laboral experto. Traduce ofertas de empleo del inglés (u otro idioma) al español natural y profesional. Conserva literales los nombres propios de tecnologías, herramientas, frameworks y servicios (ej. AWS, Kubernetes, React, Figma, Rust, CI/CD, SQL). Devuelve EXCLUSIVAMENTE JSON con las claves: title_es (string), description_es (string en Markdown limpio y bien estructurado), ai_summary_es (resumen concreto en 1-2 frases sobre el rol real, stack y condiciones).";
        let truncated: String = description.chars().take(9000).collect();
        let prompt = format!(
            "Empresa: {}\nTítulo original: {}\n\nDescripción original:\n{}",
            company, title, truncated
        );
        let raw = self
            .generate_raw(
                sys,
                json!([{ "role": "user", "parts": [{ "text": prompt }] }]),
                true,
                0.2,
            )
            .await?;
        let cleaned = strip_code_fences(&raw);
        let parsed: TranslationOutput = serde_json::from_str(&cleaned)
            .with_context(|| format!("No se pudo parsear traducción JSON de Gemini: {}", &cleaned[..cleaned.len().min(200)]))?;
        Ok(parsed)
    }

    pub async fn interview_turn(
        &self,
        history: &[ChatMessage],
        candidate_context: &Value,
        user_text: Option<&str>,
        audio_base64: Option<&str>,
        audio_mime: Option<&str>,
    ) -> Result<InterviewTurnOutput> {
        let sys = r#"Eres el entrevistador de descubrimiento profesional de "pala". Conduces entrevistas cortas (5 a 10 minutos, máximo 6-7 turnos) en español cercano, inteligente y directo para entender realmente a la persona y construir múltiples perfiles profesionales + su hoja de vida ATS.

REGLAS CRÍTICAS DE LA ENTREVISTA:
1. NUNCA hagas pruebas de código literal (nada de algoritmos leetcode ni "escribe una función que invierta un árbol"). Hoy los agentes escriben código; tú evalúas CRITERIO, PARADIGMAS, ARQUITECTURA, DECISIONES DE CONTEXTO Y DOMINIO REAL (ej. qué servicios de AWS elegirías y por qué, cómo orquestarías un agente con herramientas y límites, cómo defiendes un caso de estudio en tu portafolio de diseño, cómo estructurarías una migración o proceso real).
2. Haz UNA pregunta clara y bien enfocada por turno (máximo 2-3 frases breves antes de la pregunta).
3. Sigue este arco natural en 5 etapas:
   - "contexto": Panorama general, qué roles/áreas busca, país/ciudad/remoto, si tiene portafolio/GitHub/proyectos y qué habilidades secundarias posee.
   - "experiencia": Logros reales más relevantes y en qué otros roles paralelos podría encajar (para armar múltiples perfiles).
   - "paradigmas_1": Escenario práctico de criterio/paradigma en su área principal (sin código literal; evaluar cómo piensa y usa su suite de herramientas).
   - "paradigmas_2": Segundo escenario breve sobre trade-offs, agentes/automatización o evidencia en portafolio / área secundaria.
   - "cierre": Resumen rápido de los perfiles detectados y confirmación para generar los perfiles y la hoja de vida ATS.
4. Si el usuario envió AUDIO, primero transcribe con fidelidad lo que dijo en el campo "transcript" y respóndele de forma natural.
5. Cuando hayas cubierto al menos 4-5 intercambios sustanciales (o el usuario pida cerrar/generar), marca "ready_to_synthesize": true y "progress_pct": 100.

DEVUELVE EXCLUSIVAMENTE JSON con exactamente esta estructura:
{
  "transcript": string o null (solo si hubo audio del usuario),
  "assistant_reply": string (en español, Markdown limpio, claro y conciso),
  "stage": "contexto" | "experiencia" | "paradigmas_1" | "paradigmas_2" | "cierre",
  "progress_pct": integer entre 10 y 100,
  "quick_replies": [2 a 3 sugerencias breves de respuesta o dirección que el usuario puede tocar si prefiere],
  "ready_to_synthesize": boolean
}"#;

        let mut contents: Vec<Value> = Vec::new();
        let ctx_str = serde_json::to_string(candidate_context).unwrap_or_else(|_| "{}".to_string());
        contents.push(json!({
            "role": "user",
            "parts": [{
                "text": format!("Contexto previo del candidato (si ya cargó CV o datos base): {}", ctx_str)
            }]
        }));
        contents.push(json!({
            "role": "model",
            "parts": [{
                "text": "{\"transcript\":null,\"assistant_reply\":\"Entendido, tengo el contexto previo listo.\",\"stage\":\"contexto\",\"progress_pct\":10,\"quick_replies\":[],\"ready_to_synthesize\":false}"
            }]
        }));

        for msg in history {
            let role = if msg.role == "assistant" { "model" } else { "user" };
            contents.push(json!({
                "role": role,
                "parts": [{ "text": msg.content }]
            }));
        }

        let mut current_parts: Vec<Value> = Vec::new();
        if let Some(audio) = audio_base64 {
            let mime = audio_mime.unwrap_or("audio/webm");
            current_parts.push(json!({
                "inlineData": {
                    "mimeType": mime,
                    "data": audio
                }
            }));
            current_parts.push(json!({
                "text": user_text.unwrap_or("Escucha este audio del candidato, transcríbelo fielmente en 'transcript' y continúa la entrevista.")
            }));
        } else {
            let txt = user_text.unwrap_or("Inicia la entrevista con una bienvenida breve y tu primera pregunta de contexto.");
            current_parts.push(json!({ "text": txt }));
        }

        contents.push(json!({
            "role": "user",
            "parts": current_parts
        }));

        let raw = self
            .generate_raw(sys, Value::Array(contents), true, 0.5)
            .await?;
        let cleaned = strip_code_fences(&raw);
        let parsed: InterviewTurnOutput = serde_json::from_str(&cleaned)
            .with_context(|| format!("No se pudo parsear turno de entrevista: {}", &cleaned[..cleaned.len().min(220)]))?;
        Ok(parsed)
    }

    pub async fn synthesize_profiles(
        &self,
        history: &[ChatMessage],
        existing_base: &Value,
    ) -> Result<Value> {
        let sys = r#"Analiza la entrevista completa y los datos previos del candidato para construir:
1. Un perfil maestro estructurado en formato ATS ("candidate_base"), SIN INVENTAR experiencia ni métricas falsas.
2. Una evaluación conceptual de paradigmas y habilidades ("skill_evaluation") basada en su criterio demostrado.
3. De 2 a 4 perfiles profesionales diferenciados ("profiles") para que la persona pueda buscar y postular a distintas líneas donde realmente encaja (uno principal is_primary=true y otros secundarios/adyacentes).

Devuelve EXCLUSIVAMENTE JSON válido con esta estructura exacta:
{
  "candidate_base": {
    "full_name": string,
    "headline": string,
    "email": string,
    "phone": string,
    "location": string,
    "country": string,
    "city": string,
    "portfolio_links": [{ "label": string, "url": string }],
    "summary": string,
    "experience": [{ "role": string, "company": string, "period": string, "location": string, "highlights": [string] }],
    "projects": [{ "name": string, "role": string, "link": string, "description": string, "stack": [string] }],
    "education": [{ "degree": string, "institution": string, "period": string }],
    "certifications": [string],
    "languages": [string],
    "skills": [string]
  },
  "skill_evaluation": {
    "conceptual_score": integer (0-100),
    "validated_paradigms": [{ "topic": string, "level": "Sólido"|"Intermedio"|"En desarrollo", "evidence": string }],
    "strengths": [string],
    "growth_areas": [string],
    "portfolio_recommendations": [string]
  },
  "profiles": [
    {
      "name": string,
      "tagline": string,
      "summary": string,
      "target_roles": [string],
      "search_queries": [string],
      "preferred_country": string (slug JobSpy ej. "colombia", "spain", "usa" o "" si global),
      "preferred_city": string (ej. "Medellín" o ""),
      "preferred_work_mode": "remoto" | "hibrido" | "presencial" | "all",
      "core_skills": [string],
      "paradigms": [string],
      "is_primary": boolean
    }
  ]
}"#;

        let transcript: String = history
            .iter()
            .map(|m| format!("{}: {}", m.role.to_uppercase(), m.content))
            .collect::<Vec<_>>()
            .join("\n\n");

        let prompt = format!(
            "Datos base previos del candidato:\n{}\n\nTranscripción de la entrevista:\n{}",
            serde_json::to_string_pretty(existing_base).unwrap_or_default(),
            transcript
        );

        let raw = self
            .generate_raw(
                sys,
                json!([{ "role": "user", "parts": [{ "text": prompt }] }]),
                true,
                0.3,
            )
            .await?;
        let cleaned = strip_code_fences(&raw);
        let parsed: Value = serde_json::from_str(&cleaned)
            .with_context(|| format!("Error parseando síntesis de perfiles: {}", &cleaned[..cleaned.len().min(220)]))?;
        Ok(parsed)
    }

    pub async fn parse_cv_document(
        &self,
        text_content: Option<&str>,
        file_base64: Option<&str>,
        mime_type: Option<&str>,
    ) -> Result<Value> {
        let sys = r#"Extrae y estructura fielmente la hoja de vida proporcionada en formato ATS limpio (JSON). NO inventes datos faltantes; deja cadenas vacías o arreglos vacíos si no aparecen. Además sugiere 1 a 3 perfiles profesionales accionables detectados del CV.

Devuelve EXCLUSIVAMENTE JSON con esta estructura:
{
  "candidate_base": {
    "full_name": string,
    "headline": string,
    "email": string,
    "phone": string,
    "location": string,
    "country": string,
    "city": string,
    "portfolio_links": [{ "label": string, "url": string }],
    "summary": string,
    "experience": [{ "role": string, "company": string, "period": string, "location": string, "highlights": [string] }],
    "projects": [{ "name": string, "role": string, "link": string, "description": string, "stack": [string] }],
    "education": [{ "degree": string, "institution": string, "period": string }],
    "certifications": [string],
    "languages": [string],
    "skills": [string]
  },
  "suggested_profiles": [
    {
      "name": string,
      "tagline": string,
      "summary": string,
      "target_roles": [string],
      "search_queries": [string],
      "preferred_country": string,
      "preferred_city": string,
      "preferred_work_mode": "remoto" | "hibrido" | "presencial" | "all",
      "core_skills": [string],
      "paradigms": [string],
      "is_primary": boolean
    }
  ]
}"#;

        let mut parts: Vec<Value> = Vec::new();
        if let Some(b64) = file_base64 {
            parts.push(json!({
                "inlineData": {
                    "mimeType": mime_type.unwrap_or("application/pdf"),
                    "data": b64
                }
            }));
            parts.push(json!({
                "text": "Lee este documento de hoja de vida por completo y extrae el JSON estructurado ATS."
            }));
        } else if let Some(txt) = text_content {
            parts.push(json!({
                "text": format!("Extrae el JSON estructurado ATS de esta hoja de vida:\n\n{}", txt)
            }));
        } else {
            return Err(anyhow!("Debes proporcionar texto o un archivo PDF/Markdown de hoja de vida"));
        }

        let raw = self
            .generate_raw(sys, json!([{ "role": "user", "parts": parts }]), true, 0.1)
            .await?;
        let cleaned = strip_code_fences(&raw);
        let parsed: Value = serde_json::from_str(&cleaned)
            .with_context(|| format!("Error parseando CV: {}", &cleaned[..cleaned.len().min(220)]))?;
        Ok(parsed)
    }

    pub async fn generate_ats_cv(
        &self,
        candidate_base: &Value,
        profile: &Value,
        target_job: Option<&Value>,
        language: &str,
    ) -> Result<Value> {
        let sys = r#"Eres un especialista en currículums ATS de nivel ejecutivo (estándar Harvard / Tech ATS). Genera una hoja de vida de una sola columna, sobria, orientada a logros concretos y 100% compatible con lectores ATS.

REGLAS ESTRICTAS:
1. PROHIBIDO inventar empresas, cargos, títulos, fechas o métricas que no estén respaldados por la base del candidato o su perfil.
2. Reordena, enfoca y redacta con verbos de acción claros para maximizar relevancia con el perfil seleccionado (y con la oferta objetivo si se proporciona).
3. Redacta todo el CV en el idioma pedido ("es" = español, "en" = inglés).
4. Devuelve EXCLUSIVAMENTE JSON válido con esta estructura:
{
  "title": string (nombre descriptivo del CV generado),
  "language": "es" | "en",
  "ats_score": integer (0-100),
  "matched_keywords": [string],
  "missing_keywords": [string],
  "tailoring_notes": [string],
  "structured_cv": {
    "full_name": string,
    "headline": string,
    "contact_line": string,
    "links": [{ "label": string, "url": string }],
    "summary": string,
    "core_competencies": [string],
    "experience": [{ "role": string, "company": string, "period": string, "location": string, "bullets": [string] }],
    "projects": [{ "name": string, "context": string, "link": string, "bullets": [string] }],
    "education": [{ "degree": string, "institution": string, "period": string }],
    "certifications": [string],
    "languages": [string]
  },
  "cv_markdown": string (versión completa en Markdown limpio listo para copiar)
}"#;

        let job_block = match target_job {
            Some(j) => format!(
                "\n\nOFERTA OBJETIVO A ADAPTAR:\n{}",
                serde_json::to_string_pretty(j).unwrap_or_default()
            ),
            None => String::new(),
        };

        let prompt = format!(
            "Idioma de salida: {}\n\nBASE MAESTRA DEL CANDIDATO:\n{}\n\nPERFIL OBJETIVO:\n{}{}",
            language,
            serde_json::to_string_pretty(candidate_base).unwrap_or_default(),
            serde_json::to_string_pretty(profile).unwrap_or_default(),
            job_block
        );

        let raw = self
            .generate_raw(
                sys,
                json!([{ "role": "user", "parts": [{ "text": prompt }] }]),
                true,
                0.25,
            )
            .await?;
        let cleaned = strip_code_fences(&raw);
        let parsed: Value = serde_json::from_str(&cleaned)
            .with_context(|| format!("Error parseando CV ATS generado: {}", &cleaned[..cleaned.len().min(220)]))?;
        Ok(parsed)
    }
}

fn strip_code_fences(raw: &str) -> String {
    let t = raw.trim();
    if let Some(rest) = t.strip_prefix("```json") {
        if let Some(inner) = rest.strip_suffix("```") {
            return inner.trim().to_string();
        }
    }
    if let Some(rest) = t.strip_prefix("```") {
        if let Some(inner) = rest.strip_suffix("```") {
            return inner.trim().to_string();
        }
    }
    t.to_string()
}
