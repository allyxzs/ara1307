//! Core of ARA 1307 Cultural Heritage Archive: preservation audit of records.
//! Metadata completeness, preservation risk, duplicate detection and
//! rule-based preservation recommendations. Fully local and deterministic.

/// Metadata fields expected on every heritage record.
pub const REQUIRED_FIELDS: [&str; 8] = [
    "title", "creator", "date", "description", "subject", "rights", "provenance", "identifier",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub id: String,
    pub title: String,
    pub format: String,
    pub year: i64,
    pub metadata: Vec<String>,
    pub copies: i64,
    pub checksum: bool,
    pub condition: String, // good|fair|poor|fragile
}

#[derive(Debug, Clone, PartialEq)]
pub struct Audit {
    pub id: String,
    pub title: String,
    pub format: String,
    pub year: i64,
    pub completeness: f64, // percent 0..100
    pub missing: Vec<&'static str>,
    pub copies: i64,
    pub checksum: bool,
    pub condition: String,
    pub risk: f64, // 0..100, higher = more urgent
    pub level: &'static str, // low|moderate|high|critical
    pub duplicate: bool,
    pub recommendations: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DuplicateGroup {
    pub key: String,
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_completeness: f64,
    pub mean_risk: f64,
    pub high_or_critical: usize,
    pub without_checksum: usize,
    pub single_copy: usize,
    pub worst: String,
    pub duplicates: Vec<DuplicateGroup>,
    pub ranking: Vec<Audit>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Percent of the 8 required metadata fields present (case-insensitive).
pub fn completeness(r: &Record) -> f64 {
    let present = REQUIRED_FIELDS
        .iter()
        .filter(|f| r.metadata.iter().any(|m| m.trim().eq_ignore_ascii_case(f)))
        .count();
    round2(present as f64 / REQUIRED_FIELDS.len() as f64 * 100.0)
}

pub fn missing_fields(r: &Record) -> Vec<&'static str> {
    REQUIRED_FIELDS
        .iter()
        .filter(|f| !r.metadata.iter().any(|m| m.trim().eq_ignore_ascii_case(f)))
        .copied()
        .collect()
}

/// Format-obsolescence component of risk (0..15).
pub fn format_risk(format: &str) -> f64 {
    let f = format.trim().to_ascii_uppercase();
    match f.as_str() {
        // Open / preservation-friendly formats.
        "TIFF" | "TIF" | "PDF/A" | "WAV" | "FLAC" | "CSV" | "XML" | "JSON" | "TXT" | "PNG" => 0.0,
        "JPEG" | "JPG" | "PDF" | "MP4" | "MP3" | "ODT" | "ODS" => 3.0,
        // Proprietary but still widely readable.
        "DOCX" | "XLSX" | "PPTX" | "PSD" | "MOV" | "AVI" => 8.0,
        // Legacy / obsolete formats.
        "DOC" | "XLS" | "PPT" | "WMA" | "WMV" | "RM" | "REALMEDIA" | "SWF" | "FLV" => 15.0,
        _ => 8.0, // unknown format: treat with caution
    }
}

pub fn condition_risk(condition: &str) -> f64 {
    match condition.trim().to_ascii_lowercase().as_str() {
        "good" => 0.0,
        "fair" => 6.0,
        "poor" => 12.0,
        "fragile" => 15.0,
        _ => 6.0,
    }
}

pub fn copies_risk(copies: i64) -> f64 {
    match copies {
        i64::MIN..=0 => 25.0,
        1 => 18.0,
        2 => 8.0,
        3 => 3.0,
        _ => 0.0,
    }
}

/// Preservation risk 0..100: metadata gap (30) + copies (25) +
/// missing checksum (15) + condition (15) + format obsolescence (15).
pub fn risk(r: &Record) -> f64 {
    let metadata_gap = (100.0 - completeness(r)) / 100.0 * 30.0;
    let checksum = if r.checksum { 0.0 } else { 15.0 };
    round2(
        metadata_gap
            + copies_risk(r.copies)
            + checksum
            + condition_risk(&r.condition)
            + format_risk(&r.format),
    )
}

pub fn level(score: f64) -> &'static str {
    if score >= 70.0 {
        "critical"
    } else if score >= 45.0 {
        "high"
    } else if score >= 25.0 {
        "moderate"
    } else {
        "low"
    }
}

fn normalize_title(t: &str) -> String {
    t.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Duplicate groups: same normalized title + year, or same id repeated.
pub fn duplicate_groups(records: &[Record]) -> Vec<DuplicateGroup> {
    let mut groups: Vec<DuplicateGroup> = Vec::new();
    let add = |key: String, ids: Vec<String>, groups: &mut Vec<DuplicateGroup>| {
        if ids.len() > 1 && !groups.iter().any(|g| g.key == key) {
            groups.push(DuplicateGroup { key, ids });
        }
    };
    for r in records {
        let key = format!("{} ({})", normalize_title(&r.title), r.year);
        let ids: Vec<String> = records
            .iter()
            .filter(|x| normalize_title(&x.title) == normalize_title(&r.title) && x.year == r.year)
            .map(|x| x.id.clone())
            .collect();
        add(key, ids, &mut groups);
    }
    for r in records {
        let ids: Vec<String> = records
            .iter()
            .filter(|x| x.id == r.id)
            .map(|x| x.id.clone())
            .collect();
        if ids.len() > 1 {
            add(format!("id:{}", r.id), ids, &mut groups);
        }
    }
    groups.sort_by(|a, b| a.key.cmp(&b.key));
    groups
}

pub fn recommendations(r: &Record, duplicate: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    if completeness(r) < 100.0 {
        out.push("complete_metadata");
    }
    if r.copies < 3 {
        out.push("add_copies");
    }
    if !r.checksum {
        out.push("create_checksum");
    }
    if format_risk(&r.format) >= 8.0 {
        out.push("migrate_format");
    }
    if matches!(r.condition.trim().to_ascii_lowercase().as_str(), "poor" | "fragile") {
        out.push("stabilize_condition");
    }
    if duplicate {
        out.push("resolve_duplicate");
    }
    if out.is_empty() {
        out.push("monitor_periodically");
    }
    out
}

pub fn audit(records: &[Record]) -> Result<Summary, String> {
    if records.is_empty() {
        return Err("no records".into());
    }
    for r in records {
        if r.id.trim().is_empty() || r.title.trim().is_empty() {
            return Err("record without id or title".into());
        }
        if r.copies < 0 {
            return Err(format!("negative copies in {}", r.id));
        }
        if !(0..=2100).contains(&r.year) {
            return Err(format!("year out of range in {}", r.id));
        }
        if !matches!(
            r.condition.trim().to_ascii_lowercase().as_str(),
            "good" | "fair" | "poor" | "fragile"
        ) {
            return Err(format!("unknown condition in {}", r.id));
        }
    }
    let duplicates = duplicate_groups(records);
    let dup_ids: Vec<&str> = duplicates.iter().flat_map(|g| g.ids.iter().map(|s| s.as_str())).collect();
    let mut ranking: Vec<Audit> = records
        .iter()
        .map(|r| {
            let score = risk(r);
            let duplicate = dup_ids.contains(&r.id.as_str());
            Audit {
                id: r.id.clone(),
                title: r.title.clone(),
                format: r.format.clone(),
                year: r.year,
                completeness: completeness(r),
                missing: missing_fields(r),
                copies: r.copies,
                checksum: r.checksum,
                condition: r.condition.trim().to_ascii_lowercase(),
                risk: score,
                level: level(score),
                duplicate,
                recommendations: recommendations(r, duplicate),
            }
        })
        .collect();
    ranking.sort_by(|a, b| {
        b.risk.partial_cmp(&a.risk).unwrap().then_with(|| a.id.cmp(&b.id))
    });
    let n = ranking.len() as f64;
    Ok(Summary {
        count: ranking.len(),
        mean_completeness: round2(ranking.iter().map(|a| a.completeness).sum::<f64>() / n),
        mean_risk: round2(ranking.iter().map(|a| a.risk).sum::<f64>() / n),
        high_or_critical: ranking.iter().filter(|a| a.level == "high" || a.level == "critical").count(),
        without_checksum: ranking.iter().filter(|a| !a.checksum).count(),
        single_copy: ranking.iter().filter(|a| a.copies <= 1).count(),
        worst: ranking[0].id.clone(),
        duplicates,
        ranking,
    })
}

fn rec(id: &str, title: &str, format: &str, year: i64, meta: &[&str], copies: i64, checksum: bool, condition: &str) -> Record {
    Record {
        id: id.into(),
        title: title.into(),
        format: format.into(),
        year,
        metadata: meta.iter().map(|s| s.to_string()).collect(),
        copies,
        checksum,
        condition: condition.into(),
    }
}

/// Deterministic fictional demo data (reference date 2026-12-17).
pub fn demo_records() -> Vec<Record> {
    vec![
        rec("HER-001", "Harbour Festival Photographs", "TIFF", 1932,
            &["title", "creator", "date", "description", "subject", "rights", "provenance", "identifier"],
            3, true, "good"),
        rec("HER-002", "Oral History - River Workers", "WAV", 1978,
            &["title", "creator", "date", "description", "subject", "identifier"],
            2, true, "fair"),
        rec("HER-003", "Municipal Council Minutes", "PDF", 1910,
            &["title", "date", "description", "subject", "identifier"],
            1, false, "poor"),
        rec("HER-004", "Silent Newsreel Reel 12", "RealMedia", 1927,
            &["title", "date", "identifier"],
            1, false, "fragile"),
        rec("HER-005", "Harbour Festival Photographs", "JPEG", 1932,
            &["title", "date", "subject", "identifier"],
            1, false, "fair"),
        rec("HER-006", "Textile Pattern Ledger", "DOC", 1965,
            &["title", "identifier"],
            0, false, "poor"),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let missing: Vec<String> = a.missing.iter().map(|x| format!("\"{}\"", x)).collect();
            let recs: Vec<String> = a.recommendations.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"id\":\"{}\",\"title\":\"{}\",\"format\":\"{}\",\"year\":{},\"completeness\":{},\"missing\":[{}],\"copies\":{},\"checksum\":{},\"condition\":\"{}\",\"risk\":{},\"level\":\"{}\",\"duplicate\":{},\"recommendations\":[{}]}}",
                crate::json::escape(&a.id),
                crate::json::escape(&a.title),
                crate::json::escape(&a.format),
                a.year,
                a.completeness,
                missing.join(","),
                a.copies,
                a.checksum,
                a.condition,
                a.risk,
                a.level,
                a.duplicate,
                recs.join(",")
            )
        })
        .collect();
    let dups: Vec<String> = s
        .duplicates
        .iter()
        .map(|g| {
            let ids: Vec<String> = g.ids.iter().map(|x| format!("\"{}\"", crate::json::escape(x))).collect();
            format!("{{\"key\":\"{}\",\"ids\":[{}]}}", crate::json::escape(&g.key), ids.join(","))
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1307\",\"date\":\"2026-12-17\",\"count\":{},\"mean_completeness\":{},\"mean_risk\":{},\"high_or_critical\":{},\"without_checksum\":{},\"single_copy\":{},\"worst\":\"{}\",\"duplicates\":[{}],\"ranking\":[{}]}}",
        s.count,
        s.mean_completeness,
        s.mean_risk,
        s.high_or_critical,
        s.without_checksum,
        s.single_copy,
        crate::json::escape(&s.worst),
        dups.join(","),
        items.join(",")
    )
}
