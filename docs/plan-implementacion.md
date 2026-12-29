# Plan de Implementación Actualizado: `pala` + JobSpy MCP en Google Antigravity (Windows)

Este documento consolida y extiende la guía inicial de JobSpy MCP hacia el sistema completo **`pala`**: un binario nativo en **Rust** (MCP local + SQLite WAL + API Axum) con frontend interactivo en **TypeScript**, conectado a `mcp-jobspy` y a la skill global `job-hunter`.

## 1. Decisiones de Arquitectura

| Dimensión | Decisión | Motivo |
| :--- | :--- | :--- |
| Scraping de portales | `uvx mcp-jobspy@latest` | Aislado por `uv`, sin alterar Python global ni requerir API keys. |
| Núcleo local (MCP + API + BD) | **Rust** (`pala.exe`, binario único) | Rendimiento nativo, concurrencia segura con SQLite WAL, cero dependencias Python propias. |
| Persistencia | SQLite embebido (`%LOCALAPPDATA%\pala\pala.db`) | Sobrevive reinicios, soporta acceso simultáneo entre `pala mcp` y `pala serve`, fuera del repo Git. |
| Manejo de spillover (`> 10 KiB`) | Herramienta `pala.ingest_jobspy_file` | Lee JSON/JSONL/CSV directo desde disco en Rust, evitando saturar la ventana de contexto. |
| Alcance de búsqueda | 100% agnóstico / global | Sin perfiles ni regiones hardcodeadas; cada corrida se etiqueta dinámicamente en `search_runs`. |
| Estrategia anti-slop | Heurística Rust + revisión IA + cuarentena reversible | Combina reglas determinísticas rápidas con criterio semántico sin perder falsos positivos. |
| Frontend | React + Vite + TypeScript embebido con `rust-embed` | Diseño utilitario sobrio, paginación real en servidor, triage en 1 clic y atajos de teclado. |

## 2. Herramientas MCP de `pala`

1. `ingest_jobspy_file`: ingesta archivos JSON/JSONL/CSV (incluidos archivos de spillover de Antigravity), deduplica por huella normalizada (`empresa + título + región/remoto`), evalúa *slop* y aplica la blocklist.
2. `ingest_jobs_json`: ingesta lotes pequeños recibidos inline.
3. `get_jobs_for_review`: entrega lotes compactos de ofertas sin resumen IA para análisis semántico.
4. `annotate_jobs`: guarda `ai_summary`, `quality_score`, `slop_score`, `slop_reasons` y `mark_slop` respetando siempre `manual_override = 1`.
5. `query_jobs`: consulta filtrada y paginada desde el agente.
6. `get_stats`: métricas agregadas por estado, portal y corridas recientes.
7. `manage_blocklist`: alta, consulta y baja de reglas (`company`, `keyword`, `domain`) con cuarentena retroactiva.

## 3. Verificación y Operación

1. Recarga servidores MCP en Antigravity (**MCP Servers -> Refresh**) y valida que aparezcan `jobspy` y `pala`.
2. Levanta el frontend local con `C:\dev\pala\target\release\pala.exe serve` y abre `http://127.0.0.1:8765`.
3. Lanza una búsqueda en Antigravity invocando la skill `job-hunter` con cualquier rol y geografía.
