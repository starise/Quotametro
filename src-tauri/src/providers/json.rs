use base64::{
    engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD},
    Engine,
};
use chrono::{DateTime, Utc};
use serde_json::Value;

/// Reads a JSON number or a numeric string, rejecting non-finite results.
pub(crate) fn number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
        .filter(|number| number.is_finite())
}

/// Decodes the claims of a JWT without verifying its signature.
pub(crate) fn jwt_claims(token: &str) -> Option<Value> {
    let payload = token.split('.').nth(1)?;
    let bytes = URL_SAFE_NO_PAD
        .decode(payload)
        .or_else(|_| URL_SAFE.decode(payload))
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The `exp` claim of a JWT, read without verifying its signature.
pub(crate) fn jwt_expiry(token: &str) -> Option<DateTime<Utc>> {
    let seconds = jwt_claims(token)?.get("exp").and_then(number)?;
    DateTime::from_timestamp(seconds as i64, 0)
}

/// Reads a JSON boolean, a number (non-zero is true) or `true`, `false`, `1` or `0` as a string.
pub(crate) fn bool_value(value: &Value) -> Option<bool> {
    if let Some(value) = value.as_bool() {
        return Some(value);
    }
    if let Some(value) = value.as_f64() {
        return Some(value != 0.0);
    }
    match value.as_str()?.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// Converts Unix milliseconds, dropping the fraction. `None` when the time is out of range.
pub(crate) fn millis_time(milliseconds: f64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp_millis(milliseconds as i64)
}

/// Trims surrounding whitespace. `None` when nothing is left.
pub(crate) fn trimmed(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}

/// [`trimmed`] as an owned string.
pub(crate) fn non_empty(value: impl AsRef<str>) -> Option<String> {
    trimmed(value.as_ref()).map(str::to_owned)
}

/// Uppercases the first character and leaves the rest unchanged.
pub(crate) fn capitalize(word: &str) -> String {
    let mut characters = word.chars();
    characters
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + characters.as_str())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn number_trims_strings_and_rejects_non_finite_values() {
        assert_eq!(number(&json!(1.5)), Some(1.5));
        assert_eq!(number(&json!(" 42 ")), Some(42.0));
        for text in ["NaN", "inf", "-infinity", "abc", ""] {
            assert_eq!(number(&json!(text)), None, "{text}");
        }
        assert_eq!(number(&json!(true)), None);
        assert_eq!(number(&Value::Null), None);
    }

    #[test]
    fn jwt_claims_accept_padded_and_unpadded_payloads() {
        // Ten bytes of JSON, so the padded encoding ends in "==".
        let claims = json!({"exp": 10});
        let bytes = serde_json::to_vec(&claims).unwrap();
        let unpadded = URL_SAFE_NO_PAD.encode(&bytes);
        let padded = URL_SAFE.encode(&bytes);
        assert_ne!(unpadded, padded);

        assert_eq!(jwt_claims(&format!("h.{unpadded}.s")), Some(claims.clone()));
        assert_eq!(jwt_claims(&format!("h.{padded}.s")), Some(claims));
        assert_eq!(jwt_claims("not-a-token"), None);
    }

    #[test]
    fn jwt_expiry_reads_numeric_and_text_claims() {
        for exp in [json!(10), json!("10")] {
            let payload = URL_SAFE_NO_PAD.encode(json!({ "exp": exp }).to_string());
            let expiry = jwt_expiry(&format!("h.{payload}.s")).unwrap();
            assert_eq!(expiry.timestamp(), 10);
        }
        let payload = URL_SAFE_NO_PAD.encode("{}");
        assert_eq!(jwt_expiry(&format!("h.{payload}.s")), None);
    }

    #[test]
    fn bool_value_accepts_the_lenient_provider_forms() {
        for value in [json!(true), json!(2), json!(" TRUE "), json!("1")] {
            assert_eq!(bool_value(&value), Some(true), "{value}");
        }
        for value in [json!(false), json!(0.0), json!("False"), json!("0")] {
            assert_eq!(bool_value(&value), Some(false), "{value}");
        }
        for value in [json!("yes"), json!(""), Value::Null] {
            assert_eq!(bool_value(&value), None, "{value}");
        }
    }

    #[test]
    fn millis_time_truncates_and_rejects_out_of_range_values() {
        assert_eq!(millis_time(1_500.9).unwrap().timestamp_millis(), 1_500);
        assert_eq!(millis_time(-1.9).unwrap().timestamp_millis(), -1);
        for value in [f64::MAX, f64::MIN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(millis_time(value), None, "{value}");
        }
    }

    #[test]
    fn text_helpers_trim_and_capitalize_only_the_first_character() {
        assert_eq!(non_empty("  a b  ").as_deref(), Some("a b"));
        assert_eq!(non_empty(" \t\n "), None);
        assert_eq!(capitalize("pRO"), "PRO");
        assert_eq!(capitalize(""), "");
    }
}
