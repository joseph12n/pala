<div align="center">

<img src="docs/assets/pala-banner.jpg" alt="pala — Agarrar la pala sin comerte ofertas slop" width="520" style="border-radius: 12px;" />

# `pala`

### *¿Te da miedo agarrar la pala? Al menos que sea por una oferta real, directa y sin slop.*

**Plataforma local en Rust + TypeScript + MCP para buscar empleo en cualquier país y carrera, filtrar ofertas basura con cuarentena reversible, descubrir tus perfiles por voz/texto con Gemini Studio y generar hojas de vida ATS sin pisar Canva.**

[![Rust](https://img.shields.io/badge/Rust-1.80%2B-1C1917?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-React%2019%20%2B%20Vite-2E5E4E?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![SQLite](https://img.shields.io/badge/SQLite-WAL%20Local-57534E?style=flat-square&logo=sqlite&logoColor=white)](https://www.sqlite.org/)
[![MCP](https://img.shields.io/badge/MCP-Dual%20stdio%20Server-8A5616?style=flat-square)](https://modelcontextprotocol.io/)
[![License: MIT](https://img.shields.io/badge/License-MIT-1C1917?style=flat-square)](LICENSE)

[Inicio rápido](#-inicio-rápido-en-3-pasos) · [Arquitectura](#-arquitectura) · [Funciones clave](#-qué-resuelve-pala) · [Conectar MCP](#-integración-mcp-con-tu-agente) · [Seguridad](#-privacidad-y-seguridad)

</div>

---

## ¿Por qué existe `pala`?

Buscar trabajo hoy es pelear contra portales llenos de **ofertas fantasma**, consultoras masivas, *bancos de CVs disfrazados de vacantes* (`talent pool`, `talent community`), **falsos remotos** que exigen residencia en otro país, y perder horas rearmando el mismo currículum en Canva para cada postulación.

**`pala`** corre **100% en tu máquina** en un solo binario nativo de **Rust** (con su interfaz web en TypeScript embebida adentro):

* **Agnóstico a carreras y países:** funciona igual para software, diseño, producción multimedia, arquitectura, música, ingeniería industrial/mecánica, marketing, finanzas u oficios — en **62 países** con catálogo de ciudades y modo **Tu país + Remoto internacional**.
* **Cero ofertas presenciales imposibles:** configura tu país de residencia (detectado automáticamente por zona horaria y cambiable en 1 clic a Colombia, Perú, España, Australia, EE. UU. o cualquiera) y **`Accesibles desde <Tu país>`** oculta automáticamente presenciales en el extranjero mientras conserva tus vacantes locales + remotas reales globales.
* **Enlaces directos reales:** prioriza `job_url_direct` y detecta automáticamente ATS reales (`Greenhouse`, `Lever`, `Ashby`, `Workday`, `Workable`, `BambooHR`, `Jobvite`, `ADP`, `JazzHR`, `Avature`, etc.).
* **Anti-slop con cuarentena reversible:** nunca pierdes un falso positivo; lo sospechoso va a **Cuarentena**, tus descartes y bloqueos de empresas se guardan para siempre y ningún scrape futuro sobrescribe tus decisiones manuales.

---

## Qué resuelve `pala`

| Módulo | Qué puedes hacer |
| :--- | :--- |
| **Explorar** | Buscador globalizado (filtra SQLite al escribir + consulta portales en vivo con `Enter`), selectores buscables de **62 países** y **ciudades canónicas**, modalidad en 4 estados (`Remoto`, `Híbrido`, `Presencial`, `N/D`), expansión semántica **`Relacionados`**, traducción automática al español en caché y triage con teclado. |
| **Entrevista IA** | Conversación corta de **5–10 min por texto o nota de voz real** (Gemini escucha tu micrófono). Cero pruebas de código *leetcode*: evalúa **criterio, arquitectura, paradigmas y portafolio** para sintetizar **múltiples perfiles profesionales** accionables. |
| **Perfiles y CV ATS** | Sube tu CV actual (**PDF**, Markdown o texto) para estructurarlo automáticamente, gestiona varios perfiles con 1 clic para lanzar búsquedas y genera **Hojas de Vida ATS** (una columna, estándar Harvard/Tech) por perfil o **adaptadas a una oferta específica**, listas para exportar a **PDF vectorial imprimible** o Markdown. |
| **Dual MCP (`stdio`)** | Conecta `jobspy` + `pala mcp` a tu agente (Antigravity, Claude Code, Cursor, etc.) para búsquedas intensivas sin saturar el contexto por *spillover* y compartiendo tus perfiles y blocklist. |

---

## Arquitectura

<details open>
<summary><strong>Ver diagrama del flujo completo (click para plegar/desplegar)</strong></summary>

```mermaid
flowchart LR
    U[Navegador · UI Editorial TS] <-->|HTTP local 127.0.0.1| W[pala serve · Rust Axum]
    A[Agente IA · Antigravity / Claude] <-->|MCP stdio| M[pala mcp · Rust]
    A <-->|MCP stdio| J[mcp-jobspy · uvx]
    W <-->|MCP stdio cliente| J
    W <-->|HTTPS opcional| G[Gemini Studio API]
    W <--> DB[(SQLite WAL local)]
    M <--> DB
```

</details>

---

## Inicio rápido en 3 pasos

<details open>
<summary><strong>Prerrequisitos</strong></summary>

* **Rust** (`cargo` + `rustc`; en Windows funciona con `stable-x86_64-pc-windows-gnu` + MinGW-w64 o MSVC).
* **Node.js 20+** y `npm` (solo para compilar el bundle TypeScript que queda embebido dentro del binario).
* **`uv` / `uvx`** ([astral.sh/uv](https://docs.astral.sh/uv/)) para ejecutar `mcp-jobspy@latest` de forma aislada sin tocar tu Python del sistema.
* *(Opcional)* Una clave gratuita de **Google AI Studio** (`aistudio.google.com/apikey`) para traducción automática, entrevista por voz/texto, lectura de PDF y generación de CV ATS.

</details>

```bash
# 1. Clona el repositorio
git clone https://github.com/joseph12n/pala.git
cd pala

# 2. Compila el frontend TypeScript (queda embebido en el binario Rust)
cd web && npm install && npm run build && cd ..

# 3. Compila el binario nativo único y levanta la plataforma
cargo build --release
./target/release/pala serve
```

> En Windows PowerShell ejecuta `.\target\release\pala.exe serve` y abre **`http://127.0.0.1:8765`**.

---

## Atajos de teclado en la UI

<details>
<summary><strong>Ver atajos de triage rápido y paleta universal</strong></summary>

| Atajo | Acción |
| :---: | :--- |
| `Ctrl + K` / `⌘ + K` | Abrir paleta universal de comandos (`cmdk`) para saltar a vistas, países, ciudades o perfiles |
| `/` | Enfocar el buscador principal |
| `j` / `k` | Mover selección abajo / arriba en la lista |
| `Enter` | Abrir panel de detalle lateral de la oferta enfocada |
| `s` | Guardar oferta en favoritos |
| `x` | Descartar oferta como *slop* |
| `o` | Abrir enlace directo real en pestaña nueva |
| `Esc` | Cerrar panel lateral o paleta de comandos |

</details>

---

## Integración MCP con tu agente

<details>
<summary><strong>Configuración de <code>mcp_config.json</code> y herramientas expuestas por <code>pala mcp</code></strong></summary>

Añade ambos servidores en tu archivo de configuración MCP (ajusta la ruta al binario compilado en tu máquina):

```json
{
  "mcpServers": {
    "jobspy": {
      "command": "uvx",
      "args": ["mcp-jobspy@latest"]
    },
    "pala": {
      "command": "/ruta/a/pala/target/release/pala",
      "args": ["mcp"]
    }
  }
}
```

Herramientas disponibles en `pala mcp`:

* `ingest_jobspy_file` — Ingesta archivos JSON/JSONL/CSV (incluidos archivos de *spillover*), deduplica, aplica blocklist y motor anti-slop.
* `ingest_jobs_json` — Ingesta lotes pequeños recibidos inline.
* `get_jobs_for_review` / `annotate_jobs` — Revisión semántica IA en lotes compactos respetando `manual_override`.
* `query_jobs` / `get_stats` — Consultas correlacionadas por país, ciudad, modalidad, ATS, salario y estado.
* `manage_blocklist` — Reglas persistentes por `company`, `keyword` o `domain` con cuarentena retroactiva.
* `get_candidate_profiles` / `save_candidate_profile` — Comparte tus perfiles y base ATS con tu agente.

</details>

---

## Comandos CLI

<details>
<summary><strong>Ver subcomandos disponibles del binario <code>pala</code></strong></summary>

```bash
pala serve [--host 127.0.0.1] [--port 8765] [--db <ruta>]
pala mcp [--db <ruta>]
pala ingest <archivo.json|jsonl|csv> --label "Mi búsqueda" [--query "..."] [--location "..."]
pala stats [--db <ruta>]
```

</details>

---

## Privacidad y seguridad

* **100% local-first:** por defecto, tu base de datos SQLite (`pala.db`), tus notas, entrevistas, perfiles y hojas de vida se guardan fuera del repositorio en el directorio de datos de aplicaciones resuelto por `directories::ProjectDirs::from("dev", "joseph12n", "pala")` (con respaldo en `data/pala.db` si el sistema no define un directorio de datos, o en la ruta personalizada que indiques con `--db`). Tu `GEMINI_API_KEY` puede suministrarse por variable de entorno (`GEMINI_API_KEY`) o guardarse en tu SQLite local.
* **Loopback + CORS estricto:** `pala serve` escucha únicamente en `127.0.0.1` por defecto y valida los orígenes CORS mediante parseo estricto de URL (`http`, host exacto `localhost`, `127.0.0.1` o `[::1]`, sin subdominios externos ni credenciales).
* **Cero telemetría:** no se envían datos a ningún servidor propio; solo se contactan los portales consultados por `mcp-jobspy` y la API oficial de Gemini Studio cuando configuras tu propia clave. Consulta [SECURITY.md](SECURITY.md) para más detalles.

---

## Contribuir y licencia

Las contribuciones, reportes de bugs e ideas de mejora son bienvenidas — revisa [CONTRIBUTING.md](CONTRIBUTING.md) y los [Issues abiertos](https://github.com/joseph12n/pala/issues).

Distribuido bajo licencia **[MIT](LICENSE)**.
