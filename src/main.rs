use ara1139::grafico::chart_svg;
use ara1139::json::parse_input;
use ara1139::nucleo::{build_plan, demo_input, plan_json, Plan};
use ara1139::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn focus_label(key: &str, lang: &str) -> &'static str {
    match (key, lang) {
        ("look_far", "pt") => "olhe para longe (6 m)",
        ("look_far", "es") => "mira a lo lejos (6 m)",
        ("look_far", _) => "look far away (20 ft / 6 m)",
        ("blink", "pt") => "pisque devagar e por completo",
        ("blink", "es") => "parpadea despacio y por completo",
        ("blink", _) => "blink slowly and fully",
        ("light", "pt") => "confira luz e reflexo",
        ("light", "es") => "revisa luz y reflejos",
        ("light", _) => "check light and glare",
        ("distance", "pt") => "confira a distância da tela",
        ("distance", "es") => "revisa la distancia de la pantalla",
        ("distance", _) => "check screen distance",
        (_, "pt") => "relaxe os ombros, recoste-se",
        (_, "es") => "relaja los hombros, recuéstate",
        _ => "relax shoulders, sit back",
    }
}

fn show(p: &Plan, lang: &str) {
    let (title, week, every, breaks, schedule, total, note, breaks_word, days_word) = match lang {
        "pt" => ("ARA 1139 — Plano de Visão (demo, 2026-12-17)", "Semana", "a cada",
                 "pausas/dia", "Agenda diária (semana final)", "Total do plano",
                 "Pausas de conforto visual; não substitui oftalmologista, prescrição ou óculos.", "pausas", "dias úteis/semana"),
        "es" => ("ARA 1139 — Plan de Visión (demo, 2026-12-17)", "Semana", "cada",
                 "pausas/día", "Agenda diaria (semana final)", "Total del plan",
                 "Pausas de confort visual; no sustituye a un oftalmólogo, una receta ni las gafas.", "pausas", "días laborables/semana"),
        _ => ("ARA 1139 — Vision Plan (demo, 2026-12-17)", "Week", "every",
              "breaks/day", "Daily schedule (final week)", "Plan total",
              "Visual-comfort breaks only; not a substitute for an eye doctor, prescription or glasses.", "breaks", "workdays/week"),
    };
    println!("{}", title);
    println!("{} · {} -> {} · {} min/day", p.goal, p.start_time, p.end_time, p.work_minutes_per_day);
    for w in &p.weeks {
        println!("- {} {}: {} {} min · {} {} · {:.2} min/day · {}",
            week, w.week, every, w.break_every_min, w.breaks_per_day, breaks,
            w.break_minutes_per_day, focus_label(w.focus, lang));
    }
    let times: Vec<&str> = p.schedule.iter().map(|b| b.time.as_str()).collect();
    println!("{} ({}s): {}", schedule, p.break_seconds, times.join(" "));
    println!("{}: {} {} · {:.2} min ({} {})",
        total, p.total_breaks_plan, breaks_word, p.total_break_minutes_plan, p.workdays_per_week, days_word);
    if !p.warnings.is_empty() {
        println!("warnings: {}", p.warnings.join(", "));
    }
    println!("{}", note);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11390").expect("bind 127.0.0.1:11390");
    println!("ARA 1139 Vision Plan at http://127.0.0.1:11390");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1139\",\"porta\":11390}");
        } else if first.starts_with("GET /api/demo") {
            let p = build_plan(&demo_input()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &plan_json(&p));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body).and_then(|i| build_plan(&i)) {
                Ok(p) => respond(&mut stream, "200 OK", "application/json", &plan_json(&p)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1139::json::escape(&e))),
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
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1139 1.0.0"),
        "demo" => show(&build_plan(&demo_input()).unwrap(), lang),
        "plan" | "plano" => {
            let path = args.get(1).expect("usage: ara1139 plan exemplo/plano.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let input = parse_input(&raw).expect("parse plan input");
            show(&build_plan(&input).expect("build plan"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_input())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
