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
    pub location: Option<String>,
    pub country: Option<String>,
    pub is_remote: Option<bool>,
    pub job_type: Option<String>,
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

    // Spillover text wrappers occasionally prepend headers before a JSON array/object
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
            // Handle MCP tool content wrapper: { content: [{ type: "text", text: "[...]" }] }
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
            // Single job object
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
                if val.is_empty() || val.eq_ignore_ascii_case("nan") || val.eq_ignore_ascii_case("none") {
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

pub fn normalize_job(value: &Value) -> Option<NormalizedJob> {
    let obj = value.as_object()?;
    let title = pick_str(obj, &["title", "job_title", "position", "role"])?;
    let company = pick_str(obj, &["company", "company_name", "employer"])
        .unwrap_or_else(|| "Empresa no especificada".to_string());

    let site = pick_str(obj, &["site", "source", "portal", "board"])
        .unwrap_or_else(|| "unknown".to_string())
        .to_lowercase();

    let job_url = pick_url(obj, &["job_url", "url", "link", "apply_url"]);
    let mut job_url_direct = pick_url(obj, &["job_url_direct", "direct_url", "company_apply_url"]);

    // If job_url itself is already a direct ATS/company URL and job_url_direct is empty, promote it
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
    let country = pick_str(obj, &["country", "country_indeed"])
        .or_else(|| infer_country_from_location(location.as_deref()));

    let mut is_remote = pick_bool(obj, &["is_remote", "remote"]);
    if is_remote.is_none() {
        let loc_l = location.as_deref().unwrap_or("").to_lowercase();
        let title_l = title.to_lowercase();
        if loc_l.contains("remote")
            || loc_l.contains("remoto")
            || title_l.contains("remote")
            || title_l.contains("remoto")
        {
            is_remote = Some(true);
        }
    }

    let job_type = pick_str(obj, &["job_type", "employment_type", "type"]);
    let company_url = pick_url(obj, &["company_url", "company_url_direct"]);
    let salary_min = pick_f64(obj, &["min_amount", "salary_min", "min_salary"]);
    let salary_max = pick_f64(obj, &["max_amount", "salary_max", "max_salary"]);
    let salary_currency = pick_str(obj, &["currency", "salary_currency"]);
    let salary_interval = pick_str(obj, &["interval", "salary_interval"]);
    let salary_text = format_salary(
        salary_min,
        salary_max,
        salary_currency.as_deref(),
        salary_interval.as_deref(),
    )
    .or_else(|| pick_str(obj, &["salary", "salary_text", "compensation"]));

    let date_posted = pick_str(obj, &["date_posted", "posted_at", "published_at", "date"]);
    let description = pick_str(obj, &["description", "job_description", "summary", "snippet"]);

    let fingerprint = build_fingerprint(
        &company,
        &title,
        country.as_deref().or(location.as_deref()),
        is_remote,
    );

    let raw_json = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string());

    Some(NormalizedJob {
        fingerprint,
        title,
        company,
        company_url,
        location,
        country,
        is_remote,
        job_type,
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
    })
}

pub fn evaluate_slop(
    job: &NormalizedJob,
    block_rules: &[BlockRule],
    existing_seen_count: i32,
) -> SlopEvaluation {
    let mut slop_score: i32 = 0;
    let mut quality_bonus: i32 = 0;
    let mut reasons: BTreeSet<String> = BTreeSet::new();

    let company_l = job.company.to_lowercase();
    let title_l = job.title.to_lowercase();
    let desc_l = job.description.as_deref().unwrap_or("").to_lowercase();
    let loc_l = job.location.as_deref().unwrap_or("").to_lowercase();
    let best_url_l = job
        .job_url_direct
        .as_deref()
        .or(job.job_url.as_deref())
        .unwrap_or("")
        .to_lowercase();

    // 1. User blocklist rules (hard quarantine)
    for rule in block_rules {
        let pat = rule.pattern.trim().to_lowercase();
        if pat.is_empty() {
            continue;
        }
        let matched = match rule.kind.as_str() {
            "company" => company_l.contains(&pat),
            "keyword" => title_l.contains(&pat) || desc_l.contains(&pat),
            "domain" => best_url_l.contains(&pat),
            _ => false,
        };
        if matched {
            slop_score = 100;
            reasons.insert(format!("Bloqueado ({}): {}", rule.kind, rule.pattern));
        }
    }

    // 2. Missing / vague company
    if company_l.contains("no especificada")
        || company_l == "confidential"
        || company_l == "unknown"
        || company_l.len() < 2
    {
        slop_score += 35;
        reasons.insert("Empresa oculta o sin especificar".to_string());
    }

    // 3. Staffing mills / mass recruiting agencies
    for mill in STAFFING_MILLS {
        if company_l.contains(mill) {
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
    let claims_remote = job.is_remote == Some(true)
        || title_l.contains("remote")
        || title_l.contains("remoto")
        || loc_l.contains("remote")
        || loc_l.contains("remoto");
    if claims_remote {
        for marker in FAKE_REMOTE_MARKERS {
            if desc_l.contains(marker) {
                slop_score += 28;
                reasons.insert(format!("Posible falso remoto (\"{}\")", marker));
                break;
            }
        }
    }

    // 6. Scam / low-signal markers
    for marker in SCAM_OR_SLOP_MARKERS {
        if title_l.contains(marker) || desc_l.contains(marker) {
            slop_score += 45;
            reasons.insert(format!("Señal de baja calidad / comisión ({})", marker));
            break;
        }
    }

    // 7. Vague or AI-cliche descriptions
    let desc_len = desc_l.trim().len();
    if desc_len == 0 {
        slop_score += 18;
        reasons.insert("Sin descripción scrapeada".to_string());
    } else if desc_len < 140 {
        slop_score += 22;
        reasons.insert("Descripción demasiado corta / vaga".to_string());
    } else {
        let cliche_hits = AI_BUZZWORD_CLICHES
            .iter()
            .filter(|c| desc_l.contains(**c))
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
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;
    for ch in input.chars() {
        let lc = ch.to_ascii_lowercase();
        if lc.is_ascii_alphanumeric() {
            out.push(lc);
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

fn infer_country_from_location(location: Option<&str>) -> Option<String> {
    let loc = location?.trim();
    if loc.is_empty() {
        return None;
    }
    let parts: Vec<&str> = loc.split(',').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
    parts.last().map(|s| (*s).to_string())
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
        if n >= 1000.0 && (n % 1000.0).abs() < 1.0 {
            format!("{}k", (n / 1000.0).round() as i64)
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
