use langchainx::diagnostics::Diagnostic;
use langchainx_embedding::EmbedderError;
use langchainx_loaders::{LoaderError, MarkdownSerializerError};
use langchainx_output_parsers::OutputParserError;
use langchainx_prompt::PromptError;
use langchainx_testsuite::contracts::diagnostic::{
    assert_diagnostic_code_prefix, assert_diagnostic_has_help,
};
use langchainx_text_splitter::TextSplitterError;
use langchainx_vectorstore::VectorStoreError;

fn assert_leaf_contract<D>(diagnostic: &D)
where
    D: Diagnostic + ?Sized,
{
    assert_diagnostic_code_prefix(diagnostic, "langchainx::");
    assert_diagnostic_has_help(diagnostic);
}

#[test]
fn core_and_leaf_errors_conform() {
    assert_leaf_contract(&langchainx::tools::ToolError::InvalidInput("input".into()));
    assert_leaf_contract(&PromptError::MissingVariable("input".into()));
    assert_leaf_contract(&OutputParserError::ParsingError("output".into()));
    assert_leaf_contract(&TextSplitterError::EmptyInputText);
    assert_leaf_contract(&EmbedderError::FastEmbedError("model".into()));
    assert_leaf_contract(&LoaderError::OtherError("loader".into()));
    assert_leaf_contract(&MarkdownSerializerError::Json(
        serde_json::from_str::<serde_json::Value>("{").expect_err("invalid JSON"),
    ));
    assert_leaf_contract(&VectorStoreError::NotFound("document".into()));
}
