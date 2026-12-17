//! Minimal JSON helpers (no external crates) for the plan input object.
use crate::nucleo::Input;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
        .replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    // honor backslash escapes while scanning for the closing quote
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
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else { break; }
    }
    rest[..end].parse().ok()
}

fn field_u32(obj: &str, key: &str) -> Result<u32, String> {
    let v = field_num(obj, key).ok_or_else(|| format!("missing {}", key))?;
    if v < 0.0 || v.fract() != 0.0 || v > 100_000.0 {
        return Err(format!("{} must be a whole number", key));
    }
    Ok(v as u32)
}

/// Parse {"goal":..., "weeks":..., "workMinutesPerDay":..., ...}.
pub fn parse_input(input: &str) -> Result<Input, String> {
    if !input.contains('{') { return Err("expected a JSON object".into()); }
    Ok(Input {
        goal: field_str(input, "goal").ok_or("missing goal")?,
        weeks: field_u32(input, "weeks")?,
        work_minutes_per_day: field_u32(input, "workMinutesPerDay")?,
        start_break_every_min: field_u32(input, "startBreakEveryMin")?,
        target_break_every_min: field_u32(input, "targetBreakEveryMin")?,
        break_seconds: field_u32(input, "breakSeconds")?,
        start_time: field_str(input, "startTime").ok_or("missing startTime")?,
    })
}
