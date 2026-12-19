//! JavaScript `Number(string)`, for the cases the old routes meet through `z.coerce.number()`.
//!
//! WHY: the old backend coerces path and query values with `Number()`, so "  7 ", "7.0" and
//! "0x7" all read as 7, and "" reads as 0. A plain Rust `parse::<i64>()` would answer
//! differently and break parity on odd but valid input.

/// `Number(s)`; `None` stands for NaN.
pub fn js_number(raw: &str) -> Option<f64> {
    let s = raw.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if s.is_empty() {
        return Some(0.0);
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(digits) = s.strip_prefix(prefix) {
            return u64::from_str_radix(digits, radix).ok().map(|n| n as f64);
        }
    }
    match s {
        "Infinity" | "+Infinity" => return Some(f64::INFINITY),
        "-Infinity" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    // Rust accepts "inf", "nan" and "infinity" in any case; JavaScript does not.
    let unsigned = s.trim_start_matches(['+', '-']);
    if !unsigned.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    s.parse::<f64>().ok()
}

/// `z.coerce.number().int().positive()`, plus an optional `.max()`.
pub fn positive_int(raw: &str, max: Option<f64>) -> Option<i64> {
    let n = js_number(raw)?;
    let ok = n.is_finite() && n.fract() == 0.0 && n > 0.0 && max.is_none_or(|m| n <= m);
    (ok && n <= 9_007_199_254_740_991.0).then_some(n as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coerces_like_javascript() {
        assert_eq!(js_number(" 7 "), Some(7.0));
        assert_eq!(js_number("7.0"), Some(7.0));
        assert_eq!(js_number("0x10"), Some(16.0));
        assert_eq!(js_number("1e2"), Some(100.0));
        assert_eq!(js_number(""), Some(0.0));
        assert_eq!(js_number("abc"), None);
        assert_eq!(js_number("inf"), None);
        assert_eq!(js_number("NaN"), None);
        assert_eq!(js_number("12px"), None);
    }

    #[test]
    fn positive_int_follows_zod() {
        assert_eq!(positive_int("3", None), Some(3));
        assert_eq!(positive_int("0", None), None);
        assert_eq!(positive_int("", None), None);
        assert_eq!(positive_int("1.5", None), None);
        assert_eq!(positive_int("-2", None), None);
        assert_eq!(positive_int("101", Some(100.0)), None);
        assert_eq!(positive_int("100", Some(100.0)), Some(100));
    }
}
