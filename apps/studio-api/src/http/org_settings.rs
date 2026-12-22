//! `parseSettings` + `mergeSettings` (OrganizationSettings.ts, 7732475), the way the old
//! query service shapes `settings` on every org it returns, and the JSON details a client
//! could see: which keys appear, in which order, and how numbers print.
//!
//! WHY a JSON value and not a struct: the old code copies whatever JSON value a key holds
//! (no type check on read), so a struct would reject or reshape data the old route returns.

use serde_json::{Map, Value};

const GENERAL: [&str; 4] = ["description", "logo", "tagline", "industry"];
const CONTACT: [&str; 4] = ["website", "email", "phone", "location"];

/// The settings column as the old route returns it. `None` means the stored text is not JSON:
/// the old code throws InvalidSettingsError there, which the caller maps to an error.
pub fn shape(raw: Option<&str>) -> Option<Value> {
    let parsed = match raw {
        None | Some("") => Value::Null,
        Some(text) => serde_json::from_str::<Value>(text).ok()?,
    };
    Some(merge(&parsed))
}

/// `a?.[key]` for a JSON value: only an object has keys; null and undefined both count as absent.
fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?.get(key).filter(|x| !x.is_null())
}

fn merge(updates: &Value) -> Value {
    // `typeof parsed !== "object" || parsed === null` returns the defaults, and an array has
    // none of the keys, so both land on the same defaults as an empty update.
    let mut general = Map::new();
    let g = get(updates, "general");
    for key in GENERAL {
        if let Some(v) = g.and_then(|g| get(g, key)) {
            general.insert(key.into(), js(v));
        }
    }
    let mut contact = Map::new();
    let c = get(updates, "contact");
    for key in CONTACT {
        if let Some(v) = c.and_then(|c| get(c, key)) {
            contact.insert(key.into(), js(v));
        }
    }
    contact.insert(
        "socialLinks".into(),
        Value::Object(spread(c.and_then(|c| get(c, "socialLinks")))),
    );
    let mut access = Map::new();
    let a = get(updates, "accessControl");
    for key in ["enableDomainSuggestion", "allowDomainJoinRequest"] {
        let v = a
            .and_then(|a| get(a, key))
            .map(js)
            .unwrap_or(Value::Bool(false));
        access.insert(key.into(), v);
    }
    if let Some(v) = a.and_then(|a| get(a, "defaultJoinRole")) {
        access.insert("defaultJoinRole".into(), js(v));
    }
    let mut out = Map::new();
    out.insert("general".into(), Value::Object(general));
    out.insert("contact".into(), Value::Object(contact));
    out.insert("accessControl".into(), Value::Object(access));
    Value::Object(out)
}

/// `{...(x || {})}`: a falsy value spreads nothing, a string spreads its characters by
/// index, an array its items by index, an object its own keys; numbers and booleans nothing.
fn spread(v: Option<&Value>) -> Map<String, Value> {
    let mut out = Map::new();
    match v {
        Some(Value::Object(m)) => {
            for (k, x) in m {
                out.insert(k.clone(), js(x));
            }
            return js_order(out);
        }
        Some(Value::Array(items)) => {
            for (i, x) in items.iter().enumerate() {
                out.insert(i.to_string(), js(x));
            }
        }
        Some(Value::String(s)) => {
            // UTF-16 code units, as JavaScript indexes strings.
            let units: Vec<u16> = s.encode_utf16().collect();
            for (i, u) in units.iter().enumerate() {
                let ch = String::from_utf16_lossy(&[*u]);
                out.insert(i.to_string(), Value::String(ch));
            }
        }
        _ => {}
    }
    out
}

/// A value as `JSON.stringify(JSON.parse(text))` would print it: objects in JavaScript key
/// order, whole numbers without a fraction.
fn js(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(js_order(
            m.iter().map(|(k, x)| (k.clone(), js(x))).collect(),
        )),
        Value::Array(items) => Value::Array(items.iter().map(js).collect()),
        Value::Number(n) => match n.as_f64() {
            Some(f) if n.is_f64() && f.fract() == 0.0 && f.abs() < 9.0e15 => Value::from(f as i64),
            _ => v.clone(),
        },
        _ => v.clone(),
    }
}

/// JavaScript property order: array-index keys first, ascending, then the rest in insertion
/// order.
fn js_order(m: Map<String, Value>) -> Map<String, Value> {
    let is_index = |k: &str| {
        !k.is_empty()
            && (k == "0" || !k.starts_with('0'))
            && k.bytes().all(|b| b.is_ascii_digit())
            && k.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
    };
    let mut idx: Vec<(String, Value)> = Vec::new();
    let mut rest: Vec<(String, Value)> = Vec::new();
    for (k, v) in m {
        if is_index(&k) {
            idx.push((k, v));
        } else {
            rest.push((k, v));
        }
    }
    idx.sort_by_key(|(k, _)| k.parse::<u64>().unwrap_or(0));
    idx.into_iter().chain(rest).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(raw: Option<&str>) -> String {
        serde_json::to_string(&shape(raw).unwrap()).unwrap()
    }

    const DEFAULTS: &str = r#"{"general":{},"contact":{"socialLinks":{}},"accessControl":{"enableDomainSuggestion":false,"allowDomainJoinRequest":false}}"#;

    #[test]
    fn empty_and_non_objects_give_defaults() {
        for raw in [
            None,
            Some(""),
            Some("null"),
            Some("[1]"),
            Some("5"),
            Some("{}"),
        ] {
            assert_eq!(out(raw), DEFAULTS, "{raw:?}");
        }
        assert!(shape(Some("{bad")).is_none());
    }

    #[test]
    fn keeps_set_keys_in_the_old_order() {
        let raw = r#"{"contact":{"email":"a@b.c","socialLinks":{"x":"@a","2":"two","linkedin":"l"}},"general":{"tagline":"t","description":null},"accessControl":{"defaultJoinRole":"MEMBER","allowDomainJoinRequest":true}}"#;
        assert_eq!(
            out(Some(raw)),
            r#"{"general":{"tagline":"t"},"contact":{"email":"a@b.c","socialLinks":{"2":"two","x":"@a","linkedin":"l"}},"accessControl":{"enableDomainSuggestion":false,"allowDomainJoinRequest":true,"defaultJoinRole":"MEMBER"}}"#
        );
    }

    #[test]
    fn odd_values_pass_through_like_javascript() {
        let raw = r#"{"general":{"description":1.0},"contact":{"socialLinks":"ab"}}"#;
        assert_eq!(
            out(Some(raw)),
            r#"{"general":{"description":1},"contact":{"socialLinks":{"0":"a","1":"b"}},"accessControl":{"enableDomainSuggestion":false,"allowDomainJoinRequest":false}}"#
        );
    }
}
