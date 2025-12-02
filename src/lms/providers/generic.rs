//! Simple Generic HTTP-based provider
//!
//! This module provides a generic HTTP-based model provider that can be used
//! with OpenAI-compatible APIs.

use async_trait::async_trait;
use serde_json::{json, Value};
use reqwest::{Client, ClientBuilder};
use std::collections::HashMap;

use super::{
    BaseModelProvider, ModelProviderConfig, ProviderCapabilities, ModelInfo,
    ProviderMessage, ProviderResponse, ProviderResult, ModelProviderError,
    ToolDefinition, TokenUsage, ToolCall, Message, MessageRole,
};

/// Simple generic HTTP-based model provider
#[derive(Debug)]
pub struct SimpleGenericProvider {
    model_name: String,
    client: Client,
    config: ModelProviderConfig,
    capabilities: ProviderCapabilities,
}

#[async_trait]
impl BaseModelProvider for SimpleGenericProvider {
    fn new(model_name: &str, config: &ModelProviderConfig) -> ProviderResult<Self> {
        let client = ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| ModelProviderError::NetworkError(e.to_string()))?;

        let capabilities = ProviderCapabilities {
            supports_function_calling: true,
            supports_streaming: false, // Could be enhanced to support streaming
            supports_vision: false,
            supports_images: false,
            max_tokens: 4096,
            max_input_length: 8000,
            supported_models: vec![model_name.to_string()],
        };

        Ok(Self {
            model_name: model_name.to_string(),
            client,
            config: config.clone(),
            capabilities,
        })
    }

    async fn chat_completion(
        &self,
        messages: &[Message],
        tools: Option<&[ToolDefinition]>,
    ) -> ProviderResult<ProviderResponse> {
        let mut request_body = json!({
            "model": self.model_name,
            "messages": self.format_messages(messages),
            "max_tokens": 4096,
        });

        // Add tools if provided
        if let Some(tools) = tools {
            request_body["tools"] = json!(self.format_tools(tools));
            request_body["tool_choice"] = json!("auto");
        }

        let api_base = self.config.api_base.as_deref().unwrap_or("https://api.openai.com/v1");
        let endpoint = format!("{}/chat/completions", api_base);

        let mut request = self.client.post(&endpoint);

        if let Some(api_key) = &self.config.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }

        // Add any extra headers or parameters
        for (key, value) in &self.config.extra_params {
            if key.starts_with("header_") {
                let header_name = key.strip_prefix("header_").unwrap();
                if let Some(str_value) = value.as_str() {
                    request = request.header(header_name, str_value);
                }
            }
        }

        let response = request
            .json(&request_body)
            .send()
            .await
            .map_err(|e| ModelProviderError::NetworkError(e.to_string()))?;

        if response.status().is_success() {
            let response_json: Value = response
                .json()
                .await
                .map_err(|e| ModelProviderError::InvalidResponseFormat(e.to_string()))?;

            self.parse_response(response_json)
        } else {
            let status = response.status();
            Err(ModelProviderError::ApiError(format!(
                "HTTP {}: {}",
                status.as_u16(),
                status.canonical_reason().unwrap_or("Unknown error")
            )))
        }
    }

    fn format_tools(&self, tools: &[ToolDefinition]) -> Vec<Value> {
        tools
            .iter()
            .map(|tool| {
                json!({
                    "type": "function",
                    "function": {
                        "name": tool.name,
                        "description": tool.description,
                        "parameters": tool.parameters
                    }
                })
            })
            .collect()
    }

    fn capabilities(&self) -> ProviderCapabilities {
        self.capabilities.clone()
    }

    fn model_info(&self) -> ModelInfo {
        ModelInfo {
            name: self.model_name.clone(),
            provider: "Generic".to_string(),
            max_tokens: self.capabilities.max_tokens,
            supports_function_calling: self.capabilities.supports_function_calling,
            supports_streaming: self.capabilities.supports_streaming,
            supports_vision: self.capabilities.supports_vision,
            supports_images: self.capabilities.supports_images,
        }
    }

    fn is_available(&self) -> bool {
        // Generic provider is always available (uses built-in reqwest)
        true
    }
}

impl SimpleGenericProvider {
    /// Create messages in provider format
    fn format_messages(&self, messages: &[Message]) -> Vec<serde_json::Value> {
        messages
            .iter()
            .map(|msg| {
                json!({
                    "role": match msg.role {
                        MessageRole::System => "system",
                        MessageRole::User => "user",
                        MessageRole::Assistant => "assistant",
                        MessageRole::Tool => "tool",
                    },
                    "content": msg.content.clone(),
                })
            })
            .collect()
    }

    /// Parse response from generic API
    fn parse_response(&self, response: Value) -> ProviderResult<ProviderResponse> {
        // Try to parse OpenAI-compatible response format
        if let Some(choices) = response.get("choices").and_then(|c| c.as_array()) {
            if let Some(choice) = choices.first() {
                if let Some(message) = choice.get("message") {
                    let content = message
                        .get("content")
                        .and_then(|c| c.as_str())
                        .unwrap_or("")
                        .to_string();

                    let mut tool_calls = Vec::new();

                    if let Some(calls) = message.get("tool_calls").and_then(|c| c.as_array()) {
                        for call in calls {
                            if let (Some(id), Some(name), Some(args)) = (
                                call.get("id").and_then(|i| i.as_str()),
                                call.get("function").and_then(|n| n.as_str()),
                                call.get("arguments").and_then(|a| a.as_str()),
                            ) {
                                tool_calls.push(ToolCall {
                                    id: id.to_string(),
                                    name: name.to_string(),
                                    arguments: args.to_string(),
                                });
                            }
                        }
                    }

                    let usage = response.get("usage").map(|u| TokenUsage {
                        prompt_tokens: u
                            .get("prompt_tokens")
                            .and_then(|p| p.as_u64())
                            .unwrap_or(0) as u32,
                        completion_tokens: u
                            .get("completion_tokens")
                            .and_then(|c| c.as_u64())
                            .unwrap_or(0) as u32,
                        total_tokens: u
                            .get("total_tokens")
                            .and_then(|t| t.as_u64())
                            .unwrap_or(0) as u32,
                    });

                    return Ok(ProviderResponse {
                        content,
                        tool_calls,
                        usage,
                    });
                }
            }
        }

        // Fallback: try to parse simplified response format
        let content = response
            .get("content")
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string();

        Ok(ProviderResponse {
            content,
            tool_calls: Vec::new(),
            usage: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::messages::Message;

    #[tokio::test]
    async fn test_simple_provider_creation() {
        let config = ModelProviderConfig::new()
            .api_base("https://api.openai.com/v1")
            .api_key("test-key");

        // This should fail because we don't have proper test setup
        let provider = SimpleGenericProvider::new("gpt-3.5-turbo", &config);
        assert!(provider.is_ok());
    }

    #[tokio::test]
    async fn test_message_formatting() {
        let config = ModelProviderConfig::new();
        let provider = SimpleGenericProvider::new("gpt-3.5-turbo", &config).unwrap();

        let messages = vec![
            Message::new(MessageRole::System, "You are a helpful assistant.")
                .add_content("Hello, world!"),
            Message::new(MessageRole::User, "Hi there!")
                .add_content("How are you?"),
        ];

        let formatted = provider.format_messages(&messages);
        assert_eq!(formatted.len(), 2);
        assert_eq!(formatted[0]["role"], "system");
        assert_eq!(formatted[0]["content"], "You are a helpful assistant.\nHello, world!");
        assert_eq!(formatted[1]["role"], "user");
        assert_eq!(formatted[1]["content"], "Hi there!\nHow are you?");
    }
}