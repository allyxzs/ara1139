use crate::nucleo::{build_plan, Input};

/// Weekly break-interval bars (dawn pink -> blue), deterministic byte-for-byte.
pub fn chart_svg(input: &Input) -> String {
    let p = build_plan(input).expect("demo input is valid");
    let max_every = p.weeks.iter().map(|w| w.break_every_min).max().unwrap_or(1) as f64;
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Break interval by week\">\n");
    out.push_str("<defs><linearGradient id=\"dawn\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\"><stop offset=\"0\" stop-color=\"#f472b6\"/><stop offset=\"0.55\" stop-color=\"#a78bfa\"/><stop offset=\"1\" stop-color=\"#38bdf8\"/></linearGradient></defs>\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#0d1026\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#fdf4ff\">ARA 1139 — Break interval by week (min, shorter = more breaks)</text>\n");
    let n = p.weeks.len() as f64;
    let slot = 800.0 / n;
    for (i, w) in p.weeks.iter().enumerate() {
        let x = 40.0 + i as f64 * slot;
        let bw = (slot - 18.0).min(90.0);
        let h = w.break_every_min as f64 / max_every * 290.0;
        let y = 390.0 - h;
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"12\" fill=\"url(#dawn)\" opacity=\"{:.2}\"/>",
            x, y, bw, h, 0.55 + 0.45 * (i as f64 + 1.0) / n
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"20\" font-weight=\"700\" fill=\"#ffffff\">{}</text>",
            x + 6.0, y - 10.0, w.break_every_min
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"418\" font-family=\"monospace\" font-size=\"15\" fill=\"#fbcfe8\">W{} · {}/day</text>\n",
            x, w.week, w.breaks_per_day
        ));
    }
    out.push_str("</svg>\n");
    out
}
