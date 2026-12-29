# pala

Motor local en **Rust** (MCP + SQLite WAL + servidor web) con interfaz **TypeScript** para ejecutar búsquedas intensivas y globales de empleo mediante **JobSpy MCP**, priorizar enlaces directos reales y filtrar *slop* con cuarentena reversible.

## Arquitectura

```text
Antigravity (skill job-hunter)
   ├──► jobspy MCP (uvx mcp-jobspy@latest)   ──► Scraping concurrente (LinkedIn, Indeed, Glassdoor, Google, etc.)
   └──► pala mcp   (Rust binario stdio)      ──► Lee JSON/CSV/spillover, deduplica, puntúa slop y guarda en SQLite
                                                        │
                                                        ▼
                                            %LOCALAPPDATA%\pala\pala.db (SQLite WAL)
                                                        ▲
                                                        │
pala serve (Rust Axum + UI React/TS embebida) ──────────┘  ──► http://127.0.0.1:8765
```

* **Agnóstico a perfiles:** cero roles o países hardcodeados; cada búsqueda queda registrada como una corrida (`search_runs`) con todos los campos scrapeados.
* **Anti-slop en dos capas:**
  1. **Heurística determinística en Rust:** blocklist persistente (`company`, `keyword`, `domain`), consultoras/staffing mills, vacantes antiguas/reposteadas, falso remoto, descripciones vacías/cliché y detección de ATS directo (`Greenhouse`, `Lever`, `Ashby`, `Workday`, etc.).
  2. **Revisión semántica IA desde Antigravity:** resume ofertas en lotes compactos (`get_jobs_for_review` + `annotate_jobs`) sin saturar contexto por spillover.
* **Cuarentena reversible:** lo sospechoso entra a `Cuarentena Slop` (`slop_auto`), oculto de la bandeja principal pero revisable y restaurable en 1 clic. Las decisiones manuales en la UI nunca son sobrescritas por futuros scrapes.

## Uso diario

### 1. Abrir la interfaz web local
```powershell
C:\dev\pala\target\release\pala.exe serve
```
Abre `http://127.0.0.1:8765`. Puedes cambiar puerto o ruta de BD con `--port 8765 --db <ruta>`.

### 2. Atajos de teclado en la UI
* `/` — enfocar buscador global
* `j` / `k` — mover selección arriba/abajo
* `Enter` — abrir panel de detalle
* `s` — guardar en favoritos
* `x` — descartar como slop
* `o` — abrir enlace directo real en pestaña nueva
* `Esc` — cerrar panel / modal

### 3. Comandos CLI disponibles
```powershell
pala serve [--host 127.0.0.1] [--port 8765] [--db <ruta>]
pala mcp [--db <ruta>]
pala ingest <archivo.json|jsonl|csv> --label "Mi búsqueda" [--query "..."] [--location "..."]
pala stats [--db <ruta>]
```

## Compilar desde cero (Windows)

Prerrequisitos: Node.js + npm, `uv` (para `mcp-jobspy`), Rust (`stable-x86_64-pc-windows-gnu`) y MinGW-w64 (MSVCRT).

```powershell
# 1. Compilar frontend TypeScript
cd C:\dev\pala\web
npm install
npm run build

# 2. Compilar binario único Rust (embebe web/dist)
cd C:\dev\pala
cargo build --release
```

## Configuración MCP en Google Antigravity

En `%USERPROFILE%\.gemini\config\mcp_config.json`:

```json
{
  "mcpServers": {
    "jobspy": {
      "command": "uvx",
      "args": ["mcp-jobspy@latest"]
    },
    "pala": {
      "command": "C:\\dev\\pala\\target\\release\\pala.exe",
      "args": ["mcp"]
    }
  }
}
```

> Si recibes bloqueos `429` en búsquedas intensivas sobre LinkedIn o Glassdoor, añade `"env": { "HTTPS_PROXY": "...", "HTTP_PROXY": "..." }` dentro del bloque `jobspy`.
