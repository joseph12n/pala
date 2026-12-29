mod countries;
mod db;
mod db_career;
mod gemini;
mod jobspy_client;
mod mcp;
mod models;
mod slop;
#[cfg(test)]
mod tests;
mod web;
mod web_career;

use anyhow::Result;
use clap::{Parser, Subcommand};
use db::Database;
use directories::ProjectDirs;
use slop::parse_jobs_from_file;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "pala",
    version,
    about = "Motor local en Rust (MCP + SQLite + Web UI) para búsqueda intensiva de empleo y filtrado anti-slop"
)]
struct Cli {
    /// Ruta a la base de datos SQLite (por defecto %LOCALAPPDATA%\pala\pala.db)
    #[arg(long, env = "PALA_DB_PATH", global = true)]
    db: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inicia la interfaz web local + API HTTP sobre SQLite
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8765)]
        port: u16,
    },
    /// Inicia el servidor MCP por stdio para Antigravity u otros clientes MCP
    Mcp,
    /// Ingesta un archivo JSON, JSONL o CSV exportado por JobSpy directamente en SQLite
    Ingest {
        file: PathBuf,
        #[arg(long, default_value = "Importación manual")]
        label: String,
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        location: Option<String>,
    },
    /// Muestra estadísticas actuales de la base de datos en JSON
    Stats,
}

fn resolve_db_path(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(p) = explicit {
        return p;
    }
    if let Some(dirs) = ProjectDirs::from("dev", "joseph12n", "pala") {
        return dirs.data_local_dir().join("pala.db");
    }
    PathBuf::from("data/pala.db")
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let db_path = resolve_db_path(cli.db);
    let db = Database::new(db_path)?;

    match cli.command {
        Commands::Serve { host, port } => {
            println!("Base de datos SQLite: {}", db.path().display());
            web::start_server(db, host, port).await?;
        }
        Commands::Mcp => {
            mcp::run_stdio_server(&db)?;
        }
        Commands::Ingest {
            file,
            label,
            query,
            location,
        } => {
            let items = parse_jobs_from_file(&file)?;
            let res = db.ingest_values(
                &items,
                &label,
                query.as_deref(),
                location.as_deref(),
                Some(&file.display().to_string()),
            )?;
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
        Commands::Stats => {
            let stats = db.get_stats()?;
            println!("{}", serde_json::to_string_pretty(&stats)?);
        }
    }

    Ok(())
}
