//! Minimal JSON helpers (no external crates): parse record objects, escape strings.
use crate::nucleo::Record;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}


/// Position just after `"key":` — skips occurrences that are plain string
/// values (e.g. "title" inside the metadata array), so key order is free.
fn after_key(obj: &str, key: &str) -> Option<usize> {
    let pat = format!("\"{}\"", key);
    let mut from = 0;
    while let Some(rel) = obj[from..].find(&pat) {
        let i = from + rel + pat.len();
        let rest = obj[i..].trim_start();
        if let Some(after) = rest.strip_prefix(':') {
            return Some(obj.len() - after.trim_start().len());
        }
        from = i;
    }
    None
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let i = after_key(obj, key)?;
    let rest = &obj[i..];
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => return None,
            },
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let i = after_key(obj, key)?;
    let rest = &obj[i..];
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let i = after_key(obj, key)?;
    let rest = &obj[i..];
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// String array field, e.g. "metadata":["title","creator"].
fn field_str_array(obj: &str, key: &str) -> Vec<String> {
    let Some(i) = after_key(obj, key) else { return Vec::new() };
    let rest = &obj[i..];
    let Some(rest) = rest.strip_prefix('[') else { return Vec::new() };
    let Some(end) = rest.find(']') else { return Vec::new() };
    rest[..end]
        .split(',')
        .filter_map(|part| {
            let p = part.trim().strip_prefix('"')?.strip_suffix('"')?;
            Some(p.to_string())
        })
        .collect()
}

/// All brace-matched objects in the input (string-aware).
fn objects(input: &str) -> Vec<String> {
    let bytes: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    for start in 0..bytes.len() {
        if bytes[start] != '{' {
            continue;
        }
        let mut depth = 0i32;
        let mut in_str = false;
        let mut escaped = false;
        for (j, &c) in bytes.iter().enumerate().skip(start) {
            if in_str {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    in_str = false;
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        out.push(bytes[start..=j].iter().collect());
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// Parse {"records":[{...}, ...]} (also accepts a bare array).
/// Each record: id, title, format, year, metadata[], copies, checksum, condition.
pub fn parse_records(input: &str) -> Result<Vec<Record>, String> {
    let mut out = Vec::new();
    for obj in objects(input) {
        // Record objects have no nested objects; the wrapper does.
        if obj.matches('{').count() != 1 || !obj.contains("\"id\"") {
            continue;
        }
        out.push(Record {
            id: field_str(&obj, "id").ok_or("missing id")?,
            title: field_str(&obj, "title").ok_or("missing title")?,
            format: field_str(&obj, "format").unwrap_or_else(|| "unknown".into()),
            year: field_num(&obj, "year").ok_or("missing year")? as i64,
            metadata: field_str_array(&obj, "metadata"),
            copies: field_num(&obj, "copies").unwrap_or(0.0) as i64,
            checksum: field_bool(&obj, "checksum").unwrap_or(false),
            condition: field_str(&obj, "condition").unwrap_or_else(|| "fair".into()),
        });
    }
    if out.is_empty() {
        return Err("no records found".into());
    }
    Ok(out)
}
