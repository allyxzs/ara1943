//! Seed-to-plate notebook: germination ageing, viable seed, sow count, verdict.
use crate::json::{escape, fmt_num, get_number, get_string};

/// Typical shelf life in years per variety type.
pub fn shelf_years(variety: &str) -> Option<f64> {
    Some(match variety {
        "tomato" => 5.0,
        "lettuce" => 3.0,
        "pepper" => 4.0,
        "onion" => 2.0,
        "carrot" => 3.0,
        "basil" => 5.0,
        "squash" => 6.0,
        "pea" => 3.0,
        _ => return None,
    })
}

pub const SHELF_SERIES: &[(&str, f64)] = &[
    ("tomato", 5.0), ("lettuce", 3.0), ("pepper", 4.0), ("onion", 2.0),
    ("carrot", 3.0), ("basil", 5.0), ("squash", 6.0), ("pea", 3.0),
];

#[derive(Debug, Clone)]
pub struct SeedsInput {
    pub variety: String,
    pub seeds_saved: f64,
    pub germination_pct: f64,
    pub taste_score: f64,
    pub plants_wanted: f64,
    pub years_stored: f64,
}

#[derive(Debug, Clone)]
pub struct SeedsResult {
    pub variety: String,
    pub adjusted_germination_pct: f64,
    pub viable_seeds: i64,
    pub sow_seeds: i64,
    pub reserve_seeds: i64,
    pub overall_score: f64,
    pub storage_years_left: f64,
    pub verdict: String,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> SeedsInput {
    SeedsInput {
        variety: "tomato".to_string(),
        seeds_saved: 240.0,
        germination_pct: 88.0,
        taste_score: 9.0,
        plants_wanted: 12.0,
        years_stored: 1.0,
    }
}

pub fn parse_input(src: &str) -> Result<SeedsInput, String> {
    Ok(SeedsInput {
        variety: get_string(src, "variety").ok_or("missing variety")?,
        seeds_saved: get_number(src, "seeds_saved").ok_or("missing seeds_saved")?,
        germination_pct: get_number(src, "germination_pct").ok_or("missing germination_pct")?,
        taste_score: get_number(src, "taste_score").ok_or("missing taste_score")?,
        plants_wanted: get_number(src, "plants_wanted").ok_or("missing plants_wanted")?,
        years_stored: get_number(src, "years_stored").ok_or("missing years_stored")?,
    })
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn plan_seeds(input: &SeedsInput) -> Result<SeedsResult, String> {
    let shelf = shelf_years(&input.variety)
        .ok_or_else(|| format!("unknown variety: {}", input.variety))?;
    if !(input.seeds_saved >= 1.0 && input.seeds_saved <= 1_000_000.0) {
        return Err("seeds_saved must be in [1, 1000000]".to_string());
    }
    if !(input.germination_pct > 0.0 && input.germination_pct <= 100.0) {
        return Err("germination_pct must be in (0, 100]".to_string());
    }
    if !(input.taste_score >= 1.0 && input.taste_score <= 10.0) {
        return Err("taste_score must be in [1, 10]".to_string());
    }
    if !(input.plants_wanted >= 1.0 && input.plants_wanted <= 100_000.0) {
        return Err("plants_wanted must be in [1, 100000]".to_string());
    }
    if !(input.years_stored >= 0.0 && input.years_stored <= 50.0) {
        return Err("years_stored must be in [0, 50]".to_string());
    }
    // Past shelf life, germination halves for each extra year stored.
    let over = (input.years_stored - shelf).max(0.0);
    let adjusted = input.germination_pct * 0.5_f64.powf(over);
    let viable = (input.seeds_saved * adjusted / 100.0).floor() as i64;
    // Sow enough for the plants wanted, plus a 20% buffer for losses.
    let sow = (input.plants_wanted / (adjusted / 100.0) * 1.2).ceil() as i64;
    let reserve = viable - sow;
    let overall = round1(input.taste_score * 0.6 + adjusted / 10.0 * 0.4);
    let verdict = if adjusted < 50.0 {
        "refresh the lot"
    } else if input.taste_score < 5.0 {
        "replace the variety"
    } else if input.taste_score >= 8.0 && adjusted >= 80.0 {
        "keep and share"
    } else {
        "keep and retest next year"
    }
    .to_string();

    let mut warnings = Vec::new();
    if adjusted < 70.0 { warnings.push("low_germination".to_string()); }
    if input.years_stored >= shelf { warnings.push("old_seed".to_string()); }
    if input.taste_score >= 9.0 { warnings.push("great_taste".to_string()); }
    if adjusted < 85.0 { warnings.push("sow_extra".to_string()); }
    if reserve > 100 { warnings.push("share_surplus".to_string()); }
    if reserve < 0 { warnings.push("not_enough".to_string()); }

    Ok(SeedsResult {
        variety: input.variety.clone(),
        adjusted_germination_pct: round1(adjusted),
        viable_seeds: viable,
        sow_seeds: sow,
        reserve_seeds: reserve,
        overall_score: overall,
        storage_years_left: round1((shelf - input.years_stored).max(0.0)),
        verdict,
        warnings,
    })
}

pub fn result_json(r: &SeedsResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\"variety\":\"{}\",\"adjusted_germination_pct\":{},\"viable_seeds\":{},\"sow_seeds\":{},\"reserve_seeds\":{},\"overall_score\":{},\"storage_years_left\":{},\"verdict\":\"{}\",\"warnings\":[{}]}}",
        escape(&r.variety), fmt_num(r.adjusted_germination_pct), r.viable_seeds,
        r.sow_seeds, r.reserve_seeds, fmt_num(r.overall_score),
        fmt_num(r.storage_years_left), escape(&r.verdict), warnings.join(","))
}

pub fn result_json_pretty(r: &SeedsResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("    \"{}\"", escape(w))).collect();
    format!(
        "{{\n  \"variety\": \"{}\",\n  \"adjusted_germination_pct\": {},\n  \"viable_seeds\": {},\n  \"sow_seeds\": {},\n  \"reserve_seeds\": {},\n  \"overall_score\": {},\n  \"storage_years_left\": {},\n  \"verdict\": \"{}\",\n  \"warnings\": [\n{}\n  ]\n}}",
        escape(&r.variety), fmt_num(r.adjusted_germination_pct), r.viable_seeds,
        r.sow_seeds, r.reserve_seeds, fmt_num(r.overall_score),
        fmt_num(r.storage_years_left), escape(&r.verdict), warnings.join(",\n"))
}
