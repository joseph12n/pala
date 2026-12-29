use crate::countries::{
    canonical_country, extract_canonical_city, fold_text, infer_country_from_location,
};
use crate::models::BlockRule;
use anyhow::{anyhow, Context, Result};
use chrono::{NaiveDate, Utc};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use url::Url;

#[derive(Debug, Clone)]
pub struct NormalizedJob {
    pub fingerprint: String,
    pub title: String,
    pub company: String,
    pub company_url: Option<String>,
    pub company_industry: Option<String>,
    pub company_rating: Option<f64>,
    pub location: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub is_remote: Option<bool>,
    pub work_mode: String,
    pub language: String,
    pub job_type: Option<String>,
    pub job_level: Option<String>,
    pub site: String,
    pub job_url: Option<String>,
    pub job_url_direct: Option<String>,
    pub has_direct_url: bool,
    pub direct_ats: Option<String>,
    pub salary_min: Option<f64>,
    pub salary_max: Option<f64>,
    pub salary_currency: Option<String>,
    pub salary_interval: Option<String>,
    pub salary_text: Option<String>,
    pub date_posted: Option<String>,
    pub description: Option<String>,
    pub raw_json: String,
    pub search_norm: String,
}

#[derive(Debug, Clone)]
pub struct SlopEvaluation {
    pub quality_score: i32,
    pub slop_score: i32,
    pub reasons: Vec<String>,
    pub auto_quarantine: bool,
}

const STAFFING_MILLS: &[&str] = &[
    "bairesdev",
    "turing",
    "crossover",
    "jobot",
    "lensa",
    "cybercoders",
    "dice",
    "talent.com",
    "jooble",
    "monster",
    "clickjobs",
    "bebee",
    "careerbuilder",
    "recruit.net",
    "confidential",
    "stealth hiring",
    "staffing agency",
    "hiring agency",
    "talent acquisition partner",
    "actalent",
    "teksystems",
    "insight global",
    "robert half",
    "randstad",
    "adecco",
    "manpower",
    "kelly services",
    "kforce",
    "apex systems",
    "revature",
    "accenture",
    "tcs",
    "tata consultancy",
    "infosys",
    "wipro",
    "cognizant",
    "outlier",
    "dataannotation",
    "remotasks",
    "scale ai",
];

const AGGREGATOR_DOMAINS: &[&str] = &[
    "linkedin.com",
    "indeed.com",
    "glassdoor.com",
    "glassdoor.co",
    "ziprecruiter.com",
    "google.com",
    "lensa.com",
    "talent.com",
    "jooble.org",
    "bebee.com",
    "adzuna.com",
    "simplyhired.com",
    "careerjet.com",
    "neuvoo.com",
    "jobrapido.com",
];

const DIRECT_ATS_DOMAINS: &[(&str, &str)] = &[
    ("greenhouse.io", "Greenhouse"),
    ("grnh.se", "Greenhouse"),
    ("lever.co", "Lever"),
    ("ashbyhq.com", "Ashby"),
    ("myworkdayjobs.com", "Workday"),
    ("smartrecruiters.com", "SmartRecruiters"),
    ("bamboohr.com", "BambooHR"),
    ("workable.com", "Workable"),
    ("recruitee.com", "Recruitee"),
    ("icims.com", "iCIMS"),
    ("jobvite.com", "Jobvite"),
    ("breezy.hr", "Breezy"),
    ("personio.de", "Personio"),
    ("personio.com", "Personio"),
    ("rippling.com", "Rippling"),
    ("dover.com", "Dover"),
    ("wellfound.com", "Wellfound"),
    ("ycombinator.com", "YC"),
    ("applytojob.com", "JazzHR"),
    ("adp.com", "ADP"),
    ("isolvedhire.com", "iSolved"),
    ("avature.net", "Avature"),
    ("ultipro.com", "UKG"),
    ("ukg.net", "UKG"),
    ("paylocity.com", "Paylocity"),
    ("dayforcehcm.com", "Dayforce"),
    ("taleo.net", "Taleo"),
    ("successfactors.com", "SuccessFactors"),
    ("brassring.com", "BrassRing"),
    ("amazon.jobs", "Amazon"),
    ("careers.google.com", "Google"),
];

const FAKE_REMOTE_MARKERS: &[&str] = &[
    "must reside in the us",
    "must be located in the us",
    "us citizens only",
    "u.s. citizens only",
    "only candidates in the united states",
    "must be based in the united states",
    "no visa sponsorship",
    "security clearance required",
    "active ts/sci",
    "must work onsite",
    "100% onsite",
    "on-site required",
    "onsite required",
    "presencial obligatorio",
    "100% presencial",
    "hybrid 3 days",
    "hybrid 4 days",
    "3 days a week in office",
    "4 days in office",
    "must live within commuting distance",
];

const SCAM_OR_SLOP_MARKERS: &[&str] = &[
    "commission only",
    "100% commission",
    "unpaid internship",
    "unpaid position",
    "no experience needed",
    "make $5000",
    "earn up to $10,000 a month",
    "urgently hiring multiple",
    "mlm",
    "network marketing",
    "pay to apply",
    "crypto trading signal",
    "whatsapp only",
];

const DATA_HARVEST_MARKERS: &[&str] = &[
    "talent pool",
    "talent community",
    "general application",
    "future openings",
    "submit your resume for future",
    "always hiring",
    "evergreen requisition",
    "evergreen role",
    "base de datos de candidatos",
    "no active opening",
    "train ai models",
    "training ai models",
    "rate ai responses",
    "ai data trainer",
    "search engine evaluator",
    "multiple positions available",
];

const AI_BUZZWORD_CLICHES: &[&str] = &[
    "fast-paced dynamic environment",
    "rockstar developer",
    "ninja developer",
    "guru",
    "wear many hats",
    "self-starter who thrives in ambiguity",
    "hit the ground running",
    "passionate about leveraging cutting-edge",
    "delve into",
    "synergy",
];

pub fn parse_jobs_from_file(path: &Path) -> Result<Vec<Value>> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("No se pudo leer el archivo: {}", path.display()))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "csv" {
        return parse_csv_str(&raw);
    }

    if let Ok(items) = parse_json_payload(&raw) {
        if !items.is_empty() {
            return Ok(items);
        }
    }

    if let Ok(items) = parse_jsonl_str(&raw) {
        if !items.is_empty() {
            return Ok(items);
        }
    }

    if let Ok(items) = parse_csv_str(&raw) {
        if !items.is_empty() {
            return Ok(items);
        }
    }

    Err(anyhow!(
        "No se pudieron extraer vacantes del archivo {} (se soporta JSON, JSONL y CSV)",
        path.display()
    ))
}

pub fn parse_json_payload(raw: &str) -> Result<Vec<Value>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(vec![]);
    }

    if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
        return extract_job_array(val);
    }

    if let Some(start) = trimmed.find(['[', '{']) {
        if let Some(end) = trimmed.rfind([']', '}']) {
            if end > start {
                if let Ok(val) = serde_json::from_str::<Value>(&trimmed[start..=end]) {
                    return extract_job_array(val);
                }
            }
        }
    }

    Err(anyhow!("Contenido no es JSON válido"))
}

pub fn extract_job_array(val: Value) -> Result<Vec<Value>> {
    match val {
        Value::Array(arr) => Ok(arr.into_iter().filter(|v| v.is_object()).collect()),
        Value::Object(map) => {
            for key in ["jobs", "results", "data", "items", "listings", "vacancies"] {
                if let Some(Value::Array(arr)) = map.get(key) {
                    return Ok(arr.iter().filter(|v| v.is_object()).cloned().collect());
                }
            }
            if let Some(Value::Array(content)) = map.get("content") {
                for item in content {
                    if let Some(text) = item.get("text").and_then(|t| t.as_str()) {
                        if let Ok(parsed) = parse_json_payload(text) {
                            if !parsed.is_empty() {
                                return Ok(parsed);
                            }
                        }
                    }
                }
            }
            if map.contains_key("title") || map.contains_key("job_url") {
                return Ok(vec![Value::Object(map)]);
            }
            Ok(vec![])
        }
        _ => Ok(vec![]),
    }
}

fn parse_jsonl_str(raw: &str) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(t) {
            out.push(Value::Object(obj));
        }
    }
    Ok(out)
}

fn parse_csv_str(raw: &str) -> Result<Vec<Value>> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(raw.as_bytes());
    let headers = reader.headers()?.clone();
    let mut out = Vec::new();

    for record in reader.records() {
        let rec = match record {
            Ok(r) => r,
            Err(_) => continue,
        };
        let mut map = Map::new();
        for (i, field) in rec.iter().enumerate() {
            if let Some(h) = headers.get(i) {
                let key = h.trim().to_string();
                let val = field.trim();
                if val.is_empty()
                    || val.eq_ignore_ascii_case("nan")
                    || val.eq_ignore_ascii_case("none")
                {
                    map.insert(key, Value::Null);
                } else {
                    map.insert(key, Value::String(val.to_string()));
                }
            }
        }
        if map.contains_key("title") || map.contains_key("job_url") {
            out.push(Value::Object(map));
        }
    }
    Ok(out)
}

pub fn classify_work_mode(
    site: &str,
    is_remote_flag: Option<bool>,
    title: &str,
    location: Option<&str>,
    description: Option<&str>,
) -> (Option<bool>, String) {
    let title_f = fold_text(title);
    let loc_f = fold_text(location.unwrap_or(""));
    let desc_f = fold_text(description.unwrap_or(""));

    let hybrid_hit = title_f.contains("hybrid")
        || title_f.contains("hibrid")
        || loc_f.contains("hybrid")
        || loc_f.contains("hibrid")
        || desc_f.contains("hybrid work")
        || desc_f.contains("hybrid schedule")
        || desc_f.contains("modalidad hibrida")
        || desc_f.contains("esquema hibrido")
        || desc_f.contains("trabajo hibrido");

    let onsite_hit = title_f.contains("onsite")
        || title_f.contains("on-site")
        || title_f.contains("presencial")
        || loc_f.contains("onsite")
        || loc_f.contains("on-site")
        || loc_f.contains("presencial")
        || desc_f.contains("100% presencial")
        || desc_f.contains("presencial obligatorio")
        || desc_f.contains("100% onsite")
        || desc_f.contains("on-site required")
        || desc_f.contains("onsite required");

    let remote_text_hit = title_f.contains("remote")
        || title_f.contains("remoto")
        || title_f.contains("teletrabajo")
        || title_f.contains("desde casa")
        || title_f.contains("home office")
        || loc_f.contains("remote")
        || loc_f.contains("remoto")
        || loc_f.contains("desde casa")
        || loc_f.contains("en casa")
        || loc_f.contains("home office")
        || loc_f.contains("teletrabajo")
        || loc_f.contains("a distancia")
        || loc_f.contains("anywhere")
        || loc_f.contains("work from home")
        || desc_f.contains("100% remoto")
        || desc_f.contains("trabajo desde casa");

    if hybrid_hit {
        return (Some(false), "hibrido".to_string());
    }
    if onsite_hit {
        return (Some(false), "presencial".to_string());
    }
    if is_remote_flag == Some(true) || remote_text_hit {
        return (Some(true), "remoto".to_string());
    }

    // LinkedIn always sends `is_remote: false` even when modality is unknown unless explicitly stated
    if site == "linkedin" && description.map(|d| d.trim().is_empty()).unwrap_or(true) {
        return (None, "no_especificado".to_string());
    }

    if is_remote_flag == Some(false) {
        if location.map(|l| !l.trim().is_empty()).unwrap_or(false) {
            return (Some(false), "presencial".to_string());
        }
        return (Some(false), "no_especificado".to_string());
    }

    (None, "no_especificado".to_string())
}

pub fn build_search_norm(parts: &[Option<&str>]) -> String {
    let mut buf = String::new();
    for p in parts {
        if let Some(s) = p {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                if !buf.is_empty() {
                    buf.push(' ');
                }
                buf.push_str(&fold_text(trimmed));
            }
        }
    }
    buf
}

pub fn normalize_job(value: &Value, context_country: Option<&str>) -> Option<NormalizedJob> {
    let obj = value.as_object()?;
    let title = pick_str(obj, &["title", "job_title", "position", "role"])?;
    let company = pick_str(obj, &["company", "company_name", "employer"])
        .unwrap_or_else(|| "Empresa no especificada".to_string());

    let site = pick_str(obj, &["site", "source", "portal", "board"])
        .unwrap_or_else(|| "unknown".to_string())
        .to_lowercase();

    let job_url = pick_url(obj, &["job_url", "url", "link", "apply_url"]);
    let mut job_url_direct = pick_url(obj, &["job_url_direct", "direct_url", "company_apply_url"]);

    if job_url_direct.is_none() {
        if let Some(ref u) = job_url {
            if !is_aggregator_url(u) {
                job_url_direct = Some(u.clone());
            }
        }
    }

    let has_direct_url = job_url_direct
        .as_deref()
        .map(|u| !is_aggregator_url(u))
        .unwrap_or(false);
    let direct_ats = job_url_direct
        .as_deref()
        .and_then(detect_direct_ats)
        .or_else(|| {
            if has_direct_url {
                Some("Portal Empresa".to_string())
            } else {
                None
            }
        });

    let location = pick_str(obj, &["location", "job_location", "city"]);
    let city = extract_canonical_city(location.as_deref());
    let raw_country = pick_str(obj, &["country", "country_indeed"]);
    let ctx_canon = context_country.and_then(canonical_country);
    let allow_us_codes = ctx_canon.is_none() || ctx_canon.as_deref() == Some("USA");
    let country = raw_country
        .as_deref()
        .and_then(canonical_country)
        .or_else(|| infer_country_from_location(location.as_deref(), allow_us_codes))
        .or(ctx_canon)
        .or(raw_country);

    let raw_remote = pick_bool(obj, &["is_remote", "remote"]);
    let description = pick_str(obj, &["description", "job_description", "summary", "snippet"]);
    let language = detect_language(&title, description.as_deref());
    let (is_remote, work_mode) = classify_work_mode(
        &site,
        raw_remote,
        &title,
        location.as_deref(),
        description.as_deref(),
    );

    let job_type = pick_str(obj, &["job_type", "employment_type", "type"])
        .map(|s| normalize_job_type(&s));
    let job_level = pick_str(obj, &["job_level", "experience_level", "seniority"]);
    let company_url = pick_url(obj, &["company_url_direct", "company_url"]);
    let company_industry = pick_str(obj, &["company_industry", "industry"]);
    let company_rating = pick_f64(obj, &["company_rating"]);

    let salary_min = pick_f64(obj, &["min_amount", "salary_min", "min_salary"]);
    let salary_max = pick_f64(obj, &["max_amount", "salary_max", "max_salary"]);
    let salary_currency = pick_str(obj, &["currency", "salary_currency"])
        .map(|c| c.to_ascii_uppercase());
    let salary_interval = pick_str(obj, &["interval", "salary_interval"])
        .map(|i| i.to_ascii_lowercase());
    let salary_text = format_salary(
        salary_min,
        salary_max,
        salary_currency.as_deref(),
        salary_interval.as_deref(),
    )
    .or_else(|| pick_str(obj, &["salary", "salary_text", "compensation"]));

    let date_posted = pick_str(obj, &["date_posted", "posted_at", "published_at", "date"]);

    let fingerprint = build_fingerprint(
        &company,
        &title,
        country.as_deref().or(location.as_deref()),
        is_remote,
    );

    let search_norm = build_search_norm(&[
        Some(&title),
        Some(&company),
        city.as_deref(),
        location.as_deref(),
        country.as_deref(),
        Some(&work_mode),
        job_type.as_deref(),
        job_level.as_deref(),
        company_industry.as_deref(),
        Some(&site),
        direct_ats.as_deref(),
        salary_text.as_deref(),
        description.as_deref(),
    ]);

    let raw_json = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string());

    Some(NormalizedJob {
        fingerprint,
        title,
        company,
        company_url,
        company_industry,
        company_rating,
        location,
        city,
        country,
        is_remote,
        work_mode,
        language,
        job_type,
        job_level,
        site,
        job_url,
        job_url_direct,
        has_direct_url,
        direct_ats,
        salary_min,
        salary_max,
        salary_currency,
        salary_interval,
        salary_text,
        date_posted,
        description,
        raw_json,
        search_norm,
    })
}

fn normalize_job_type(raw: &str) -> String {
    let f = fold_text(raw).replace(['-', '_', ' '], "");
    match f.as_str() {
        "fulltime" | "tiempocompleto" | "jornadacompleta" => "fulltime".to_string(),
        "parttime" | "mediotiempo" | "tiempoparcial" => "parttime".to_string(),
        "contract" | "contractor" | "contrato" | "freelance" => "contract".to_string(),
        "internship" | "intern" | "practicas" | "pasantia" => "internship".to_string(),
        "temporary" | "temporal" => "temporary".to_string(),
        _ => raw.trim().to_lowercase(),
    }
}

pub fn evaluate_slop(
    job: &NormalizedJob,
    block_rules: &[BlockRule],
    existing_seen_count: i32,
) -> SlopEvaluation {
    let mut slop_score: i32 = 0;
    let mut quality_bonus: i32 = 0;
    let mut reasons: BTreeSet<String> = BTreeSet::new();

    let company_f = fold_text(&job.company);
    let title_f = fold_text(&job.title);
    let desc_f = fold_text(job.description.as_deref().unwrap_or(""));
    let loc_f = fold_text(job.location.as_deref().unwrap_or(""));
    let best_url_l = job
        .job_url_direct
        .as_deref()
        .or(job.job_url.as_deref())
        .unwrap_or("")
        .to_lowercase();

    // 1. User blocklist rules (hard quarantine)
    for rule in block_rules {
        let pat = fold_text(rule.pattern.trim());
        if pat.is_empty() {
            continue;
        }
        let matched = match rule.kind.as_str() {
            "company" => company_f.contains(&pat),
            "keyword" => title_f.contains(&pat) || desc_f.contains(&pat),
            "domain" => best_url_l.contains(&pat),
            _ => false,
        };
        if matched {
            slop_score = 100;
            reasons.insert(format!("Bloqueado ({}): {}", rule.kind, rule.pattern));
        }
    }

    // 2. Missing / vague company
    if company_f.contains("no especificada")
        || company_f == "confidential"
        || company_f == "unknown"
        || company_f.len() < 2
    {
        slop_score += 35;
        reasons.insert("Empresa oculta o sin especificar".to_string());
    }

    // 3. Staffing mills / mass recruiting agencies
    for mill in STAFFING_MILLS {
        if company_f.contains(mill) {
            slop_score += 45;
            reasons.insert(format!("Consultora / staffing masivo ({})", mill));
            break;
        }
    }

    // 4. Stale / ghost job signals
    if let Some(days) = days_since_posted(job.date_posted.as_deref()) {
        if days > 45 {
            slop_score += 35;
            reasons.insert(format!("Vacante muy antigua ({} días — posible fantasma)", days));
        } else if days > 21 {
            slop_score += 20;
            reasons.insert(format!("Vacante antigua ({} días)", days));
        } else if days <= 3 {
            quality_bonus += 10;
        }
    }

    if existing_seen_count >= 3 {
        slop_score += 20;
        reasons.insert(format!(
            "Reposteo recurrente (vista {} veces)",
            existing_seen_count + 1
        ));
    }

    // 5. Fake remote contradiction
    let claims_remote = job.work_mode == "remoto"
        || job.is_remote == Some(true)
        || title_f.contains("remote")
        || title_f.contains("remoto")
        || loc_f.contains("remote")
        || loc_f.contains("remoto");
    if claims_remote && !desc_f.is_empty() {
        for marker in FAKE_REMOTE_MARKERS {
            if desc_f.contains(marker) {
                slop_score += 28;
                reasons.insert(format!("Posible falso remoto (\"{}\")", marker));
                break;
            }
        }
    }

    // 6. Scam / low-signal / data-harvesting markers
    for marker in SCAM_OR_SLOP_MARKERS {
        if title_f.contains(marker) || desc_f.contains(marker) {
            slop_score += 45;
            reasons.insert(format!("Señal de baja calidad / comisión ({})", marker));
            break;
        }
    }

    for marker in DATA_HARVEST_MARKERS {
        if title_f.contains(marker) || desc_f.contains(marker) {
            slop_score += 32;
            reasons.insert(format!("Posible vacante trampa / banco de CVs ({})", marker));
            break;
        }
    }

    // 7. Vague or AI-cliche descriptions (do not penalize LinkedIn when fetch_description=false)
    let desc_len = desc_f.trim().len();
    if desc_len == 0 {
        if job.site != "linkedin" {
            slop_score += 12;
            reasons.insert("Sin descripción scrapeada".to_string());
        }
    } else if desc_len < 120 {
        slop_score += 20;
        reasons.insert("Descripción demasiado corta / vaga".to_string());
    } else {
        let cliche_hits = AI_BUZZWORD_CLICHES
            .iter()
            .filter(|c| desc_f.contains(**c))
            .count();
        if cliche_hits >= 3 {
            slop_score += 20;
            reasons.insert("Descripción genérica / clichés IA".to_string());
        }
    }

    // 8. Link quality & transparency bonuses
    if job.has_direct_url {
        quality_bonus += 12;
        if job
            .direct_ats
            .as_deref()
            .map(|a| a != "Portal Empresa")
            .unwrap_or(false)
        {
            quality_bonus += 5;
        }
    } else if job.job_url.is_none() {
        slop_score += 40;
        reasons.insert("Sin enlace válido a la oferta".to_string());
    }

    if job.salary_text.is_some() {
        quality_bonus += 10;
    }

    let slop_score = slop_score.clamp(0, 100);
    let quality_score = (78 + quality_bonus - slop_score).clamp(0, 100);
    let auto_quarantine = slop_score >= 50;

    SlopEvaluation {
        quality_score,
        slop_score,
        reasons: reasons.into_iter().collect(),
        auto_quarantine,
    }
}

pub fn build_fingerprint(
    company: &str,
    title: &str,
    location: Option<&str>,
    is_remote: Option<bool>,
) -> String {
    let c = slug_norm(company);
    let t = slug_norm(title);
    let loc_part = if is_remote == Some(true) {
        "remote".to_string()
    } else {
        slug_norm(location.unwrap_or(""))
            .split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join("_")
    };
    format!("{}::{}::{}", c, t, loc_part)
}

fn slug_norm(input: &str) -> String {
    let folded = fold_text(input);
    let mut out = String::with_capacity(folded.len());
    let mut prev_space = true;
    for ch in folded.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    out.trim().to_string()
}

pub fn is_aggregator_url(raw: &str) -> bool {
    let Ok(parsed) = Url::parse(raw) else {
        return true;
    };
    let Some(host) = parsed.host_str() else {
        return true;
    };
    let host_l = host.to_lowercase();
    AGGREGATOR_DOMAINS
        .iter()
        .any(|d| host_l == *d || host_l.ends_with(&format!(".{}", d)))
}

pub fn detect_direct_ats(raw: &str) -> Option<String> {
    let parsed = Url::parse(raw).ok()?;
    let host = parsed.host_str()?.to_lowercase();
    for (domain, label) in DIRECT_ATS_DOMAINS {
        if host == *domain || host.ends_with(&format!(".{}", domain)) {
            return Some((*label).to_string());
        }
    }
    None
}

fn days_since_posted(raw: Option<&str>) -> Option<i64> {
    let s = raw?.trim();
    if s.len() >= 10 {
        if let Ok(date) = NaiveDate::parse_from_str(&s[..10], "%Y-%m-%d") {
            let today = Utc::now().date_naive();
            return Some((today - date).num_days());
        }
    }
    None
}

fn pick_str(obj: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(v) = obj.get(*k) {
            match v {
                Value::String(s) => {
                    let t = s.trim();
                    if !t.is_empty()
                        && !t.eq_ignore_ascii_case("nan")
                        && !t.eq_ignore_ascii_case("none")
                        && !t.eq_ignore_ascii_case("null")
                    {
                        return Some(t.to_string());
                    }
                }
                Value::Number(n) => return Some(n.to_string()),
                _ => {}
            }
        }
    }
    None
}

fn pick_url(obj: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    let s = pick_str(obj, keys)?;
    if s.starts_with("http://") || s.starts_with("https://") {
        Some(s)
    } else {
        None
    }
}

fn pick_bool(obj: &Map<String, Value>, keys: &[&str]) -> Option<bool> {
    for k in keys {
        if let Some(v) = obj.get(*k) {
            match v {
                Value::Bool(b) => return Some(*b),
                Value::Number(n) => {
                    if let Some(i) = n.as_i64() {
                        return Some(i != 0);
                    }
                }
                Value::String(s) => {
                    let t = s.trim().to_lowercase();
                    if matches!(t.as_str(), "true" | "1" | "yes" | "si" | "sí") {
                        return Some(true);
                    }
                    if matches!(t.as_str(), "false" | "0" | "no") {
                        return Some(false);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

fn pick_f64(obj: &Map<String, Value>, keys: &[&str]) -> Option<f64> {
    for k in keys {
        if let Some(v) = obj.get(*k) {
            match v {
                Value::Number(n) => {
                    if let Some(f) = n.as_f64() {
                        if f.is_finite() && f > 0.0 {
                            return Some(f);
                        }
                    }
                }
                Value::String(s) => {
                    let cleaned = s.trim().replace([',', '$', ' '], "");
                    if let Ok(f) = cleaned.parse::<f64>() {
                        if f.is_finite() && f > 0.0 {
                            return Some(f);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    None
}

fn format_salary(
    min: Option<f64>,
    max: Option<f64>,
    currency: Option<&str>,
    interval: Option<&str>,
) -> Option<String> {
    if min.is_none() && max.is_none() {
        return None;
    }
    let curr = currency.unwrap_or("USD");
    let fmt_num = |n: f64| -> String {
        if n >= 1_000_000.0 {
            let m = n / 1_000_000.0;
            if (m - m.round()).abs() < 0.05 {
                format!("{}M", m.round() as i64)
            } else {
                format!("{:.1}M", m)
            }
        } else if n >= 10_000.0 {
            let k = n / 1_000.0;
            if (k - k.round()).abs() < 0.05 {
                format!("{}k", k.round() as i64)
            } else {
                format!("{:.1}k", k)
            }
        } else {
            format!("{:.0}", n)
        }
    };
    let range = match (min, max) {
        (Some(a), Some(b)) if (a - b).abs() > 1.0 => format!("{}–{}", fmt_num(a), fmt_num(b)),
        (Some(a), _) => fmt_num(a),
        (_, Some(b)) => fmt_num(b),
        _ => return None,
    };
    let suffix = match interval.map(|s| s.to_lowercase()).as_deref() {
        Some("yearly") | Some("annual") => "/año",
        Some("monthly") => "/mes",
        Some("hourly") => "/h",
        Some("weekly") => "/sem",
        Some(other) if !other.is_empty() => return Some(format!("{} {} ({})", curr, range, other)),
        _ => "",
    };
    Some(format!("{} {}{}", curr, range, suffix))
}

pub fn detect_language(title: &str, description: Option<&str>) -> String {
    let sample = format!("{} {}", title, description.unwrap_or(""));
    let folded = fold_text(&sample);
    let words: Vec<&str> = folded
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 2)
        .take(200)
        .collect();
    if words.is_empty() {
        return "unknown".to_string();
    }
    let es_hits = words
        .iter()
        .filter(|w| {
            matches!(
                **w,
                "para"
                    | "con"
                    | "experiencia"
                    | "empresa"
                    | "trabajo"
                    | "equipo"
                    | "requisitos"
                    | "funciones"
                    | "buscamos"
                    | "conocimientos"
                    | "desarrollo"
                    | "habilidades"
                    | "ofrecemos"
                    | "beneficios"
                    | "remoto"
                    | "presencial"
                    | "contrato"
                    | "salario"
                    | "diseno"
                    | "ingeniero"
            )
        })
        .count();
    let en_hits = words
        .iter()
        .filter(|w| {
            matches!(
                **w,
                "the"
                    | "and"
                    | "with"
                    | "experience"
                    | "team"
                    | "requirements"
                    | "responsibilities"
                    | "skills"
                    | "working"
                    | "years"
                    | "role"
                    | "company"
                    | "benefits"
                    | "strong"
                    | "ability"
                    | "engineer"
                    | "developer"
                    | "looking"
                    | "qualifications"
                    | "position"
            )
        })
        .count();
    if en_hits >= es_hits + 2 || (en_hits >= 2 && es_hits == 0) {
        "en".to_string()
    } else if es_hits >= 1 {
        "es".to_string()
    } else {
        "unknown".to_string()
    }
}

pub fn excerpt(text: Option<&str>, max_chars: usize) -> String {
    let raw = text.unwrap_or("").trim();
    if raw.is_empty() {
        return String::new();
    }
    let collapsed: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = collapsed.chars().take(max_chars).collect();
    if collapsed.chars().count() > max_chars {
        out.push_str("...");
    }
    out
}
