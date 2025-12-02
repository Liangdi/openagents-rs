//! OpenAI provider for Rust OpenAgents
//!
//! This module provides an OpenAI provider that supports both standard OpenAI
//! and Azure OpenAI APIs.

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

/// OpenAI provider supporting both OpenAI and Azure OpenAI
#[derive(Debug)]
pub struct OpenAIProvider {
    model_name: String,
    client: Client,
    config: ModelProviderConfig,
    capabilities: ProviderCapabilities,
    is_azure: bool,
}

#[async_trait]
impl BaseModelProvider for OpenAIProvider {
    fn new(model_name: &str, config: &ModelProviderConfig) -> ProviderResult<Self> {
        let client = ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| ModelProviderError::NetworkError(e.to_string()))?;

        // Check if this is Azure OpenAI
        let api_base = config.api_base.as_deref().unwrap_or("https://api.openai.com/v1");
        let is_azure = api_base.contains("azure.com") || api_base.contains("openai.azure.com");

        let capabilities = ProviderCapabilities {
            supports_function_calling: true,
            supports_streaming: true, // OpenAI supports streaming
            supports_vision: true,    // GPT-4 Vision supports vision
            supports_images: true,
            max_tokens: 4096,
            max_input_length: 128000, // GPT-4 supports up to 128k
            supported_models: vec![
                "gpt-4o".to_string(),
                "gpt-4o-mini".to_string(),
                "gpt-4-turbo".to_string(),
                "gpt-4".to_string(),
                "gpt-3.5-turbo".to_string(),
            ],
        };

        Ok(Self {
            model_name: model_name.to_string(),
            client,
            config: config.clone(),
            capabilities,
            is_azure,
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

        let endpoint = if self.is_azure {
            // Azure OpenAI endpoint format
            let api_base = self.config.api_base.as_deref().unwrap_or("https://your-resource.openai.azure.com");
            let api_version = self.config.api_version.as_deref()
                .or_else(|| self.config.extra_params.get("api_version").and_then(|v| v.as_str()))
                .unwrap_or("2024-07-01-preview");
            format!("{}/openai/deployments/{}/chat/completions?api-version={}",
                api_base, self.model_name, api_version)
        } else {
            // Standard OpenAI endpoint
            let api_base = self.config.api_base.as_deref().unwrap_or("https://api.openai.com/v1");
            format!("{}/chat/completions", api_base)
        };

        let mut request = self.client.post(&endpoint);

        // Set up authentication
        if let Some(api_key) = &self.config.api_key {
            if self.is_azure {
                // Azure uses API key directly
                request = request.header("api-key", api_key.clone());
            } else {
                // OpenAI uses Bearer token
                request = request.header("Authorization", format!("Bearer {}", api_key));
            }
        }

        // Add any extra headers or parameters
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
            provider: if self.is_azure {
                "Azure OpenAI".to_string()
            } else {
                "OpenAI".to_string()
            },
            max_tokens: self.capabilities.max_tokens,
            supports_function_calling: self.capabilities.supports_function_calling,
            supports_streaming: self.capabilities.supports_streaming,
            supports_vision: self.capabilities.supports_vision,
            supports_images: self.capabilities.supports_images,
        }
    }

    fn is_available(&self) -> bool {
        // Check if openai crate feature is available
        // For now, we'll use the built-in HTTP client
        true
    }
}

impl OpenAIProvider {
    /// Create messages in OpenAI format
    fn format_messages(&self, messages: &[Message]) -> Vec<Value> {
        messages
            .iter()
            .map(|msg| {
                let mut message = json!({
                    "role": match msg.role {
                        MessageRole::System => "system",
                        MessageRole::User => "user",
                        MessageRole::Assistant => "assistant",
                        MessageRole::Tool => "tool",
                    },
                    "content": msg.content.clone(),
                });

                // Add tool_call_id if this is a tool response
                if msg.role == MessageRole::Tool {
                    if let Some(tool_call_id) = msg.metadata.get("tool_call_id") {
                        message["tool_call_id"] = json!(tool_call_id);
                    }
                }

                // Add tool calls if this is an assistant message with tool calls
                if msg.role == MessageRole::Assistant {
                    if let Some(tool_calls) = msg.metadata.get("tool_calls") {
                        if let Ok(calls) = serde_json::from_value::<Vec<ToolCall>>(tool_calls.clone()) {
                            let formatted_calls: Vec<Value> = calls
                                .into_iter()
                                .map(|call| {
                                    json!({
                                        "id": call.id,
                                        "type": "function",
                                        "function": {
                                            "name": call.name,
                                            "arguments": call.arguments,
                                        }
                                    })
                                })
                                .collect();
                            message["tool_calls"] = json!(formatted_calls);
                        }
                    }
                }

                message
            })
            .collect()
    }

    /// Parse response from OpenAI API
    fn parse_response(&self, response: Value) -> ProviderResult<ProviderResponse> {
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
                            if let (Some(id), Some(function)) = (
                                call.get("id").and_then(|i| i.as_str()),
                                call.get("function"),
                            ) {
                                let name = function
                                    .get("name")
                                    .and_then(|n| n.as_str())
                                    .unwrap_or("");
                                let arguments = function
                                    .get("arguments")
                                    .and_then(|a| a.as_str())
                                    .unwrap_or("");

                                tool_calls.push(ToolCall {
                                    id: id.to_string(),
                                    name: name.to_string(),
                                    arguments: arguments.to_string(),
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

        // If we can't parse the expected format, return an error
        Err(ModelProviderError::InvalidResponseFormat(
            "Unable to parse OpenAI response format".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::messages::Message;

    #[tokio::test]
    async fn test_openai_provider_creation() {
        let config = ModelProviderConfig::new()
            .api_key("test-key");

        // This should work for basic creation
        let provider = OpenAIProvider::new("gpt-4o-mini", &config);
        assert!(provider.is_ok());
    }

    #[tokio::test]
    async fn test_azure_provider_creation() {
        let config = ModelProviderConfig::new()
            .api_base("https://your-resource.openai.azure.com")
            .api_key("azure-key")
            .api_version("2024-07-01-preview");

        let provider = OpenAIProvider::new("gpt-4", &config);
        assert!(provider.is_ok());
        assert!(provider.unwrap().is_azure);
    }

    #[tokio::test]
    async fn test_message_formatting() {
        let config = ModelProviderConfig::new();
        let provider = OpenAIProvider::new("gpt-4o-mini", &config).unwrap();

        let messages = vec![
            Message::new(MessageRole::System, "You are a helpful assistant."),
            Message::new(MessageRole::User, "Hello, world!"),
        ];

        let formatted = provider.format_messages(&messages);
        assert_eq!(formatted.len(), 2);
        assert_eq!(formatted[0]["role"], "system");
        assert_eq!(formatted[0]["content"], "You are a helpful assistant.");
        assert_eq!(formatted[1]["role"], "user");
        assert_eq!(formatted[1]["content"], "Hello, world!");
    }

    #[tokio::test]
    async fn test_tool_formatting() {
        let config = ModelProviderConfig::new();
        let provider = OpenAIProvider::new("gpt-4o-mini", &config).unwrap();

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
        assert_eq!(formatted[0]["type"], "function");
        assert_eq!(formatted[0]["function"]["name"], "get_weather");
        assert_eq!(formatted[0]["function"]["description"], "Get weather information");
    }
}