# Plan de Arquitectura e Implementación: `pala`

Este documento resume la arquitectura actual de **`pala`**: un binario nativo único en **Rust** (servidor MCP `stdio` + SQLite WAL + API Axum + cliente MCP JobSpy + integración Gemini Studio) con interfaz editorial **React + Vite + TypeScript** embebida mediante `rust-embed`.

## 1. Decisiones de Arquitectura

| Dimensión | Decisión | Motivo |
| :--- | :--- | :--- |
| Scraping de portales | `uvx mcp-jobspy@latest` | Aislado por `uv`, sin alterar Python global ni requerir API keys. |
| Núcleo local (MCP + API + BD) | **Rust** (`pala`, binario único) | Rendimiento nativo, concurrencia segura con SQLite WAL, cero código Python propio. |
| Persistencia | SQLite embebido en directorio local del SO | Sobrevive reinicios, soporta acceso simultáneo entre `pala mcp` y `pala serve`, fuera de Git. |
| Manejo de spillover (`> 10 KiB`) | `pala.ingest_jobspy_file` | Lee JSON/JSONL/CSV directo desde disco en Rust, evitando saturar la ventana de contexto del agente. |
| Alcance geográfico | País base configurable + 62 países + Remoto Intl | Evita sesgo a un solo país: muestra locales de tu país + remotas reales internacionales sin presenciales extranjeras. |
| Estrategia anti-slop | Heurística Rust + blocklist + cuarentena reversible | Detecta consultoras masivas, vacantes fantasma, bancos de CVs (`talent pool`/`talent community`) y falsos remotos sin perder falsos positivos. |
| Entrevistas, traducción y CV ATS | Gemini Studio API (`gemini-3.5-flash-lite` con fallback) | Traducción con caché SQLite, entrevista corta por texto o voz real, evaluación por paradigmas, perfiles múltiples y CV ATS imprimible a PDF vectorial. |
| Seguridad local | Loopback `127.0.0.1` + CORS restringido a localhost | Evita exposición en red y accesos cross-origin desde otras pestañas del navegador. |

## 2. Herramientas MCP de `pala`

1. `ingest_jobspy_file`: ingesta archivos JSON/JSONL/CSV (incluidos archivos de *spillover*), deduplica por huella normalizada, evalúa *slop* y aplica la blocklist.
2. `ingest_jobs_json`: ingesta lotes pequeños recibidos inline.
3. `get_jobs_for_review`: entrega lotes compactos de ofertas sin resumen IA para análisis semántico.
4. `annotate_jobs`: guarda `ai_summary`, `quality_score`, `slop_score`, `slop_reasons` y `mark_slop` respetando `manual_override = 1`.
5. `query_jobs`: consulta correlacionada por texto Unicode, país, ciudad, modalidad, ATS, empresa, portal, corrida, salario y estado.
6. `get_stats`: métricas agregadas por estado, portal y corridas recientes.
7. `manage_blocklist`: alta, consulta y baja de reglas (`company`, `keyword`, `domain`) con cuarentena retroactiva.
8. `get_candidate_profiles` / `save_candidate_profile`: expone y actualiza perfiles y base ATS para el agente.

## 3. Verificación rápida

```bash
cd web && npm install && npm run build && cd ..
cargo test
cargo build --release
./target/release/pala serve
```
