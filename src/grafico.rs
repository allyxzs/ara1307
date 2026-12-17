use crate::nucleo::{audit, Record};

/// Preservation-risk bars per record, deterministic byte-for-byte.
pub fn chart_svg(records: &[Record]) -> String {
    let s = audit(records).expect("demo records are valid");
    let colors = |lvl: &str| match lvl {
        "critical" => "#f87171",
        "high" => "#fb923c",
        "moderate" => "#38bdf8",
        _ => "#34d399",
    };
    let height = 120 + s.ranking.len() * 62;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Preservation risk by record\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#050d1f\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#dbeafe\">ARA 1307 — Preservation risk by record (0-100)</text>\n",
        height
    ));
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 80 + i * 62;
        let w = a.risk / 100.0 * 500.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#93c5fd\">{}</text>",
            y + 22,
            a.id
        ));
        out.push_str(&format!(
            "<rect x=\"170\" y=\"{}\" width=\"500\" height=\"32\" rx=\"8\" fill=\"#12294d\"/>",
            y
        ));
        out.push_str(&format!(
            "<rect x=\"170\" y=\"{}\" width=\"{:.1}\" height=\"32\" rx=\"8\" fill=\"{}\"/>",
            y,
            w,
            colors(a.level)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {} · metadata {:.0}%</text>\n",
            182.0 + w,
            y + 22,
            a.risk,
            a.level,
            a.completeness
        ));
    }
    out.push_str("</svg>\n");
    out
}
