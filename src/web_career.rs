use crate::gemini::{ChatMessage, GeminiClient};
use crate::models::{UpdateSettingsRequest, UpsertProfileRequest};
use crate::web::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

type ApiResult = Result<Json<Value>, (StatusCode, Json<Value>)>;

fn err_resp(status: StatusCode, msg: impl ToString) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": msg.to_string() })))
}

fn build_gemini(state: &AppState) -> Result<GeminiClient, (StatusCode, Json<Value>)> {
    let (key, model) = state
        .db
        .resolve_gemini_credentials()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    GeminiClient::new(key, Some(model))
        .map_err(|e| err_resp(StatusCode::PRECONDITION_REQUIRED, e))
}

pub fn career_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/settings", get(api_get_settings).put(api_update_settings))
        .route("/settings/test-gemini", post(api_test_gemini))
        .route("/search/expand", post(api_expand_search))
        .route("/jobs/{id}/translate", post(api_translate_job))
        .route("/candidate", get(api_get_candidate).put(api_save_candidate))
        .route("/candidate/import-cv", post(api_import_cv))
        .route("/profiles", get(api_list_profiles).post(api_create_profile))
        .route(
            "/profiles/{id}",
            put(api_update_profile).delete(api_delete_profile),
        )
        .route(
            "/interviews",
            get(api_list_interviews).post(api_start_interview),
        )
        .route(
            "/interviews/{id}",
            get(api_get_interview).delete(api_delete_interview),
        )
        .route("/interviews/{id}/turn", post(api_interview_turn))
        .route("/interviews/{id}/synthesize", post(api_synthesize_interview))
        .route("/cvs", get(api_list_cvs))
        .route("/cvs/generate", post(api_generate_cv))
        .route("/cvs/{id}", delete(api_delete_cv))
}

async fn api_get_settings(State(state): State<Arc<AppState>>) -> ApiResult {
    let s = state
        .db
        .get_settings_public()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::to_value(s).unwrap()))
}

async fn api_update_settings(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdateSettingsRequest>,
) -> ApiResult {
    let s = state
        .db
        .update_settings(&req)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::to_value(s).unwrap()))
}

async fn api_test_gemini(State(state): State<Arc<AppState>>) -> ApiResult {
    let client = build_gemini(&state)?;
    let (latency_ms, _) = client
        .test_connection()
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;
    Ok(Json(json!({
        "ok": true,
        "model": client.model(),
        "latency_ms": latency_ms
    })))
}

#[derive(Deserialize)]
struct ExpandSearchReq {
    query: String,
    country: Option<String>,
}

async fn api_expand_search(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ExpandSearchReq>,
) -> ApiResult {
    let client = build_gemini(&state)?;
    let res = client
        .expand_search_terms(req.query.trim(), req.country.as_deref())
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;
    Ok(Json(res))
}

async fn api_translate_job(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> ApiResult {
    let job = state
        .db
        .get_job_detail(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Oferta no encontrada"))?;

    // Return cached translation immediately if already present
    if job.description_es.is_some() {
        return Ok(Json(serde_json::to_value(job).unwrap()));
    }

    let desc = job
        .description
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_string();
    if desc.is_empty() && job.summary.language == "es" {
        return Ok(Json(serde_json::to_value(job).unwrap()));
    }

    let client = build_gemini(&state)?;
    let translated = client
        .translate_job_to_spanish(
            &job.summary.title,
            &job.summary.company,
            if desc.is_empty() {
                &job.summary.title
            } else {
                &desc
            },
        )
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    state
        .db
        .save_job_translation(
            id,
            &translated.title_es,
            &translated.description_es,
            &translated.ai_summary_es,
        )
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let updated = state
        .db
        .get_job_detail(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Oferta no encontrada"))?;
    Ok(Json(serde_json::to_value(updated).unwrap()))
}

// --- Candidate Base & CV Import ---

async fn api_get_candidate(State(state): State<Arc<AppState>>) -> ApiResult {
    let c = state
        .db
        .get_candidate()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::to_value(c).unwrap()))
}

#[derive(Deserialize)]
struct SaveCandidateReq {
    data: Value,
    evaluation: Option<Value>,
}

async fn api_save_candidate(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SaveCandidateReq>,
) -> ApiResult {
    let c = state
        .db
        .save_candidate(&req.data, req.evaluation.as_ref())
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::to_value(c).unwrap()))
}

#[derive(Deserialize)]
struct ImportCvReq {
    text: Option<String>,
    file_base64: Option<String>,
    mime_type: Option<String>,
    create_suggested_profiles: Option<bool>,
}

async fn api_import_cv(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ImportCvReq>,
) -> ApiResult {
    let client = build_gemini(&state)?;
    let parsed = client
        .parse_cv_document(
            req.text.as_deref(),
            req.file_base64.as_deref(),
            req.mime_type.as_deref(),
        )
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    let base = parsed
        .get("candidate_base")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let saved_candidate = state
        .db
        .save_candidate(&base, None)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let mut created_profiles = Vec::new();
    if req.create_suggested_profiles.unwrap_or(true) {
        if let Some(arr) = parsed.get("suggested_profiles").and_then(|v| v.as_array()) {
            for p in arr {
                if let Ok(upsert) = serde_json::from_value::<UpsertProfileRequest>(p.clone()) {
                    if let Ok(rec) = state.db.create_profile(&upsert) {
                        created_profiles.push(rec);
                    }
                }
            }
        }
    }

    Ok(Json(json!({
        "candidate": saved_candidate,
        "created_profiles": created_profiles
    })))
}

// --- Profiles CRUD ---

async fn api_list_profiles(State(state): State<Arc<AppState>>) -> ApiResult {
    let list = state
        .db
        .list_profiles()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "profiles": list })))
}

async fn api_create_profile(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpsertProfileRequest>,
) -> ApiResult {
    let p = state
        .db
        .create_profile(&req)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::to_value(p).unwrap()))
}

async fn api_update_profile(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(req): Json<UpsertProfileRequest>,
) -> ApiResult {
    let p = state
        .db
        .update_profile(id, &req)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, e))?
        .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Perfil no encontrado"))?;
    Ok(Json(serde_json::to_value(p).unwrap()))
}

async fn api_delete_profile(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> ApiResult {
    let ok = state
        .db
        .delete_profile(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "deleted": ok })))
}

// --- Interviews (Text + Voice via Gemini Studio) ---

async fn api_list_interviews(State(state): State<Arc<AppState>>) -> ApiResult {
    let list = state
        .db
        .list_interviews()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "interviews": list })))
}

#[derive(Deserialize, Default)]
struct StartInterviewReq {
    title: Option<String>,
    focus_area: Option<String>,
}

async fn api_start_interview(
    State(state): State<Arc<AppState>>,
    Json(req): Json<StartInterviewReq>,
) -> ApiResult {
    let client = build_gemini(&state)?;
    let candidate = state
        .db
        .get_candidate()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let prompt = match req.focus_area.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        Some(focus) => format!(
            "Inicia una entrevista breve (5-10 min) para descubrir mis perfiles profesionales y evaluar mi criterio. Quiero enfocarme especialmente en: {}. Haz una bienvenida breve y tu primera pregunta.",
            focus
        ),
        None => "Inicia una entrevista breve (5-10 min) para conocer mi trayectoria, los roles/ciudades que me interesan y evaluar mis paradigmas reales de trabajo. Haz una bienvenida cálida y breve con tu primera pregunta.".to_string(),
    };

    let turn = client
        .interview_turn(&[], &candidate.data, Some(&prompt), None, None)
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    let title = req
        .title
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            req.focus_area
                .filter(|s| !s.trim().is_empty())
                .map(|f| format!("Entrevista · {}", f))
                .unwrap_or_else(|| "Entrevista de descubrimiento".to_string())
        });

    let messages = vec![json!({
        "role": "assistant",
        "content": turn.assistant_reply,
        "stage": turn.stage
    })];

    let session = state
        .db
        .create_interview(
            &title,
            &turn.stage,
            turn.progress_pct,
            &messages,
            &turn.quick_replies,
        )
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::to_value(session).unwrap()))
}

async fn api_get_interview(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> ApiResult {
    let s = state
        .db
        .get_interview(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Entrevista no encontrada"))?;
    Ok(Json(serde_json::to_value(s).unwrap()))
}

#[derive(Deserialize)]
struct InterviewTurnReq {
    text: Option<String>,
    audio_base64: Option<String>,
    audio_mime: Option<String>,
}

async fn api_interview_turn(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(req): Json<InterviewTurnReq>,
) -> ApiResult {
    let client = build_gemini(&state)?;
    let session = state
        .db
        .get_interview(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Entrevista no encontrada"))?;

    let candidate = state
        .db
        .get_candidate()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let history: Vec<ChatMessage> = session
        .messages
        .iter()
        .filter_map(|m| {
            Some(ChatMessage {
                role: m.get("role")?.as_str()?.to_string(),
                content: m.get("content")?.as_str()?.to_string(),
                is_voice: m.get("is_voice").and_then(|v| v.as_bool()),
            })
        })
        .collect();

    let is_voice = req.audio_base64.is_some();
    let turn = client
        .interview_turn(
            &history,
            &candidate.data,
            req.text.as_deref(),
            req.audio_base64.as_deref(),
            req.audio_mime.as_deref(),
        )
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    let user_visible_text = if is_voice {
        turn.transcript
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or(req.text.clone())
            .unwrap_or_else(|| "[Respuesta de voz]".to_string())
    } else {
        req.text.clone().unwrap_or_default()
    };

    let mut next_messages = session.messages.clone();
    next_messages.push(json!({
        "role": "user",
        "content": user_visible_text,
        "is_voice": is_voice
    }));
    next_messages.push(json!({
        "role": "assistant",
        "content": turn.assistant_reply,
        "stage": turn.stage
    }));

    let updated = state
        .db
        .update_interview(
            id,
            &turn.stage,
            turn.progress_pct,
            &next_messages,
            &turn.quick_replies,
            turn.ready_to_synthesize,
            session.synthesized,
        )
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Entrevista no encontrada"))?;

    Ok(Json(serde_json::to_value(updated).unwrap()))
}

async fn api_synthesize_interview(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> ApiResult {
    let client = build_gemini(&state)?;
    let session = state
        .db
        .get_interview(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Entrevista no encontrada"))?;
    let candidate = state
        .db
        .get_candidate()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let history: Vec<ChatMessage> = session
        .messages
        .iter()
        .filter_map(|m| {
            Some(ChatMessage {
                role: m.get("role")?.as_str()?.to_string(),
                content: m.get("content")?.as_str()?.to_string(),
                is_voice: m.get("is_voice").and_then(|v| v.as_bool()),
            })
        })
        .collect();

    let synth = client
        .synthesize_profiles(&history, &candidate.data)
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    let new_base = synth
        .get("candidate_base")
        .cloned()
        .unwrap_or_else(|| candidate.data.clone());
    let new_eval = synth
        .get("skill_evaluation")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let saved_candidate = state
        .db
        .save_candidate(&new_base, Some(&new_eval))
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let mut created_profiles = Vec::new();
    if let Some(arr) = synth.get("profiles").and_then(|v| v.as_array()) {
        for p in arr {
            if let Ok(upsert) = serde_json::from_value::<UpsertProfileRequest>(p.clone()) {
                if let Ok(rec) = state.db.create_profile(&upsert) {
                    created_profiles.push(rec);
                }
            }
        }
    }

    let _ = state.db.update_interview(
        id,
        "cierre",
        100,
        &session.messages,
        &[],
        true,
        true,
    );

    Ok(Json(json!({
        "candidate": saved_candidate,
        "profiles": created_profiles
    })))
}

async fn api_delete_interview(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> ApiResult {
    let ok = state
        .db
        .delete_interview(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "deleted": ok })))
}

// --- Generated ATS CVs ---

async fn api_list_cvs(State(state): State<Arc<AppState>>) -> ApiResult {
    let list = state
        .db
        .list_cvs()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "cvs": list })))
}

#[derive(Deserialize)]
struct GenerateCvReq {
    profile_id: Option<i64>,
    job_id: Option<i64>,
    language: Option<String>,
}

async fn api_generate_cv(
    State(state): State<Arc<AppState>>,
    Json(req): Json<GenerateCvReq>,
) -> ApiResult {
    let client = build_gemini(&state)?;
    let candidate = state
        .db
        .get_candidate()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let profile_val = if let Some(pid) = req.profile_id {
        let p = state
            .db
            .get_profile(pid)
            .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
            .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Perfil no encontrado"))?;
        serde_json::to_value(p).unwrap()
    } else {
        let list = state
            .db
            .list_profiles()
            .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
        list.first()
            .map(|p| serde_json::to_value(p).unwrap())
            .unwrap_or_else(|| json!({ "name": "Perfil General", "summary": "" }))
    };

    let target_job_val = if let Some(jid) = req.job_id {
        let j = state
            .db
            .get_job_detail(jid)
            .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
            .ok_or_else(|| err_resp(StatusCode::NOT_FOUND, "Oferta no encontrada"))?;
        Some(json!({
            "title": j.summary.title,
            "company": j.summary.company,
            "location": j.summary.location,
            "work_mode": j.summary.work_mode,
            "description": j.description.unwrap_or_default()
        }))
    } else {
        None
    };

    let lang = req
        .language
        .as_deref()
        .filter(|l| matches!(*l, "es" | "en"))
        .unwrap_or("es");

    let generated = client
        .generate_ats_cv(&candidate.data, &profile_val, target_job_val.as_ref(), lang)
        .await
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    let saved = state
        .db
        .save_generated_cv(req.profile_id, req.job_id, &generated)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::to_value(saved).unwrap()))
}

async fn api_delete_cv(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> ApiResult {
    let ok = state
        .db
        .delete_cv(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "deleted": ok })))
}
