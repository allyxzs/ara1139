//! Core of ARA 1139 Vision Plan: gradual visual-comfort break plans.
//! Comfort breaks only — this does not treat any condition and does not
//! replace an eye-care professional, a prescription or glasses.

#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub goal: String,
    pub weeks: u32,
    pub work_minutes_per_day: u32,
    pub start_break_every_min: u32,
    pub target_break_every_min: u32,
    pub break_seconds: u32,
    pub start_time: String, // "HH:MM"
}

#[derive(Debug, Clone, PartialEq)]
pub struct Week {
    pub week: u32,
    pub break_every_min: u32,
    pub breaks_per_day: u32,
    pub break_minutes_per_day: f64,
    pub focus: &'static str, // i18n key
}

#[derive(Debug, Clone, PartialEq)]
pub struct BreakSlot {
    pub time: String, // HH:MM
    pub minute_of_day: u32,
    pub seconds: u32,
    pub instruction: &'static str, // i18n key, 20-20-20 look-far
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub goal: String,
    pub weeks: Vec<Week>,
    pub schedule: Vec<BreakSlot>, // daily schedule of the final (target) week
    pub start_time: String,
    pub end_time: String,
    pub work_minutes_per_day: u32,
    pub break_seconds: u32,
    pub final_break_every_min: u32,
    pub breaks_per_day: u32,
    pub break_minutes_per_day: f64,
    pub workdays_per_week: u32,
    pub total_breaks_plan: u32,
    pub total_break_minutes_plan: f64,
    pub warnings: Vec<&'static str>, // i18n keys (warn_*)
}

pub const WORKDAYS_PER_WEEK: u32 = 5;
const FOCUSES: [&str; 5] = ["look_far", "blink", "light", "distance", "posture"];

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn parse_time(s: &str) -> Result<u32, String> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    if parts.len() != 2 { return Err("startTime must be HH:MM".into()); }
    let h: u32 = parts[0].parse().map_err(|_| "startTime must be HH:MM")?;
    let m: u32 = parts[1].parse().map_err(|_| "startTime must be HH:MM")?;
    if h > 23 || m > 59 { return Err("startTime out of range".into()); }
    Ok(h * 60 + m)
}

pub fn fmt_time(minute_of_day: u32) -> String {
    format!("{:02}:{:02}", minute_of_day / 60, minute_of_day % 60)
}

/// Breaks strictly inside the work block: first after one interval,
/// none at the exact end of the block.
pub fn breaks_per_day(work_minutes: u32, every_min: u32) -> u32 {
    if every_min == 0 || work_minutes <= every_min { return 0; }
    (work_minutes - 1) / every_min
}

/// Weekly interval: linear from start (week 1) to target (final week),
/// rounded, monotonic non-increasing. A 1-week plan goes straight to target.
pub fn interval_for_week(input: &Input, week: u32) -> u32 {
    if input.weeks <= 1 { return input.target_break_every_min; }
    let t = (week - 1) as f64 / (input.weeks - 1) as f64;
    let v = input.start_break_every_min as f64
        + (input.target_break_every_min as f64 - input.start_break_every_min as f64) * t;
    (v.round() as u32).clamp(input.target_break_every_min, input.start_break_every_min)
}

pub fn validate(input: &Input) -> Result<u32, String> {
    let goal = input.goal.trim();
    if goal.is_empty() { return Err("goal is required".into()); }
    if goal.chars().count() > 120 { return Err("goal too long (max 120 chars)".into()); }
    if !(1..=12).contains(&input.weeks) { return Err("weeks must be 1..=12".into()); }
    if !(30..=960).contains(&input.work_minutes_per_day) {
        return Err("workMinutesPerDay must be 30..=960".into());
    }
    if !(10..=90).contains(&input.start_break_every_min) {
        return Err("startBreakEveryMin must be 10..=90".into());
    }
    if !(10..=90).contains(&input.target_break_every_min) {
        return Err("targetBreakEveryMin must be 10..=90".into());
    }
    if input.target_break_every_min > input.start_break_every_min {
        return Err("targetBreakEveryMin must be <= startBreakEveryMin (interval shortens gradually)".into());
    }
    if !(10..=300).contains(&input.break_seconds) {
        return Err("breakSeconds must be 10..=300".into());
    }
    let start = parse_time(&input.start_time)?;
    if start + input.work_minutes_per_day > 24 * 60 {
        return Err("work block must end by 24:00".into());
    }
    Ok(start)
}

pub fn build_plan(input: &Input) -> Result<Plan, String> {
    let start = validate(input)?;
    let mut weeks = Vec::new();
    let mut prev = u32::MAX;
    for w in 1..=input.weeks {
        // enforce monotonic non-increasing even after rounding
        let every = interval_for_week(input, w).min(prev);
        prev = every;
        let breaks = breaks_per_day(input.work_minutes_per_day, every);
        weeks.push(Week {
            week: w,
            break_every_min: every,
            breaks_per_day: breaks,
            break_minutes_per_day: round2(breaks as f64 * input.break_seconds as f64 / 60.0),
            focus: FOCUSES[((w - 1) as usize) % FOCUSES.len()],
        });
    }
    let final_week = weeks.last().unwrap().clone();
    let mut schedule = Vec::new();
    let mut t = start + final_week.break_every_min;
    while t < start + input.work_minutes_per_day {
        schedule.push(BreakSlot {
            time: fmt_time(t),
            minute_of_day: t,
            seconds: input.break_seconds,
            instruction: "look_far",
        });
        t += final_week.break_every_min;
    }
    let total_breaks_plan: u32 =
        weeks.iter().map(|w| w.breaks_per_day).sum::<u32>() * WORKDAYS_PER_WEEK;
    let mut warnings = Vec::new();
    if input.target_break_every_min > 30 { warnings.push("interval_long"); }
    if input.work_minutes_per_day > 600 { warnings.push("long_day"); }
    if input.break_seconds < 20 { warnings.push("short_break"); }
    Ok(Plan {
        goal: input.goal.trim().to_string(),
        weeks,
        breaks_per_day: schedule.len() as u32,
        schedule,
        start_time: fmt_time(start),
        end_time: fmt_time(start + input.work_minutes_per_day),
        work_minutes_per_day: input.work_minutes_per_day,
        break_seconds: input.break_seconds,
        final_break_every_min: final_week.break_every_min,
        break_minutes_per_day: final_week.break_minutes_per_day,
        workdays_per_week: WORKDAYS_PER_WEEK,
        total_breaks_plan,
        total_break_minutes_plan: round2(
            total_breaks_plan as f64 * input.break_seconds as f64 / 60.0),
        warnings,
    })
}

pub fn demo_input() -> Input {
    Input {
        goal: "Look far more often during screen work".into(),
        weeks: 6,
        work_minutes_per_day: 480,
        start_break_every_min: 45,
        target_break_every_min: 20,
        break_seconds: 20,
        start_time: "09:00".into(),
    }
}

pub fn plan_json(p: &Plan) -> String {
    let weeks: Vec<String> = p.weeks.iter().map(|w| format!(
        "{{\"week\":{},\"breakEveryMin\":{},\"breaksPerDay\":{},\"breakMinutesPerDay\":{},\"focus\":\"{}\"}}",
        w.week, w.break_every_min, w.breaks_per_day, w.break_minutes_per_day, w.focus
    )).collect();
    let sched: Vec<String> = p.schedule.iter().map(|b| format!(
        "{{\"time\":\"{}\",\"seconds\":{},\"instruction\":\"{}\"}}",
        b.time, b.seconds, b.instruction
    )).collect();
    let warns: Vec<String> = p.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!(
        "{{\"agent\":\"ara1139\",\"date\":\"2026-12-17\",\"goal\":\"{}\",\"startTime\":\"{}\",\"endTime\":\"{}\",\"workMinutesPerDay\":{},\"breakSeconds\":{},\"finalBreakEveryMin\":{},\"breaksPerDay\":{},\"breakMinutesPerDay\":{},\"workdaysPerWeek\":{},\"totalBreaksPlan\":{},\"totalBreakMinutesPlan\":{},\"weeks\":[{}],\"schedule\":[{}],\"warnings\":[{}]}}",
        crate::json::escape(&p.goal), p.start_time, p.end_time, p.work_minutes_per_day,
        p.break_seconds, p.final_break_every_min, p.breaks_per_day, p.break_minutes_per_day,
        p.workdays_per_week, p.total_breaks_plan, p.total_break_minutes_plan,
        weeks.join(","), sched.join(","), warns.join(",")
    )
}
