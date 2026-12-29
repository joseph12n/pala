use crate::db::Database;
use crate::models::{AnnotationUpdate, CreateBlockRuleRequest, JobFilter, UpsertProfileRequest};
use crate::slop::{extract_job_array, parse_jobs_from_file};
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::Path;

pub fn run_stdio_server(db: &Database) -> Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let line = match line_res {
            Ok(l) => l,
            Err(e) => {
                eprintln!("[pala-mcp] stdin read error: {}", e);
                break;
            }
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {}", e) }
                });
                writeln!(out, "{}", err_resp)?;
                out.flush()?;
                continue;
            }
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        // Notifications have no id and must not receive a response
        if id.is_none() {
            continue;
        }
        let id = id.unwrap();

        let response = match method {
            "initialize" => {
                let client_proto = params
                    .get("protocolVersion")
                    .and_then(|v| v.as_str())
                    .unwrap_or("2024-11-05");
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocolVersion": client_proto,
                        "capabilities": {
                            "tools": {}
                        },
                        "serverInfo": {
                            "name": "pala",
                            "version": env!("CARGO_PKG_VERSION")
                        },
                        "instructions": "Servidor MCP local de pala (SQLite + motor anti-slop). Usa ingest_jobspy_file para ingestar archivos JSON/JSONL/CSV generados por jobspy (incluyendo archivos de spillover), get_jobs_for_review para inspeccionar lotes compactos, annotate_jobs para guardar resúmenes y red flags semánticos, y manage_blocklist para bloquear empresas o patrones."
                    }
                })
            }
            "ping" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {}
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": tool_definitions()
                }
            }),
            "tools/call" => {
                let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                match dispatch_tool(db, name, &args) {
                    Ok(payload) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
                            }],
                            "isError": false
                        }
                    }),
                    Err(e) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": format!("Error en {}: {}", name, e)
                            }],
                            "isError": true
                        }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {}", method)
                }
            }),
        };

        writeln!(out, "{}", response)?;
        out.flush()?;
    }

    Ok(())
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "ingest_jobspy_file",
            "description": "Lee un archivo JSON, JSONL o CSV en disco (salida de mcp-jobspy o archivo de spillover de Antigravity), deduplica vacantes entre portales, aplica reglas anti-slop y blocklist, guarda todo en SQLite y devuelve un resumen compacto junto a candidatos limpios para revisión semántica.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file_path": { "type": "string", "description": "Ruta absoluta del archivo JSON, JSONL o CSV a ingestar." },
                    "label": { "type": "string", "description": "Etiqueta humana de esta corrida de búsqueda (ej. 'Rust Remoto Global - Dic 2026')." },
                    "query": { "type": "string", "description": "Consulta o rol buscado." },
                    "location": { "type": "string", "description": "Ubicación o modalidad solicitada." }
                },
                "required": ["file_path", "label"]
            }
        },
        {
            "name": "ingest_jobs_json",
            "description": "Ingesta directamente una lista JSON de vacantes devueltas inline por jobspy (cuando no hubo spillover a disco), deduplicando y aplicando el motor anti-slop.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "jobs": { "type": "array", "items": { "type": "object" }, "description": "Arreglo de objetos de vacantes." },
                    "label": { "type": "string", "description": "Etiqueta humana de esta corrida de búsqueda." },
                    "query": { "type": "string" },
                    "location": { "type": "string" }
                },
                "required": ["jobs", "label"]
            }
        },
        {
            "name": "get_jobs_for_review",
            "description": "Obtiene un lote compacto de vacantes sin resumen IA todavía (con extracto de descripción y heurística inicial) para evaluar slop semántico y redactar resúmenes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "description": "Máximo de vacantes a devolver (1-100, default 25)." },
                    "run_id": { "type": "integer", "description": "Opcional: filtrar solo una corrida específica." }
                }
            }
        },
        {
            "name": "annotate_jobs",
            "description": "Actualiza en lote el resumen IA (ai_summary), quality_score (0-100), slop_score (0-100), slop_reasons y cuarentena automática (mark_slop) de vacantes evaluadas. Nunca sobrescribe decisiones manuales del usuario.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "updates": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "id": { "type": "integer" },
                                "ai_summary": { "type": "string", "description": "Resumen breve en 1-2 frases sobre el rol real, stack y condiciones." },
                                "quality_score": { "type": "integer" },
                                "slop_score": { "type": "integer" },
                                "slop_reasons": { "type": "array", "items": { "type": "string" } },
                                "mark_slop": { "type": "boolean", "description": "true para enviar a cuarentena slop_auto, false para mantener en nuevo." }
                            },
                            "required": ["id"]
                        }
                    }
                },
                "required": ["updates"]
            }
        },
        {
            "name": "query_jobs",
            "description": "Consulta y filtra vacantes almacenadas en SQLite por texto (insensible a tildes), país, ubicación, modalidad (remoto/hibrido/presencial), tipo de contrato, empresa, ATS directo, estado, portal, corrida, salario o antigüedad.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "q": { "type": "string" },
                    "status": { "type": "string", "enum": ["nuevo", "guardado", "aplicado", "slop_auto", "descartado", "all"] },
                    "country": { "type": "string" },
                    "city": { "type": "string" },
                    "location": { "type": "string" },
                    "work_mode": { "type": "string", "enum": ["all", "remoto", "hibrido", "presencial", "no_especificado"] },
                    "job_type": { "type": "string" },
                    "company": { "type": "string" },
                    "site": { "type": "string" },
                    "direct_ats": { "type": "string" },
                    "run_id": { "type": "integer" },
                    "direct_only": { "type": "boolean" },
                    "has_salary": { "type": "boolean" },
                    "max_age_days": { "type": "integer" },
                    "sort": { "type": "string", "enum": ["quality", "recent", "slop", "salary"] },
                    "page": { "type": "integer" },
                    "page_size": { "type": "integer" }
                }
            }
        },
        {
            "name": "get_stats",
            "description": "Devuelve estadísticas globales de la base SQLite: conteos por estado, portales, corridas recientes y tamaño de la blocklist.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "manage_blocklist",
            "description": "Lista, agrega o elimina reglas de bloqueo permanente (company, keyword o domain). Al agregar una regla, pone en cuarentena retroactiva las vacantes nuevas que coincidan.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["list", "add", "delete"] },
                    "kind": { "type": "string", "enum": ["company", "keyword", "domain"] },
                    "pattern": { "type": "string" },
                    "reason": { "type": "string" },
                    "id": { "type": "integer", "description": "ID de regla para action='delete'." }
                },
                "required": ["action"]
            }
        },
        {
            "name": "get_candidate_profiles",
            "description": "Obtiene la hoja de vida base estructurada en formato ATS, la evaluación conceptual de paradigmas y todos los perfiles profesionales guardados por el usuario para orientar búsquedas precisas.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "save_candidate_profile",
            "description": "Crea un nuevo perfil profesional accionable (con roles objetivo, queries de búsqueda, país, ciudad, modalidad y skills) para el usuario.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "tagline": { "type": "string" },
                    "summary": { "type": "string" },
                    "target_roles": { "type": "array", "items": { "type": "string" } },
                    "search_queries": { "type": "array", "items": { "type": "string" } },
                    "preferred_country": { "type": "string" },
                    "preferred_city": { "type": "string" },
                    "preferred_work_mode": { "type": "string" },
                    "core_skills": { "type": "array", "items": { "type": "string" } },
                    "paradigms": { "type": "array", "items": { "type": "string" } },
                    "is_primary": { "type": "boolean" }
                },
                "required": ["name"]
            }
        }
    ])
}

fn dispatch_tool(db: &Database, name: &str, args: &Value) -> Result<Value> {
    match name {
        "ingest_jobspy_file" => {
            let file_path = args
                .get("file_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("Falta file_path"))?;
            let label = args
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("Búsqueda JobSpy");
            let query = args.get("query").and_then(|v| v.as_str());
            let location = args.get("location").and_then(|v| v.as_str());

            let items = parse_jobs_from_file(Path::new(file_path))?;
            let res = db.ingest_values(&items, label, query, location, Some(file_path))?;
            Ok(serde_json::to_value(res)?)
        }
        "ingest_jobs_json" => {
            let jobs_val = args
                .get("jobs")
                .cloned()
                .ok_or_else(|| anyhow!("Falta jobs"))?;
            let items = extract_job_array(jobs_val)?;
            let label = args
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("Búsqueda JobSpy");
            let query = args.get("query").and_then(|v| v.as_str());
            let location = args.get("location").and_then(|v| v.as_str());
            let res = db.ingest_values(&items, label, query, location, None)?;
            Ok(serde_json::to_value(res)?)
        }
        "get_jobs_for_review" => {
            let limit = args.get("limit").and_then(|v| v.as_i64()).unwrap_or(25);
            let run_id = args.get("run_id").and_then(|v| v.as_i64());
            let items = db.get_unreviewed_jobs(limit, run_id)?;
            Ok(json!({ "count": items.len(), "jobs": items }))
        }
        "annotate_jobs" => {
            let updates_val = args
                .get("updates")
                .cloned()
                .ok_or_else(|| anyhow!("Falta updates"))?;
            let updates: Vec<AnnotationUpdate> = serde_json::from_value(updates_val)?;
            let updated = db.annotate_jobs(&updates)?;
            Ok(json!({ "annotated": updated }))
        }
        "query_jobs" => {
            let filter: JobFilter = serde_json::from_value(args.clone()).unwrap_or_default();
            let res = db.list_jobs(&filter)?;
            Ok(serde_json::to_value(res)?)
        }
        "get_stats" => {
            let stats = db.get_stats()?;
            Ok(serde_json::to_value(stats)?)
        }
        "manage_blocklist" => {
            let action = args
                .get("action")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("Falta action"))?;
            match action {
                "list" => {
                    let rules = db.list_block_rules()?;
                    Ok(json!({ "rules": rules }))
                }
                "add" => {
                    let kind = args
                        .get("kind")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| anyhow!("Falta kind"))?
                        .to_string();
                    let pattern = args
                        .get("pattern")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| anyhow!("Falta pattern"))?
                        .to_string();
                    let reason = args
                        .get("reason")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    let (rule, quarantined) = db.add_block_rule(&CreateBlockRuleRequest {
                        kind,
                        pattern,
                        reason,
                    })?;
                    Ok(json!({ "rule": rule, "retroactively_quarantined": quarantined }))
                }
                "delete" => {
                    let id = args
                        .get("id")
                        .and_then(|v| v.as_i64())
                        .ok_or_else(|| anyhow!("Falta id"))?;
                    let deleted = db.delete_block_rule(id)?;
                    Ok(json!({ "deleted": deleted }))
                }
                _ => Err(anyhow!("action desconocida: {}", action)),
            }
        }
        "get_candidate_profiles" => {
            let candidate = db.get_candidate()?;
            let profiles = db.list_profiles()?;
            Ok(json!({ "candidate": candidate, "profiles": profiles }))
        }
        "save_candidate_profile" => {
            let req: UpsertProfileRequest = serde_json::from_value(args.clone())?;
            let saved = db.create_profile(&req)?;
            Ok(serde_json::to_value(saved)?)
        }
        _ => Err(anyhow!("Herramienta desconocida: {}", name)),
    }
}
