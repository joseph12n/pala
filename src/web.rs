use crate::db::Database;
use crate::jobspy_client::{run_jobspy_scrape, ScrapeRequest};
use crate::models::{
    BulkStatusRequest, CreateBlockRuleRequest, JobFilter, UpdateJobRequest,
};
use anyhow::Result;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use rust_embed::Embed;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

#[derive(Embed)]
#[folder = "web/dist"]
struct WebAssets;

pub struct AppState {
    pub db: Database,
}

pub async fn start_server(db: Database, host: String, port: u16) -> Result<()> {
    let state = Arc::new(AppState { db });

    let api = Router::new()
        .route("/stats", get(api_stats))
        .route("/scrape", post(api_scrape))
        .route("/jobs", get(api_list_jobs))
        .route("/jobs/bulk-status", post(api_bulk_status))
        .route("/jobs/{id}", get(api_get_job))
        .route("/jobs/{id}", patch(api_update_job))
        .route("/blocklist", get(api_list_blocklist))
        .route("/blocklist", post(api_add_block_rule))
        .route("/blocklist/{id}", delete(api_delete_block_rule))
        .route("/runs", get(api_list_runs))
        .route("/runs/{id}", delete(api_delete_run));

    let app = Router::new()
        .nest("/api", api)
        .fallback(serve_static)
        .layer(CorsLayer::permissive())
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

async fn api_stats(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let stats = state
        .db
        .get_stats()
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::to_value(stats).unwrap()))
}

async fn api_scrape(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ScrapeRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let req_clone = req.clone();
    let outcome = tokio::task::spawn_blocking(move || run_jobspy_scrape(&req_clone))
        .await
        .map_err(|e| err_resp(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .map_err(|e| err_resp(StatusCode::BAD_GATEWAY, e))?;

    let label = req
        .label
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            let loc = req
                .location
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .or(req.country_indeed.as_deref())
                .unwrap_or("Global");
            format!("{} · {}", req.search_term.trim(), loc)
        });

    let ingest = state
        .db
        .ingest_values(
            &outcome.jobs,
            &label,
            Some(req.search_term.trim()),
            req.location.as_deref().or(req.country_indeed.as_deref()),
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
        "search_id": outcome.search_id,
        "warnings": outcome.warnings,
        "errors": outcome.errors
    })))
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

async fn api_delete_run(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let deleted = state
        .db
        .delete_run(id)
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
