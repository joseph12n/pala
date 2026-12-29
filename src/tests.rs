use crate::countries::{
    canonical_country, extract_canonical_city, fold_text, infer_country_from_location,
    to_jobspy_country_slug,
};
use crate::db::Database;
use crate::models::{
    CreateBlockRuleRequest, JobFilter, UpdateJobRequest, UpdateSettingsRequest,
    UpsertProfileRequest,
};
use crate::slop::{classify_work_mode, detect_direct_ats, detect_language};
use serde_json::json;
use std::env;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_db(name: &str) -> (Database, std::path::PathBuf) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = env::temp_dir().join(format!("pala_unit_{}_{}.db", name, ts));
    let db = Database::new(path.clone()).unwrap();
    (db, path)
}

fn cleanup(path: &std::path::Path) {
    let _ = fs::remove_file(path);
    let _ = fs::remove_file(format!("{}-wal", path.display()));
    let _ = fs::remove_file(format!("{}-shm", path.display()));
}

#[test]
fn test_unicode_folding_and_country_normalization() {
    assert_eq!(fold_text("Diseño UX/UI Bogotá México España"), "diseno ux/ui bogota mexico espana");
    assert_eq!(canonical_country("Colombia").as_deref(), Some("Colombia"));
    assert_eq!(canonical_country("United States").as_deref(), Some("USA"));
    assert_eq!(canonical_country("España").as_deref(), Some("España"));
    assert_eq!(canonical_country("United Kingdom").as_deref(), Some("UK"));

    assert_eq!(
        infer_country_from_location(Some("Bogotá, D.C., Colombia"), true).as_deref(),
        Some("Colombia")
    );
    assert_eq!(
        infer_country_from_location(Some("Medellín, Antioquia"), true).as_deref(),
        Some("Colombia")
    );
    assert_eq!(
        infer_country_from_location(Some("Austin, TX"), true).as_deref(),
        Some("USA")
    );
    // Spanish province codes (MA, AL, CO, CA, VA) must NOT mis-classify as USA when inside Spain context
    assert_eq!(
        infer_country_from_location(Some("Málaga, MA"), false).as_deref(),
        None
    );
    assert_eq!(
        infer_country_from_location(Some("Madrid, España"), false).as_deref(),
        Some("España")
    );

    assert_eq!(to_jobspy_country_slug("Colombia"), Some("colombia"));
    assert_eq!(to_jobspy_country_slug("España"), Some("spain"));
    assert_eq!(to_jobspy_country_slug("México"), Some("mexico"));
    assert_eq!(to_jobspy_country_slug("Global"), None);
}

#[test]
fn test_work_mode_and_ats_detection() {
    assert_eq!(
        classify_work_mode("linkedin", Some(false), "Backend Java", Some("Bogotá, Colombia"), None).1,
        "no_especificado"
    );
    assert_eq!(
        classify_work_mode("indeed", Some(false), "Diseñador UX - Híbrido", Some("Madrid"), None).1,
        "hibrido"
    );
    assert_eq!(
        classify_work_mode("linkedin", Some(false), "Java Engineer - Onsite Tampa", Some("Tampa, FL"), None).1,
        "presencial"
    );
    assert_eq!(
        classify_work_mode("indeed", Some(true), "Product Designer", Some("Remote, Colombia"), None).1,
        "remoto"
    );
    assert_eq!(
        classify_work_mode("indeed", Some(false), "Frontend Developer", Some("Desde casa, Colombia"), None).1,
        "remoto"
    );

    assert_eq!(detect_direct_ats("https://grnh.se/y95zvhi54us").as_deref(), Some("Greenhouse"));
    assert_eq!(
        detect_direct_ats("https://workforcenow.adp.com/mascsr/job/1").as_deref(),
        Some("ADP")
    );
    assert_eq!(
        detect_direct_ats("https://company.applytojob.com/apply/123").as_deref(),
        Some("JazzHR")
    );
}

#[test]
fn test_correlated_filters_accents_and_manual_override() {
    let (db, path) = temp_db("correlations");
    let sample = vec![
        json!({
            "site": "indeed",
            "title": "Diseñador de Producto Senior",
            "company": "Nubank",
            "location": "Bogotá, Cundinamarca",
            "is_remote": true,
            "job_type": "fulltime",
            "min_amount": 4500,
            "max_amount": 6000,
            "currency": "USD",
            "interval": "monthly",
            "date_posted": "2026-12-28",
            "job_url": "https://co.indeed.com/viewjob?jk=1",
            "job_url_direct": "https://grnh.se/nubank123",
            "description": "Rol de diseño UX/UI en equipo de producto digital con trabajo remoto en Colombia y beneficios completos."
        }),
        json!({
            "site": "linkedin",
            "title": "Desarrollador Backend Rust",
            "company": "Rappi",
            "location": "Medellín, Antioquia",
            "is_remote": false,
            "job_type": "fulltime",
            "date_posted": "2026-12-28",
            "job_url": "https://www.linkedin.com/jobs/view/2",
            "description": "Esquema híbrido en Medellín trabajando con Rust y microservicios."
        }),
        json!({
            "site": "indeed",
            "title": "Staff Product Designer",
            "company": "Factorial",
            "location": "Barcelona, España",
            "is_remote": false,
            "job_type": "contract",
            "min_amount": 65000,
            "max_amount": 80000,
            "currency": "EUR",
            "interval": "yearly",
            "date_posted": "2026-12-27",
            "job_url": "https://es.indeed.com/viewjob?jk=3",
            "job_url_direct": "https://jobs.lever.co/factorial/3",
            "description": "100% presencial en Barcelona, diseño de sistemas y experiencia de usuario."
        }),
        json!({
            "site": "linkedin",
            "title": "Remote Rockstar Java Developer",
            "company": "BairesDev",
            "location": "Remote, USA",
            "is_remote": true,
            "date_posted": "2026-10-01",
            "job_url": "https://www.linkedin.com/jobs/view/4",
            "description": "Fast-paced dynamic environment rockstar developer ninja developer wear many hats synergy."
        }),
    ];

    let ing = db
        .ingest_values_with_country(&sample, "Multi Test", Some("mixed"), None, None, None)
        .unwrap();
    assert_eq!(ing.inserted, 4);
    assert_eq!(ing.quarantined, 1); // BairesDev auto-quarantined

    // 1. Accent-insensitive search: "diseno" must find "Diseñador de Producto Senior" AND "diseño de sistemas"
    let accent_res = db
        .list_jobs(&JobFilter {
            q: Some("diseno".to_string()),
            status: Some("nuevo".to_string()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(accent_res.total, 2);

    // 2. Multi-token accent-insensitive search: "diseno bogota" -> exact 1 match
    let multi_res = db
        .list_jobs(&JobFilter {
            q: Some("diseno bogota".to_string()),
            status: Some("nuevo".to_string()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(multi_res.total, 1);
    assert_eq!(multi_res.items[0].company, "Nubank");
    assert_eq!(multi_res.items[0].country.as_deref(), Some("Colombia"));
    assert_eq!(multi_res.items[0].work_mode, "remoto");
    assert_eq!(multi_res.items[0].direct_ats.as_deref(), Some("Greenhouse"));

    // 3. Country -> Location facet correlation: filtering by Colombia narrows locations to Bogotá & Medellín only
    let co_facets = db
        .get_facets(&JobFilter {
            status: Some("nuevo".to_string()),
            country: Some("colombia".to_string()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(co_facets.locations.len(), 2);
    assert!(co_facets.locations.iter().all(|l| !l.value.contains("Barcelona")));
    // Countries facet still shows both Colombia and España so user can switch
    assert_eq!(co_facets.countries.len(), 2);

    // 4. Work mode filter: hibrido -> Rappi
    let hybrid_res = db
        .list_jobs(&JobFilter {
            status: Some("nuevo".to_string()),
            work_mode: Some("hibrido".to_string()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(hybrid_res.total, 1);
    assert_eq!(hybrid_res.items[0].company, "Rappi");

    // 5. Manual override preservation across re-ingest
    let job_id = multi_res.items[0].id;
    db.update_job(
        job_id,
        &UpdateJobRequest {
            status: Some("guardado".to_string()),
            notes: Some("Revisar portafolio".to_string()),
        },
    )
    .unwrap();
    db.ingest_values_with_country(&sample[0..1], "Re-ingest", None, None, None, None)
        .unwrap();
    let after = db.get_job_detail(job_id).unwrap().unwrap();
    assert_eq!(after.summary.status, "guardado");
    assert_eq!(after.summary.seen_count, 2);

    // 6. Retroactive blocklist quarantine
    let (_rule, affected) = db
        .add_block_rule(&CreateBlockRuleRequest {
            kind: "company".to_string(),
            pattern: "Factorial".to_string(),
            reason: Some("Test".to_string()),
        })
        .unwrap();
    assert_eq!(affected, 1);

    cleanup(&path);
}

#[test]
fn test_canonical_cities_language_and_career_tables() {
    assert_eq!(
        extract_canonical_city(Some("Medellín, ANT, Colombia")).as_deref(),
        Some("Medellín")
    );
    assert_eq!(
        extract_canonical_city(Some("Medellin, Antioquia, Colombia")).as_deref(),
        Some("Medellín")
    );
    assert_eq!(
        extract_canonical_city(Some("Bogota, D.C., Capital District, Colombia")).as_deref(),
        Some("Bogotá")
    );
    assert_eq!(extract_canonical_city(Some("Desde casa, Colombia")), None);
    assert_eq!(extract_canonical_city(Some("Remote, USA")), None);

    assert_eq!(
        detect_language("Senior Cloud Engineer", Some("We are looking for an engineer with strong AWS experience and team skills.")),
        "en"
    );
    assert_eq!(
        detect_language("Diseñador UX Senior", Some("Buscamos un profesional con experiencia en diseño de producto para nuestro equipo remoto.")),
        "es"
    );

    let (db, path) = temp_db("career");
    let settings = db
        .update_settings(&UpdateSettingsRequest {
            gemini_api_key: Some("dummy-local-key-000000".to_string()),
            clear_api_key: None,
            gemini_model: Some("gemini-3.5-flash-lite".to_string()),
            auto_translate: Some(true),
            home_country: Some("colombia".to_string()),
        })
        .unwrap();
    assert!(settings.has_api_key);
    assert_eq!(settings.gemini_model, "gemini-3.5-flash-lite");
    assert_eq!(settings.home_country, "colombia");
    assert!(settings.auto_translate);

    let p = db
        .create_profile(&UpsertProfileRequest {
            name: "Arquitecto Cloud & Agentes".to_string(),
            tagline: Some("AWS, Rust y automatización".to_string()),
            summary: Some("Diseño de sistemas distribuidos".to_string()),
            target_roles: Some(vec!["Solutions Architect".to_string()]),
            search_queries: Some(vec!["aws architect".to_string(), "ai agents".to_string()]),
            preferred_country: Some("colombia".to_string()),
            preferred_city: Some("Medellín".to_string()),
            preferred_work_mode: Some("remoto".to_string()),
            core_skills: Some(vec!["AWS".to_string(), "Rust".to_string()]),
            paradigms: Some(vec!["Event-driven architecture".to_string()]),
            is_primary: Some(true),
        })
        .unwrap();
    assert_eq!(p.preferred_city, "Medellín");
    assert!(p.is_primary);
    assert_eq!(db.list_profiles().unwrap().len(), 1);

    // Verify city filter unifies messy Medellín variants
    let city_jobs = vec![
        json!({
            "site": "indeed",
            "title": "Arquitecto AWS",
            "company": "Pragma",
            "location": "Medellín, ANT, Colombia",
            "job_url": "https://co.indeed.com/viewjob?jk=m1",
            "description": "Arquitectura cloud en Medellín con AWS y contenedores."
        }),
        json!({
            "site": "linkedin",
            "title": "Product Designer",
            "company": "Bold",
            "location": "Bogotá, CUN, Colombia",
            "job_url": "https://www.linkedin.com/jobs/view/m2",
            "description": "Diseño de producto en Bogotá."
        }),
    ];
    db.ingest_values_with_country(&city_jobs, "Test CO", Some("cloud"), Some("Colombia"), Some("colombia"), None)
        .unwrap();
    let med = db
        .list_jobs(&JobFilter {
            status: Some("all".to_string()),
            country: Some("colombia".to_string()),
            city: Some("Medellin".to_string()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(med.total, 1);
    assert_eq!(med.items[0].city.as_deref(), Some("Medellín"));

    let facets = db
        .get_facets(&JobFilter {
            status: Some("all".to_string()),
            country: Some("colombia".to_string()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(facets.cities.len(), 2);

    cleanup(&path);
}

#[test]
fn test_cors_local_origin_validation() {
    use crate::web::is_allowed_local_origin;

    assert!(is_allowed_local_origin("http://localhost"));
    assert!(is_allowed_local_origin("http://localhost:5173"));
    assert!(is_allowed_local_origin("http://127.0.0.1"));
    assert!(is_allowed_local_origin("http://127.0.0.1:8765"));
    assert!(is_allowed_local_origin("http://[::1]:8765"));

    assert!(!is_allowed_local_origin("http://localhost.evil.com"));
    assert!(!is_allowed_local_origin("http://127.0.0.1.evil.com"));
    assert!(!is_allowed_local_origin("https://localhost:8765"));
    assert!(!is_allowed_local_origin("http://user@localhost:8765"));
    assert!(!is_allowed_local_origin("http://127.0.0.1:8765/api"));
    assert!(!is_allowed_local_origin("https://evil.example"));
    assert!(!is_allowed_local_origin("not-a-url"));
}
