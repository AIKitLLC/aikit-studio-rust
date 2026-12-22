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

/// `String(x)` (Number::toString) for a finite double, as `JSON.stringify` writes it.
///
/// WHY: the org list echoes `page` and `limit` as the caller sent them, so 1.5, 1e15 or
/// 9007199254740993 must come back as JavaScript prints them, and -0 as "0". Rust's `{:e}`
/// gives the same shortest digits; only the layout rules below differ.
pub fn js_to_string(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        // JSON.stringify writes -0 as 0 and non-finite numbers as null; the callers never
        // pass a non-finite one (zod refuses it).
        return if x.is_finite() { "0" } else { "null" }.into();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let sci = format!("{:e}", x.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let (k, n) = (digits.len() as i32, exp.parse::<i32>().unwrap_or(0) + 1);
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        let (int, frac) = digits.split_at(n as usize);
        format!("{int}.{frac}")
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let e_sign = if e >= 0 { '+' } else { '-' };
        let (first, rest) = digits.split_at(1);
        let rest = if rest.is_empty() {
            String::new()
        } else {
            format!(".{rest}")
        };
        format!("{first}{rest}e{e_sign}{}", e.abs())
    };
    format!("{sign}{body}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_numbers_as_javascript_does() {
        for (x, want) in [
            (1.5, "1.5"),
            (-6.0, "-6"),
            (-0.0, "0"),
            (0.75, "0.75"),
            (10.0, "10"),
            (1e15, "1000000000000000"),
            (9_007_199_254_740_993.0, "9007199254740992"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (1.5e300, "1.5e+300"),
            (0.000001, "0.000001"),
            (1e-7, "1e-7"),
            (1.2345e-7, "1.2345e-7"),
            (123.456, "123.456"),
            (9.2e18, "9200000000000000000"),
        ] {
            assert_eq!(js_to_string(x), want, "{x:e}");
        }
    }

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
