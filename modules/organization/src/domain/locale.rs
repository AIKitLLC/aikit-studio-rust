//! An org's default locale and time zone as the old read returns them
//! (OrgLocaleDefaults.fromStored, lumilink-be 7732475): a stored value that no longer passes
//! the checks reads as not set.
//!
//! WHY the time zone check copies `isUserTimeZone` step by step: the old code accepts a name
//! when it has the IANA shape, is not a fixed offset, and `Intl.DateTimeFormat` knows it. Intl
//! matches names without regard to case, so the tz database lookup here does too. Where ICU and
//! the tz database disagree on a rare name, contract-tests/tools/diff_time_zones.py shows it.

const LOCALES: [&str; 2] = ["vi", "en"];

/// ICU still knows these old System V names; the tz database dropped them. Measured on the old
/// Worker on 2026-12-22 (contract-tests/tools/diff_time_zones.py): all 13 kept, any case.
const ICU_SYSTEM_V: [&str; 13] = [
    "AST4", "AST4ADT", "CST6", "CST6CDT", "EST5", "EST5EDT", "HST10", "MST7", "MST7MDT", "PST8",
    "PST8PDT", "YST9", "YST9YDT",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleDefaults {
    pub locale: Option<String>,
    pub time_zone: Option<String>,
}

impl LocaleDefaults {
    pub fn from_stored(locale: Option<&str>, time_zone: Option<&str>) -> Self {
        Self {
            locale: locale.filter(|l| LOCALES.contains(l)).map(str::to_owned),
            time_zone: time_zone
                .filter(|t| is_user_time_zone(t))
                .map(str::to_owned),
        }
    }
}

/// `isUserTimeZone`: at most 64 chars, `^(?:UTC|[A-Za-z]+(?:/[A-Za-z0-9_+-]+)+)$`, not
/// `^(?:Etc/GMT[+-]\d+|[+-]\d{1,2}(?::?\d{2})?)$` (any case), and a known zone.
pub fn is_user_time_zone(value: &str) -> bool {
    value.chars().count() <= 64
        && iana_shape(value)
        && !fixed_offset(value)
        && (chrono_tz::Tz::from_str_insensitive(value).is_ok() || icu_system_v(value))
}

fn icu_system_v(v: &str) -> bool {
    v.split_once('/').is_some_and(|(head, name)| {
        head.eq_ignore_ascii_case("SystemV")
            && ICU_SYSTEM_V.iter().any(|z| z.eq_ignore_ascii_case(name))
    })
}

fn iana_shape(v: &str) -> bool {
    if v == "UTC" {
        return true;
    }
    let mut parts = v.split('/');
    let head = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    let tail_ok = |p: &&str| {
        !p.is_empty()
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-'))
    };
    !head.is_empty()
        && head.chars().all(|c| c.is_ascii_alphabetic())
        && !rest.is_empty()
        && rest.iter().all(tail_ok)
}

fn fixed_offset(v: &str) -> bool {
    let lower = v.to_ascii_lowercase();
    if let Some(n) = lower
        .strip_prefix("etc/gmt+")
        .or_else(|| lower.strip_prefix("etc/gmt-"))
    {
        return !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
    }
    let Some(rest) = v.strip_prefix(['+', '-']) else {
        return false;
    };
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    match rest.split_once(':') {
        // `\d{1,2}:\d{2}`
        Some((h, m)) => (1..=2).contains(&h.len()) && digits(h) && m.len() == 2 && digits(m),
        // `\d{1,2}` or `\d{1,2}\d{2}`: one to four digits.
        None => rest.len() <= 4 && digits(rest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_zone_rules() {
        for ok in [
            "UTC",
            "Asia/Ho_Chi_Minh",
            "asia/ho_chi_minh",
            "America/Chicago",
            "Asia/Saigon",
        ] {
            assert!(is_user_time_zone(ok), "{ok}");
        }
        for bad in [
            "",
            "GMT",
            "utc",
            "Etc/GMT+7",
            "etc/gmt-3",
            "+07:00",
            "-0700",
            "Mars/Base",
            "Asia/",
        ] {
            assert!(!is_user_time_zone(bad), "{bad}");
        }
    }

    #[test]
    fn stored_values_that_fail_read_as_not_set() {
        let d = LocaleDefaults::from_stored(Some("fr"), Some("Mars/Base"));
        assert_eq!((d.locale, d.time_zone), (None, None));
        let d = LocaleDefaults::from_stored(Some("vi"), Some("Asia/Ho_Chi_Minh"));
        assert_eq!(d.locale.as_deref(), Some("vi"));
    }
}
