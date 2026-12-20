//! Masks credentials in captured provider output before it reaches reports or an agent.
//! Some list commands return connection URIs or passwords (database services, Redis).
//! Interactive passthrough (`stackpaca <provider> -- …`) is not captured and not masked.
use serde_json::Value;

const SECRET_WORDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "private_key",
    "privatekey",
    "access_key",
    "accesskey",
    "credential",
    "authorization",
    "bearer",
    "signature",
    "claim_url",
    "claimurl",
    "connectionstring",
    "connection_string",
    "database_url",
    "privatekeydata",
    "signed_url",
    "client_key",
    "sessionkey",
];
pub const MASK: &str = "[redacted]";

fn is_secret_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase().replace('-', "_");
    SECRET_WORDS.iter().any(|w| key.contains(w))
}

/// Mask secret-named fields and URL credentials anywhere in a JSON value.
pub fn value(v: &mut Value) {
    match v {
        Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                match item {
                    Value::String(s) if is_secret_key(key) && !s.is_empty() => {
                        *s = MASK.to_string();
                    }
                    Value::Array(_) | Value::Object(_) if is_secret_key(key) => {
                        *item = Value::String(MASK.into())
                    }
                    _ => value(item),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(value),
        Value::String(s) => {
            let masked = text(s);
            if masked != *s {
                *s = masked;
            }
        }
        _ => {}
    }
}

/// Mask `scheme://user:password@host` and `password: value` style pairs in plain text.
pub fn text(input: &str) -> String {
    input
        .lines()
        .map(|line| {
            let l = line.to_ascii_lowercase();
            if [
                "bearer ",
                "authorization:",
                "claimtoken",
                "claim url",
                "claim_url",
                "claimurl",
                "x-amz-signature",
                "-----begin ",
                "api-key:",
                "set-cookie:",
            ]
            .iter()
            .any(|w| l.contains(w))
            {
                MASK.into()
            } else {
                key_values(&url_credentials(line))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Prefer structural masking for machine-readable output.
pub fn captured(input: &str) -> String {
    if let Ok(mut data) = serde_json::from_str::<Value>(input)
        && (data.is_array() || data.is_object())
    {
        value(&mut data);
        data.to_string()
    } else {
        text(input)
    }
}

pub fn unsafe_args(args: &[String]) -> bool {
    args.iter().any(|arg| {
        let lower = arg.to_ascii_lowercase().replace('-', "_");
        arg.chars().any(char::is_control)
            || text(arg) != *arg
            || [
                "password",
                "api_key",
                "apikey",
                "access_token",
                "auth_token",
                "print_credentials",
                "print_access_token",
                "get_credentials",
                "secret",
                "connection_string",
                "connectionstring",
                "claim_url",
                "authorization",
                "private_key",
            ]
            .iter()
            .any(|w| lower.contains(w))
            || matches!(
                lower.as_str(),
                "__token" | "token" | "credentials" | "claim"
            )
            || lower.starts_with("__token=")
    })
}

fn url_credentials(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(i) = rest.find("://") {
        let (head, tail) = rest.split_at(i + 3);
        out.push_str(head);
        let end = tail
            .find(|c: char| {
                matches!(c, '/' | '?' | '#' | '"' | '\'' | '<' | '>' | '`') || c.is_whitespace()
            })
            .unwrap_or(tail.len());
        let authority = &tail[..end];
        match (authority.rfind('@'), authority.find(':')) {
            (Some(at), Some(colon)) if colon < at => {
                out.push_str(&authority[..=colon]);
                out.push_str(MASK);
                out.push_str(&authority[at..]);
            }
            _ => out.push_str(authority),
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

fn key_values(input: &str) -> String {
    let bytes = input.as_bytes();
    let lower = input.to_ascii_lowercase();
    let lower = lower.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut copied = 0;
    let mut i = 0;
    while i < bytes.len() {
        let Some(word) = SECRET_WORDS
            .iter()
            .find(|w| lower[i..].starts_with(w.as_bytes()))
        else {
            i += 1;
            continue;
        };
        // The rest of the identifier: `token_value`, `secretKey`.
        let mut j = i + word.len();
        while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
            j += 1;
        }
        let mut k = j;
        while k < bytes.len() && matches!(bytes[k], b'"' | b'\'' | b' ') {
            k += 1;
        }
        if k < bytes.len() && matches!(bytes[k], b':' | b'=') {
            k += 1;
            while k < bytes.len() && matches!(bytes[k], b' ' | b'"' | b'\'') {
                k += 1;
            }
            let start = k;
            while k < bytes.len()
                && !matches!(
                    bytes[k],
                    b' ' | b'"' | b'\'' | b',' | b'\n' | b'\r' | b'\t' | b'}' | b';'
                )
            {
                k += 1;
            }
            // `[redacted]` from an earlier pass is not masked again.
            if k > start && &input[start..k] != MASK {
                out.push_str(&input[copied..start]);
                out.push_str(MASK);
                copied = k;
            }
            i = k.max(i + 1);
        } else {
            i = j;
        }
    }
    out.push_str(&input[copied..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn masks_url_credentials() {
        assert_eq!(
            text("db postgres://app:s3cr3t@ep-1.neon.tech/main?sslmode=require ok"),
            "db postgres://app:[redacted]@ep-1.neon.tech/main?sslmode=require ok"
        );
        assert_eq!(
            text("https://example.com/a:b@c"),
            "https://example.com/a:b@c"
        );
        assert_eq!(text("ssh://git@github.com"), "ssh://git@github.com");
    }

    #[test]
    fn masks_secret_pairs_in_text() {
        assert_eq!(
            text("user: bob\nPASSWORD=hunter2\napi_key: \"sk-123\""),
            "user: bob\nPASSWORD=[redacted]\napi_key: \"[redacted]\""
        );
        assert_eq!(text("tokens used 5, naïve"), "tokens used 5, naïve");
    }

    #[test]
    fn masks_json_fields_and_nested_strings() {
        let mut v = json!([{
            "name": "cache",
            "password": "p",
            "rest_token": "t",
            "max_tokens": 5,
            "uri": "rediss://default:p@x.upstash.io:6379",
            "nested": {"secretKey": "k", "empty_secret": ""}
        }]);
        value(&mut v);
        assert_eq!(
            v,
            json!([{
                "name": "cache",
                "password": MASK,
                "rest_token": MASK,
                "max_tokens": 5,
                "uri": "rediss://default:[redacted]@x.upstash.io:6379",
                "nested": {"secretKey": MASK, "empty_secret": ""}
            }])
        );
    }
}
