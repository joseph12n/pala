use crate::countries::{
    canonical_country, english_country_for_slug, fold_text, infer_country_from_location,
    to_jobspy_country_slug,
};
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Deserialize)]
pub struct ScrapeRequest {
    pub search_term: String,
    pub country: Option<String>,
    pub location: Option<String>,
    pub country_indeed: Option<String>,
    pub work_mode: Option<String>,
    pub job_type: Option<String>,
    pub site_name: Option<Vec<String>>,
    pub is_remote: Option<bool>,
    pub hours_old: Option<u32>,
    pub results_wanted: Option<u32>,
    pub fetch_description: Option<bool>,
    pub include_international_remote: Option<bool>,
    pub international_hubs: Option<Vec<String>>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScrapeOutcome {
    pub jobs: Vec<Value>,
    pub warnings: Option<Value>,
    pub errors: Option<Value>,
    pub search_id: Option<String>,
    pub resolved_country: Option<String>,
    pub resolved_location: Option<String>,
    pub effective_portals: Vec<String>,
}

pub fn resolve_uvx_binary() -> PathBuf {
    if let Ok(explicit) = env::var("PALA_UVX_PATH") {
        let p = PathBuf::from(explicit);
        if p.exists() {
            return p;
        }
    }

    if let Ok(local_app) = env::var("LOCALAPPDATA") {
        let winget_pkgs = PathBuf::from(&local_app)
            .join("Microsoft")
            .join("WinGet")
            .join("Packages");
        if let Ok(entries) = fs::read_dir(&winget_pkgs) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.starts_with("astral-sh.uv") {
                    let candidate = entry.path().join("uvx.exe");
                    if candidate.exists() {
                        return candidate;
                    }
                }
            }
        }
        let link_candidate = PathBuf::from(&local_app)
            .join("Microsoft")
            .join("WinGet")
            .join("Links")
            .join("uvx.exe");
        if link_candidate.exists() {
            return link_candidate;
        }
    }

    if let Ok(profile) = env::var("USERPROFILE") {
        let local_bin = PathBuf::from(profile)
            .join(".local")
            .join("bin")
            .join("uvx.exe");
        if local_bin.exists() {
            return local_bin;
        }
    }

    PathBuf::from("uvx")
}

pub fn run_jobspy_scrape<F>(req: &ScrapeRequest, mut on_progress: F) -> Result<ScrapeOutcome>
where
    F: FnMut(&str, &str),
{
    let term = req.search_term.trim();
    if term.is_empty() {
        return Err(anyhow!(
            "Debes escribir un término de búsqueda (ej. 'diseño', 'contabilidad', 'rust', 'ventas')"
        ));
    }

    on_progress("connecting", "Iniciando puente MCP con JobSpy (uvx)...");

    let uvx = resolve_uvx_binary();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temp_file = env::temp_dir().join(format!("pala_jobspy_{}.json", ts));
    let temp_file_str = temp_file.to_string_lossy().to_string();

    let sites: Vec<String> = req
        .site_name
        .clone()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| vec!["indeed".to_string(), "linkedin".to_string()]);

    let raw_country_input = req
        .country
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            req.country_indeed
                .as_deref()
                .filter(|s| !s.trim().is_empty())
        });

    let user_location = req
        .location
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());

    // Resolve exact JobSpy country slug + canonical country name
    let inferred_from_loc = infer_country_from_location(user_location, true);
    let country_slug = raw_country_input
        .and_then(to_jobspy_country_slug)
        .or_else(|| {
            inferred_from_loc
                .as_deref()
                .and_then(to_jobspy_country_slug)
        });
    let canonical_ctry = raw_country_input
        .and_then(canonical_country)
        .or(inferred_from_loc);
    let linkedin_ctry = country_slug
        .map(english_country_for_slug)
        .or_else(|| canonical_ctry.clone());

    let want_remote = req.is_remote == Some(true)
        || req.work_mode.as_deref() == Some("remoto");

    // Align location using English country name so LinkedIn AND Indeed search the exact same geography
    let effective_location: Option<String> = match (user_location, linkedin_ctry.as_deref()) {
        (Some(loc), Some(ctry)) => {
            let loc_f = fold_text(loc);
            let ctry_f = fold_text(ctry);
            let canon_f = canonical_ctry
                .as_deref()
                .map(fold_text)
                .unwrap_or_default();
            if loc_f.contains(&ctry_f) || (!canon_f.is_empty() && loc_f.contains(&canon_f)) {
                Some(loc.to_string())
            } else {
                Some(format!("{}, {}", loc, ctry))
            }
        }
        (Some(loc), None) => Some(loc.to_string()),
        (None, Some(ctry)) => Some(ctry.to_string()),
        (None, None) => {
            if want_remote {
                Some("Remote".to_string())
            } else {
                None
            }
        }
    };

    let mut args = serde_json::Map::new();
    args.insert("search_term".to_string(), Value::String(term.to_string()));
    args.insert(
        "site_name".to_string(),
        Value::Array(sites.iter().cloned().map(Value::String).collect()),
    );
    args.insert(
        "results_wanted".to_string(),
        json!(req.results_wanted.unwrap_or(15).clamp(1, 50)),
    );
    args.insert("save_to".to_string(), Value::String(temp_file_str));

    if let Some(ref loc) = effective_location {
        args.insert("location".to_string(), Value::String(loc.clone()));
    }
    if let Some(slug) = country_slug {
        args.insert("country_indeed".to_string(), Value::String(slug.to_string()));
    }
    if want_remote {
        args.insert("is_remote".to_string(), Value::Bool(true));
    }
    if let Some(ref jt) = req.job_type {
        let j = jt.trim().to_lowercase();
        if matches!(
            j.as_str(),
            "fulltime" | "parttime" | "contract" | "temporary" | "internship" | "perdiem" | "other" | "volunteer"
        ) {
            args.insert("job_type".to_string(), Value::String(j));
        }
    }
    if let Some(hours) = req.hours_old {
        if hours > 0 {
            args.insert("hours_old".to_string(), json!(hours));
        }
    }
    if let Some(fetch_desc) = req.fetch_description {
        args.insert("fetch_description".to_string(), Value::Bool(fetch_desc));
    }

    let mut child = Command::new(&uvx)
        .arg("mcp-jobspy@latest")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("No se pudo ejecutar {:?} mcp-jobspy@latest", uvx))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| anyhow!("No se pudo abrir stdin de mcp-jobspy"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("No se pudo abrir stdout de mcp-jobspy"))?;
    let mut reader = BufReader::new(stdout);

    // 1. Initialize handshake
    let init_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "pala-web", "version": env!("CARGO_PKG_VERSION") }
        }
    });
    writeln!(stdin, "{}", init_req)?;
    stdin.flush()?;
    let _init_resp = read_rpc_response(&mut reader, 1)?;

    // 2. Initialized notification
    writeln!(
        stdin,
        "{}",
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
    )?;
    stdin.flush()?;

    let scope_desc = effective_location
        .as_deref()
        .or(canonical_ctry.as_deref())
        .unwrap_or("Global");
    on_progress(
        "scraping",
        &format!(
            "Consultando {} para \"{}\" ({})...",
            sites.join(", "),
            term,
            scope_desc
        ),
    );

    // 3. Call search_jobs
    let call_req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "search_jobs",
            "arguments": Value::Object(args)
        }
    });
    writeln!(stdin, "{}", call_req)?;
    stdin.flush()?;

    let call_resp = read_rpc_response(&mut reader, 2)?;
    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();

    if let Some(err) = call_resp.get("error") {
        let _ = fs::remove_file(&temp_file);
        return Err(anyhow!("Error RPC de jobspy: {}", err));
    }

    let result = call_resp
        .get("result")
        .ok_or_else(|| anyhow!("Respuesta MCP sin campo result"))?;
    let is_error = result
        .get("isError")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let text = result
        .get("content")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|item| item.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or("");

    if is_error {
        let _ = fs::remove_file(&temp_file);
        return Err(anyhow!("JobSpy devolvió error: {}", text));
    }

    on_progress(
        "normalizing",
        "Normalizando países, ubicaciones, enlaces directos y evaluando anti-slop...",
    );

    let parsed_resp: Value = serde_json::from_str(text).unwrap_or_else(|_| json!({}));
    let warnings = parsed_resp.get("warnings").cloned();
    let errors = parsed_resp.get("errors").cloned();
    let search_id = parsed_resp
        .get("search_id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let jobs = if temp_file.exists() {
        let full = crate::slop::parse_jobs_from_file(&temp_file).unwrap_or_default();
        let _ = fs::remove_file(&temp_file);
        full
    } else {
        parsed_resp
            .get("jobs")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default()
    };

    Ok(ScrapeOutcome {
        jobs,
        warnings,
        errors,
        search_id,
        resolved_country: canonical_ctry,
        resolved_location: effective_location,
        effective_portals: sites,
    })
}

fn read_rpc_response(
    reader: &mut BufReader<std::process::ChildStdout>,
    expected_id: i64,
) -> Result<Value> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Err(anyhow!(
                "mcp-jobspy cerró la conexión antes de responder (id={})",
                expected_id
            ));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if val.get("id").and_then(|v| v.as_i64()) == Some(expected_id) {
            return Ok(val);
        }
    }
}
