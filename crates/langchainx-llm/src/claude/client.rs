//! Anthropic Messages API implementation of the language-model interface.
use crate::{
    AnthropicError,
    language_models::{GenerateResult, LLMError, TokenUsage, llm::LLM, options::CallOptions},
    schemas::{Message, MessageType, StreamData},
    sse::SseDecoder,
};
use async_trait::async_trait;
use futures::{Stream, StreamExt};
use langchainx_diagnostics::{
    DefaultDiagnosticSourceSanitizer, DiagnosticSourceKind, DiagnosticSourceSanitizer,
};
use reqwest::Client;
use serde_json::Value;
use std::{collections::HashMap, fmt, pin::Pin};

use super::models::{ApiResponse, ClaudeMessage, Payload};

const DEFAULT_MAX_TOKENS: u32 = 1024;

/// Anthropic model identifiers supported by the convenience enum.
pub enum ClaudeModel {
    /// Claude 3 Opus, dated 2024-02-29.
    Claude3pus20240229,
    /// Claude 3 Sonnet, dated 2024-02-29.
    Claude3sonnet20240229,
    /// Claude 3 Haiku, dated 2024-03-07.
    Claude3haiku20240307,
    /// Claude 3.5 Sonnet, dated 2024-06-20.
    Claude3_5sonnet20240620,
}

impl fmt::Display for ClaudeModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ClaudeModel::Claude3pus20240229 => "claude-3-opus-20240229",
            ClaudeModel::Claude3sonnet20240229 => "claude-3-sonnet-20240229",
            ClaudeModel::Claude3haiku20240307 => "claude-3-haiku-20240307",
            ClaudeModel::Claude3_5sonnet20240620 => "claude-3-5-sonnet-20240620",
        };
        write!(f, "{s}")
    }
}

#[derive(Clone)]
/// A client for generating and streaming responses from Anthropic Claude.
pub struct Claude {
    model: String,
    options: CallOptions,
    api_key: String,
    anthropic_version: String,
}

impl Default for Claude {
    fn default() -> Self {
        Self::new()
    }
}

impl Claude {
    /// Creates a client using `CLAUDE_API_KEY` and the default model and API version.
    pub fn new() -> Self {
        Self {
            model: ClaudeModel::Claude3pus20240229.to_string(),
            options: CallOptions::default(),
            api_key: std::env::var("CLAUDE_API_KEY").unwrap_or_default(),
            anthropic_version: "2023-06-01".to_string(),
        }
    }

    /// Sets the Anthropic model identifier.
    pub fn with_model<S: Into<String>>(mut self, model: S) -> Self {
        self.model = model.into();
        self
    }

    /// Replaces the model call options.
    pub fn with_options(mut self, options: CallOptions) -> Self {
        self.options = options;
        self
    }

    /// Sets the Anthropic API key.
    pub fn with_api_key<S: Into<String>>(mut self, api_key: S) -> Self {
        self.api_key = api_key.into();
        self
    }

    /// Sets the `anthropic-version` request header.
    pub fn with_anthropic_version<S: Into<String>>(mut self, version: S) -> Self {
        self.anthropic_version = version.into();
        self
    }

    async fn generate(&self, messages: &[Message]) -> Result<GenerateResult, LLMError> {
        let client = Client::new();
        let payload = self.build_payload(messages, false);
        let res = client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", self.anthropic_version.clone())
            .header("content-type", "application/json; charset=utf-8")
            .json(&payload)
            .send()
            .await?;
        let res = match res.status().as_u16() {
            401 => Err(LLMError::AnthropicError(
                AnthropicError::AuthenticationError("Invalid API Key".to_string()),
            )),
            403 => Err(LLMError::AnthropicError(AnthropicError::PermissionError(
                "Permission Denied".to_string(),
            ))),
            404 => Err(LLMError::AnthropicError(AnthropicError::NotFoundError(
                "Not Found".to_string(),
            ))),
            429 => Err(LLMError::AnthropicError(AnthropicError::RateLimitError(
                "Rate Limit Exceeded".to_string(),
            ))),
            503 => Err(LLMError::AnthropicError(AnthropicError::OverloadedError(
                "Service Unavailable".to_string(),
            ))),
            _ => Ok(res.json::<ApiResponse>().await?),
        }?;

        let generation = res
            .content
            .first()
            .map(|c| c.text.clone())
            .unwrap_or_default();

        let tokens = Some(TokenUsage::new(
            res.usage.input_tokens,
            res.usage.output_tokens,
        ));

        Ok(GenerateResult { tokens, generation })
    }

    fn build_payload(&self, messages: &[Message], stream: bool) -> Payload {
        let (system_message, other_messages): (Vec<_>, Vec<_>) = messages
            .iter()
            .partition(|m| m.message_type == MessageType::SystemMessage);
        let mut payload = Payload {
            model: self.model.clone(),
            system: system_message.first().map(|m| m.content.clone()),
            messages: other_messages
                .into_iter()
                .map(ClaudeMessage::from_message)
                .collect::<Vec<_>>(),
            max_tokens: self.options.max_tokens.unwrap_or(DEFAULT_MAX_TOKENS),
            stream: None,
            stop_sequences: self.options.stop_words.clone(),
            temperature: self.options.temperature,
            top_p: self.options.top_p,
            top_k: self.options.top_k,
        };
        if stream {
            payload.stream = Some(true);
        }
        payload
    }
}

#[async_trait]
impl LLM for Claude {
    async fn generate(&self, messages: &[Message]) -> Result<GenerateResult, LLMError> {
        self.generate(messages).await
    }
    async fn stream(
        &self,
        messages: &[Message],
    ) -> Result<Pin<Box<dyn Stream<Item = Result<StreamData, LLMError>> + Send>>, LLMError> {
        let client = Client::new();
        let payload = self.build_payload(messages, true);
        let request = client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", &self.anthropic_version)
            .header("content-type", "application/json; charset=utf-8")
            .json(&payload)
            .build()?;

        // Instead of sending the request directly, return a stream wrapper
        let stream = client.execute(request).await?;
        let stream = stream.bytes_stream();
        let processed_stream = async_stream::try_stream! {
            let mut decoder = SseDecoder::default();
            futures::pin_mut!(stream);
            while let Some(result) = stream.next().await {
                let bytes = result.map_err(LLMError::RequestError)?;
                for data in decoder.push(&bytes)? {
                    let value: Value = parse_sse_to_json(&data)?;
                    if value["type"].as_str().unwrap_or("") == "content_block_delta" {
                        let content = value["delta"]["text"].clone();
                        yield StreamData::new(value, None, content.as_str().unwrap_or(""));
                    } else if value["type"].as_str().unwrap_or("") == "message_start" {
                        let input_tokens = value["message"]["usage"]["input_tokens"]
                            .as_u64()
                            .unwrap_or(0) as u32;
                        let tokens = TokenUsage::new(input_tokens, 0);
                        yield StreamData::new(value, Some(tokens), "");
                    } else if value["type"].as_str().unwrap_or("") == "message_delta" {
                        let output_tokens =
                            value["usage"]["output_tokens"].as_u64().unwrap_or(0) as u32;
                        let tokens = TokenUsage::new(0, output_tokens);
                        yield StreamData::new(value, Some(tokens), "");
                    } else {
                        yield StreamData::new(value, None, "");
                    }
                }
            }
            decoder.finish()?;
        };

        Ok(Box::pin(processed_stream))
    }

    fn add_options(&mut self, options: CallOptions) {
        self.options.merge_options(options)
    }
}

fn parse_sse_to_json(sse_data: &str) -> Result<Value, LLMError> {
    if let Ok(json) = serde_json::from_str::<Value>(sse_data) {
        return parse_error(&json);
    }

    let lines: Vec<&str> = sse_data.trim().split('\n').collect();
    let mut event_data: HashMap<&str, String> = HashMap::new();

    for line in lines {
        if let Some((key, value)) = line.split_once(": ") {
            event_data.insert(key, value.to_string());
        }
    }

    if let Some(data) = event_data.get("data") {
        let data: Value = serde_json::from_str(data)?;
        return match data["type"].as_str() {
            Some("error") => parse_error(&data),
            _ => Ok(data),
        };
    }
    log::error!("No data field in the SSE event");
    Err(LLMError::ContentNotFound("data".to_string()))
}

fn parse_error(json: &Value) -> Result<Value, LLMError> {
    let error_type = json["error"]["type"].as_str().unwrap_or("");
    let message = sanitize_provider_message(json["error"]["message"].as_str().unwrap_or(""));
    match error_type {
        "invalid_request_error" => Err(AnthropicError::InvalidRequestError(message))?,
        "authentication_error" => Err(AnthropicError::AuthenticationError(message))?,
        "permission_error" => Err(AnthropicError::PermissionError(message))?,
        "not_found_error" => Err(AnthropicError::NotFoundError(message))?,
        "rate_limit_error" => Err(AnthropicError::RateLimitError(message))?,
        "api_error" => Err(AnthropicError::ApiError(message))?,
        "overloaded_error" => Err(AnthropicError::OverloadedError(message))?,
        _ => Err(LLMError::OtherError("Unknown error".to_string())),
    }
}

fn sanitize_provider_message(message: &str) -> String {
    DefaultDiagnosticSourceSanitizer::default()
        .sanitize(
            DiagnosticSourceKind::ModelOutput,
            "anthropic-error",
            message,
        )
        .source()
        .inner()
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::test;

    #[test]
    async fn anthropic_provider_errors_omit_secrets() {
        let secret = "anthropic-secret-value";
        let payload = serde_json::json!({
            "error": {
                "type": "invalid_request_error",
                "message": format!("request rejected: api_key={secret}")
            }
        });
        let error = parse_error(&payload).expect_err("error payload must fail");
        let message = error.to_string();

        assert!(!message.contains(secret));
        assert!(!message.contains("api_key="));
    }

    #[test]
    #[ignore]
    async fn test_cloudia_generate() {
        let cloudia = Claude::new();

        let res = cloudia
            .generate(&[Message::new_human_message("Hi, how are you doing")])
            .await
            .unwrap();

        println!("{:?}", res)
    }

    #[test]
    #[ignore]
    async fn test_cloudia_stream() {
        let cloudia = Claude::new();
        let mut stream = cloudia
            .stream(&[Message::new_human_message("Hi, how are you doing")])
            .await
            .unwrap();
        while let Some(data) = stream.next().await {
            match data {
                Ok(value) => value.to_stdout().unwrap(),
                Err(e) => panic!("Error invoking LLMChain: {:?}", e),
            }
        }
    }
}
