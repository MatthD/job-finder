use crate::domain::entities::{ApiSettings, ContractType, GeoScope, JobOffer, MatchedTerm, RemotePolicy, SearchFilter, SortBy, UserCriteria};
use crate::infrastructure::ai_client;
use regex::Regex;
use strsim::jaro_winkler;

/// Parse user's job_title field as logical OR clauses (split by comma, '/', '|', or " ou ").
pub fn parse_title_or_clauses(job_title: &str) -> Vec<String> {
    let re = Regex::new(r"(?i)\s*(?:,|/|\||\bou\b|\bor\b)\s*").unwrap();
    re.split(job_title)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn country_matches_geo(country: Option<&str>, city: Option<&str>, scope: &GeoScope) -> bool {
    if *scope == GeoScope::World {
        return true;
    }
    let hay = format!(
        "{} {}",
        country.unwrap_or(""),
        city.unwrap_or("")
    )
    .to_lowercase();
    if hay.trim().is_empty() {
        return true;
    }

    let fr_markers = ["france", "paris", "lyon", "marseille", "toulouse", "bordeaux", "nantes", "lille", "levallois", "nancy"];
    let de_markers = ["germany", "allemagne", "deutschland", "berlin", "munich", "hamburg", "frankfurt", "cologne"];
    let lu_markers = ["luxembourg", "kirchberg"];
    let uk_markers = ["uk", "united kingdom", "great britain", "england", "london", "manchester", "edinburgh"];
    let ch_markers = ["switzerland", "suisse", "zurich", "geneva", "genève", "lausanne", "basel"];
    let us_markers = ["united states", "usa", "us", "new york", "san francisco", "austin", "seattle", "boston", "california"];
    let asia_markers = ["asia", "asie", "japan", "tokyo", "singapore", "india", "bangalore", "korea", "seoul", "taiwan", "china", "hong kong"];
    let eu_markers = [
        "europe", "eu", "emea", "spain", "madrid", "barcelona", "netherlands", "amsterdam",
        "belgium", "brussels", "bruxelles", "italy", "milan", "portugal", "lisbon", "ireland", "dublin",
        "remote",
    ];

    let has = |list: &[&str]| list.iter().any(|m| hay.contains(m));

    match scope {
        GeoScope::France => has(&fr_markers),
        GeoScope::Germany => has(&de_markers),
        GeoScope::Luxembourg => has(&lu_markers),
        GeoScope::UnitedKingdom => has(&uk_markers),
        GeoScope::Switzerland => has(&ch_markers),
        GeoScope::Us => has(&us_markers),
        GeoScope::Asia => has(&asia_markers),
        GeoScope::Europe => {
            has(&fr_markers)
                || has(&de_markers)
                || has(&lu_markers)
                || has(&uk_markers)
                || has(&ch_markers)
                || has(&eu_markers)
        }
        GeoScope::World => true,
    }
}

/// Deterministic local matching score (0-100), OR-logic matching terms, local summary & pitch.
pub fn score_heuristic(job: &mut JobOffer, criteria: &UserCriteria) {
    let mut score: f64 = 0.0;
    let mut reasons: Vec<String> = Vec::new();
    let mut matched_terms: Vec<String> = Vec::new();
    let mut matched_term_details: Vec<MatchedTerm> = Vec::new();
    let is_en = criteria.preferred_language.to_lowercase().starts_with("en");

    let title_lower = job.title.to_lowercase();
    let plain_desc = strip_tags_for_match(&job.description);
    let full_text_lower = format!("{} {}", title_lower, plain_desc.to_lowercase());

    // =========================================================================
    // Barème 40% Profil & Expérience / 30% Zone géo & Remote / 30% Salaire
    // =========================================================================

    // 1. Profil / Métier / Stack / Contrat — max 40 pts
    // 1a. Métier / Poste recherché => OU logique dans le titre du job (max 16 pts)
    let title_clauses = parse_title_or_clauses(&criteria.job_title);
    let mut best_title_pts = 0.0_f64;
    for clause in &title_clauses {
        let c_lower = clause.to_lowercase();
        let words: Vec<&str> = c_lower.split_whitespace().filter(|w| w.len() >= 2).collect();
        let mut clause_hits = 0usize;
        for w in &words {
            if title_lower.contains(w) {
                clause_hits += 1;
                push_unique_ci(&mut matched_terms, w);
                push_term_detail(&mut matched_term_details, w, "job_title");
            }
        }
        let ratio = if words.is_empty() {
            0.0
        } else {
            clause_hits as f64 / words.len() as f64
        };
        let sim = jaro_winkler(&title_lower, &c_lower);
        let pts = ratio.max(sim) * 16.0;
        if pts > best_title_pts {
            best_title_pts = pts;
        }
    }
    if title_clauses.is_empty() {
        best_title_pts = 10.0;
    }
    score += best_title_pts;
    if best_title_pts >= 9.0 {
        reasons.push(if is_en {
            "Job title aligns with your target role".to_string()
        } else {
            "Intitulé du poste aligné avec votre métier".to_string()
        });
    }

    // 1b. Mots-clés / Stack => OU logique dans le texte intégral et le titre (max 14 pts)
    let non_empty_kws: Vec<&String> = criteria
        .keywords
        .iter()
        .filter(|k| !k.trim().is_empty())
        .collect();
    if non_empty_kws.is_empty() {
        score += 8.0;
    } else {
        let mut kw_hits: Vec<String> = Vec::new();
        for kw in &non_empty_kws {
            let k_clean = kw.trim();
            if full_text_lower.contains(&k_clean.to_lowercase()) {
                kw_hits.push(k_clean.to_string());
                push_unique_ci(&mut matched_terms, k_clean);
                push_term_detail(&mut matched_term_details, k_clean, "keyword");
            }
        }
        if !kw_hits.is_empty() {
            let base_or = 7.0;
            let bonus = (kw_hits.len() as f64 / non_empty_kws.len() as f64) * 7.0;
            score += base_or + bonus;
            reasons.push(if is_en {
                format!("Keywords / Stack (OR): {}", kw_hits.join(", "))
            } else {
                format!("Stack / mots-clés (OU) : {}", kw_hits.join(", "))
            });
        }
    }

    // 1c. Contrat CDI / Freelance (max 10 pts)
    let contract_ok = match (&criteria.contract_type, &job.contract_type) {
        (ContractType::Both, _) | (_, ContractType::Both) => true,
        (a, b) => a == b,
    };
    if contract_ok {
        score += 10.0;
        let label = match job.contract_type {
            ContractType::Cdi => "CDI",
            ContractType::Freelance => "Freelance",
            ContractType::Both => "CDI / Freelance",
        };
        reasons.push(format!("Contrat compatible ({})", label));
    }

    // 2. Zone géographique + Remote — max 30 pts (12 pts géo + 18 pts remote)
    let geo_ok = match job.ai_geo_scope.as_ref() {
        Some(assigned) => matches_geo_scope(assigned, &criteria.geo_scope),
        None => country_matches_geo(job.country.as_deref(), job.city.as_deref(), &criteria.geo_scope),
    };
    if geo_ok {
        score += 12.0;
    }
    if criteria.any_remote {
        score += 18.0;
    } else {
        match (&criteria.remote_preference, &job.remote_policy) {
            (RemotePolicy::FullRemote, RemotePolicy::FullRemote) => {
                score += 18.0;
                reasons.push("100% Full Remote".to_string());
            }
            (RemotePolicy::FullRemote, RemotePolicy::Hybrid) => {
                score += 6.0;
                reasons.push("Télétravail hybride".to_string());
            }
            (RemotePolicy::Hybrid, RemotePolicy::FullRemote | RemotePolicy::Hybrid) => {
                score += 18.0;
                reasons.push("Mode remote/hybride compatible".to_string());
            }
            (RemotePolicy::Onsite, _) => score += 15.0,
            (_, RemotePolicy::Unknown) => score += 7.0,
            _ => {
                if let Some(ref c) = job.city {
                    if !criteria.city.is_empty() && c.to_lowercase().contains(&criteria.city.to_lowercase()) {
                        score += 6.0;
                        reasons.push(format!("Localisation : {}", c));
                    }
                }
            }
        }
    }

    // 3. Salaire / TJM — max 30 pts
    if let (Some(j_min), j_max_opt) = (job.salary_min, job.salary_max) {
        let j_max = j_max_opt.unwrap_or(j_min);
        let (target_min, target_max) = if job.is_tjm {
            (criteria.tjm_min, criteria.tjm_max)
        } else {
            (criteria.salary_min, criteria.salary_max)
        };
        match (target_min, target_max) {
            (Some(t_min), Some(t_max)) => {
                if j_max >= t_min && j_min <= t_max * 1.3 {
                    score += 30.0;
                    reasons.push("Rémunération dans votre fourchette".to_string());
                } else if j_max >= t_min * 0.85 {
                    score += 18.0;
                } else {
                    score += 4.0;
                }
            }
            (Some(t_min), None) if j_max >= t_min => {
                score += 30.0;
                reasons.push("Rémunération >= minimum souhaité".to_string());
            }
            _ => score += 20.0,
        }
    } else {
        score += 10.0;
    }

    job.match_score = score.round().clamp(5.0, 99.0) as u8;
    job.match_reasons = reasons;
    job.matched_terms = matched_terms;
    job.matched_term_details = matched_term_details;

    if job.ai_summary.is_empty() {
        job.ai_summary = build_local_summary(job, &plain_desc, is_en);
    }
    if job.ai_pitch.is_empty() {
        job.ai_pitch = build_local_pitch(job, criteria, is_en);
    }
    if job.ai_missing_points.is_empty() {
        job.ai_missing_points = build_local_missing_points(job, criteria, is_en);
    }
    if job.ai_cover_letter.is_empty() {
        job.ai_cover_letter = build_local_cover_letter(job, criteria, is_en);
    }
}

fn build_local_missing_points(job: &JobOffer, criteria: &UserCriteria, is_en: bool) -> Vec<String> {
    let mut missing = Vec::new();
    let plain = strip_tags_for_match(&job.description).to_lowercase();

    for kw in &criteria.keywords {
        let k = kw.trim();
        if !k.is_empty() && !plain.contains(&k.to_lowercase()) && !job.title.to_lowercase().contains(&k.to_lowercase()) {
            missing.push(if is_en {
                format!("Keyword not mentioned in offer: {k}")
            } else {
                format!("Mot-clé absent de l'offre : {k}")
            });
        }
    }
    if job.salary_display.is_none() {
        missing.push(if is_en {
            "Compensation not disclosed in the posting".to_string()
        } else {
            "Rémunération non communiquée dans l'annonce".to_string()
        });
    }
    if !criteria.any_remote && criteria.remote_preference == RemotePolicy::FullRemote && job.remote_policy != RemotePolicy::FullRemote {
        missing.push(if is_en {
            "Not explicitly Full Remote".to_string()
        } else {
            "Mode Full Remote non garanti".to_string()
        });
    }
    if !criteria.has_profile_data() {
        missing.push(if is_en {
            "Add your CV or LinkedIn profile in Settings for deeper gap analysis".to_string()
        } else {
            "Ajoutez votre CV ou LinkedIn dans les réglages pour affiner l'analyse".to_string()
        });
    }
    missing.truncate(4);
    missing
}

fn build_local_cover_letter(job: &JobOffer, criteria: &UserCriteria, is_en: bool) -> String {
    let skills = if job.matched_terms.is_empty() {
        criteria.job_title.clone()
    } else {
        job.matched_terms.join(", ")
    };

    if is_en {
        format!(
            "Hello {} team,\n\nI am excited to apply for the {} position. My background in {} aligns closely with your current needs and I would welcome the opportunity to contribute to your upcoming technical milestones.\n\nI would be glad to discuss how my experience can bring immediate value to your team.\n\nBest regards,",
            job.company_name, job.title, skills
        )
    } else {
        format!(
            "Bonjour l'équipe {},\n\nJe vous propose ma candidature pour le poste de {}. Mon expérience autour de {} correspond directement à vos enjeux et je serais ravi de contribuer à vos prochains objectifs.\n\nJe reste disponible pour échanger sur la manière dont mon parcours peut apporter rapidement de la valeur à votre équipe.\n\nBien cordialement,",
            job.company_name, job.title, skills
        )
    }
}

fn push_term_detail(list: &mut Vec<MatchedTerm>, term: &str, kind: &str) {
    let lower = term.to_lowercase();
    if let Some(existing) = list.iter_mut().find(|m| m.term.to_lowercase() == lower) {
        if existing.kind != kind {
            existing.kind = "both".to_string();
        }
    } else {
        list.push(MatchedTerm {
            term: term.to_string(),
            kind: kind.to_string(),
        });
    }
}

fn push_unique_ci(vec: &mut Vec<String>, term: &str) {
    let lower = term.to_lowercase();
    if !vec.iter().any(|x| x.to_lowercase() == lower) {
        vec.push(term.to_string());
    }
}

fn strip_tags_for_match(input: &str) -> String {
    let re_tag = Regex::new(r"<[^>]+>").unwrap();
    let re_ws = Regex::new(r"\s+").unwrap();
    re_ws.replace_all(&re_tag.replace_all(input, " "), " ").trim().to_string()
}

fn build_local_summary(job: &JobOffer, plain_desc: &str, is_en: bool) -> Vec<String> {
    let mut pts = Vec::new();
    let remote_str = match job.remote_policy {
        RemotePolicy::FullRemote => "100% Full Remote",
        RemotePolicy::Hybrid => if is_en { "Hybrid" } else { "Hybride" },
        RemotePolicy::Onsite => if is_en { "On-site" } else { "Sur site" },
        RemotePolicy::Unknown => if is_en { "Work mode unspecified" } else { "Mode de travail non précisé" },
    };
    let sal_str = job.salary_display.as_deref().unwrap_or(if is_en {
        "Compensation undisclosed"
    } else {
        "Rémunération non communiquée"
    });
    if is_en {
        pts.push(format!("Role {} at {} ({}) — {}", job.title, job.company_name, remote_str, sal_str));
    } else {
        pts.push(format!("Poste {} chez {} ({}) — {}", job.title, job.company_name, remote_str, sal_str));
    }

    let sentences: Vec<&str> = plain_desc
        .split(['.', '!', '?'])
        .map(|s| s.trim())
        .filter(|s| s.len() > 28 && s.len() < 180)
        .take(2)
        .collect();
    for s in sentences {
        pts.push(format!("{s}."));
    }
    pts
}

fn build_local_pitch(job: &JobOffer, criteria: &UserCriteria, is_en: bool) -> String {
    let mut positives = Vec::new();
    if !job.matched_terms.is_empty() {
        positives.push(if is_en {
            format!("your key skills ({}) directly match their requirements", job.matched_terms.join(", "))
        } else {
            format!("vos compétences clés ({}) répondent directement au besoin", job.matched_terms.join(", "))
        });
    }
    if let Some(ref sal) = job.salary_display {
        positives.push(if is_en {
            format!("the compensation package ({}) is clearly stated", sal)
        } else {
            format!("le package annoncé ({}) est transparent", sal)
        });
    }
    if job.remote_policy == RemotePolicy::FullRemote && criteria.remote_preference == RemotePolicy::FullRemote {
        positives.push(if is_en {
            "the Full Remote setup matches your preference".to_string()
        } else {
            "le format Full Remote correspond exactement à votre recherche".to_string()
        });
    }

    if positives.is_empty() {
        if is_en {
            format!(
                "Highlight your versatility around \"{}\" and ask early about team topology, tech stack, and product roadmap.",
                criteria.job_title
            )
        } else {
            format!(
                "Mettez en avant votre polyvalence sur « {} » et demandez dès le premier échange des précisions sur l'équipe, la stack technique et la roadmap produit.",
                criteria.job_title
            )
        }
    } else if is_en {
        format!(
            "Strengths to highlight: {}. Steer the conversation toward your production achievements with {} and measurable business impact.",
            positives.join("; "),
            if job.matched_terms.is_empty() { &criteria.job_title } else { &job.matched_terms[0] }
        )
    } else {
        format!(
            "Points forts à valoriser : {}. Orientez la discussion vers vos réalisations concrètes sur {} et l'impact mesurable apporté en production.",
            positives.join(" ; "),
            if job.matched_terms.is_empty() { &criteria.job_title } else { &job.matched_terms[0] }
        )
    }
}

pub async fn score_jobs(jobs: &mut [JobOffer], criteria: &UserCriteria, settings: &ApiSettings) {
    for job in jobs.iter_mut() {
        score_heuristic(job, criteria);
    }
    ai_client::enrich_with_ai(jobs, criteria, settings).await;
}

pub fn normalized_annual_salary(job: &JobOffer) -> f64 {
    let raw = job.salary_max.or(job.salary_min).unwrap_or(0.0);
    if raw <= 0.0 {
        return -1.0;
    }
    if job.is_tjm {
        raw * 218.0
    } else {
        raw
    }
}

pub fn matches_filter(job: &JobOffer, filter: &SearchFilter, query_lower: &str) -> bool {
    if filter.only_with_salary && job.salary_display.is_none() {
        return false;
    }
    if job.match_score < filter.min_match_score {
        return false;
    }
    if !matches_contract(&job.contract_type, &filter.contract_type) {
        return false;
    }
    if let Some(ref r) = filter.remote_policy {
        if job.remote_policy != *r {
            return false;
        }
    }
    if let Some(ref geo) = filter.geo_scope {
        let ok = match job.ai_geo_scope.as_ref() {
            Some(assigned) => matches_geo_scope(assigned, geo),
            None => country_matches_geo(job.country.as_deref(), job.city.as_deref(), geo),
        };
        if !ok {
            return false;
        }
    }
    if let Some(ref src) = filter.source {
        if !job.sources.contains(src) {
            return false;
        }
    }
    if query_lower.is_empty() {
        return true;
    }
    let hay = format!(
        "{} {} {} {}",
        job.title,
        job.company_name,
        job.city.as_deref().unwrap_or(""),
        job.description
    )
    .to_lowercase();
    query_lower.split_whitespace().all(|term| hay.contains(term))
}

fn matches_geo_scope(job_geo: &GeoScope, wanted: &GeoScope) -> bool {
    match wanted {
        GeoScope::World => true,
        GeoScope::Europe => matches!(
            job_geo,
            GeoScope::France
                | GeoScope::Germany
                | GeoScope::Luxembourg
                | GeoScope::UnitedKingdom
                | GeoScope::Switzerland
                | GeoScope::Europe
        ),
        other => job_geo == other,
    }
}

fn matches_contract(job_contract: &ContractType, wanted: &Option<ContractType>) -> bool {
    match wanted {
        None | Some(ContractType::Both) => true,
        Some(target) => job_contract == target,
    }
}

pub fn apply_filters(jobs: Vec<JobOffer>, filter: &SearchFilter) -> Vec<JobOffer> {
    let q = filter.query.trim().to_lowercase();
    let mut out: Vec<JobOffer> = jobs
        .into_iter()
        .filter(|job| matches_filter(job, filter, &q))
        .collect();

    match filter.sort_by {
        SortBy::MatchScore => out.sort_by(|a, b| b.match_score.cmp(&a.match_score)),
        SortBy::HighestSalary => {
            out.retain(|job| normalized_annual_salary(job) > 0.0);
            out.sort_by(|a, b| {
                normalized_annual_salary(b)
                    .partial_cmp(&normalized_annual_salary(a))
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b.match_score.cmp(&a.match_score))
            });
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::{ApiSource, JobStatus};

    #[test]
    fn logical_or_matching_highlights_terms() {
        let mut job = JobOffer {
            id: "1".into(),
            title: "Senior TypeScript Engineer".into(),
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
            description: "<p>Nous utilisons <strong>Nuxt</strong> et PostgreSQL.</p>".into(),
            description_is_html: true,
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
        };
        let criteria = UserCriteria::default();
        score_heuristic(&mut job, &criteria);
        assert!(job.match_score >= 70);
        assert!(job.matched_terms.iter().any(|t| t.eq_ignore_ascii_case("nuxt")));
        assert!(!job.ai_summary.is_empty());
        assert!(!job.ai_pitch.is_empty());
        assert!(!job.ai_cover_letter.is_empty());
    }

    #[test]
    fn contract_filter_is_strict_for_cdi_and_freelance() {
        let base = |id: &str, c: ContractType, sal: Option<f64>, is_tjm: bool| JobOffer {
            id: id.into(),
            title: "Dev".into(),
            company_name: "Co".into(),
            company_logo: None,
            remote_policy: RemotePolicy::FullRemote,
            city: Some("Paris".into()),
            country: Some("France".into()),
            contract_type: c,
            salary_display: sal.map(|s| format!("{s}")),
            salary_min: sal,
            salary_max: sal,
            is_tjm,
            currency: "EUR".into(),
            description: "Rust".into(),
            description_is_html: false,
            language: "fr".into(),
            url: "https://example.com".into(),
            sources: vec![ApiSource::Demo],
            source_urls: vec![],
            published_at: None,
            match_score: 50,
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
        };

        let jobs = vec![
            base("cdi", ContractType::Cdi, Some(70000.0), false),
            base("free", ContractType::Freelance, Some(600.0), true),
            base("both", ContractType::Both, None, false),
        ];

        let only_free = apply_filters(
            jobs.clone(),
            &SearchFilter { contract_type: Some(ContractType::Freelance), ..Default::default() },
        );
        assert_eq!(only_free.len(), 1);
        assert_eq!(only_free[0].id, "free");

        let only_cdi = apply_filters(
            jobs.clone(),
            &SearchFilter { contract_type: Some(ContractType::Cdi), ..Default::default() },
        );
        assert_eq!(only_cdi.len(), 1);
        assert_eq!(only_cdi[0].id, "cdi");

        let by_salary = apply_filters(
            jobs,
            &SearchFilter { sort_by: SortBy::HighestSalary, ..Default::default() },
        );
        // 600 €/j * 218 = 130 800 € > 70 000 €; offers without salary are excluded
        assert_eq!(by_salary.len(), 2);
        assert_eq!(by_salary[0].id, "free");
        assert_eq!(by_salary[1].id, "cdi");
    }
}
