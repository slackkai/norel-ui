//! Pure-Rust ordered form field validation errors and composable validation helpers.

/// Ordered collection of field-level validation errors (`field_key -> message`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldErrors {
    entries: Vec<(String, String)>,
}

impl FieldErrors {
    /// Creates an empty error set.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Inserts or replaces the validation error message for `field`.
    pub fn insert(&mut self, field: impl Into<String>, message: impl Into<String>) {
        let field = field.into();
        let message = message.into();
        if let Some((_, existing)) = self.entries.iter_mut().find(|(k, _)| *k == field) {
            *existing = message;
        } else {
            self.entries.push((field, message));
        }
    }

    /// Removes any validation error registered for `field`.
    pub fn remove(&mut self, field: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|(k, _)| k != field);
        self.entries.len() != before
    }

    /// Clears all registered field errors.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Returns the error message for `field`, if present.
    #[must_use]
    pub fn get(&self, field: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(k, _)| k == field)
            .map(|(_, msg)| msg.as_str())
    }

    /// Returns `true` when `field` currently has a validation error.
    #[must_use]
    pub fn contains(&self, field: &str) -> bool {
        self.get(field).is_some()
    }

    /// Returns `true` when no validation errors are present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Semantic alias for [`Self::is_empty`].
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.entries.is_empty()
    }

    /// Number of invalid fields.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// First `(field, message)` entry in deterministic insertion order.
    #[must_use]
    pub fn first(&self) -> Option<(&str, &str)> {
        self.entries.first().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Iterates over all `(field, message)` entries in deterministic order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Formats a concise human-readable summary for form footers or toasts.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        let (_, first_msg) = self.first()?;
        let extra = self.entries.len().saturating_sub(1);
        if extra == 0 {
            Some(first_msg.to_owned())
        } else {
            Some(format!("{first_msg} (+{extra} more)"))
        }
    }
}

/// Trait implemented by domain draft structs to participate in [`super::DraftController`]
/// automatic validation before saving.
pub trait FormValidate {
    /// Validates all fields and returns any errors (empty means valid).
    fn validate(&self) -> FieldErrors;
}

/// Records an error when `value.trim()` is empty.
pub fn require_non_empty(
    errors: &mut FieldErrors,
    field: &str,
    value: &str,
    message: impl Into<String>,
) {
    if value.trim().is_empty() {
        errors.insert(field, message);
    }
}

/// Records an error when `value` contains fewer than `min_chars` Unicode scalar values.
pub fn require_min_chars(
    errors: &mut FieldErrors,
    field: &str,
    value: &str,
    min_chars: usize,
    message: impl Into<String>,
) {
    if value.trim().chars().count() < min_chars {
        errors.insert(field, message);
    }
}

/// Records an error when `value` exceeds `max_chars` Unicode scalar values.
pub fn require_max_chars(
    errors: &mut FieldErrors,
    field: &str,
    value: &str,
    max_chars: usize,
    message: impl Into<String>,
) {
    if value.chars().count() > max_chars {
        errors.insert(field, message);
    }
}

/// Records an error when `value` falls outside the inclusive range `min..=max`.
pub fn require_range<V: PartialOrd>(
    errors: &mut FieldErrors,
    field: &str,
    value: V,
    min: V,
    max: V,
    message: impl Into<String>,
) {
    if !(value >= min && value <= max) {
        errors.insert(field, message);
    }
}

/// Records an error when `value` is not a plausible `local@domain.tld` email address.
pub fn require_email(
    errors: &mut FieldErrors,
    field: &str,
    value: &str,
    message: impl Into<String>,
) {
    let trimmed = value.trim();
    let valid = trimmed.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty()
            && !local.contains(char::is_whitespace)
            && !domain.contains('@')
            && !domain.contains(char::is_whitespace)
            && domain.split_once('.').is_some_and(|(host, tld)| {
                !host.is_empty() && tld.len() >= 2 && !tld.ends_with('.')
            })
    });
    if !valid {
        errors.insert(field, message);
    }
}

/// Records an error when `value` does not start with `http://` or `https://` followed by a host.
pub fn require_http_url(
    errors: &mut FieldErrors,
    field: &str,
    value: &str,
    message: impl Into<String>,
) {
    let trimmed = value.trim();
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"));
    let valid = rest.is_some_and(|host| !host.is_empty() && !host.contains(char::is_whitespace));
    if !valid {
        errors.insert(field, message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_errors_and_validators_cover_common_form_rules() {
        let mut errors = FieldErrors::new();
        assert!(errors.is_valid());
        assert_eq!(errors.summary(), None);

        require_non_empty(&mut errors, "name", "   ", "Name is required");
        require_email(&mut errors, "email", "bad@", "Enter a valid email");
        require_http_url(
            &mut errors,
            "website",
            "ftp://example.com",
            "Use http/https",
        );
        require_range(
            &mut errors,
            "port",
            70_000_u32,
            1,
            65_535,
            "Port out of range",
        );
        require_min_chars(&mut errors, "code", "a", 2, "Too short");
        require_max_chars(&mut errors, "bio", "abcdef", 4, "Too long");

        assert_eq!(errors.len(), 6);
        assert_eq!(errors.get("name"), Some("Name is required"));
        assert_eq!(
            errors.summary().as_deref(),
            Some("Name is required (+5 more)")
        );

        assert!(errors.remove("bio"));
        assert!(!errors.contains("bio"));

        let mut ok = FieldErrors::new();
        require_non_empty(&mut ok, "name", "Alice", "required");
        require_email(&mut ok, "email", "alice@norel.dev", "invalid");
        require_http_url(&mut ok, "website", "https://norel.dev", "invalid");
        require_range(&mut ok, "port", 8080_u32, 1, 65_535, "invalid");
        require_min_chars(&mut ok, "code", "ab", 2, "invalid");
        require_max_chars(&mut ok, "bio", "ok", 4, "invalid");
        assert!(ok.is_valid());
    }
}
