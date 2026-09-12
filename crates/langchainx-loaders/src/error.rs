//! Errors produced while loading or splitting documents.
use std::{io, string::FromUtf8Error};

use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

use langchainx_text_splitter::TextSplitterError;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced by document loaders.
pub enum LoaderError {
    #[error("Error loading document: {0}")]
    #[diagnostic(
        code(langchainx::loader::load_document_error),
        help("verify the document source, permissions, and response format")
    )]
    /// A loader could not retrieve or decode a document.
    LoadDocumentError(String),

    #[error("{0}")]
    #[diagnostic(transparent)]
    /// A document could not be split.
    TextSplitterError(#[from] TextSplitterError),

    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::io_error),
        help("verify the document path and filesystem permissions")
    )]
    /// An I/O operation failed.
    IOError(#[from] io::Error),

    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::from_utf8_error),
        help("provide document content encoded as valid UTF-8")
    )]
    /// Loaded bytes were not valid UTF-8.
    FromUtf8Error(#[from] FromUtf8Error),

    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::csv_error),
        help("verify the CSV delimiter, quoting, headers, and row structure")
    )]
    /// CSV parsing failed.
    CSVError(#[from] csv::Error),

    #[cfg(feature = "lopdf")]
    #[cfg(not(feature = "pdf-extract"))]
    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::lopdf_error),
        help("verify that the input is a valid, supported PDF document")
    )]
    /// PDF parsing with `lopdf` failed.
    LoPdfError(#[from] lopdf::Error),

    #[cfg(feature = "pdf-extract")]
    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::pdf_extract_error),
        help("verify that the PDF content can be parsed and extracted")
    )]
    /// PDF parsing with `pdf-extract` failed.
    PdfExtractError(#[from] pdf_extract::Error),

    #[cfg(feature = "pdf-extract")]
    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::pdf_extract_output_error),
        help("verify the destination writer and PDF extraction output")
    )]
    /// Writing extracted PDF text failed.
    PdfExtractOutputError(#[from] pdf_extract::OutputError),

    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::readability_error),
        help("verify the document URL and HTML readability structure")
    )]
    /// HTML readability extraction failed.
    ReadabilityError(#[from] readability::error::Error),

    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::join_error),
        help("inspect the loader task failure and retry the operation")
    )]
    /// A spawned Tokio task failed.
    JoinError(#[from] tokio::task::JoinError),

    #[cfg(feature = "git")]
    #[error(transparent)]
    #[diagnostic(
        code(langchainx::loader::discovery_error),
        help("verify the path belongs to a discoverable Git repository")
    )]
    /// Git repository discovery failed.
    DiscoveryError(Box<gix::discover::Error>),

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::loader::other_error),
        help("inspect the loader input and source configuration")
    )]
    /// A loader-specific error not represented by another variant.
    OtherError(String),
}

#[cfg(feature = "git")]
impl From<gix::discover::Error> for LoaderError {
    fn from(error: gix::discover::Error) -> Self {
        Self::DiscoveryError(Box::new(error))
    }
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;
    use langchainx_text_splitter::TextSplitterError;

    use super::LoaderError;

    #[tokio::test]
    async fn loader_errors_expose_diagnostic_metadata() {
        let utf8_error = String::from_utf8(vec![0xff]).expect_err("invalid UTF-8 must fail");
        let join_error = tokio::spawn(async { panic!("loader task failed") })
            .await
            .expect_err("panicking task must fail");
        #[allow(unused_mut)]
        let mut cases = vec![
            (
                LoaderError::LoadDocumentError("unavailable".to_owned()),
                "langchainx::loader::load_document_error",
            ),
            (
                LoaderError::TextSplitterError(TextSplitterError::EmptyInputText),
                "langchainx::text_splitter::empty_input_text",
            ),
            (
                LoaderError::IOError(std::io::Error::other("disk failure")),
                "langchainx::loader::io_error",
            ),
            (
                LoaderError::FromUtf8Error(utf8_error),
                "langchainx::loader::from_utf8_error",
            ),
            (
                LoaderError::CSVError(csv::Error::from(std::io::Error::other("bad CSV"))),
                "langchainx::loader::csv_error",
            ),
            (
                LoaderError::ReadabilityError(readability::error::Error::Unexpected),
                "langchainx::loader::readability_error",
            ),
            (
                LoaderError::JoinError(join_error),
                "langchainx::loader::join_error",
            ),
            (
                LoaderError::OtherError("unknown loader failure".to_owned()),
                "langchainx::loader::other_error",
            ),
        ];

        #[cfg(feature = "pdf-extract")]
        cases.extend([
            (
                LoaderError::PdfExtractError(pdf_extract::Error::IO(std::io::Error::other(
                    "invalid PDF",
                ))),
                "langchainx::loader::pdf_extract_error",
            ),
            (
                LoaderError::PdfExtractOutputError(pdf_extract::OutputError::IoError(
                    std::io::Error::other("output failure"),
                )),
                "langchainx::loader::pdf_extract_output_error",
            ),
        ]);

        #[cfg(feature = "git")]
        {
            let directory = tempfile::tempdir().expect("temporary directory");
            let discovery_error = gix::discover(directory.path())
                .expect_err("directory outside a repository must fail discovery");
            cases.push((
                LoaderError::DiscoveryError(Box::new(discovery_error)),
                "langchainx::loader::discovery_error",
            ));
        }

        let mut codes = std::collections::HashSet::new();
        for (error, expected_code) in cases {
            let code = error.code().expect("diagnostic code").to_string();
            assert_eq!(code, expected_code);
            assert!(codes.insert(code), "diagnostic codes must be unique");
            assert!(error.help().is_some());
        }
    }
}
