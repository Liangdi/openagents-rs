//! Anthropic Claude provider for Rust OpenAgents
//!
//! This module provides an Anthropic provider that supports Claude models
//! with tool use capabilities.

use async_trait::async_trait;
use serde_json::{json, Value};
use reqwest::{Client, ClientBuilder};
use std::collections::HashMap;

use super::{
    BaseModelProvider, ModelProviderConfig, ProviderCapabilities, ModelInfo,
    ProviderMessage, ProviderResponse, ProviderResult, ModelProviderError,
    ToolDefinition, TokenUsage, ToolCall,
};

use super::{Message, MessageRole};

/// Anthropic Claude provider
#[derive(Debug)]
pub struct AnthropicProvider {
    model_name: String,
    client: Client,
    config: ModelProviderConfig,
    capabilities: ProviderCapabilities,
}

#[async_trait]
impl BaseModelProvider for AnthropicProvider {
    fn new(model_name: &str, config: &ModelProviderConfig) -> ProviderResult<Self> {
        let client = ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| ModelProviderError::NetworkError(e.to_string()))?;

        let capabilities = ProviderCapabilities {
            supports_function_calling: true,
            supports_streaming: true, // Claude supports streaming
            supports_vision: true,    // Claude models with vision support
            supports_images: true,
            max_tokens: 4096,
            max_input_length: 200000, // Claude supports up to 200k context
            supported_models: vec![
                "claude-3-5-sonnet-20241022".to_string(),
                "claude-3-5-haiku-20241022".to_string(),
                "claude-3-opus-20240229".to_string(),
                "claude-3-sonnet-20240229".to_string(),
                "claude-3-haiku-20240307".to_string(),
            ],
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
        // Convert messages to Anthropic format
        let (anthropic_messages, system_message) = self.format_messages(messages);

        let mut request_body = json!({
            "model": self.model_name,
            "messages": anthropic_messages,
            "max_tokens": 4096,
        });

        // Add system message if present
        if let Some(system) = system_message {
            request_body["system"] = json!(system);
        }

        // Add tools if provided
        if let Some(tools) = tools {
            request_body["tools"] = json!(self.format_tools(tools));
        }

        let api_base = self.config.api_base.as_deref()
            .unwrap_or("https://api.anthropic.com/v1");
        let endpoint = format!("{}/messages", api_base);

        let mut request = self.client.post(&endpoint);

        // Set up authentication - Anthropic uses x-api-key header
        if let Some(api_key) = &self.config.api_key {
            request = request.header("x-api-key", api_key.clone());
        }

        // Add required headers for Anthropic
        request = request.header("anthropic-version", "2023-06-01");
        request = request.header("content-type", "application/json");

        // Add any extra headers
        for (key, value) in &self.config.extra_params {
            if key.starts_with("header_") {
                let header_name = key.strip_prefix("header_").unwrap();
                request = request.header(header_name, value.as_str().unwrap_or(""));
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
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            Err(ModelProviderError::ApiError(format!(
                "HTTP {}: {}",
                status.as_u16(),
                error_text
            )))
        }
    }

    fn format_tools(&self, tools: &[ToolDefinition]) -> Vec<Value> {
        tools
            .iter()
            .map(|tool| {
                json!({
                    "name": tool.name,
                    "description": tool.description,
                    "input_schema": tool.parameters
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
            provider: "Anthropic".to_string(),
            max_tokens: self.capabilities.max_tokens,
            supports_function_calling: self.capabilities.supports_function_calling,
            supports_streaming: self.capabilities.supports_streaming,
            supports_vision: self.capabilities.supports_vision,
            supports_images: self.capabilities.supports_images,
        }
    }

    fn is_available(&self) -> bool {
        // Anthropic provider is always available with HTTP client
        true
    }
}

impl AnthropicProvider {
    /// Convert messages to Anthropic format
    /// Returns (messages, system_message) where system_message is optional
    fn format_messages(&self, messages: &[Message]) -> (Vec<Value>, Option<String>) {
        let mut anthropic_messages = Vec::new();
        let mut system_message = None;

        for msg in messages {
            match msg.role {
                MessageRole::System => {
                    system_message = Some(msg.content.clone());
                }
                MessageRole::User => {
                    anthropic_messages.push(json!({
                        "role": "user",
                        "content": msg.content.clone(),
                    }));
                }
                MessageRole::Assistant => {
                    // Check if this assistant message has tool calls
                    if let Some(tool_calls) = msg.metadata.get("tool_calls") {
                        if let Ok(calls) = serde_json::from_value::<Vec<ToolCall>>(tool_calls.clone()) {
                            let mut content = vec![json!({
                                "type": "text",
                                "text": msg.content.clone()
                            })];

                            // Add tool_use blocks
                            for call in calls {
                                content.push(json!({
                                    "type": "tool_use",
                                    "id": call.id,
                                    "name": call.name,
                                    "input": serde_json::from_str::<Value>(&call.arguments)
                                        .unwrap_or_else(|_| json!({})),
                                }));
                            }

                            anthropic_messages.push(json!({
                                "role": "assistant",
                                "content": content,
                            }));
                        } else {
                            anthropic_messages.push(json!({
                                "role": "assistant",
                                "content": msg.content.clone(),
                            }));
                        }
                    } else {
                        anthropic_messages.push(json!({
                            "role": "assistant",
                            "content": msg.content.clone(),
                        }));
                    }
                }
                MessageRole::Tool => {
                    // For tool responses, we need to create a user message with tool_result content
                    if let Some(tool_call_id) = msg.metadata.get("tool_call_id") {
                        anthropic_messages.push(json!({
                            "role": "user",
                            "content": vec![
                                json!({
                                    "type": "tool_result",
                                    "tool_use_id": tool_call_id,
                                    "content": msg.content.clone(),
                                })
                            ],
                        }));
                    }
                }
            }
        }

        (anthropic_messages, system_message)
    }

    /// Parse response from Anthropic API
    fn parse_response(&self, response: Value) -> ProviderResult<ProviderResponse> {
        let mut content = String::new();
        let mut tool_calls = Vec::new();

        if let Some(content_blocks) = response.get("content").and_then(|c| c.as_array()) {
            for block in content_blocks {
                if let Some(block_type) = block.get("type").and_then(|t| t.as_str()) {
                    match block_type {
                        "text" => {
                            if let Some(text) = block.get("text").and_then(|t| t.as_str()) {
                                content.push_str(text);
                            }
                        }
                        "tool_use" => {
                            if let (Some(id), Some(name), Some(input)) = (
                                block.get("id").and_then(|i| i.as_str()),
                                block.get("name").and_then(|n| n.as_str()),
                                block.get("input"),
                            ) {
                                tool_calls.push(ToolCall {
                                    id: id.to_string(),
                                    name: name.to_string(),
                                    arguments: input.to_string(),
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        let usage = response.get("usage").map(|u| TokenUsage {
            prompt_tokens: u
                .get("input_tokens")
                .and_then(|p| p.as_u64())
                .unwrap_or(0) as u32,
            completion_tokens: u
                .get("output_tokens")
                .and_then(|c| c.as_u64())
                .unwrap_or(0) as u32,
            total_tokens: {
                let input = u.get("input_tokens").and_then(|p| p.as_u64()).unwrap_or(0) as u32;
                let output = u.get("output_tokens").and_then(|c| c.as_u64()).unwrap_or(0) as u32;
                input + output
            },
        });

        Ok(ProviderResponse {
            content,
            tool_calls,
            usage,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::messages::Message;

    #[tokio::test]
    async fn test_anthropic_provider_creation() {
        let config = ModelProviderConfig::new()
            .api_key("test-key");

        let provider = AnthropicProvider::new("claude-3-5-sonnet-20241022", &config);
        assert!(provider.is_ok());
    }

    #[tokio::test]
    async fn test_message_formatting() {
        let config = ModelProviderConfig::new();
        let provider = AnthropicProvider::new("claude-3-5-sonnet-20241022", &config).unwrap();

        let messages = vec![
            Message::new(MessageRole::System, "You are a helpful assistant."),
            Message::new(MessageRole::User, "Hello, world!"),
        ];

        let (formatted, system) = provider.format_messages(&messages);
        assert_eq!(formatted.len(), 1);
        assert_eq!(formatted[0]["role"], "user");
        assert_eq!(formatted[0]["content"], "Hello, world!");
        assert_eq!(system.unwrap(), "You are a helpful assistant.");
    }

    #[tokio::test]
    async fn test_tool_formatting() {
        let config = ModelProviderConfig::new();
        let provider = AnthropicProvider::new("claude-3-5-sonnet-20241022", &config).unwrap();

        let tools = vec![ToolDefinition {
            name: "get_weather".to_string(),
            description: "Get weather information".to_string(),
            parameters: ToolParameters {
                param_type: "object".to_string(),
                properties: HashMap::new(),
                required: vec!["location".to_string()],
            },
        }];

        let formatted = provider.format_tools(&tools);
        assert_eq!(formatted.len(), 1);
        assert_eq!(formatted[0]["name"], "get_weather");
        assert_eq!(formatted[0]["description"], "Get weather information");
        assert!(formatted[0]["input_schema"].is_object());
    }
}