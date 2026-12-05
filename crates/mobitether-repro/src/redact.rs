const CREDENTIAL_KEYS: &[&str] = &[
    "token",
    "access_token",
    "refresh_token",
    "password",
    "secret",
    "client_secret",
    "api_key",
];

/// Scrubs common sensitive credentials (Bearer tokens, JWTs, Cookie headers, key=value secrets)
/// so PoC / Bug Reproduction Bundles can be shared safely with triage teams or issue trackers.
pub fn redact_sensitive_text(input: &str) -> String {
    if let Some(safe) = redact_json_tokens(input) {
        return safe;
    }
    let mut out = String::with_capacity(input.len());

    for (idx, line) in input.lines().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&redact_line(line));
    }
    if input.ends_with('\n') {
        out.push('\n');
    }
    out
}

// Validate JSON without materializing its numbers or object maps, then replace only
// sensitive token spans. Evidence retains duplicate keys, exact numbers and whitespace.
fn redact_json_tokens(input: &str) -> Option<String> {
    if !matches!(input.trim_start().as_bytes().first(), Some(b'{' | b'[')) {
        return None;
    }
    serde_json::from_str::<serde::de::IgnoredAny>(input).ok()?;
    let bytes = input.as_bytes();
    let mut pos = 0;
    let mut copied = 0;
    let mut out = String::with_capacity(input.len());
    while pos < bytes.len() {
        if bytes[pos] != b'"' {
            pos += 1;
            continue;
        }
        let start = pos;
        pos += 1;
        while pos < bytes.len() {
            if bytes[pos] == b'\\' {
                pos += 2;
            } else if bytes[pos] == b'"' {
                pos += 1;
                break;
            } else {
                pos += 1;
            }
        }
        let text: String = serde_json::from_str(&input[start..pos]).ok()?;
        let mut next = pos;
        while bytes.get(next).is_some_and(u8::is_ascii_whitespace) {
            next += 1;
        }
        let is_key = bytes.get(next) == Some(&b':');
        let sensitive_key = is_key
            && CREDENTIAL_KEYS
                .iter()
                .chain(["authorization", "cookie", "set-cookie", "x-api-key"].iter())
                .any(|key| text.eq_ignore_ascii_case(key));
        if sensitive_key {
            next += 1;
            while bytes.get(next).is_some_and(u8::is_ascii_whitespace) {
                next += 1;
            }
            let mut value = serde_json::Deserializer::from_str(&input[next..])
                .into_iter::<serde::de::IgnoredAny>();
            value.next()?.ok()?;
            out.push_str(&input[copied..next]);
            out.push_str("\"[REDACTED]\"");
            pos = next + value.byte_offset();
            copied = pos;
        } else {
            let safe = redact_sensitive_text(&text);
            if safe != text {
                out.push_str(&input[copied..start]);
                out.push_str(&serde_json::to_string(&safe).ok()?);
                copied = pos;
            }
        }
    }
    out.push_str(&input[copied..]);
    Some(out)
}

fn redact_line(line: &str) -> String {
    let mut current = line.to_string();

    // Redact Cookie / Set-Cookie header lines completely after the header name.
    for header in ["cookie:", "set-cookie:", "x-api-key:"] {
        if let Some(pos) = current.to_ascii_lowercase().find(header) {
            let cut = pos + header.len();
            current = format!("{} [REDACTED]", &current[..cut]);
        }
    }

    // Redact `Bearer <token>` sequences.
    current = redact_bearer(&current);

    // Redact JWT tokens (`eyJ...eyJ...`).
    current = redact_jwts(&current);

    // Redact common key=value or "key": "value" patterns.
    for key in CREDENTIAL_KEYS {
        current = redact_kv_key(&current, key);
    }

    current
}

fn redact_bearer(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut cursor = 0;
    while let Some(pos) = lower[cursor..].find("bearer ") {
        let pos = cursor + pos;
        let start = pos + "bearer ".len();
        let end = s[start..]
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ',' || c == ';')
            .map(|rel| start + rel)
            .unwrap_or(s.len());
        out.push_str(&s[cursor..start]);
        out.push_str("[REDACTED]");
        cursor = end;
    }
    out.push_str(&s[cursor..]);
    out
}

fn redact_jwts(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find("eyJ") {
        result.push_str(&rest[..pos]);
        let candidate = &rest[pos..];
        let end = candidate
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.'))
            .unwrap_or(candidate.len());
        let token = &candidate[..end];
        if token.matches('.').count() == 2 && token.len() > 24 {
            result.push_str("[REDACTED_JWT]");
        } else {
            result.push_str(token);
        }
        rest = &candidate[end..];
    }
    result.push_str(rest);
    result
}

fn redact_kv_key(s: &str, key: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut search = 0;
    let mut copied = 0;
    while let Some(found) = lower[search..].find(key) {
        let pos = search + found;
        search = pos + key.len();
        // Match complete keys, not suffixes such as `not_password` or `token_type`.
        if pos > 0 && (bytes[pos - 1].is_ascii_alphanumeric() || b"_-".contains(&bytes[pos - 1])) {
            continue;
        }
        let mut start = search;
        if pos > 0 && b"\"'".contains(&bytes[pos - 1]) && bytes.get(start) == Some(&bytes[pos - 1])
        {
            start += 1;
        }
        while bytes.get(start).is_some_and(u8::is_ascii_whitespace) {
            start += 1;
        }
        if !bytes.get(start).is_some_and(|c| b"=:".contains(c)) {
            continue;
        }
        let json_value = bytes[start] == b':';
        start += 1;
        while bytes.get(start).is_some_and(u8::is_ascii_whitespace) {
            start += 1;
        }
        let quote = bytes.get(start).copied().filter(|c| b"\"'".contains(c));
        if quote.is_some() {
            start += 1;
        }
        let mut end = start;
        while end < bytes.len() {
            if bytes[end] == b'\\' && end + 1 < bytes.len() {
                end += 2;
                continue;
            }
            if let Some(q) = quote {
                if bytes[end] == q {
                    break;
                }
            } else if bytes[end].is_ascii_whitespace()
                || b"&\"',;".contains(&bytes[end])
                || (json_value && b"}]".contains(&bytes[end]))
            {
                break;
            }
            end += 1;
        }
        out.push_str(&s[copied..start]);
        out.push_str(if json_value && quote.is_none() {
            "\"[REDACTED]\""
        } else {
            "[REDACTED]"
        });
        copied = end;
        search = end;
    }
    out.push_str(&s[copied..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_credentials_before_inline_cookie_headers() {
        let safe = redact_sensitive_text("Authorization: Bearer private_bearer; token=private_token; X-API-Key: private_key; Cookie: private_cookie");
        assert!(!safe.contains("private_"));
        assert!(safe.starts_with("Authorization: Bearer [REDACTED]"));
    }

    #[test]
    fn preserves_duplicate_members_and_exact_numbers_while_scrubbing_json_keys() {
        let raw = r#"{ "value":1, "value":2, "large":123456789012345678901234567890, "precise":0.123456789012345678901234567890, "huge":1e400 }"#;
        assert_eq!(redact_sensitive_text(raw), raw);
        let raw = r#"{"Bearer private_key":1, "value":1,"value":2,"large":123456789012345678901234567890,"token":"private_value"}"#;
        let safe = redact_sensitive_text(raw);
        assert!(!safe.contains("private_"));
        assert!(safe.contains(r#""Bearer [REDACTED]":1"#));
        assert!(safe.contains(r#""value":1,"value":2,"large":123456789012345678901234567890"#));
        serde_json::from_str::<serde::de::IgnoredAny>(&safe).unwrap();
    }

    #[test]
    fn preserves_embedded_json_escapes_and_header_structure() {
        let safe = redact_sensitive_text(
            r#"{"message":"password=secret\" rest", "cookie":"private", "other":"Cookie: hidden; theme=dark"}"#,
        );
        let parsed: serde_json::Value = serde_json::from_str(&safe).unwrap();
        assert_eq!(parsed["message"], "password=[REDACTED]\" rest");
        assert_eq!(parsed["cookie"], "[REDACTED]");
        assert_eq!(parsed["other"], "Cookie: [REDACTED]");
        assert!(!safe.contains("secret"));
        assert!(!safe.contains("private"));
        let prefixed = redact_sensitive_text(r#"payload={"message":"password=secret\" rest"}"#);
        serde_json::from_str::<serde_json::Value>(prefixed.strip_prefix("payload=").unwrap())
            .unwrap();
        assert!(!prefixed.contains("secret"));
    }

    #[test]
    fn redacts_full_unquoted_passwords_and_preserves_json_delimiters() {
        assert_eq!(
            redact_sensitive_text(r"password=alpha]suffix\tail#fragment"),
            "password=[REDACTED]"
        );
        assert_eq!(
            redact_sensitive_text("Observed password=alpha`tail"),
            "Observed password=[REDACTED]"
        );
        let safe = redact_sensitive_text(r#"{"password":123,"token":456}"#);
        let parsed: serde_json::Value = serde_json::from_str(&safe).unwrap();
        assert_eq!(parsed["password"], "[REDACTED]");
        assert_eq!(parsed["token"], "[REDACTED]");
    }

    #[test]
    fn redacts_oauth_client_secrets_in_queries_and_json() {
        let safe = redact_sensitive_text(
            r#"?client_secret=oauth_query&client_id=public {"client_secret":"oauth_json"}"#,
        );
        assert!(!safe.contains("oauth_query"));
        assert!(!safe.contains("oauth_json"));
        assert!(safe.contains("client_id=public"));
    }

    #[test]
    fn redacts_all_credentials_and_quoted_values_without_matching_key_suffixes() {
        let raw = r#"{"password": "space and \"quoted\" secret", "TOKEN":"first", "token":"second", "not_password":"keep"} password='two words' token=a&token=b Authorization: Bearer first, Bearer second"#;
        let safe = redact_sensitive_text(raw);
        for secret in [
            "space and",
            "quoted",
            "first",
            "second",
            "two words",
            "token=a",
            "token=b",
        ] {
            assert!(
                !safe.contains(secret),
                "redacted output contains a credential fixture"
            );
        }
        assert!(safe.contains(r#""not_password":"keep""#));
        assert!(safe.contains("password='[REDACTED]'"));
    }

    #[test]
    fn preserves_unicode_and_valid_json() {
        let raw = r#"{"message":"Tiếng Việt", "password":"mật khẩu", "token":"abc"}"#;
        let safe = redact_sensitive_text(raw);
        let parsed: serde_json::Value = serde_json::from_str(&safe).unwrap();
        assert_eq!(parsed["message"], "Tiếng Việt");
        assert_eq!(parsed["password"], "[REDACTED]");
        assert_eq!(parsed["token"], "[REDACTED]");
    }

    #[test]
    fn redacts_bearer_jwt_cookies_and_query_tokens() {
        let raw = "\
Authorization: Bearer sk_live_1234567890abcdef
Cookie: session_id=supersecret; theme=dark
GET /v1/auth?token=abc999xyz&user=alice
jwt=eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.signaturepart12345
";
        let redacted = redact_sensitive_text(raw);
        assert!(redacted.contains("Authorization: Bearer [REDACTED]"));
        assert!(redacted.contains("Cookie: [REDACTED]"));
        assert!(redacted.contains("token=[REDACTED]&user=alice"));
        assert!(redacted.contains("[REDACTED_JWT]"));
        assert!(!redacted.contains("sk_live_1234567890abcdef"));
        assert!(!redacted.contains("supersecret"));
        assert!(!redacted.contains("abc999xyz"));
    }
}
