//! Formatting and parsing helpers shared by the UI.

const MONTHS: [&str; 12] = [
    "gennaio",
    "febbraio",
    "marzo",
    "aprile",
    "maggio",
    "giugno",
    "luglio",
    "agosto",
    "settembre",
    "ottobre",
    "novembre",
    "dicembre",
];
const MONTHS_TITLE: [&str; 12] = [
    "Gennaio",
    "Febbraio",
    "Marzo",
    "Aprile",
    "Maggio",
    "Giugno",
    "Luglio",
    "Agosto",
    "Settembre",
    "Ottobre",
    "Novembre",
    "Dicembre",
];
const WEEKDAYS: [&str; 7] = [
    "domenica",
    "lunedì",
    "martedì",
    "mercoledì",
    "giovedì",
    "venerdì",
    "sabato",
];

/// Formats an integer with Italian thousands separators (`1.200`).
pub fn fmt_int(value: i64) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if negative {
        format!("-{out}")
    } else {
        out
    }
}

/// Formats a number as a dollar amount (`$ 1.200`), optionally compact (`$ 12,5k`).
pub fn fmt_money(value: f64, compact: bool) -> String {
    let value = if value.is_finite() { value } else { 0.0 };
    if compact {
        let abs = value.abs();
        if abs >= 1_000_000.0 {
            return format!("$ {}M", decimal_comma(value / 1_000_000.0, 1));
        }
        if abs >= 10_000.0 {
            return format!("$ {}k", decimal_comma(value / 1_000.0, 1));
        }
    }
    let rounded = (value * 100.0).round() / 100.0;
    if (rounded.fract()).abs() < f64::EPSILON {
        format!("$ {}", fmt_int(rounded as i64))
    } else {
        let integer = rounded.trunc() as i64;
        let cents = (rounded.fract().abs() * 100.0).round() as i64;
        format!("$ {},{:02}", fmt_int(integer), cents)
    }
}

fn decimal_comma(value: f64, decimals: usize) -> String {
    let fixed = format!("{value:.decimals$}");
    fixed.replace('.', ",")
}

/// Normalizes the value input into a positive, two-decimal dollar amount.
pub fn parse_dollar(raw: &str) -> Option<f64> {
    let trimmed: String = raw
        .trim()
        .chars()
        .filter(|ch| *ch != '$' && !ch.is_whitespace())
        .collect();
    if trimmed.is_empty() {
        return None;
    }
    let cleaned = if trimmed.contains(',') && !trimmed.contains('.') {
        trimmed.replace(',', ".")
    } else {
        trimmed.replace(',', "")
    };
    let value = cleaned.parse::<f64>().ok()?;
    if value.is_finite() && value > 0.0 {
        Some((value * 100.0).round() / 100.0)
    } else {
        None
    }
}

/// Formats an ISO date `YYYY-MM-DD` as `lunedì 28 dicembre 2026`.
pub fn fmt_date_long(iso: &str) -> String {
    let Some((year, month, day)) = split_date(iso) else {
        return iso.to_string();
    };
    let weekday = weekday_index(year, month, day);
    format!(
        "{} {} {} {}",
        WEEKDAYS[weekday],
        day,
        MONTHS[(month as usize).saturating_sub(1).min(11)],
        year
    )
}

/// Formats an ISO date as `28 dic`.
pub fn fmt_date_short(iso: &str) -> String {
    let Some((_, month, day)) = split_date(iso) else {
        return iso.to_string();
    };
    let name = MONTHS_TITLE[(month as usize).saturating_sub(1).min(11)];
    let short: String = name.chars().take(3).collect();
    format!("{day} {}", short.to_lowercase())
}

/// Formats a month as `Dicembre 2026`.
pub fn month_label(year: i32, month: u32) -> String {
    let name = MONTHS_TITLE[(month as usize).saturating_sub(1).min(11)];
    format!("{name} {year}")
}

fn split_date(iso: &str) -> Option<(i32, u32, u32)> {
    let mut parts = iso.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day = parts.next()?.get(..2)?.parse::<u32>().ok()?;
    Some((year, month, day))
}

fn weekday_index(year: i32, month: u32, day: u32) -> usize {
    let date = js_sys::Date::new_with_year_month_day(year as u32, month as i32 - 1, day as i32);
    date.get_day() as usize % 7
}

/// Adds `delta` days to an ISO date.
pub fn add_days(iso: &str, delta: i64) -> String {
    let Some((year, month, day)) = split_date(iso) else {
        return iso.to_string();
    };
    let date = js_sys::Date::new_with_year_month_day(year as u32, month as i32 - 1, day as i32);
    date.set_date((date.get_date() as i64 + delta) as u32);
    format!(
        "{:04}-{:02}-{:02}",
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date()
    )
}

/// Returns today's local date as `YYYY-MM-DD`.
pub fn today_iso() -> String {
    let date = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date()
    )
}

/// Returns the current local year.
pub fn current_year() -> i32 {
    js_sys::Date::new_0().get_full_year() as i32
}

/// Returns the Monday of the week containing the given ISO date.
pub fn monday_of(iso: &str) -> String {
    let Some((year, month, day)) = split_date(iso) else {
        return iso.to_string();
    };
    let date = js_sys::Date::new_with_year_month_day(year as u32, month as i32 - 1, day as i32);
    let day_of_week = date.get_day() as i64;
    let offset = (day_of_week + 6) % 7;
    add_days(iso, -offset)
}

/// Formats a week starting on Monday as `23 – 29 dic`.
pub fn fmt_week_label(week_start_iso: &str) -> String {
    let monday = monday_of(week_start_iso);
    let sunday = add_days(&monday, 6);
    format!("{} – {}", fmt_date_short(&monday), fmt_date_short(&sunday))
}

/// Formats a dollar amount for use as a plain numeric input value.
pub fn plain_money(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return String::new();
    }
    let rounded = (value * 100.0).round() / 100.0;
    if rounded.fract().abs() < f64::EPSILON {
        format!("{}", rounded as i64)
    } else {
        format!("{:.2}", rounded)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

/// Returns the first two meaningful letters of the session email.
pub fn initials(email: &str) -> String {
    let local = email.split('@').next().unwrap_or("utente");
    let parts: Vec<&str> = local
        .split(['.', '-', '_', ' '])
        .filter(|part| !part.is_empty())
        .collect();
    let initials: String = if parts.len() >= 2 {
        parts[0].chars().chain(parts[1].chars()).take(2).collect()
    } else {
        local.chars().take(2).collect()
    };
    if initials.is_empty() {
        "UT".to_string()
    } else {
        initials.to_uppercase()
    }
}

/// Returns a time-of-day greeting based on the local clock.
pub fn greeting() -> &'static str {
    let hour = js_sys::Date::new_0().get_hours();
    match hour {
        0..=5 => "Buonanotte",
        6..=11 => "Buongiorno",
        12..=17 => "Buon pomeriggio",
        _ => "Buonasera",
    }
}

/// Returns the current pathname.
pub fn current_path() -> String {
    web_sys::window()
        .and_then(|window| window.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string())
}

/// Builds a `<style>` variable string for stagger delays.
pub fn stagger(index: usize) -> String {
    format!("--i:{}", index.min(40))
}

/// Used by `toast` to keep DOM ids unique.
pub fn static_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Escapes text when a raw HTML string is needed.
pub fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
