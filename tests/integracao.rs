use ara1307::grafico::chart_svg;
use ara1307::json::parse_records;
use ara1307::nucleo::{
    audit, completeness, demo_records, duplicate_groups, format_risk, level, missing_fields,
    recommendations, risk, summary_json, Record,
};
use ara1307::web::PAGE;
use std::collections::BTreeSet;

fn rec(id: &str, meta: &[&str], copies: i64, checksum: bool, condition: &str, format: &str) -> Record {
    Record {
        id: id.into(),
        title: format!("Title {}", id),
        format: format.into(),
        year: 1950,
        metadata: meta.iter().map(|s| s.to_string()).collect(),
        copies,
        checksum,
        condition: condition.into(),
    }
}

#[test]
fn demo_audit_ranking_and_duplicates() {
    let s = audit(&demo_records()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.worst, "HER-006");
    assert!(s.ranking[0].risk > s.ranking[5].risk);
    assert_eq!(s.duplicates.len(), 1);
    assert_eq!(s.duplicates[0].ids, vec!["HER-001", "HER-005"]);
    assert_eq!(s.without_checksum, 4);
    assert_eq!(s.single_copy, 4);
    let her001 = s.ranking.iter().find(|a| a.id == "HER-001").unwrap();
    assert_eq!(her001.completeness, 100.0);
    assert!(her001.missing.is_empty());
    assert!(her001.duplicate);
}

#[test]
fn completeness_and_missing() {
    let r = rec("X-1", &["title", "date", "identifier"], 3, true, "good", "TIFF");
    assert_eq!(completeness(&r), 37.5);
    assert_eq!(missing_fields(&r).len(), 5);
    assert!(missing_fields(&r).contains(&"rights"));
    let full = rec(
        "X-2",
        &["title", "creator", "date", "description", "subject", "rights", "provenance", "identifier"],
        3,
        true,
        "good",
        "TIFF",
    );
    assert_eq!(completeness(&full), 100.0);
}

#[test]
fn risk_components_and_levels() {
    let perfect = rec(
        "P-1",
        &["title", "creator", "date", "description", "subject", "rights", "provenance", "identifier"],
        4,
        true,
        "good",
        "TIFF",
    );
    assert_eq!(risk(&perfect), 3.0 - 3.0); // zero risk
    let worst = rec("W-1", &[], 0, false, "fragile", "SWF");
    assert_eq!(risk(&worst), 100.0);
    assert_eq!(level(100.0), "critical");
    assert_eq!(level(45.0), "high");
    assert_eq!(level(25.0), "moderate");
    assert_eq!(level(10.0), "low");
    assert_eq!(format_risk("TIFF"), 0.0);
    assert_eq!(format_risk("doc"), 15.0);
    assert_eq!(format_risk("XYZ"), 8.0);
}

#[test]
fn recommendations_rules() {
    let r = rec("R-1", &["title"], 1, false, "poor", "DOC");
    let recs = recommendations(&r, true);
    for code in [
        "complete_metadata",
        "add_copies",
        "create_checksum",
        "migrate_format",
        "stabilize_condition",
        "resolve_duplicate",
    ] {
        assert!(recs.contains(&code), "missing {code}");
    }
    let ok = rec(
        "R-2",
        &["title", "creator", "date", "description", "subject", "rights", "provenance", "identifier"],
        3,
        true,
        "good",
        "WAV",
    );
    assert_eq!(recommendations(&ok, false), vec!["monitor_periodically"]);
}

#[test]
fn duplicate_by_id() {
    let a = rec("DUP", &["title"], 1, false, "fair", "PDF");
    let mut b = rec("DUP", &["title"], 1, false, "fair", "PDF");
    b.title = "Another title".into();
    b.year = 1999;
    let groups = duplicate_groups(&[a, b]);
    assert!(groups.iter().any(|g| g.key == "id:DUP"));
}

#[test]
fn errors() {
    assert!(audit(&[]).is_err());
    let mut bad = rec("B-1", &["title"], 1, false, "melted", "PDF");
    assert!(audit(&[bad.clone()]).is_err());
    bad.condition = "good".into();
    bad.copies = -1;
    assert!(audit(&[bad]).is_err());
    assert!(parse_records("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/registros.json").unwrap();
    let records = parse_records(&raw).unwrap();
    assert_eq!(records.len(), 6);
    assert_eq!(records[0].metadata.len(), 8);
    let s = audit(&records).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"worst\":\"HER-006\""));
    assert!(json.contains("\"duplicates\":[{\"key\":\"harbour festival photographs (1932)\""));
    // Bare array also parses.
    let bare = parse_records(
        "[{\"id\":\"A-1\",\"title\":\"T\",\"format\":\"CSV\",\"year\":2001,\"metadata\":[\"title\"],\"copies\":2,\"checksum\":true,\"condition\":\"good\"}]",
    )
    .unwrap();
    assert_eq!(bare.len(), 1);
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_records()), chart_svg(&demo_records()));
    assert!(chart_svg(&demo_records()).contains("HER-006"));
}

/// Extract the key set of one language dictionary from the page.
fn dict_keys(lang: &str) -> BTreeSet<String> {
    let marker = format!("\n{}:{{", lang);
    let start = PAGE.find(&marker).unwrap_or_else(|| panic!("dict {lang}")) + marker.len();
    let rest = &PAGE[start..];
    // Each dictionary is a single line.
    let end = rest.find('\n').unwrap_or(rest.len());
    let body = &rest[..end];
    let mut keys = BTreeSet::new();
    for part in body.split("\",") {
        if let Some((k, _)) = part.split_once(":\"") {
            let key = k.trim().trim_start_matches('{');
            if !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                keys.insert(key.to_string());
            }
        }
    }
    keys
}

#[test]
fn trilingual_page_same_keys() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1307-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en");
    let pt = dict_keys("pt");
    let es = dict_keys("es");
    assert!(en.len() >= 30, "en keys: {}", en.len());
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
    for key in ["title", "subtitle", "drawers", "auditbtn", "limits", "complete_metadata"] {
        assert!(en.contains(key), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg", "13070"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
