use ara1307::grafico::chart_svg;
use ara1307::json::parse_records;
use ara1307::nucleo::{audit, demo_records, summary_json, Summary};
use ara1307::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1307 — Arquivo de Patrimônio Cultural (demo, 2026-12-17)",
        "es" => "ARA 1307 — Archivo de Patrimonio Cultural (demo, 2026-12-17)",
        _ => "ARA 1307 — Cultural Heritage Archive (demo, 2026-12-17)",
    };
    println!("{}", title);
    for a in &s.ranking {
        println!(
            "- {:<8} risk {:>6.2} {:<8} metadata {:>5.1}% copies {} checksum {} {}{} -> {}",
            a.id,
            a.risk,
            a.level,
            a.completeness,
            a.copies,
            if a.checksum { "yes" } else { "no" },
            a.condition,
            if a.duplicate { " [duplicate?]" } else { "" },
            a.recommendations.join(", ")
        );
    }
    for g in &s.duplicates {
        println!("duplicate group: {} -> {}", g.key, g.ids.join(", "));
    }
    println!(
        "{} records · mean metadata {:.2}% · mean risk {:.2} · {} high/critical · {} without checksum · worst {}",
        s.count, s.mean_completeness, s.mean_risk, s.high_or_critical, s.without_checksum, s.worst
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13070").expect("bind 127.0.0.1:13070");
    println!("ARA 1307 Cultural Heritage Archive at http://127.0.0.1:13070");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1307\",\"porta\":13070}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = audit(&demo_records()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/audit") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_records(body).and_then(|r| audit(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1307::json::escape(&e)),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1307 1.0.0"),
        "demo" => show(&audit(&demo_records()).unwrap(), lang),
        "audit" | "auditar" => {
            let path = args.get(1).expect("usage: ara1307 audit exemplo/registros.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let records = parse_records(&raw).expect("parse records");
            show(&audit(&records).expect("audit"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_records())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | audit <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
