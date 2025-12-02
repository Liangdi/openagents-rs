//! Google Gemini provider for Rust OpenAgents
//!
//! This module provides a Google Gemini provider that supports Gemini models
//! through Google's Generative AI API.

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

/// Google Gemini provider
#[derive(Debug)]
pub struct GeminiProvider {
    model_name: String,
    client: Client,
    config: ModelProviderConfig,
    capabilities: ProviderCapabilities,
}

#[async_trait]
impl BaseModelProvider for GeminiProvider {
    fn new(model_name: &str, config: &ModelProviderConfig) -> ProviderResult<Self> {
        let client = ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| ModelProviderError::NetworkError(e.to_string()))?;

        let capabilities = ProviderCapabilities {
            supports_function_calling: true, // Gemini supports function calling
            supports_streaming: true,        // Gemini supports streaming
            supports_vision: true,          // Gemini Pro Vision supports images
            supports_images: true,
            max_tokens: 8192,              // Gemini token limit
            max_input_length: 32768,       // Gemini context length
            supported_models: vec![
                "gemini-1.5-pro".to_string(),
                "gemini-1.5-flash".to_string(),
                "gemini-1.0-pro".to_string(),
                "gemini-pro-vision".to_string(),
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
        // Convert messages to Gemini format
        let gemini_messages = self.format_messages(messages);

        let mut request_body = json!({
            "contents": gemini_messages,
            "generationConfig": {
                "maxOutputTokens": 4096,
                "temperature": 0.9,
            },
        });

        // Add tools if provided (function calling)
        if let Some(tools) = tools {
            request_body["tools"] = json!(self.format_tools(tools));
        }

        let api_base = self.config.api_base.as_deref()
            .unwrap_or("https://generativelanguage.googleapis.com/v1beta");
        let endpoint = format!("{}/models/{}:generateContent", api_base, self.model_name);

        let mut request = self.client.post(&endpoint);

        // Set up authentication - Gemini uses API key as query parameter
        if let Some(api_key) = &self.config.api_key {
            request = request.query(&[("key", api_key)]);
        }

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
        let function_declarations: Vec<Value> = tools
            .iter()
            .map(|tool| {
                json!({
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": tool.parameters
                })
            })
            .collect();

        vec![json!({
            "functionDeclarations": function_declarations
        })]
    }

    fn capabilities(&self) -> ProviderCapabilities {
        self.capabilities.clone()
    }

    fn model_info(&self) -> ModelInfo {
        ModelInfo {
            name: self.model_name.clone(),
            provider: "Google".to_string(),
            max_tokens: self.capabilities.max_tokens,
            supports_function_calling: self.capabilities.supports_function_calling,
            supports_streaming: self.capabilities.supports_streaming,
            supports_vision: self.capabilities.supports_vision,
            supports_images: self.capabilities.supports_images,
        }
    }

    fn is_available(&self) -> bool {
        // Gemini provider is always available with HTTP client
        true
    }
}

impl GeminiProvider {
    /// Convert messages to Gemini format
    fn format_messages(&self, messages: &[Message]) -> Vec<Value> {
        let mut gemini_messages = Vec::new();

        for msg in messages {
            match msg.role {
                MessageRole::System => {
                    // Gemini handles system messages as a user message followed by model response
                    gemini_messages.push(json!({
                        "role": "user",
                        "parts": vec![json!({
                            "text": msg.content.clone()
                        })]
                    }));
                    gemini_messages.push(json!({
                        "role": "model",
                        "parts": vec![json!({
                            "text": "I understand. I'll follow these instructions."
                        })]
                    }));
                }
                MessageRole::User => {
                    gemini_messages.push(json!({
                        "role": "user",
                        "parts": vec![json!({
                            "text": msg.content.clone()
                        })]
                    }));
                }
                MessageRole::Assistant => {
                    gemini_messages.push(json!({
                        "role": "model",
                        "parts": vec![json!({
                            "text": msg.content.clone()
                        })]
                    }));
                }
                MessageRole::Tool => {
                    // Gemini expects tool responses to be sent as user messages with function response
                    if let Some(tool_call_id) = msg.metadata.get("tool_call_id") {
                        gemini_messages.push(json!({
                            "role": "user",
                            "parts": vec![json!({
                                "functionResponse": {
                                    "name": tool_call_id,
                                    "response": {
                                        "result": msg.content.clone()
                                    }
                                }
                            })]
                        }));
                    }
                }
            }
        }

        gemini_messages
    }

    /// Parse response from Gemini API
    fn parse_response(&self, response: Value) -> ProviderResult<ProviderResponse> {
        let mut content = String::new();
        let mut tool_calls = Vec::new();

        if let Some(candidates) = response.get("candidates").and_then(|c| c.as_array()) {
            if let Some(candidate) = candidates.first() {
                if let Some(content_parts) = candidate.get("content").and_then(|c| c.get("parts")).and_then(|p| p.as_array()) {
                    for part in content_parts {
                        // Handle text content
                        if let Some(text) = part.get("text").and_then(|t| t.as_str()) {
                            content.push_str(text);
                        }

                        // Handle function calls
                        if let Some(function_call) = part.get("functionCall") {
                            if let (Some(name), Some(args)) = (
                                function_call.get("name").and_then(|n| n.as_str()),
                                function_call.get("args"),
                            ) {
                                tool_calls.push(ToolCall {
                                    id: format!("call_{}", uuid::Uuid::new_v4()), // Generate unique ID
                                    name: name.to_string(),
                                    arguments: args.to_string(),
                                });
                            }
                        }
                    }
                }

                // Extract usage information if available
                let usage = candidate.get("usageMetadata").map(|u| TokenUsage {
                    prompt_tokens: u
                        .get("promptTokenCount")
                        .and_then(|p| p.as_u64())
                        .unwrap_or(0) as u32,
                    completion_tokens: u
                        .get("candidatesTokenCount")
                        .and_then(|c| c.as_u64())
                        .unwrap_or(0) as u32,
                    total_tokens: u
                        .get("totalTokenCount")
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

        // If we can't parse the expected format, return an error
        Err(ModelProviderError::InvalidResponseFormat(
            "Unable to parse Gemini response format".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::messages::Message;

    #[tokio::test]
    async fn test_gemini_provider_creation() {
        let config = ModelProviderConfig::new()
            .api_key("test-key");

        let provider = GeminiProvider::new("gemini-1.5-pro", &config);
        assert!(provider.is_ok());
    }

    #[tokio::test]
    async fn test_message_formatting() {
        let config = ModelProviderConfig::new();
        let provider = GeminiProvider::new("gemini-1.5-pro", &config).unwrap();

        let messages = vec![
            Message::new(MessageRole::System, "You are a helpful assistant."),
            Message::new(MessageRole::User, "Hello, world!"),
        ];

        let formatted = provider.format_messages(&messages);
        assert_eq!(formatted.len(), 4); // System becomes 2 messages, user becomes 1
        assert_eq!(formatted[0]["role"], "user");
        assert_eq!(formatted[1]["role"], "model");
        assert_eq!(formatted[2]["role"], "user");
    }

    #[tokio::test]
    async fn test_tool_formatting() {
        let config = ModelProviderConfig::new();
        let provider = GeminiProvider::new("gemini-1.5-pro", &config).unwrap();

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
        assert!(formatted[0]["functionDeclarations"].is_array());
        assert_eq!(formatted[0]["functionDeclarations"][0]["name"], "get_weather");
        assert_eq!(formatted[0]["functionDeclarations"][0]["description"], "Get weather information");
    }
}