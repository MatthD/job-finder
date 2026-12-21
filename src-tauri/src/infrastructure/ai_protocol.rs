use crate::domain::entities::{GeoScope, JobOffer, UserCriteria};
use chrono::Utc;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedAiJob {
    pub id: String,
    pub score: Option<u8>,
    pub geo_scope: Option<GeoScope>,
    pub summary: Vec<String>,
    pub company_info: String,
    pub pitch: String,
    pub missing_points: Vec<String>,
    pub cover_letter: String,
}

#[derive(Debug, Clone)]
pub struct BatchSeparators {
    pub token: String,
    pub job_prefix: String,
    pub score: String,
    pub geo: String,
    pub summary: String,
    pub company: String,
    pub convergence: String,
    pub missing: String,
    pub cover: String,
}

impl BatchSeparators {
    pub fn generate() -> Self {
        let short = Uuid::new_v4().simple().to_string();
        let token = format!("{}_{}", Utc::now().timestamp_millis(), &short[..6]);
        Self::from_token(&token)
    }

    pub fn from_token(token: &str) -> Self {
        Self {
            token: token.to_string(),
            job_prefix: format!("<<JOB::{token}::"),
            score: format!("<<SCORE::{token}>>"),
            geo: format!("<<GEO::{token}>>"),
            summary: format!("<<SUMMARY::{token}>>"),
            company: format!("<<COMPANY::{token}>>"),
            convergence: format!("<<CONVERGENCE::{token}>>"),
            missing: format!("<<MISSING::{token}>>"),
            cover: format!("<<COVER::{token}>>"),
        }
    }

    pub fn job_header(&self, job_id: &str) -> String {
        format!("<<JOB::{}::{}>>", self.token, job_id)
    }
}

fn resolve_language_label(raw: &str) -> (&'static str, &'static str) {
    match raw.trim().to_lowercase().replace('_', "-").as_str() {
        "fr" => ("fr", "French (Français)"),
        "en" => ("en", "English"),
        "it" => ("it", "Italian (Italiano)"),
        "de" => ("de", "German (Deutsch)"),
        "de-at" => ("de-AT", "Austrian German (Österreichisches Deutsch)"),
        "pl" => ("pl", "Polish (Polski)"),
        "pt" => ("pt", "Portuguese (Português)"),
        "es" => ("es", "Spanish (Español)"),
        "nl" => ("nl", "Dutch (Nederlands)"),
        "zh" => ("zh", "Simplified Chinese (简体中文)"),
        "ja" => ("ja", "Japanese (日本語)"),
        "ar" => ("ar", "Arabic (العربية)"),
        _ => ("en", "English"),
    }
}

/// Build a single AI prompt containing:
/// 1) Candidate profile (criteria + CV / LinkedIn plain text)
/// 2) Up to 10 jobs separated by unique timestamp+ID markers
/// 3) Sub-separators for Score, Summary (+fit +hiring process), Convergence/Pitch, Missing, Cover Letter.
pub fn build_batch_prompt(jobs: &[JobOffer], criteria: &UserCriteria, sep: &BatchSeparators) -> String {
    let (lang, lang_name) = resolve_language_label(&criteria.preferred_language);

    let profile_text = criteria.build_profile_text();
    let profile_section = if profile_text.is_empty() {
        "Aucun CV ou profil LinkedIn fourni.".to_string()
    } else {
        profile_text
    };

    let per_job_limit = if jobs.len() == 1 { 8000 } else { 2500 };

    let jobs_block: Vec<String> = jobs
        .iter()
        .take(10)
        .map(|j| {
            let plain = strip_html_for_prompt(&j.description);
            let desc: String = plain.chars().take(per_job_limit).collect();
            format!(
                "{}\nTitre: {}\nEntreprise: {}\nContrat: {:?}\nRemote: {:?}\nLieu: {} {}\nSalaire: {}\nDescription: {}",
                sep.job_header(&j.id),
                j.title,
                j.company_name,
                j.contract_type,
                j.remote_policy,
                j.city.as_deref().unwrap_or(""),
                j.country.as_deref().unwrap_or(""),
                j.salary_display.as_deref().unwrap_or("Non communiqué"),
                desc
            )
        })
        .collect();

    let first_id = jobs.first().map(|j| j.id.as_str()).unwrap_or("JOB_ID");

    format!(
        "Tu es un coach carrière et expert recrutement tech.\n\
        LANGUE OBLIGATOIRE : Rédige ABSOLUMENT toute ta réponse en **{lang_name}** (code ISO `{lang}`), même si les offres sont dans une autre langue.\n\n\
        === PROFIL CANDIDAT ===\n\
        Métier visé: {title}\n\
        Mots-clés: {keywords}\n\
        Contrat souhaité: {contract:?} | Remote: {remote:?} (any={any_remote}) | Zone: {geo:?} | Ville: {city}\n\
        Fourchette CDI: {sal_min:?} - {sal_max:?} EUR | TJM Freelance: {tjm_min:?} - {tjm_max:?} EUR/j\n\
        {profile}\n\n\
        === INSTRUCTIONS DE FORMAT STRICT ===\n\
        Chaque bloc ci-dessous doit obligatoirement être rempli de manière concise (quelques éléments clairs et utiles), SAUF la lettre de motivation qui doit faire au moins 20 lignes.\n\
        Pour CHAQUE offre ci-dessous, renvoie exactement cette structure avec les séparateurs fournis (ne change aucun caractère des marqueurs) :\n\
        {sample_header}\n\
        {s_score}\n\
        Un nombre entier entre 0 et 100 calculé OBLIGATOIREMENT selon cette pondération : 30% Zone géographique & politique Remote (très important si Full Remote souhaité), 30% Salaire / TJM, 40% Matching profil / expérience / stack / contrat.\n\
        {s_geo}\n\
        EXACTEMENT un seul mot parmi : france, germany, luxembourg, united_kingdom, switzerland, europe, us, asia, world (la grande zone géographique couverte par l'offre).\n\
        {s_summary}\n\
        [Langue obligatoire : {lang} | Format bien indenté] Concis : 3 à 5 puces commençant par '- ' incluant : points essentiels du poste, en quoi cette offre correspond au candidat, et un résumé du process de recrutement (s'il est mentionné, sinon préciser qu'il n'est pas détaillé).\n\
        {s_company}\n\
        [Langue obligatoire : {lang} | ULTRA CONCIS : 8 lignes maximum, 10 à 12 mots max par ligne, aucun paragraphe]\n\
        Privilégie le site officiel et Pappers/Societe.com :\n\
        - 📅 **Création** : année (source)\n\
        - 📍 **Siège** : ville/adresse courte\n\
        - 🏢 **Métier** : 1 phrase courte (besoin résolu)\n\
        - 💼 **Modèle** : 3 à 6 mots\n\
        - 👥 **Effectif** : nombre approx.\n\
        - 📝 **Blog** : 1 sujet ou *Non trouvé*\n\
        - 📰 **Actu** : 1 fait court ou *Non trouvé*\n\
        - ⚔️ **Concurrents** : 2-3 noms\n\
        IMPORTANT : garde ce bloc très court pour NE JAMAIS couper {s_conv}, {s_missing} ni {s_cover}.\n\
        {s_conv}\n\
        [Langue obligatoire : {lang} | Format structuré et bien indenté avec retours à la ligne]\n\
        Concis (quelques puces claires). Structure obligatoirement en deux blocs avec puces '- ' :\n\
        Points de convergence :\n\
        - ...\n\
        Comment orienter la discussion :\n\
        - ...\n\
        {s_missing}\n\
        [Langue obligatoire : {lang} | Format bien indenté] Concis : 2 à 4 puces commençant par '- ' listant les éléments à prendre en considération avant de postuler ou d'accepter (écarts de compétences, prérequis manquants, infos absentes comme salaire/remote/process, points d'attention ou questions à vérifier).\n\
        {s_cover}\n\
        [Langue obligatoire : {lang} | Format bien indenté] Lettre de motivation personnalisée COMPLÈTE d'au moins 20 lignes (objet, formule d'appel, 3 à 4 paragraphes détaillés et aérés avec sauts de ligne, accroche entreprise, réalisations concrètes liées au CV, valeur ajoutée, conclusion et signature).\n\n\
        === OFFRES À ANALYSER ===\n\
        {jobs}",
        lang = lang,
        title = criteria.job_title,
        keywords = criteria.keywords.join(", "),
        contract = criteria.contract_type,
        remote = criteria.remote_preference,
        any_remote = criteria.any_remote,
        geo = criteria.geo_scope,
        city = criteria.city,
        sal_min = criteria.salary_min,
        sal_max = criteria.salary_max,
        tjm_min = criteria.tjm_min,
        tjm_max = criteria.tjm_max,
        profile = profile_section,
        sample_header = sep.job_header(first_id),
        s_score = sep.score,
        s_geo = sep.geo,
        s_summary = sep.summary,
        s_company = sep.company,
        s_conv = sep.convergence,
        s_missing = sep.missing,
        s_cover = sep.cover,
        jobs = jobs_block.join("\n\n")
    )
}

/// Parse the AI response by splitting on unique `<<JOB::{token}::` blocks and sub-separators.
pub fn parse_batch_response(raw: &str, sep: &BatchSeparators) -> Vec<ParsedAiJob> {
    let mut results = Vec::new();

    for chunk in raw.split(&sep.job_prefix).skip(1) {
        let Some(end_id) = chunk.find(">>") else {
            continue;
        };
        let id = chunk[..end_id].trim().to_string();
        if id.is_empty() {
            continue;
        }
        let body = &chunk[end_id + 2..];

        let score_txt = extract_section(body, &sep.score, &[&sep.geo, &sep.summary, &sep.company, &sep.convergence, &sep.missing, &sep.cover]);
        let geo_txt = extract_section(body, &sep.geo, &[&sep.summary, &sep.company, &sep.convergence, &sep.missing, &sep.cover]);
        let summary_txt = extract_section(body, &sep.summary, &[&sep.company, &sep.convergence, &sep.missing, &sep.cover]);
        let company_txt = extract_section(body, &sep.company, &[&sep.convergence, &sep.missing, &sep.cover]);
        let conv_txt = extract_section(body, &sep.convergence, &[&sep.missing, &sep.cover]);
        let missing_txt = extract_section(body, &sep.missing, &[&sep.cover]);
        let cover_txt = extract_section(body, &sep.cover, &[]);

        let parsed = ParsedAiJob {
            id,
            score: parse_score(&score_txt),
            geo_scope: parse_geo_scope(&geo_txt),
            summary: parse_bullets(&summary_txt),
            company_info: company_txt.trim().to_string(),
            pitch: conv_txt.trim().to_string(),
            missing_points: parse_bullets(&missing_txt),
            cover_letter: cover_txt.trim().to_string(),
        };
        eprintln!(
            "[AI:parse] id={} score={:?} geo={:?} summary={} company_len={} pitch_len={} missing={} cover_len={}",
            parsed.id,
            parsed.score,
            parsed.geo_scope,
            parsed.summary.len(),
            parsed.company_info.len(),
            parsed.pitch.len(),
            parsed.missing_points.len(),
            parsed.cover_letter.len()
        );
        results.push(parsed);
    }

    results
}

fn strip_html_for_prompt(input: &str) -> String {
    let re_tag = regex::Regex::new(r"<[^>]+>").unwrap();
    let re_ws = regex::Regex::new(r"\s+").unwrap();
    let no_tags = re_tag.replace_all(input, " ");
    re_ws.replace_all(&no_tags, " ").trim().to_string()
}

fn find_marker_start_and_end(haystack: &str, marker: &str) -> Option<(usize, usize)> {
    if let Some(pos) = haystack.find(marker) {
        return Some((pos, pos + marker.len()));
    }
    // Tolerant fallback: match prefix like "<<MISSING" ignoring case/token quirks
    let prefix = marker.split("::").next()?;
    let lower_hay = haystack.to_lowercase();
    let lower_prefix = prefix.to_lowercase();
    let start = lower_hay.find(&lower_prefix)?;
    let end_rel = haystack[start..].find(">>")?;
    Some((start, start + end_rel + 2))
}

fn extract_section(body: &str, marker: &str, next_markers: &[&str]) -> String {
    let Some((_, content_start)) = find_marker_start_and_end(body, marker) else {
        return String::new();
    };
    let rest = &body[content_start..];
    let end = next_markers
        .iter()
        .filter_map(|m| find_marker_start_and_end(rest, m).map(|(p, _)| p))
        .min()
        .unwrap_or(rest.len());
    rest[..end].trim().to_string()
}

fn parse_geo_scope(text: &str) -> Option<GeoScope> {
    let lower = text.trim().to_lowercase();
    if lower.contains("france") {
        Some(GeoScope::France)
    } else if lower.contains("germany") || lower.contains("allemagne") || lower.contains("deutschland") {
        Some(GeoScope::Germany)
    } else if lower.contains("luxembourg") {
        Some(GeoScope::Luxembourg)
    } else if lower.contains("united_kingdom") || lower.contains("uk") || lower.contains("grande") || lower.contains("britain") {
        Some(GeoScope::UnitedKingdom)
    } else if lower.contains("switzerland") || lower.contains("suisse") {
        Some(GeoScope::Switzerland)
    } else if lower.contains("europe") {
        Some(GeoScope::Europe)
    } else if lower == "us" || lower.contains("usa") || lower.contains("united states") || lower.contains("états-unis") {
        Some(GeoScope::Us)
    } else if lower.contains("asia") || lower.contains("asie") {
        Some(GeoScope::Asia)
    } else if lower.contains("world") {
        Some(GeoScope::World)
    } else {
        None
    }
}

fn parse_score(text: &str) -> Option<u8> {
    let digits: String = text
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u8>().ok().map(|s| s.clamp(1, 100))
}

fn parse_bullets(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim())
        .map(|l| l.trim_start_matches(['-', '*', '•', '·']).trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string())
        .collect()
}

/// Build ONE lightweight prompt to assign a macro geo scope (france | europe | world)
/// to all jobs in a single AI call using `id => zone` lines.
pub fn build_geo_classification_prompt(jobs: &[JobOffer], token: &str) -> String {
    let lines: Vec<String> = jobs
        .iter()
        .map(|j| {
            format!(
                "{} | city={} | country={} | remote={:?}",
                j.id,
                j.city.as_deref().unwrap_or(""),
                j.country.as_deref().unwrap_or(""),
                j.remote_policy
            )
        })
        .collect();

    format!(
        "Zones géographiques disponibles : france, germany, luxembourg, united_kingdom, switzerland, europe, us, asia, world.\n\
        Pour CHAQUE ligne ci-dessous (format: ID | city | country | remote), associe la grande zone correspondante.\n\
        Réponds UNIQUEMENT entre les marqueurs <<GEO_MAP::{token}>> et <<END_GEO_MAP::{token}>> avec une ligne par offre au format exact :\n\
        ID => france|germany|luxembourg|united_kingdom|switzerland|europe|us|asia|world\n\n\
        <<GEO_MAP::{token}>>\n\
        {}\n\
        <<END_GEO_MAP::{token}>>",
        lines.join("\n")
    )
}

/// Parse `ID => france|europe|world` lines from the single geo classification response.
pub fn parse_geo_classification_response(raw: &str, token: &str) -> Vec<(String, GeoScope)> {
    let start_marker = format!("<<GEO_MAP::{token}>>");
    let end_marker = format!("<<END_GEO_MAP::{token}>>");
    let section = match raw.find(&start_marker) {
        Some(idx) => {
            let rest = &raw[idx + start_marker.len()..];
            let end = rest.find(&end_marker).unwrap_or(rest.len());
            &rest[..end]
        }
        None => raw,
    };

    section
        .lines()
        .filter_map(|line| {
            let (id_part, geo_part) = line.split_once("=>")?;
            let id = id_part.trim().to_string();
            let geo = parse_geo_scope(geo_part)?;
            (!id.is_empty()).then_some((id, geo))
        })
        .collect()
}

/// Build a structured prompt to research company facts (with web search grounding if supported).
pub fn build_company_info_prompt(company_name: &str, job_title: &str, offer_url: &str, lang: &str) -> String {
    let (language, lang_name) = resolve_language_label(lang);
    format!(
        "Utilise la recherche web pour synthétiser les informations vérifiées sur l'entreprise **{company}** (poste : {title}, lien : {url}).\n\
        SOURCES PRIVILÉGIÉES : pour la **date de création** et l'**adresse exacte du siège social**, privilégie le **site officiel** de l'entreprise et les registres officiels (**Pappers.fr**, **Societe.com**, **INSEE/SIRENE**, **Crunchbase**, **LinkedIn Company**). Indique la source entre parenthèses si disponible.\n\
        LANGUE OBLIGATOIRE : Rédige toute la réponse en **{lang_name}** (code ISO `{language}`).\n\
        FORMAT : Markdown léger bien structuré avec **gras**, *italique*, sauts de ligne et smileys.\n\
        Inclus obligatoirement ces rubriques (si une info est introuvable, indique-le clairement en *italique* sans inventer) :\n\
        - 📅 **Date de création** : ...\n\
        - 📍 **Adresse du siège social** : ...\n\
        - 🏢 **Domaine métier** : ... (et en *quoi* ils répondent à un besoin et *de quelle manière*)\n\
        - 💼 **Business model** : ...\n\
        - 👥 **Nombre d'employés** : ...\n\
        - 📝 **Derniers sujets de blog** : ...\n\
        - 📰 **Dernières actualités** : ...\n\
        - ⚔️ **Concurrents principaux** : ...",
        company = company_name,
        title = job_title,
        url = offer_url,
        language = language
    )
}

/// Build ONE lightweight prompt to compute ONLY match scores (0..100) for all jobs
/// using the 30% Geo/Remote + 30% Salary + 40% Profile/Experience ratio.
pub fn build_bulk_score_prompt(jobs: &[JobOffer], criteria: &UserCriteria, token: &str) -> String {
    let lines: Vec<String> = jobs
        .iter()
        .map(|j| {
            format!(
                "{} | {} | {} | {:?} | {:?} | {} | {}",
                j.id,
                j.title,
                j.company_name,
                j.contract_type,
                j.remote_policy,
                j.city.as_deref().unwrap_or(""),
                j.salary_display.as_deref().unwrap_or("NA")
            )
        })
        .collect();

    let profile_hint: String = criteria.build_profile_text().chars().take(1200).collect();

    format!(
        "Note chaque offre de 0 à 100 selon cette pondération stricte : \
        30% Zone géo & Remote (très important si Full Remote), 30% Salaire/TJM, 40% Profil/Expérience/Contrat.\n\
        Critères: {} | Stack: {} | Contrat: {:?} | Remote: {:?} (any={}) | Zone: {:?} | CDI: {:?}-{:?} | TJM: {:?}-{:?}\n\
        Profil court: {}\n\
        Réponds UNIQUEMENT entre <<SCORE_MAP::{token}>> et <<END_SCORE_MAP::{token}>> avec une ligne par offre au format exact:\n\
        ID => 82\n\n\
        <<SCORE_MAP::{token}>>\n\
        {}\n\
        <<END_SCORE_MAP::{token}>>",
        criteria.job_title,
        criteria.keywords.join(", "),
        criteria.contract_type,
        criteria.remote_preference,
        criteria.any_remote,
        criteria.geo_scope,
        criteria.salary_min,
        criteria.salary_max,
        criteria.tjm_min,
        criteria.tjm_max,
        profile_hint,
        lines.join("\n")
    )
}

/// Parse `ID => 82` lines from the bulk scoring response.
pub fn parse_bulk_score_response(raw: &str, token: &str) -> Vec<(String, u8)> {
    let start_marker = format!("<<SCORE_MAP::{token}>>");
    let end_marker = format!("<<END_SCORE_MAP::{token}>>");
    let section = match raw.find(&start_marker) {
        Some(idx) => {
            let rest = &raw[idx + start_marker.len()..];
            let end = rest.find(&end_marker).unwrap_or(rest.len());
            &rest[..end]
        }
        None => raw,
    };

    section
        .lines()
        .filter_map(|line| {
            let (id_part, score_part) = line.split_once("=>")?;
            let id = id_part.trim().to_string();
            let score = parse_score(score_part)?;
            (!id.is_empty()).then_some((id, score))
        })
        .collect()
}

/// Apply bulk AI match scores without marking `ai_analyzed = true`
/// (full analysis happens lazily when each offer is displayed on screen).
pub fn apply_bulk_scores(jobs: &mut [JobOffer], mappings: Vec<(String, u8)>) -> usize {
    let mut updated = 0usize;
    for (id, score) in mappings {
        if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
            job.match_score = score;
            updated += 1;
        }
    }
    updated
}

/// Apply bulk geo classifications to matching offers.
pub fn apply_geo_classifications(jobs: &mut [JobOffer], mappings: Vec<(String, GeoScope)>) -> usize {
    let mut updated = 0usize;
    for (id, geo) in mappings {
        if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
            job.ai_geo_scope = Some(geo);
            updated += 1;
        }
    }
    updated
}

/// Apply parsed AI fields directly onto matching jobs.
pub fn apply_parsed_ai_jobs(jobs: &mut [JobOffer], parsed: Vec<ParsedAiJob>) -> usize {
    let mut updated = 0usize;
    for item in parsed {
        let Some(job) = jobs.iter_mut().find(|j| j.id == item.id) else {
            continue;
        };
        if let Some(score) = item.score {
            job.match_score = score;
        }
        if let Some(geo) = item.geo_scope {
            job.ai_geo_scope = Some(geo);
        }
        if !item.summary.is_empty() {
            job.ai_summary = item.summary;
        }
        if !item.company_info.is_empty() {
            job.ai_company_info = item.company_info;
        }
        if !item.pitch.is_empty() {
            job.ai_pitch = item.pitch;
        }
        if !item.missing_points.is_empty() {
            job.ai_missing_points = item.missing_points;
        }
        if !item.cover_letter.is_empty() {
            job.ai_cover_letter = item.cover_letter;
        }
        job.ai_analyzed = true;
        updated += 1;
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::{ApiSource, ContractType, JobStatus, RemotePolicy};

    fn sample_job(id: &str) -> JobOffer {
        JobOffer {
            id: id.into(),
            title: "Senior Rust Developer".into(),
            company_name: "Acme".into(),
            company_logo: None,
            remote_policy: RemotePolicy::FullRemote,
            city: Some("Paris".into()),
            country: Some("France".into()),
            contract_type: ContractType::Cdi,
            salary_display: Some("75k €".into()),
            salary_min: Some(75000.0),
            salary_max: Some(75000.0),
            is_tjm: false,
            currency: "EUR".into(),
            description: "Rust, Nuxt, API.".into(),
            description_is_html: false,
            language: "fr".into(),
            url: "https://example.com".into(),
            sources: vec![ApiSource::Demo],
            source_urls: vec![],
            published_at: None,
            match_score: 0,
            match_reasons: vec![],
            matched_terms: vec![],
            matched_term_details: vec![],
            ai_summary: vec![],
            ai_pitch: String::new(),
            ai_missing_points: vec![],
            ai_cover_letter: String::new(),
            ai_company_info: String::new(),
            ai_geo_scope: None,
            ai_analyzed: false,
            status: JobStatus::New,
            decision_at: None,
            comments: vec![],
        }
    }

    #[test]
    fn builds_and_parses_unique_batch_separators() {
        let sep = BatchSeparators::from_token("1700000000_abc123");
        let jobs = vec![sample_job("job_1"), sample_job("job_2")];
        let mut criteria = UserCriteria::default();
        criteria.cv_text = "5 ans d'expérience Rust & TypeScript".into();

        let prompt = build_batch_prompt(&jobs, &criteria, &sep);
        assert!(prompt.contains("5 ans d'expérience Rust & TypeScript"));
        assert!(prompt.contains("<<JOB::1700000000_abc123::job_1>>"));
        assert!(prompt.contains("<<JOB::1700000000_abc123::job_2>>"));

        let fake_ai = format!(
            "Intro ignorée\n\
            {}\n{}\n88\n{}\nfrance\n{}\n- Point A\n- Point B\n{}\n- 📅 **Création** : 2016\n{}\nForte convergence Rust.\n{}\n- Manque Kubernetes\n{}\nBonjour Acme,\nCandidature motivée.\n\
            {}\n{}\n62\n{}\neurope\n{}\n* Point C\n{}\n- 📅 **Création** : 2020\n{}\nBon fit produit.\n{}\n- Salaire absent\n{}\nBonjour,\nLettre 2.",
            sep.job_header("job_1"),
            sep.score, sep.geo, sep.summary, sep.company, sep.convergence, sep.missing, sep.cover,
            sep.job_header("job_2"),
            sep.score, sep.geo, sep.summary, sep.company, sep.convergence, sep.missing, sep.cover,
        );

        let parsed = parse_batch_response(&fake_ai, &sep);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].id, "job_1");
        assert_eq!(parsed[0].score, Some(88));
        assert_eq!(parsed[0].geo_scope, Some(GeoScope::France));
        assert_eq!(parsed[0].summary, vec!["Point A", "Point B"]);
        assert!(parsed[0].company_info.contains("2016"));
        assert_eq!(parsed[0].missing_points, vec!["Manque Kubernetes"]);
        assert!(parsed[0].cover_letter.contains("Bonjour Acme"));
        assert_eq!(parsed[1].id, "job_2");
        assert_eq!(parsed[1].score, Some(62));
        assert_eq!(parsed[1].geo_scope, Some(GeoScope::Europe));

        let mut mutable_jobs = jobs;
        let count = apply_parsed_ai_jobs(&mut mutable_jobs, parsed);
        assert_eq!(count, 2);
        assert!(mutable_jobs[0].ai_analyzed);
        assert_eq!(mutable_jobs[0].match_score, 88);
    }

    #[test]
    fn builds_and_parses_bulk_geo_classification() {
        let jobs = vec![sample_job("id_fr"), sample_job("id_eu")];
        let prompt = build_geo_classification_prompt(&jobs, "tok1");
        assert!(prompt.contains("Zones géographiques disponibles : france, germany, luxembourg, united_kingdom, switzerland, europe, us, asia, world."));
        assert!(prompt.contains("id_fr"));

        let fake = "Ok voici:\n<<GEO_MAP::tok1>>\nid_fr => france\nid_eu => europe\n<<END_GEO_MAP::tok1>>";
        let parsed = parse_geo_classification_response(fake, "tok1");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0], ("id_fr".to_string(), GeoScope::France));
        assert_eq!(parsed[1], ("id_eu".to_string(), GeoScope::Europe));
    }
}
