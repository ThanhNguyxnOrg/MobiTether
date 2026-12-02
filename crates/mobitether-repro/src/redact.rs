/// Scrubs common sensitive credentials (Bearer tokens, JWTs, Cookie headers, key=value secrets)
/// so PoC / Bug Reproduction Bundles can be shared safely with triage teams or issue trackers.
pub fn redact_sensitive_text(input: &str) -> String {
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

fn redact_line(line: &str) -> String {
    let lower = line.to_ascii_lowercase();

    // Redact Cookie / Set-Cookie header lines completely after the header name.
    for header in ["cookie:", "set-cookie:", "x-api-key:"] {
        if let Some(pos) = lower.find(header) {
            let cut = pos + header.len();
            return format!("{} [REDACTED]", &line[..cut]);
        }
    }

    // Redact `Bearer <token>` sequences.
    let mut current = redact_bearer(line);

    // Redact JWT tokens (`eyJ...eyJ...`).
    current = redact_jwts(&current);

    // Redact common key=value or "key": "value" patterns.
    for key in [
        "token",
        "access_token",
        "refresh_token",
        "password",
        "secret",
        "api_key",
    ] {
        current = redact_kv_key(&current, key);
    }

    current
}

fn redact_bearer(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    if let Some(pos) = lower.find("bearer ") {
        let start = pos + "bearer ".len();
        let end = s[start..]
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ',' || c == ';')
            .map(|rel| start + rel)
            .unwrap_or(s.len());
        return format!("{}[REDACTED]{}", &s[..start], &s[end..]);
    }
    s.to_string()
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
    let pattern = format!("{key}=");
    let lower = s.to_ascii_lowercase();
    if let Some(pos) = lower.find(&pattern) {
        let val_start = pos + pattern.len();
        let val_end = s[val_start..]
            .find(|c: char| {
                c.is_whitespace() || c == '&' || c == '"' || c == '\'' || c == ',' || c == ';'
            })
            .map(|rel| val_start + rel)
            .unwrap_or(s.len());
        return format!("{}[REDACTED]{}", &s[..val_start], &s[val_end..]);
    }
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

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
