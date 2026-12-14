use base64::{
    engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD},
    Engine,
};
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
}
