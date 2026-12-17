use ara1139::grafico::chart_svg;
use ara1139::json::parse_input;
use ara1139::nucleo::{
    breaks_per_day, build_plan, demo_input, fmt_time, interval_for_week, parse_time, plan_json,
    Input,
};
use ara1139::web::PAGE;
use std::io::{Read, Write};

fn input() -> Input { demo_input() }

#[test]
fn demo_progression_shortens_to_target() {
    let p = build_plan(&input()).unwrap();
    let intervals: Vec<u32> = p.weeks.iter().map(|w| w.break_every_min).collect();
    assert_eq!(intervals, vec![45, 40, 35, 30, 25, 20]);
    assert!(intervals.windows(2).all(|w| w[0] >= w[1]));
    assert_eq!(p.final_break_every_min, 20);
    assert_eq!(p.weeks[5].breaks_per_day, 23);
    assert_eq!(p.weeks[0].breaks_per_day, 10);
}

#[test]
fn daily_schedule_times() {
    let p = build_plan(&input()).unwrap();
    assert_eq!(p.start_time, "09:00");
    assert_eq!(p.end_time, "17:00");
    assert_eq!(p.schedule.len(), 23);
    assert_eq!(p.schedule.first().unwrap().time, "09:20");
    assert_eq!(p.schedule.last().unwrap().time, "16:40");
    assert!(p.schedule.iter().all(|b| b.seconds == 20 && b.instruction == "look_far"));
    assert_eq!(p.break_minutes_per_day, 7.67);
}

#[test]
fn totals_assume_five_workdays() {
    let p = build_plan(&input()).unwrap();
    // breaks/day by week: 10,11,13,15,19,23 = 91 -> x5 days
    assert_eq!(p.total_breaks_plan, 455);
    assert_eq!(p.total_break_minutes_plan, 151.67);
    assert_eq!(p.workdays_per_week, 5);
}

#[test]
fn breaks_strictly_inside_block() {
    assert_eq!(breaks_per_day(480, 20), 23); // none at exact end
    assert_eq!(breaks_per_day(60, 60), 0);
    assert_eq!(breaks_per_day(61, 60), 1);
    assert_eq!(breaks_per_day(480, 45), 10);
}

#[test]
fn single_week_goes_to_target_and_equal_interval_ok() {
    let mut i = input();
    i.weeks = 1;
    assert_eq!(interval_for_week(&i, 1), 20);
    let mut j = input();
    j.start_break_every_min = 20;
    let p = build_plan(&j).unwrap();
    assert!(p.weeks.iter().all(|w| w.break_every_min == 20));
}

#[test]
fn validations_and_caps() {
    let cases: Vec<Box<dyn Fn(&mut Input)>> = vec![
        Box::new(|i| i.goal = "  ".into()),
        Box::new(|i| i.goal = "x".repeat(121)),
        Box::new(|i| i.weeks = 0),
        Box::new(|i| i.weeks = 13),
        Box::new(|i| i.work_minutes_per_day = 29),
        Box::new(|i| i.work_minutes_per_day = 961),
        Box::new(|i| i.start_break_every_min = 9),
        Box::new(|i| i.target_break_every_min = 91),
        Box::new(|i| i.target_break_every_min = 46), // target > start
        Box::new(|i| i.break_seconds = 9),
        Box::new(|i| i.break_seconds = 301),
        Box::new(|i| i.start_time = "9h00".into()),
        Box::new(|i| i.start_time = "24:00".into()),
        Box::new(|i| i.start_time = "20:00".into()), // 480 min crosses midnight
    ];
    for mutate in cases {
        let mut i = input();
        mutate(&mut i);
        assert!(build_plan(&i).is_err());
    }
}

#[test]
fn warnings() {
    let mut i = input();
    i.start_break_every_min = 60;
    i.target_break_every_min = 45;
    i.break_seconds = 15;
    i.work_minutes_per_day = 660;
    i.start_time = "08:00".into();
    let p = build_plan(&i).unwrap();
    assert_eq!(p.warnings, vec!["interval_long", "long_day", "short_break"]);
    assert!(build_plan(&input()).unwrap().warnings.is_empty());
}

#[test]
fn time_helpers() {
    assert_eq!(parse_time("09:30").unwrap(), 570);
    assert_eq!(fmt_time(570), "09:30");
    assert!(parse_time("12:60").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/plano.json").unwrap();
    let parsed = parse_input(&raw).unwrap();
    assert_eq!(parsed, input());
    let p = build_plan(&parsed).unwrap();
    let j = plan_json(&p);
    assert!(j.contains("\"agent\":\"ara1139\""));
    assert!(j.contains("\"finalBreakEveryMin\":20"));
    assert!(j.contains("\"time\":\"09:20\""));
    assert!(parse_input("{}").is_err());
    assert!(parse_input("not json").is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&input()), chart_svg(&input()));
    assert!(chart_svg(&input()).contains("W6 · 23/day"));
}

#[test]
fn trilingual_page_same_keys() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1139-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "/api/demo", "/api/plan", "horizon", "timeline"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "horizon", "progression", "schedule", "week",
                "every", "min", "breaks_day", "break_min_day", "focus", "build",
                "goal", "weeks", "work_day", "start_every", "target_every",
                "break_sec", "start_time", "total_breaks", "total_minutes",
                "final_interval", "rule", "rule_text", "days_note", "limits",
                "ok", "err", "look_far", "blink", "light", "distance", "posture",
                "warn_interval_long", "warn_long_day", "warn_short_break",
                "warnings", "none", "at", "seconds"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key} must exist in en/pt/es");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "11390", "/api/plan"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}

fn http(req: &str) -> String {
    let mut s = std::net::TcpStream::connect("127.0.0.1:11390").unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn server_health_demo_plan() {
    let bin = env!("CARGO_BIN_EXE_ara1139");
    let mut child = std::process::Command::new(bin)
        .arg("serve")
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut up = false;
    for _ in 0..100 {
        if std::net::TcpStream::connect("127.0.0.1:11390").is_ok() { up = true; break; }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(up, "server did not start on 127.0.0.1:11390");
    let health = http("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara1139\",\"porta\":11390}"), "{health}");
    let demo = http("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"finalBreakEveryMin\":20"), "{demo}");
    let body = std::fs::read_to_string("exemplo/plano.json").unwrap();
    let post = http(&format!(
        "POST /api/plan HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        body.len(), body));
    assert!(post.contains("\"totalBreaksPlan\":455"), "{post}");
    let bad = http("POST /api/plan HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\n{}");
    assert!(bad.contains("400"), "{bad}");
    let page = http("GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(page.contains("Vision Plan") || page.contains("ara1139-lang"));
    child.kill().unwrap();
    let _ = child.wait();
}
