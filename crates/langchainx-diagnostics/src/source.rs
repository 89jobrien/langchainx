use miette::NamedSource;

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
        _kind: DiagnosticSourceKind,
        name: &str,
        source: &str,
    ) -> SanitizedDiagnosticSource {
        let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
        let redacted = redact_credentials(&normalized);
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

fn redact_credentials(source: &str) -> String {
    source
        .split_inclusive('\n')
        .map(redact_credential_line)
        .collect()
}

fn redact_credential_line(line: &str) -> String {
    let (body, newline) = line
        .strip_suffix('\n')
        .map_or((line, ""), |body| (body, "\n"));
    let value = body.trim_start();
    let indent = &body[..body.len() - value.len()];

    for (key, token) in CREDENTIAL_KEYS {
        let Some(prefix) = value.get(..key.len()) else {
            continue;
        };
        if !prefix.eq_ignore_ascii_case(key) {
            continue;
        }
        let separator = value[key.len()..].chars().next();
        if separator.is_some_and(|character| {
            character == '=' || character == ':' || character.is_ascii_whitespace()
        }) {
            return format!("{indent}{prefix}=[REDACTED_{token}]{newline}");
        }
    }

    line.to_owned()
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
