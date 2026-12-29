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
    pub location: Option<String>,
    pub country_indeed: Option<String>,
    pub site_name: Option<Vec<String>>,
    pub is_remote: Option<bool>,
    pub hours_old: Option<u32>,
    pub results_wanted: Option<u32>,
    pub fetch_description: Option<bool>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScrapeOutcome {
    pub jobs: Vec<Value>,
    pub warnings: Option<Value>,
    pub errors: Option<Value>,
    pub search_id: Option<String>,
}

pub fn resolve_uvx_binary() -> PathBuf {
    if let Ok(explicit) = env::var("PALA_UVX_PATH") {
        let p = PathBuf::from(explicit);
        if p.exists() {
            return p;
        }
    }

    // Check Windows WinGet package installation directly (works even if process PATH is stale)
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
        let local_bin = PathBuf::from(profile).join(".local").join("bin").join("uvx.exe");
        if local_bin.exists() {
            return local_bin;
        }
    }

    PathBuf::from("uvx")
}

pub fn run_jobspy_scrape(req: &ScrapeRequest) -> Result<ScrapeOutcome> {
    let term = req.search_term.trim();
    if term.is_empty() {
        return Err(anyhow!("Debes indicar un término de búsqueda (ej. 'java', 'rust', 'rpa')"));
    }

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

    let mut args = serde_json::Map::new();
    args.insert("search_term".to_string(), Value::String(term.to_string()));
    args.insert(
        "site_name".to_string(),
        Value::Array(sites.into_iter().map(Value::String).collect()),
    );
    args.insert(
        "results_wanted".to_string(),
        json!(req.results_wanted.unwrap_or(15).clamp(1, 50)),
    );
    args.insert("save_to".to_string(), Value::String(temp_file_str));

    if let Some(ref loc) = req.location {
        let l = loc.trim();
        if !l.is_empty() {
            args.insert("location".to_string(), Value::String(l.to_string()));
        }
    }
    if let Some(ref country) = req.country_indeed {
        let c = country.trim();
        if !c.is_empty() {
            args.insert("country_indeed".to_string(), Value::String(c.to_string()));
        }
    }
    if let Some(remote) = req.is_remote {
        args.insert("is_remote".to_string(), Value::Bool(remote));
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

    let parsed_resp: Value = serde_json::from_str(text).unwrap_or_else(|_| json!({}));
    let warnings = parsed_resp.get("warnings").cloned();
    let errors = parsed_resp.get("errors").cloned();
    let search_id = parsed_resp
        .get("search_id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    // Prefer full dataset saved to disk via save_to; fallback to inline preview jobs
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
    })
}

fn read_rpc_response(reader: &mut BufReader<std::process::ChildStdout>, expected_id: i64) -> Result<Value> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Err(anyhow!("mcp-jobspy cerró la conexión antes de responder (id={})", expected_id));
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
