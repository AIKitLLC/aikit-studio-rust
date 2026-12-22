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
}
