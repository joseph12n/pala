use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CountryInfo {
    pub slug: &'static str,
    pub label: &'static str,
    pub region: &'static str,
}

/// All 62 countries supported natively by JobSpy (`jobspy.model.Country`).
pub const JOBSPY_COUNTRIES: &[CountryInfo] = &[
    // Latinoamérica
    CountryInfo { slug: "argentina", label: "Argentina", region: "Latinoamérica" },
    CountryInfo { slug: "brazil", label: "Brasil", region: "Latinoamérica" },
    CountryInfo { slug: "chile", label: "Chile", region: "Latinoamérica" },
    CountryInfo { slug: "colombia", label: "Colombia", region: "Latinoamérica" },
    CountryInfo { slug: "costa rica", label: "Costa Rica", region: "Latinoamérica" },
    CountryInfo { slug: "ecuador", label: "Ecuador", region: "Latinoamérica" },
    CountryInfo { slug: "mexico", label: "México", region: "Latinoamérica" },
    CountryInfo { slug: "panama", label: "Panamá", region: "Latinoamérica" },
    CountryInfo { slug: "peru", label: "Perú", region: "Latinoamérica" },
    CountryInfo { slug: "uruguay", label: "Uruguay", region: "Latinoamérica" },
    CountryInfo { slug: "venezuela", label: "Venezuela", region: "Latinoamérica" },
    // Norteamérica
    CountryInfo { slug: "canada", label: "Canadá", region: "Norteamérica" },
    CountryInfo { slug: "usa", label: "Estados Unidos (USA)", region: "Norteamérica" },
    // Europa
    CountryInfo { slug: "germany", label: "Alemania", region: "Europa" },
    CountryInfo { slug: "austria", label: "Austria", region: "Europa" },
    CountryInfo { slug: "belgium", label: "Bélgica", region: "Europa" },
    CountryInfo { slug: "denmark", label: "Dinamarca", region: "Europa" },
    CountryInfo { slug: "spain", label: "España", region: "Europa" },
    CountryInfo { slug: "finland", label: "Finlandia", region: "Europa" },
    CountryInfo { slug: "france", label: "Francia", region: "Europa" },
    CountryInfo { slug: "greece", label: "Grecia", region: "Europa" },
    CountryInfo { slug: "hungary", label: "Hungría", region: "Europa" },
    CountryInfo { slug: "ireland", label: "Irlanda", region: "Europa" },
    CountryInfo { slug: "italy", label: "Italia", region: "Europa" },
    CountryInfo { slug: "luxembourg", label: "Luxemburgo", region: "Europa" },
    CountryInfo { slug: "norway", label: "Noruega", region: "Europa" },
    CountryInfo { slug: "netherlands", label: "Países Bajos", region: "Europa" },
    CountryInfo { slug: "poland", label: "Polonia", region: "Europa" },
    CountryInfo { slug: "portugal", label: "Portugal", region: "Europa" },
    CountryInfo { slug: "uk", label: "Reino Unido (UK)", region: "Europa" },
    CountryInfo { slug: "czech republic", label: "República Checa", region: "Europa" },
    CountryInfo { slug: "romania", label: "Rumanía", region: "Europa" },
    CountryInfo { slug: "sweden", label: "Suecia", region: "Europa" },
    CountryInfo { slug: "switzerland", label: "Suiza", region: "Europa" },
    CountryInfo { slug: "türkiye", label: "Turquía", region: "Europa" },
    CountryInfo { slug: "ukraine", label: "Ucrania", region: "Europa" },
    // Asia-Pacífico
    CountryInfo { slug: "australia", label: "Australia", region: "Asia-Pacífico" },
    CountryInfo { slug: "china", label: "China", region: "Asia-Pacífico" },
    CountryInfo { slug: "south korea", label: "Corea del Sur", region: "Asia-Pacífico" },
    CountryInfo { slug: "philippines", label: "Filipinas", region: "Asia-Pacífico" },
    CountryInfo { slug: "hong kong", label: "Hong Kong", region: "Asia-Pacífico" },
    CountryInfo { slug: "india", label: "India", region: "Asia-Pacífico" },
    CountryInfo { slug: "indonesia", label: "Indonesia", region: "Asia-Pacífico" },
    CountryInfo { slug: "japan", label: "Japón", region: "Asia-Pacífico" },
    CountryInfo { slug: "malaysia", label: "Malasia", region: "Asia-Pacífico" },
    CountryInfo { slug: "new zealand", label: "Nueva Zelanda", region: "Asia-Pacífico" },
    CountryInfo { slug: "pakistan", label: "Pakistán", region: "Asia-Pacífico" },
    CountryInfo { slug: "singapore", label: "Singapur", region: "Asia-Pacífico" },
    CountryInfo { slug: "thailand", label: "Tailandia", region: "Asia-Pacífico" },
    CountryInfo { slug: "taiwan", label: "Taiwán", region: "Asia-Pacífico" },
    CountryInfo { slug: "vietnam", label: "Vietnam", region: "Asia-Pacífico" },
    // Medio Oriente y África
    CountryInfo { slug: "saudi arabia", label: "Arabia Saudita", region: "Medio Oriente y África" },
    CountryInfo { slug: "bahrain", label: "Baréin", region: "Medio Oriente y África" },
    CountryInfo { slug: "egypt", label: "Egipto", region: "Medio Oriente y África" },
    CountryInfo { slug: "united arab emirates", label: "Emiratos Árabes Unidos", region: "Medio Oriente y África" },
    CountryInfo { slug: "israel", label: "Israel", region: "Medio Oriente y África" },
    CountryInfo { slug: "kuwait", label: "Kuwait", region: "Medio Oriente y África" },
    CountryInfo { slug: "morocco", label: "Marruecos", region: "Medio Oriente y África" },
    CountryInfo { slug: "nigeria", label: "Nigeria", region: "Medio Oriente y África" },
    CountryInfo { slug: "oman", label: "Omán", region: "Medio Oriente y África" },
    CountryInfo { slug: "qatar", label: "Catar", region: "Medio Oriente y África" },
    CountryInfo { slug: "south africa", label: "Sudáfrica", region: "Medio Oriente y África" },
];

/// Strip Latin diacritics and lowercase for exact accent-insensitive matching.
pub fn fold_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        for lc in ch.to_lowercase() {
            let mapped = match lc {
                'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
                'é' | 'è' | 'ë' | 'ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
                'ú' | 'ù' | 'ü' | 'û' => 'u',
                'ñ' => 'n',
                'ç' => 'c',
                'ý' | 'ÿ' => 'y',
                other => other,
            };
            out.push(mapped);
        }
    }
    out
}

/// Maps any raw country string, ISO code, or Spanish/English alias to a canonical display country name.
pub fn canonical_country(raw: &str) -> Option<String> {
    let norm = fold_text(raw)
        .replace(['.', '(', ')'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if norm.is_empty() {
        return None;
    }

    let mapped = match norm.as_str() {
        "us" | "usa" | "u s" | "u s a" | "united states" | "united states of america"
        | "estados unidos" | "eeuu" => "USA",
        "uk" | "gb" | "great britain" | "united kingdom" | "reino unido" | "england"
        | "scotland" | "wales" => "UK",
        "co" | "col" | "colombia" => "Colombia",
        "mx" | "mex" | "mexico" | "cdmx" => "México",
        "es" | "esp" | "spain" | "espana" => "España",
        "ar" | "arg" | "argentina" => "Argentina",
        "cl" | "chl" | "chile" => "Chile",
        "pe" | "per" | "peru" => "Perú",
        "br" | "bra" | "brazil" | "brasil" => "Brasil",
        "ec" | "ecu" | "ecuador" => "Ecuador",
        "uy" | "ury" | "uruguay" => "Uruguay",
        "cr" | "cri" | "costa rica" => "Costa Rica",
        "pa" | "pan" | "panama" => "Panamá",
        "ve" | "ven" | "venezuela" => "Venezuela",
        "ca" | "can" | "canada" => "Canadá",
        "de" | "deu" | "germany" | "alemania" | "deutschland" => "Alemania",
        "fr" | "fra" | "france" | "francia" => "Francia",
        "it" | "ita" | "italy" | "italia" => "Italia",
        "pt" | "prt" | "portugal" => "Portugal",
        "nl" | "nld" | "netherlands" | "paises bajos" | "holanda" => "Países Bajos",
        "be" | "bel" | "belgium" | "belgica" => "Bélgica",
        "ch" | "che" | "switzerland" | "suiza" => "Suiza",
        "at" | "aut" | "austria" => "Austria",
        "ie" | "irl" | "ireland" | "irlanda" => "Irlanda",
        "pl" | "pol" | "poland" | "polonia" => "Polonia",
        "se" | "swe" | "sweden" | "suecia" => "Suecia",
        "no" | "nor" | "norway" | "noruega" => "Noruega",
        "dk" | "dnk" | "denmark" | "dinamarca" => "Dinamarca",
        "fi" | "fin" | "finland" | "finlandia" => "Finlandia",
        "cz" | "cze" | "czech republic" | "czechia" | "republica checa" => "República Checa",
        "ro" | "rou" | "romania" | "rumania" => "Rumanía",
        "gr" | "grc" | "greece" | "grecia" => "Grecia",
        "hu" | "hun" | "hungary" | "hungria" => "Hungría",
        "lu" | "lux" | "luxembourg" | "luxemburgo" => "Luxemburgo",
        "tr" | "tur" | "turkey" | "turkiye" | "turquia" => "Turquía",
        "ua" | "ukr" | "ukraine" | "ucrania" => "Ucrania",
        "au" | "aus" | "australia" => "Australia",
        "nz" | "nzl" | "new zealand" | "nueva zelanda" => "Nueva Zelanda",
        "in" | "ind" | "india" => "India",
        "jp" | "jpn" | "japan" | "japon" => "Japón",
        "cn" | "chn" | "china" => "China",
        "kr" | "kor" | "south korea" | "corea del sur" => "Corea del Sur",
        "sg" | "sgp" | "singapore" | "singapur" => "Singapur",
        "hk" | "hkg" | "hong kong" => "Hong Kong",
        "tw" | "twn" | "taiwan" => "Taiwán",
        "ph" | "phl" | "philippines" | "filipinas" => "Filipinas",
        "id" | "idn" | "indonesia" => "Indonesia",
        "my" | "mys" | "malaysia" | "malasia" => "Malasia",
        "th" | "tha" | "thailand" | "tailandia" => "Tailandia",
        "vn" | "vnm" | "vietnam" => "Vietnam",
        "pk" | "pak" | "pakistan" => "Pakistán",
        "ae" | "uae" | "united arab emirates" | "emiratos arabes unidos" => "Emiratos Árabes Unidos",
        "sa" | "sau" | "saudi arabia" | "arabia saudita" => "Arabia Saudita",
        "il" | "isr" | "israel" => "Israel",
        "eg" | "egy" | "egypt" | "egipto" => "Egipto",
        "za" | "zaf" | "south africa" | "sudafrica" => "Sudáfrica",
        "ma" | "mar" | "morocco" | "marruecos" => "Marruecos",
        "ng" | "nga" | "nigeria" => "Nigeria",
        "qa" | "qat" | "qatar" | "catar" => "Catar",
        "kw" | "kwt" | "kuwait" => "Kuwait",
        "bh" | "bhr" | "bahrain" | "barein" => "Baréin",
        "om" | "omn" | "oman" => "Omán",
        _ => return None,
    };

    Some(mapped.to_string())
}

/// Converts a user/canonical country input to the exact JobSpy `country_indeed` slug.
pub fn to_jobspy_country_slug(raw: &str) -> Option<&'static str> {
    let norm = fold_text(raw).trim().to_string();
    if norm.is_empty() || norm == "global" || norm == "all" || norm == "worldwide" {
        return None;
    }

    for info in JOBSPY_COUNTRIES {
        if fold_text(info.slug) == norm || fold_text(info.label) == norm {
            return Some(info.slug);
        }
    }

    let canon = canonical_country(raw)?;
    let canon_fold = fold_text(&canon);
    for info in JOBSPY_COUNTRIES {
        if fold_text(info.label) == canon_fold
            || fold_text(info.slug) == canon_fold
            || (canon == "USA" && info.slug == "usa")
            || (canon == "UK" && info.slug == "uk")
        {
            return Some(info.slug);
        }
    }
    None
}

/// Returns the clean English country name for LinkedIn geo-resolution from a JobSpy slug.
pub fn english_country_for_slug(slug: &str) -> String {
    match slug {
        "usa" => "United States".to_string(),
        "uk" => "United Kingdom".to_string(),
        "türkiye" => "Turkey".to_string(),
        other => other
            .split_whitespace()
            .map(|w| {
                let mut chs = w.chars();
                match chs.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), chs.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Infer canonical country from a location string like "Bogotá, D.C., Colombia" or "Austin, TX, USA".
/// Only uses ambiguous 2-letter US state codes when `allow_us_state_codes` is true (i.e. not inside another country search).
pub fn infer_country_from_location(location: Option<&str>, allow_us_state_codes: bool) -> Option<String> {
    let loc = location?.trim();
    if loc.is_empty() {
        return None;
    }
    // Check comma-separated segments from right to left (explicit country name is usually last)
    let parts: Vec<&str> = loc
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    for part in parts.iter().rev() {
        // Ignore 2-letter abbreviations when we already know another country context (e.g., Spain's CO/CA/MA/AL/VA provinces)
        if !allow_us_state_codes && part.chars().count() <= 2 {
            continue;
        }
        if let Some(c) = canonical_country(part) {
            return Some(c);
        }
    }
    // Well-known US 2-letter state codes when location is "Austin, TX" or "NJ"
    if allow_us_state_codes {
        if let Some(last) = parts.last() {
            let up = last.trim().to_ascii_uppercase();
            if US_STATE_CODES.contains(&up.as_str()) {
                return Some("USA".to_string());
            }
        }
    }
    // Check major Colombian / LatAm / Spanish cities when country suffix is omitted by Indeed
    let folded = fold_text(loc);
    if folded.contains("bogota")
        || folded.contains("medellin")
        || folded.contains("cali,")
        || folded.contains("barranquilla")
        || folded.contains("bucaramanga")
        || folded.contains("cartagena")
        || folded.contains("cundinamarca")
        || folded.contains("antioquia")
    {
        return Some("Colombia".to_string());
    }
    if folded.contains("ciudad de mexico")
        || folded.contains("cdmx")
        || folded.contains("guadalajara")
        || folded.contains("monterrey")
        || folded.contains("queretaro")
    {
        return Some("México".to_string());
    }
    if folded.contains("madrid")
        || folded.contains("barcelona")
        || folded.contains("valencia, espana")
        || folded.contains("sevilla")
        || folded.contains("bilbao")
    {
        return Some("España".to_string());
    }
    if folded.contains("buenos aires") || folded.contains("cordoba, argentina") {
        return Some("Argentina".to_string());
    }
    None
}

const US_STATE_CODES: &[&str] = &[
    "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "DC", "FL", "GA", "HI", "ID", "IL", "IN",
    "IA", "KS", "KY", "LA", "ME", "MD", "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV", "NH",
    "NJ", "NM", "NY", "NC", "ND", "OH", "OK", "OR", "PA", "RI", "SC", "SD", "TN", "TX", "UT",
    "VT", "VA", "WA", "WV", "WI", "WY",
];

/// Returns major representative cities for a JobSpy country slug so users anywhere in the world
/// get instant city suggestions even before scraping (never US-centric).
pub fn major_cities_for_country(slug: &str) -> &'static [&'static str] {
    match slug {
        "colombia" => &["Bogotá", "Medellín", "Cali", "Barranquilla", "Cartagena", "Bucaramanga", "Pereira", "Manizales", "Envigado"],
        "peru" => &["Lima", "Arequipa", "Trujillo", "Cusco", "Piura"],
        "mexico" => &["Ciudad de México", "Guadalajara", "Monterrey", "Querétaro", "Puebla", "Tijuana", "Mérida"],
        "argentina" => &["Buenos Aires", "Córdoba", "Rosario", "Mendoza", "La Plata"],
        "chile" => &["Santiago", "Valparaíso", "Concepción", "Viña del Mar", "Antofagasta"],
        "brazil" => &["São Paulo", "Río de Janeiro", "Belo Horizonte", "Curitiba", "Porto Alegre", "Florianópolis", "Brasília"],
        "ecuador" => &["Quito", "Guayaquil", "Cuenca"],
        "uruguay" => &["Montevideo", "Punta del Este"],
        "costa rica" => &["San José", "Heredia", "Alajuela"],
        "panama" => &["Ciudad de Panamá", "David"],
        "venezuela" => &["Caracas", "Valencia", "Maracaibo"],
        "spain" => &["Madrid", "Barcelona", "Valencia", "Sevilla", "Málaga", "Bilbao", "Zaragoza"],
        "uk" => &["London", "Manchester", "Edinburgh", "Bristol", "Birmingham", "Leeds"],
        "germany" => &["Berlín", "Múnich", "Hamburgo", "Frankfurt", "Colonia"],
        "france" => &["París", "Lyon", "Toulouse", "Marsella", "Burdeos"],
        "portugal" => &["Lisboa", "Oporto", "Braga"],
        "italy" => &["Milán", "Roma", "Turín", "Bolonia"],
        "netherlands" => &["Ámsterdam", "Róterdam", "Utrecht", "Eindhoven"],
        "ireland" => &["Dublin", "Cork", "Galway"],
        "switzerland" => &["Zúrich", "Ginebra", "Basilea"],
        "poland" => &["Varsovia", "Cracovia", "Breslavia"],
        "sweden" => &["Estocolmo", "Gotemburgo", "Malmö"],
        "australia" => &["Sydney", "Melbourne", "Brisbane", "Perth", "Adelaide"],
        "new zealand" => &["Auckland", "Wellington", "Christchurch"],
        "canada" => &["Toronto", "Vancouver", "Montreal", "Calgary", "Ottawa"],
        "usa" => &["New York", "San Francisco", "Austin", "Seattle", "Miami", "Chicago", "Boston", "Denver"],
        "india" => &["Bengaluru", "Mumbai", "Hyderabad", "Pune", "Delhi"],
        "singapore" => &["Singapore"],
        "japan" => &["Tokyo", "Osaka", "Fukuoka"],
        "united arab emirates" => &["Dubai", "Abu Dhabi"],
        _ => &[],
    }
}

pub fn countries_with_cities() -> Vec<serde_json::Value> {
    JOBSPY_COUNTRIES
        .iter()
        .map(|c| {
            serde_json::json!({
                "slug": c.slug,
                "label": c.label,
                "region": c.region,
                "cities": major_cities_for_country(c.slug)
            })
        })
        .collect()
}

/// Extract a clean canonical city name from raw portal location strings.
/// Examples:
/// - "Medellín, ANT, Colombia" -> Some("Medellín")
/// - "Medellin, Antioquia, Colombia" -> Some("Medellín")
/// - "Bogota, D.C., Capital District, Colombia" -> Some("Bogotá")
/// - "Bogotá D.C. Metropolitan Area" -> Some("Bogotá")
/// - "Madrid, Community of Madrid, Spain" -> Some("Madrid")
/// - "Remote, USA" / "Desde casa, Colombia" -> None (modality, not a city)
pub fn extract_canonical_city(location: Option<&str>) -> Option<String> {
    let raw = location?.trim();
    if raw.is_empty() {
        return None;
    }

    let first = raw.split(',').next()?.trim();
    if first.is_empty() {
        return None;
    }

    // Strip common trailing descriptors like "Metropolitan Area", "Area", "D.C."
    let cleaned = first
        .replace("Metropolitan Area", "")
        .replace("metropolitan area", "")
        .replace("Greater ", "")
        .replace("Área metropolitana de ", "")
        .replace("Area metropolitana de ", "")
        .replace(" D.C.", "")
        .replace(" d.c.", "")
        .trim()
        .trim_end_matches('.')
        .trim()
        .to_string();

    if cleaned.is_empty() || cleaned.chars().count() <= 2 {
        return None;
    }

    let folded = fold_text(&cleaned);

    // Exclude non-city modality or country-only strings
    if matches!(
        folded.as_str(),
        "remote"
            | "remoto"
            | "desde casa"
            | "en casa"
            | "home office"
            | "teletrabajo"
            | "anywhere"
            | "worldwide"
            | "global"
            | "hybrid"
            | "hibrido"
            | "onsite"
            | "presencial"
    ) || canonical_country(&cleaned).is_some()
    {
        return None;
    }

    // Canonical display names for frequently misspelled / unaccented cities
    let canon = match folded.as_str() {
        "bogota" | "santa fe de bogota" | "bogota dc" => "Bogotá",
        "medellin" => "Medellín",
        "cali" | "santiago de cali" => "Cali",
        "barranquilla" => "Barranquilla",
        "cartagena" | "cartagena de indias" => "Cartagena",
        "bucaramanga" => "Bucaramanga",
        "pereira" => "Pereira",
        "manizales" => "Manizales",
        "ciudad de mexico" | "cdmx" | "mexico city" | "distrito federal" => "Ciudad de México",
        "guadalajara" => "Guadalajara",
        "monterrey" => "Monterrey",
        "queretaro" => "Querétaro",
        "madrid" => "Madrid",
        "barcelona" => "Barcelona",
        "valencia" => "Valencia",
        "sevilla" | "seville" => "Sevilla",
        "malaga" => "Málaga",
        "bilbao" => "Bilbao",
        "buenos aires" | "caba" => "Buenos Aires",
        "cordoba" => "Córdoba",
        "santiago" | "santiago de chile" => "Santiago",
        "lima" => "Lima",
        "quito" => "Quito",
        "guayaquil" => "Guayaquil",
        "montevideo" => "Montevideo",
        "san jose" => "San José",
        "panama" | "ciudad de panama" | "panama city" => "Ciudad de Panamá",
        "sao paulo" => "São Paulo",
        "rio de janeiro" => "Río de Janeiro",
        "london" | "londres" => "London",
        "new york" | "new york city" | "nyc" => "New York",
        "san francisco" => "San Francisco",
        "austin" => "Austin",
        "seattle" => "Seattle",
        "miami" => "Miami",
        "toronto" => "Toronto",
        "berlin" => "Berlín",
        "munich" | "munchen" => "Múnich",
        "paris" => "París",
        "lisbon" | "lisboa" => "Lisboa",
        "amsterdam" => "Ámsterdam",
        _ => return Some(cleaned),
    };

    Some(canon.to_string())
}
