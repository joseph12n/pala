<div align="center">

<img src="docs/assets/pala-banner.jpg" alt="pala — hora de agarrar la pala sin comerte ofertas slop" width="680" />

# pala

**Plataforma local-first en Rust + React + MCP para buscar empleo real en 62 países, mandar el *slop* a cuarentena, descubrir tus perfiles por voz/texto y generar CVs ATS sin salir de tu equipo.**

[![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![React + TypeScript](https://img.shields.io/badge/React%20%2B%20TypeScript-Vite-3178C6?logo=typescript&logoColor=white)](https://vitejs.dev/)
[![SQLite WAL](https://img.shields.io/badge/SQLite-WAL%20Local-003B57?logo=sqlite&logoColor=white)](https://www.sqlite.org/)
[![MCP](https://img.shields.io/badge/MCP-stdio%20%2B%20JobSpy-6E56CF)](https://modelcontextprotocol.io/)
[![Quality Gate Status](https://sonarcloud.io/api/project_badges/measure?project=joseph12n_pala&metric=alert_status)](https://sonarcloud.io/dashboard?id=joseph12n_pala)
[![License: MIT](https://img.shields.io/badge/License-MIT-2ea44f.svg)](LICENSE)

[🚀 Levantar la app](#-cómo-levantar-pala) ·
[🔑 Configurar API Keys](#-cómo-configurar-tu-gemini_api_key) ·
[📸 Recorrido visual](#-recorrido-visual-y-uso-paso-a-paso) ·
[🤖 Conectar MCP](#-conectar-pala-con-tu-agente-ia-mcp) ·
[🧱 Arquitectura](#-arquitectura) ·
[⌨️ Atajos](#️-atajos-de-teclado)

</div>

---

## ¿Qué es `pala` y qué resuelve?

Buscar trabajo en 2026 suele ser abrir 40 pestañas repetidas, perder tiempo con vacantes fantasma (*slop*), toparte con ofertas de otro país donde exigen presencialidad y rehacer tu hoja de vida a mano para cada rol.

**`pala`** empaqueta todo en un **único binario nativo en Rust** con interfaz web embebida y base **SQLite local**:

| Qué funciona **100 % sin API Key** | Qué desbloqueas al añadir tu **`GEMINI_API_KEY`** |
| :--- | :--- |
| Búsqueda multi-portal en vivo en **62 países** (`LinkedIn`, `Indeed`, `Glassdoor`, `Google Jobs`) | **Traducción automática al español** de vacantes en inglés (guardada en caché SQLite) |
| Elegibilidad real desde tu país base (`Accesibles desde tu país` + `Remoto internacional`) | **Entrevistas cortas (5–10 min)** por **texto o voz** enfocadas en criterio y paradigmas |
| Motor **anti-slop determinista**, cuarentena reversible y *blocklist* persistente | **Síntesis multi-perfil** y lectura/importación automática de tu CV actual (PDF o texto) |
| Triage rápido (`Guardar`, `Aplicada`, `Descartar`, notas) y **servidor MCP (`pala mcp`)** | **Generador de CV ATS** de columna única adaptado a cada vacante, listo para exportar a PDF |

---

## 🚀 Cómo levantar `pala`

### 1. Requisitos previos

* **[Rust (`cargo`)](https://rustup.rs/)** — compila el binario nativo con la UI embebida.
* **[Node.js 20+ (`npm`)](https://nodejs.org/)** — compila la interfaz web React/Vite.
* **[`uv` / `uvx`](https://docs.astral.sh/uv/)** — ejecuta `uvx mcp-jobspy@latest` bajo demanda para consultar portales reales en vivo.

### 2. Clonar, compilar y arrancar

<details open>
<summary><strong>🪟 Windows (PowerShell)</strong></summary>

```powershell
# 1. Clonar el repositorio
git clone https://github.com/joseph12n/pala.git
cd pala

# 2. Instalar dependencias y compilar la interfaz web
cd web
npm ci
npm run build
cd ..

# 3. Compilar el binario nativo en Rust (incluye web/dist embebido)
cargo build --release

# 4. Levantar la aplicación web local
.\target\release\pala.exe serve
```

Abre **[http://127.0.0.1:8765](http://127.0.0.1:8765)** en tu navegador.

</details>

<details>
<summary><strong>🐧 Linux / 🍎 macOS (Bash / Zsh)</strong></summary>

```bash
# 1. Clonar el repositorio
git clone https://github.com/joseph12n/pala.git
cd pala

# 2. Instalar dependencias y compilar la interfaz web
cd web && npm ci && npm run build && cd ..

# 3. Compilar el binario nativo en Rust
cargo build --release

# 4. Levantar la aplicación web local
./target/release/pala serve
```

Abre **[http://127.0.0.1:8765](http://127.0.0.1:8765)** en tu navegador.

</details>

<details>
<summary><strong>⚙️ Opciones útiles de arranque (puerto personalizado, base de datos propia, modo dev)</strong></summary>

```bash
# Cambiar puerto (por defecto 8765)
pala serve --port 9000

# Usar una base de datos SQLite en una ruta específica (útil para pruebas o backups)
pala serve --db ./mi-prueba.db --port 9000

# Ver estadísticas rápidas desde terminal sin abrir el navegador
pala stats

# Ingestar un archivo JSON/JSONL/CSV descargado manualmente
pala ingest ./ofertas.json --label "Diseño Medellín" --query "product designer" --location "Medellín"
```

> **Modo desarrollo de frontend:** si estás editando archivos en `web/src`, corre `pala serve` en una terminal (puerto `8765`) y `cd web && npm run dev` en otra (Vite redirige automáticamente `/api` al backend local).

</details>

---

## 🔑 Cómo configurar tu `GEMINI_API_KEY`

La clave de **Google AI Studio** es **opcional** (puedes buscar, filtrar y usar el motor anti-slop sin ella), pero necesaria para traducción automática, entrevistas IA, lectura de PDF y generación de CV ATS.

1. Crea una clave gratuita o de pago en **[aistudio.google.com/apikey](https://aistudio.google.com/apikey)**.
2. Cárgala usando cualquiera de estas dos opciones:

### Opción A — Desde la interfaz web *(recomendada)*

1. Abre `http://127.0.0.1:8765` y entra a **Ajustes e IA** en la barra lateral izquierda.
2. Pega tu clave en el campo **`GEMINI_API_KEY`**, elige tu modelo (por defecto `gemini-3.5-flash-lite`) y selecciona tu **país base de residencia** (p. ej. `Colombia · Latinoamérica`, `España`, `México`, `Perú`, `Australia`...).
3. Haz clic en **Guardar configuración** y luego en **Probar conexión** para verificar latencia y respuesta real.

<p align="center">
  <img src="docs/assets/screenshots/05-ajustes-keys.png" alt="Pantalla de Ajustes e IA: configuración de GEMINI_API_KEY, país base y blocklist anti-slop" width="96%" />
</p>

> La clave se guarda **únicamente** en la tabla `app_settings` de tu SQLite local. La API HTTP nunca devuelve la clave completa al navegador (solo un indicador enmascarado).

### Opción B — Por variable de entorno *(prioridad sobre SQLite)*

<details>
<summary><strong>Ver comandos para PowerShell y Bash/Zsh</strong></summary>

**Windows PowerShell:**
```powershell
$env:GEMINI_API_KEY = "tu_clave_de_google_ai_studio"
.\target\release\pala.exe serve
```

**Linux / macOS:**
```bash
export GEMINI_API_KEY="tu_clave_de_google_ai_studio"
./target/release/pala serve
```

> Si `GEMINI_API_KEY` está definida en el entorno, `pala` la toma automáticamente con prioridad sin necesidad de guardarla en SQLite.

</details>

---

## 📸 Recorrido visual y uso paso a paso

> *Todas las capturas siguientes fueron generadas con un entorno de demostración aislado y datos ficticios.*

<details open>
<summary><strong>1. Explorar ofertas — Búsqueda global sin hardcodeo, filtros correlacionados y elegibilidad real</strong></summary>

<br />

<p align="center">
  <img src="docs/assets/screenshots/01-explorar.png" alt="Vista Explorar ofertas en pala con filtros por país, ciudad, modalidad y enlaces directos" width="96%" />
</p>

**Cómo sacarle provecho:**
1. Escribe cualquier rol, disciplina o empresa (*diseño*, *cloud*, *ingeniería industrial*, *audiovisual*, *Rust*, etc.) y presiona **`Enter`** o **Buscar en portales** para disparar una búsqueda en vivo con barra de progreso animada.
2. Activa **`Accesibles desde [Tu país]`** para ver únicamente vacantes locales de tu país + ofertas remotas internacionales que realmente aceptan candidatos fuera del país de origen (eliminando ofertas presenciales extranjeras).
3. Combina **País**, **Ciudad**, **Modalidad** (`Remoto` / `Híbrido` / `Presencial`) y **Filtros y portales** (ATS directo, salario declarado, calidad mínima).
4. Revisa la pestaña **Cuarentena** si quieres auditar o rescatar alguna vacante marcada automáticamente por el motor anti-slop.

</details>

<details open>
<summary><strong>2. Detalle de oferta — Traducción automática cacheada, enlace directo y triage en un clic</strong></summary>

<br />

<p align="center">
  <img src="docs/assets/screenshots/02-detalle-traduccion.png" alt="Panel lateral de detalle con traducción al español, enlace directo a Greenhouse y acciones de triage" width="96%" />
</p>

**Qué puedes hacer aquí:**
* **Ir directo a la fuente:** el botón principal abre el ATS directo (`Greenhouse`, `Lever`, `Ashby`, `Workday`, etc.) cuando existe, evitando intermediarios.
* **Alternar idioma (`Español (IA)` / `Original`):** si la oferta viene en inglés y tienes tu clave configurada, `pala` la traduce al abrirla y guarda la traducción en SQLite para futuras consultas sin volver a gastar tokens.
* **Adaptar CV ATS en un clic:** pulsa **`Adaptar CV ATS a esta oferta`** para generar una hoja de vida ajustada exactamente a las palabras clave de esa vacante.
* **Triage y notas:** guarda, marca como aplicada, descarta como *slop* o bloquea la empresa completa de forma retroactiva desde la barra inferior.

</details>

<details open>
<summary><strong>3. Entrevista IA (texto y voz) — Descubrimiento de perfiles por criterio y paradigmas</strong></summary>

<br />

<p align="center">
  <img src="docs/assets/screenshots/03-entrevista-ia.png" alt="Entrevista IA corta por texto y voz en pala evaluando criterio arquitectónico" width="96%" />
</p>

**Cómo funciona:**
1. Crea una entrevista nueva desde **Entrevista IA** (dura entre **5 y 10 minutos**).
2. Responde por **texto** o pulsa el **micrófono** para hablar naturalmente (transcripción integrada vía Web Speech API / audio).
3. En lugar de acertijos de código artificiales, la entrevista evalúa **paradigmas, criterio práctico, herramientas y decisiones reales** de tu disciplina (software, diseño, ingeniería, producción, operaciones, etc.).
4. Al llegar a síntesis, pulsa **`Sintetizar perfiles`** para generar uno o varios perfiles accionables que aparecen inmediatamente en la barra lateral (`PERFILES ACTIVOS`) para dirigir tus búsquedas.

</details>

<details open>
<summary><strong>4. Perfiles y Estudio de CV ATS — Múltiples perfiles y exportación limpia a PDF</strong></summary>

<br />

<p align="center">
  <img src="docs/assets/screenshots/04-perfiles-cv-ats.png" alt="Estudio de Perfiles y Generador de CV ATS con puntaje, palabras clave y vista previa de columna única" width="96%" />
</p>

**Flujo completo sin pasar por Canva:**
1. En **Base maestra y evaluación**, importa tu hoja de vida actual (**PDF o texto**) o complétala desde tus entrevistas IA.
2. En **Mis perfiles**, administra varios enfoques profesionales (p. ej. un perfil principal y uno secundario con distintas búsquedas sugeridas).
3. En **Generador CV ATS**, elige el perfil objetivo, el idioma (`Español` o `English`) y genera un CV de **columna única optimizado para filtros ATS** con puntaje (`ATS Score`), palabras clave cubiertas, brechas detectadas, copia en Markdown y botón **`Exportar PDF (ATS)`**.

</details>

---

## 🤖 Conectar `pala` con tu agente IA (MCP)

Además de la interfaz web, puedes conectar `pala mcp` junto con `mcp-jobspy` en cualquier cliente compatible con **Model Context Protocol** (Antigravity, Claude Desktop, Cursor, etc.):

<details>
<summary><strong>Ver bloque JSON para <code>mcp_config.json</code> y herramientas expuestas</strong></summary>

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

> En Windows, apunta `"command"` a `C:\\ruta\\a\\pala\\target\\release\\pala.exe` (y si tu cliente MCP no hereda `PATH`, usa la ruta completa de `uvx.exe`).

**Herramientas disponibles en `pala mcp`:**
* `ingest_jobspy_file` / `ingest_jobs_json` — Ingesta lotes (incluidos archivos de *spillover*), deduplica y aplica blocklist + anti-slop.
* `get_jobs_for_review` / `annotate_jobs` — Revisión semántica IA en lotes compactos respetando `manual_override`.
* `query_jobs` / `get_stats` — Consultas correlacionadas por país, ciudad, modalidad, ATS, salario y estado.
* `manage_blocklist` — Reglas persistentes por `company`, `keyword` o `domain` con cuarentena retroactiva.
* `get_candidate_profiles` / `save_candidate_profile` — Comparte tus perfiles y base ATS con tu agente.

</details>

---

## 🧱 Arquitectura

```mermaid
flowchart LR
    U[Navegador Local<br/>React + TypeScript + Vite] <-->|HTTP /api localhost| W[pala serve<br/>Axum + UI embebida]
    A[Agente IA / IDE<br/>Antigravity, Claude, Cursor] <-->|MCP stdio JSON-RPC| M[pala mcp]
    W --> DB[(SQLite WAL Local<br/>pala.db fuera de Git)]
    M --> DB
    W -->|Scraping bajo demanda| JS[uvx mcp-jobspy<br/>LinkedIn · Indeed · Glassdoor · Google]
    W -->|Opcional con tu API key| G[Google AI Studio<br/>Gemini API]
```

---

## ⌨️ Atajos de teclado

| Atajo | Acción |
| :---: | :--- |
| `Ctrl + K` / `Cmd + K` | Abrir la paleta de comandos rápida (navegar vistas, país, ciudad, perfil o tema) |
| `/` | Enfocar la barra de búsqueda |
| `j` / `k` | Mover la selección entre ofertas |
| `Enter` / `o` | Abrir el detalle de la oferta enfocada |
| `s` | Guardar oferta |
| `x` | Enviar a cuarentena / descartar como *slop* |
| `Esc` | Cerrar panel lateral o paleta de comandos |

---

## 🔒 Privacidad y seguridad

* **100 % local-first:** por defecto, tu base de datos SQLite (`pala.db`), tus notas, entrevistas, perfiles y hojas de vida se guardan fuera del repositorio en el directorio de datos de aplicaciones resuelto por `directories::ProjectDirs::from("dev", "joseph12n", "pala")` (con respaldo en `data/pala.db` si el sistema no define un directorio de datos, o en la ruta personalizada que indiques con `--db`). Tu `GEMINI_API_KEY` puede suministrarse por variable de entorno (`GEMINI_API_KEY`) o guardarse en tu SQLite local.
* **Loopback + CORS estricto:** `pala serve` escucha únicamente en `127.0.0.1` por defecto y valida los orígenes CORS mediante parseo estricto de URL (`http`, host exacto `localhost`, `127.0.0.1` o `[::1]`, sin subdominios externos ni credenciales).
* **Cero telemetría:** no se envían datos a ningún servidor propio; solo se contactan los portales consultados por `mcp-jobspy` y la API oficial de Gemini Studio cuando configuras tu propia clave. Consulta [SECURITY.md](SECURITY.md) para más detalles.

---

## 🤝 Contribuir y licencia

Las contribuciones, reportes de bugs e ideas de mejora son bienvenidas — revisa [CONTRIBUTING.md](CONTRIBUTING.md) y los [Issues abiertos](https://github.com/joseph12n/pala/issues).

Distribuido bajo licencia **[MIT](LICENSE)**.
