//! Sanitization and size limits for source excerpts attached to diagnostics.

use miette::NamedSource;
use url::Url;

const DEFAULT_MAX_SOURCE_BYTES: usize = 8 * 1024;
const DEFAULT_MAX_SOURCE_LINES: usize = 100;
const CREDENTIAL_KEYS: [(&str, &str); 8] = [
    ("api_key", "API_KEY"),
    ("apikey", "APIKEY"),
    ("token", "TOKEN"),
    ("secret", "SECRET"),
    ("password", "PASSWORD"),
    ("authorization", "AUTHORIZATION"),
    ("cookie", "COOKIE"),
    ("appid", "APPID"),
];
const CREDENTIAL_ALIASES: [(&str, &str); 2] = [("x-api-key", "API_KEY"), ("set-cookie", "COOKIE")];

/// Identifies the kind of source text being attached to a diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DiagnosticSourceKind {
    /// A rendered or unrendered prompt.
    Prompt,
    /// Text returned by a model.
    ModelOutput,
    /// A SQL statement or fragment.
    Sql,
    /// Document content.
    Document,
    /// Configuration text.
    Configuration,
    /// A URL.
    Url,
    /// Source text without a more specific category.
    Other,
}

/// Size limits applied to diagnostic source excerpts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosticSourceLimits {
    max_bytes: usize,
    max_lines: usize,
}

impl DiagnosticSourceLimits {
    /// Creates source limits from byte and line bounds.
    pub const fn new(max_bytes: usize, max_lines: usize) -> Self {
        Self {
            max_bytes,
            max_lines,
        }
    }

    /// Returns the maximum source size in bytes.
    pub const fn max_bytes(self) -> usize {
        self.max_bytes
    }

    /// Returns the maximum number of source lines.
    pub const fn max_lines(self) -> usize {
        self.max_lines
    }
}

impl Default for DiagnosticSourceLimits {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_SOURCE_BYTES, DEFAULT_MAX_SOURCE_LINES)
    }
}

/// Source text that has passed through a diagnostic source sanitizer.
#[derive(Clone, Debug)]
pub struct SanitizedDiagnosticSource {
    source: NamedSource<String>,
    truncated: bool,
}

impl SanitizedDiagnosticSource {
    /// Returns the sanitized named source.
    pub fn source(&self) -> &NamedSource<String> {
        &self.source
    }

    /// Consumes the wrapper and returns the sanitized named source.
    pub fn into_source(self) -> NamedSource<String> {
        self.source
    }

    /// Reports whether source content was removed to satisfy configured limits.
    pub const fn is_truncated(&self) -> bool {
        self.truncated
    }
}

/// Sanitizes source text before it is attached to a diagnostic report.
pub trait DiagnosticSourceSanitizer: Send + Sync {
    /// Sanitizes one named source according to its content kind.
    fn sanitize(
        &self,
        kind: DiagnosticSourceKind,
        name: &str,
        source: &str,
    ) -> SanitizedDiagnosticSource;
}

/// Default bounded diagnostic source sanitizer.
#[derive(Clone, Debug, Default)]
pub struct DefaultDiagnosticSourceSanitizer {
    limits: DiagnosticSourceLimits,
}

impl DefaultDiagnosticSourceSanitizer {
    /// Creates a sanitizer with explicit limits.
    pub const fn new(limits: DiagnosticSourceLimits) -> Self {
        Self { limits }
    }
}

impl DiagnosticSourceSanitizer for DefaultDiagnosticSourceSanitizer {
    fn sanitize(
        &self,
        kind: DiagnosticSourceKind,
        name: &str,
        source: &str,
    ) -> SanitizedDiagnosticSource {
        let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
        let safe_source = if has_disallowed_control(&normalized) {
            "[REDACTED_CONTROL_SEQUENCE]".to_owned()
        } else {
            match kind {
                DiagnosticSourceKind::Url => sanitize_url(&normalized),
                _ => normalized,
            }
        };
        let redacted = redact_credentials(&safe_source);
        let (mut text, mut truncated) = truncate_lines(&redacted, self.limits.max_lines());
        if text.len() > self.limits.max_bytes() {
            let mut boundary = self.limits.max_bytes();
            while !text.is_char_boundary(boundary) {
                boundary -= 1;
            }
            text.truncate(boundary);
            truncated = true;
        }

        SanitizedDiagnosticSource {
            source: NamedSource::new(name, text),
            truncated,
        }
    }
}

fn has_disallowed_control(source: &str) -> bool {
    source
        .chars()
        .any(|character| character.is_control() && character != '\n' && character != '\t')
}

fn sanitize_url(source: &str) -> String {
    let Ok(mut parsed) = Url::parse(source.trim()) else {
        return "[INVALID_URL]".to_owned();
    };
    if parsed.set_username("").is_err() || parsed.set_password(None).is_err() {
        return "[INVALID_URL]".to_owned();
    }
    parsed.set_query(None);
    parsed.set_fragment(None);
    parsed.to_string()
}

fn redact_credentials(source: &str) -> String {
    let mut output = String::new();
    let mut continuation = None;
    for line in source.split_inclusive('\n') {
        if let Some(token) = continuation
            && line.starts_with(char::is_whitespace)
        {
            let newline = if line.ends_with('\n') { "\n" } else { "" };
            output.push_str(&format!("[REDACTED_{token}]{newline}"));
            continue;
        }
        let (redacted, pending) = redact_credential_line(line);
        output.push_str(&redacted);
        continuation = pending;
    }
    output
}

fn redact_credential_line(line: &str) -> (String, Option<&'static str>) {
    let (body, newline) = line
        .strip_suffix('\n')
        .map_or((line, ""), |body| (body, "\n"));
    let value = body.trim_start();
    let indent = &body[..body.len() - value.len()];
    let lowercase = value.to_ascii_lowercase();

    for (key, token) in CREDENTIAL_KEYS.into_iter().chain(CREDENTIAL_ALIASES) {
        for (offset, _) in lowercase.match_indices(key) {
            if let Some(needs_continuation) = credential_key_at(value, offset, key.len()) {
                let pending = needs_continuation.then_some(token);
                return (format!("{indent}[REDACTED_{token}]{newline}"), pending);
            }
        }
    }

    (line.to_owned(), None)
}

fn credential_key_at(value: &str, offset: usize, key_len: usize) -> Option<bool> {
    let before = value[..offset].chars().next_back();
    if before.is_some_and(|character| character.is_ascii_alphanumeric()) {
        return None;
    }

    let identifier_end = value[offset + key_len..]
        .char_indices()
        .take_while(|(_, character)| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
        })
        .last()
        .map_or(offset + key_len, |(index, character)| {
            offset + key_len + index + character.len_utf8()
        });
    let remainder = &value[identifier_end..];
    let after_key = remainder
        .strip_prefix(['"', '\''])
        .unwrap_or(remainder)
        .trim_start();
    if let Some(value) = after_key.strip_prefix(['=', ':']) {
        return Some(value.trim_matches([' ', '\t', '"', '\'']).is_empty());
    }
    remainder
        .chars()
        .next()
        .is_some_and(char::is_whitespace)
        .then_some(after_key.is_empty())
}

fn truncate_lines(source: &str, max_lines: usize) -> (String, bool) {
    let mut text = String::new();
    let mut lines = source.split_inclusive('\n');
    for _ in 0..max_lines {
        let Some(line) = lines.next() else {
            return (text, false);
        };
        text.push_str(line);
    }
    let truncated = lines.next().is_some();
    (text, truncated)
}
