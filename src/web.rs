use crate::countries::{canonical_country, countries_with_cities, to_jobspy_country_slug};
use crate::db::Database;
use crate::gemini::GeminiClient;
use crate::jobspy_client::{run_jobspy_scrape, ScrapeRequest};
use crate::models::{
    BulkStatusRequest, CreateBlockRuleRequest, JobFilter, UpdateJobRequest,
};
use crate::slop::normalize_job;
use crate::web_career::career_routes;
use anyhow::Result;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use rust_embed::Embed;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

#[derive(Embed)]
#[folder = "web/dist"]
struct WebAssets;

#[derive(Debug, Clone, Serialize)]
pub struct ScrapeTaskStatus {
    pub task_id: String,
    pub phase: String,
    pub message: String,
    pub query: String,
    pub country: Option<String>,
    pub location: Option<String>,
    pub portals: Vec<String>,
    pub started_at_ms: u128,
    pub elapsed_ms: u128,
    pub result: Option<Value>,
    pub error: Option<String>,
}

pub struct AppState {
    pub db: Database,
    pub tasks: Mutex<HashMap<String, ScrapeTaskStatus>>,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub(crate) fn is_allowed_local_origin(origin: &str) -> bool {
    let Ok(parsed) = url::Url::parse(origin) else {
        return false;
    };
    if parsed.scheme() != "http"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.path() != "/"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return false;
    }
    matches!(
        parsed.host(),
        Some(url::Host::Domain("localhost"))
            | Some(url::Host::Ipv4(std::net::Ipv4Addr::LOCALHOST))
            | Some(url::Host::Ipv6(std::net::Ipv6Addr::LOCALHOST))
    )
}

pub async fn start_server(db: Database, host: String, port: u16) -> Result<()> {
    let state = Arc::new(AppState {
        db,
        tasks: Mutex::new(HashMap::new()),
    });

    let api = Router::new()
        .route("/countries", get(api_countries))
        .route("/stats", get(api_stats))
        .route("/facets", get(api_facets))
        .route("/scrape", post(api_scrape_sync))
        .route("/scrape/start", post(api_scrape_start))
        .route("/scrape/status/{task_id}", get(api_scrape_status))
        .route("/jobs", get(api_list_jobs))
        .route("/jobs/bulk-status", post(api_bulk_status))
        .route("/jobs/{id}", get(api_get_job))
        .route("/jobs/{id}", patch(api_update_job))
        .route("/blocklist", get(api_list_blocklist))
        .route("/blocklist", post(api_add_block_rule))
        .route("/blocklist/{id}", delete(api_delete_block_rule))
        .route("/runs", get(api_list_runs))
        .route("/runs/{id}", delete(api_delete_run))
        .merge(career_routes());

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|origin, _req| {
            origin.to_str().is_ok_and(is_allowed_local_origin)
        }))
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .nest("/api", api)
        .fallback(serve_static)
        .layer(cors)
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("pala web UI activa en http://{}", addr);
    println!("Presiona Ctrl+C para detener el servidor.");

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;

    Ok(())
}

fn err_resp(status: StatusCode, msg: impl ToString) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": msg.to_string() })))
}

async fn api_countries() -> Json<Value> {
    Json(json!({ "countries": countries_with_cities() }))
}

async fn api_stats(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let stats = state
        .db
        .get_stats()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::to_value(stats).unwrap()))
}

async fn api_facets(
    State(state): State<Arc<AppState>>,
    Query(filter): Query<JobFilter>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let facets = state
        .db
        .get_facets(&filter)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::to_value(facets).unwrap()))
}

fn build_scrape_label(req: &ScrapeRequest, resolved_country: Option<&str>, resolved_loc: Option<&str>) -> String {
    if let Some(lbl) = req.label.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        return lbl.to_string();
    }
    let scope = resolved_loc
        .or(resolved_country)
        .unwrap_or("Global");
    format!("{} · {}", req.search_term.trim(), scope)
}

async fn api_scrape_sync(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ScrapeRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let req_clone = req.clone();
    let outcome = tokio::task::spawn_blocking(move || run_jobspy_scrape(&req_clone, |_, _| {}))
        .await
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    let label = build_scrape_label(
        &req,
        outcome.resolved_country.as_deref(),
        outcome.resolved_location.as_deref(),
    );

    let ingest = state
        .db
        .ingest_values_with_country(
            &outcome.jobs,
            &label,
            Some(req.search_term.trim()),
            outcome.resolved_location.as_deref(),
            outcome.resolved_country.as_deref(),
            None,
        )
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(json!({
        "run_id": ingest.run_id,
        "label": ingest.label,
        "total_raw": ingest.total_raw,
        "inserted": ingest.inserted,
        "updated": ingest.updated,
        "quarantined": ingest.quarantined,
        "resolved_country": outcome.resolved_country,
        "resolved_location": outcome.resolved_location,
        "search_id": outcome.search_id,
        "warnings": outcome.warnings,
        "errors": outcome.errors
    })))
}

async fn api_scrape_start(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ScrapeRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    if req.search_term.trim().is_empty() {
        return Err(err_resp(
            StatusCode::BAD_REQUEST,
            "Debes indicar un término de búsqueda",
        ));
    }

    let started = now_ms();
    let task_id = format!("scr-{}", started);
    let portals = req
        .site_name
        .clone()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| vec!["indeed".to_string(), "linkedin".to_string()]);

    let initial = ScrapeTaskStatus {
        task_id: task_id.clone(),
        phase: "starting".to_string(),
        message: "Preparando búsqueda global en portales...".to_string(),
        query: req.search_term.trim().to_string(),
        country: req.country.clone().or(req.country_indeed.clone()),
        location: req.location.clone(),
        portals: portals.clone(),
        started_at_ms: started,
        elapsed_ms: 0,
        result: None,
        error: None,
    };

    {
        let mut map = state.tasks.lock().unwrap();
        // Keep last 20 tasks in memory
        if map.len() > 20 {
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            for old_k in keys.into_iter().take(10) {
                map.remove(&old_k);
            }
        }
        map.insert(task_id.clone(), initial.clone());
    }

    let state_bg = Arc::clone(&state);
    let tid_bg = task_id.clone();
    let req_bg = req.clone();

    tokio::spawn(async move {
        let include_intl = req_bg.include_international_remote.unwrap_or(false);

        // Optional semantic English term for international remote hubs (1 tiny call if Gemini configured)
        let mut intl_term = req_bg.search_term.trim().to_string();
        if include_intl {
            if let Ok((key, model)) = state_bg.db.resolve_gemini_credentials() {
                if let Ok(client) = GeminiClient::new(key, Some(model)) {
                    let ctry_lbl = req_bg
                        .country
                        .as_deref()
                        .and_then(canonical_country);
                    if let Ok(exp) = client
                        .expand_search_terms(req_bg.search_term.trim(), ctry_lbl.as_deref())
                        .await
                    {
                        if let Some(en) = exp.get("international_en").and_then(|v| v.as_str()) {
                            if !en.trim().is_empty() {
                                intl_term = en.trim().to_string();
                            }
                        }
                    }
                }
            }
        }

        let state_progress = Arc::clone(&state_bg);
        let tid_progress = tid_bg.clone();
        let req_exec = req_bg.clone();

        let join_res = tokio::task::spawn_blocking(move || {
            run_jobspy_scrape(&req_exec, |phase, msg| {
                if let Ok(mut map) = state_progress.tasks.lock() {
                    if let Some(t) = map.get_mut(&tid_progress) {
                        t.phase = phase.to_string();
                        t.message = msg.to_string();
                        t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                    }
                }
            })
        })
        .await;

        match join_res {
            Ok(Ok(outcome)) => {
                let mut all_jobs = outcome.jobs;

                // Automatic freshness fallback: for non-software or niche professions (multimedia,
                // diseño, arquitectura, música, oficios, ingeniería industrial/mecánica), a narrow
                // hours_old window (e.g. 72h) can return very few results. If < 8 jobs returned,
                // automatically widen once without hours_old so the user gets real coverage.
                if all_jobs.len() < 8 && req_bg.hours_old.unwrap_or(0) > 0 {
                    if let Ok(mut map) = state_bg.tasks.lock() {
                        if let Some(t) = map.get_mut(&tid_bg) {
                            t.phase = "scraping".to_string();
                            t.message = format!(
                                "Pocas vacantes recientes ({}); ampliando ventana de fechas para \"{}\"...",
                                all_jobs.len(),
                                req_bg.search_term.trim()
                            );
                            t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                        }
                    }
                    let mut widened = req_bg.clone();
                    widened.hours_old = None;
                    if let Ok(Ok(wide_out)) =
                        tokio::task::spawn_blocking(move || run_jobspy_scrape(&widened, |_, _| {}))
                            .await
                    {
                        all_jobs.extend(wide_out.jobs);
                    }
                }

                let mut intl_added: usize = 0;

                // Optional Pass 2: Multi-country remote hubs (strictly keeping ONLY remote offers!)
                if include_intl {
                    let home_slug = req_bg
                        .country
                        .as_deref()
                        .and_then(to_jobspy_country_slug)
                        .unwrap_or("");
                    let hubs: Vec<String> = req_bg
                        .international_hubs
                        .clone()
                        .filter(|v| !v.is_empty())
                        .unwrap_or_else(|| {
                            vec![
                                "spain".to_string(),
                                "uk".to_string(),
                                "brazil".to_string(),
                                "usa".to_string(),
                            ]
                        })
                        .into_iter()
                        .filter(|h| h.to_lowercase() != home_slug)
                        .take(4)
                        .collect();

                    for hub in hubs {
                        if let Ok(mut map) = state_bg.tasks.lock() {
                            if let Some(t) = map.get_mut(&tid_bg) {
                                t.phase = "scraping".to_string();
                                t.message = format!(
                                    "Buscando remoto internacional en {} (\"{}\")...",
                                    hub.to_uppercase(),
                                    intl_term
                                );
                                t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                            }
                        }

                        let hub_req = ScrapeRequest {
                            search_term: if hub == "spain" {
                                req_bg.search_term.trim().to_string()
                            } else {
                                intl_term.clone()
                            },
                            country: Some(hub.clone()),
                            location: None,
                            country_indeed: Some(hub.clone()),
                            work_mode: Some("remoto".to_string()),
                            job_type: req_bg.job_type.clone(),
                            site_name: Some(vec!["indeed".to_string()]),
                            is_remote: Some(true),
                            // Use at least 14 days (336h) for international remote hubs so non-software roles appear
                            hours_old: Some(req_bg.hours_old.unwrap_or(336).max(336)),
                            results_wanted: Some(8),
                            fetch_description: Some(false),
                            include_international_remote: Some(false),
                            international_hubs: None,
                            label: None,
                        };

                        if let Ok(Ok(hub_out)) =
                            tokio::task::spawn_blocking(move || run_jobspy_scrape(&hub_req, |_, _| {}))
                                .await
                        {
                            let hub_canon = canonical_country(&hub);
                            for mut val in hub_out.jobs {
                                if let Some(obj) = val.as_object_mut() {
                                    if !obj.contains_key("country") {
                                        if let Some(ref c) = hub_canon {
                                            obj.insert("country".to_string(), Value::String(c.clone()));
                                        }
                                    }
                                }
                                if let Some(norm) = normalize_job(&val, hub_canon.as_deref()) {
                                    if norm.work_mode == "remoto" {
                                        all_jobs.push(val);
                                        intl_added += 1;
                                    }
                                }
                            }
                        }
                    }
                }

                if let Ok(mut map) = state_bg.tasks.lock() {
                    if let Some(t) = map.get_mut(&tid_bg) {
                        t.phase = "saving".to_string();
                        t.message = format!(
                            "Guardando y deduplicando {} ofertas en SQLite...",
                            all_jobs.len()
                        );
                        t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                    }
                }

                let mut label = build_scrape_label(
                    &req_bg,
                    outcome.resolved_country.as_deref(),
                    outcome.resolved_location.as_deref(),
                );
                if include_intl && intl_added > 0 {
                    label = format!("{} + Remoto Intl", label);
                }

                match state_bg.db.ingest_values_with_country(
                    &all_jobs,
                    &label,
                    Some(req_bg.search_term.trim()),
                    outcome.resolved_location.as_deref(),
                    outcome.resolved_country.as_deref(),
                    None,
                ) {
                    Ok(ingest) => {
                        let payload = json!({
                            "run_id": ingest.run_id,
                            "label": ingest.label,
                            "total_raw": ingest.total_raw,
                            "inserted": ingest.inserted,
                            "updated": ingest.updated,
                            "quarantined": ingest.quarantined,
                            "resolved_country": outcome.resolved_country,
                            "resolved_location": outcome.resolved_location,
                            "search_id": outcome.search_id,
                            "warnings": outcome.warnings,
                            "errors": outcome.errors
                        });
                        if let Ok(mut map) = state_bg.tasks.lock() {
                            if let Some(t) = map.get_mut(&tid_bg) {
                                t.phase = "done".to_string();
                                t.message = format!(
                                    "Completado: {} scrapeadas · {} nuevas · {} duplicadas · {} en cuarentena",
                                    ingest.total_raw, ingest.inserted, ingest.updated, ingest.quarantined
                                );
                                t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                                t.result = Some(payload);
                            }
                        }
                    }
                    Err(e) => {
                        if let Ok(mut map) = state_bg.tasks.lock() {
                            if let Some(t) = map.get_mut(&tid_bg) {
                                t.phase = "error".to_string();
                                t.message = format!("Error guardando en SQLite: {}", e);
                                t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                                t.error = Some(e.to_string());
                            }
                        }
                    }
                }
            }
            Ok(Err(e)) => {
                if let Ok(mut map) = state_bg.tasks.lock() {
                    if let Some(t) = map.get_mut(&tid_bg) {
                        t.phase = "error".to_string();
                        t.message = format!("Error consultando portales: {}", e);
                        t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                        t.error = Some(e.to_string());
                    }
                }
            }
            Err(e) => {
                if let Ok(mut map) = state_bg.tasks.lock() {
                    if let Some(t) = map.get_mut(&tid_bg) {
                        t.phase = "error".to_string();
                        t.message = format!("Error interno de ejecución: {}", e);
                        t.elapsed_ms = now_ms().saturating_sub(t.started_at_ms);
                        t.error = Some(e.to_string());
                    }
                }
            }
        }
    });

    Ok((StatusCode::ACCEPTED, Json(serde_json::to_value(initial).unwrap())))
}

async fn api_scrape_status(
    State(state): State<Arc<AppState>>,
    Path(task_id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut map = state.tasks.lock().unwrap();
    let Some(task) = map.get_mut(&task_id) else {
        return Err(err_resp(StatusCode::NOT_FOUND, "Tarea de búsqueda no encontrada"));
    };
    if task.phase != "done" && task.phase != "error" {
        task.elapsed_ms = now_ms().saturating_sub(task.started_at_ms);
    }
    Ok(Json(serde_json::to_value(task.clone()).unwrap()))
}

async fn api_list_jobs(
    State(state): State<Arc<AppState>>,
    Query(filter): Query<JobFilter>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let res = state
        .db
        .list_jobs(&filter)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::to_value(res).unwrap()))
}

async fn api_get_job(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let job = state
        .db
        .get_job_detail(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    match job {
        Some(j) => Ok(Json(serde_json::to_value(j).unwrap())),
        None => Err(err_resp(StatusCode::NOT_FOUND, "Oferta no encontrada")),
    }
}

async fn api_update_job(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateJobRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let updated = state
        .db
        .update_job(id, &req)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, e))?;
    match updated {
        Some(j) => Ok(Json(serde_json::to_value(j).unwrap())),
        None => Err(err_resp(StatusCode::NOT_FOUND, "Oferta no encontrada")),
    }
}

async fn api_bulk_status(
    State(state): State<Arc<AppState>>,
    Json(req): Json<BulkStatusRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let changed = state
        .db
        .bulk_update_status(&req)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, e))?;
    Ok(Json(json!({ "updated": changed })))
}

async fn api_list_blocklist(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let rules = state
        .db
        .list_block_rules()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "rules": rules })))
}

async fn api_add_block_rule(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateBlockRuleRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let (rule, quarantined) = state
        .db
        .add_block_rule(&req)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, e))?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "rule": rule, "retroactively_quarantined": quarantined })),
    ))
}

async fn api_delete_block_rule(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let deleted = state
        .db
        .delete_block_rule(id)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "deleted": deleted })))
}

async fn api_list_runs(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let runs = state
        .db
        .list_runs(50)
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "runs": runs })))
}

#[derive(serde::Deserialize, Default)]
struct DeleteRunQuery {
    delete_jobs: Option<bool>,
}

async fn api_delete_run(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Query(q): Query<DeleteRunQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let deleted = state
        .db
        .delete_run(id, q.delete_jobs.unwrap_or(true))
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "deleted": deleted })))
}

async fn serve_static(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let asset_path = if path.is_empty() { "index.html" } else { path };

    if let Some(content) = WebAssets::get(asset_path) {
        let mime = mime_guess::from_path(asset_path).first_or_octet_stream();
        return (
            [(header::CONTENT_TYPE, mime.as_ref().to_string())],
            content.data.into_owned(),
        )
            .into_response();
    }

    if let Some(index) = WebAssets::get("index.html") {
        return (
            [(header::CONTENT_TYPE, "text/html; charset=utf-8".to_string())],
            index.data.into_owned(),
        )
            .into_response();
    }

    (
        StatusCode::NOT_FOUND,
        "Frontend no compilado. Ejecuta `npm run build` en web/ y vuelve a compilar pala.",
    )
        .into_response()
}
