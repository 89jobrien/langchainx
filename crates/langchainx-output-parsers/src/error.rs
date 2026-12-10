//! Errors produced while parsing language-model output.
use langchainx_diagnostics::{Diagnostic, miette};
use regex::Error as RegexError;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while configuring or running an output parser.
pub enum OutputParserError {
    #[error("Regex error: {0}")]
    #[diagnostic(
        code(langchainx::output_parser::regex),
        help("provide a valid regular expression with a capture group")
    )]
    /// The parser's regular expression is invalid.
    RegexError(#[from] RegexError),

    #[error("Parsing error: {0}")]
    #[diagnostic(
        code(langchainx::output_parser::parsing),
        help("ensure model output contains the structure expected by the parser")
    )]
    /// The output does not contain the expected structure.
    ParsingError(String),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::OutputParserError;

    #[test]
    #[allow(clippy::invalid_regex)]
    fn parser_errors_expose_diagnostic_metadata() {
        let regex_error = regex::Regex::new("(").expect_err("unclosed group must fail");
        let cases = [
            (
                OutputParserError::RegexError(regex_error),
                "langchainx::output_parser::regex",
                "provide a valid regular expression with a capture group",
            ),
            (
                OutputParserError::ParsingError("missing code block".to_owned()),
                "langchainx::output_parser::parsing",
                "ensure model output contains the structure expected by the parser",
            ),
        ];

        for (error, expected_code, expected_help) in cases {
            assert_eq!(
                error.code().map(|code| code.to_string()).as_deref(),
                Some(expected_code)
            );
            assert_eq!(
                error.help().map(|help| help.to_string()).as_deref(),
                Some(expected_help)
            );
        }
    }
}
