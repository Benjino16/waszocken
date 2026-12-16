use crate::error::AppError;

pub const MAX_NAME_LEN: usize = 100;
pub const MAX_URL_LEN: usize = 2048;

/// Trims a required text field and rejects empty or overly long values.
pub fn required(
    value: &str,
    max_len: usize,
    empty: &'static str,
    too_long: &'static str,
) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::Validation(empty));
    }
    if value.chars().count() > max_len {
        return Err(AppError::Validation(too_long));
    }
    Ok(value.to_owned())
}

/// Trims an optional text field; blank values become `None`.
pub fn optional(
    value: Option<&str>,
    max_len: usize,
    too_long: &'static str,
) -> Result<Option<String>, AppError> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if value.chars().count() > max_len => Err(AppError::Validation(too_long)),
        value => Ok(value.map(str::to_owned)),
    }
}

/// Names of lists and members.
pub fn name(value: &str) -> Result<String, AppError> {
    required(value, MAX_NAME_LEN, "name_empty", "name_too_long")
}

/// Optional user-supplied link. Only http(s) is accepted, so the frontend can
/// safely use it as `href` or `src` (no `javascript:` URLs).
pub fn optional_url(value: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = optional(value, MAX_URL_LEN, "url_invalid")? else {
        return Ok(None);
    };
    match url::Url::parse(&value) {
        Ok(url) if matches!(url.scheme(), "http" | "https") && url.has_host() => {
            Ok(Some(url.into()))
        }
        _ => Err(AppError::Validation("url_invalid")),
    }
}

/// Comparison key for names that must be unique regardless of case and
/// spacing: Unicode-lowercased with whitespace collapsed.
pub fn key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_is_trimmed_and_checked() {
        assert_eq!(name("  Jörg ").unwrap(), "Jörg");
        assert!(matches!(
            name("   "),
            Err(AppError::Validation("name_empty"))
        ));
        assert!(name(&"ä".repeat(MAX_NAME_LEN)).is_ok());
        assert!(matches!(
            name(&"ä".repeat(MAX_NAME_LEN + 1)),
            Err(AppError::Validation("name_too_long"))
        ));
    }

    #[test]
    fn optional_blank_is_none() {
        assert_eq!(optional(Some("  "), 10, "x").unwrap(), None);
        assert_eq!(optional(None, 10, "x").unwrap(), None);
        assert_eq!(
            optional(Some(" a "), 10, "x").unwrap().as_deref(),
            Some("a")
        );
        assert!(optional(Some("abc"), 2, "x").is_err());
    }

    #[test]
    fn only_http_urls_are_accepted() {
        assert_eq!(
            optional_url(Some(" https://example.com/a.png "))
                .unwrap()
                .as_deref(),
            Some("https://example.com/a.png")
        );
        assert_eq!(optional_url(Some("")).unwrap(), None);
        for bad in [
            "javascript:alert(1)",
            "data:image/png;base64,AA",
            "example.com",
            "ftp://x.de",
        ] {
            assert!(optional_url(Some(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn key_ignores_case_and_spacing() {
        assert_eq!(key("JÖRG"), key("jörg"));
        assert_eq!(key("Max   Mustermann"), "max mustermann");
    }
}
