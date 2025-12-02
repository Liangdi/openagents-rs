//! AWS Bedrock provider for Rust OpenAgents
//!
//! This module provides an AWS Bedrock provider that supports Claude and other models
//! through AWS Bedrock service.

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

/// AWS Bedrock provider supporting Claude and other models
#[derive(Debug)]
pub struct BedrockProvider {
    model_name: String,
    client: Client,
    config: ModelProviderConfig,
    capabilities: ProviderCapabilities,
    region: String,
}

#[async_trait]
impl BaseModelProvider for BedrockProvider {
    fn new(model_name: &str, config: &ModelProviderConfig) -> ProviderResult<Self> {
        let client = ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| ModelProviderError::NetworkError(e.to_string()))?;

        let region = config.region.clone()
            .or_else(|| config.extra_params.get("region").and_then(|r| r.as_str().map(String::from)))
            .unwrap_or_else(|| "us-east-1".to_string());

        let capabilities = ProviderCapabilities {
            supports_function_calling: true,
            supports_streaming: true, // Bedrock supports streaming
            supports_vision: true,    // Some Bedrock models support vision
            supports_images: true,
            max_tokens: 4096,
            max_input_length: 200000, // Claude on Bedrock supports up to 200k
            supported_models: vec![
                "anthropic.claude-3-5-sonnet-20241022-v2:0".to_string(),
                "anthropic.claude-3-5-haiku-20241022-v1:0".to_string(),
                "anthropic.claude-3-opus-20240229-v1:0".to_string(),
                "anthropic.claude-3-sonnet-20240229-v1:0".to_string(),
                "anthropic.claude-3-haiku-20240307-v1:0".to_string(),
            ],
        };

        Ok(Self {
            model_name: model_name.to_string(),
            client,
            config: config.clone(),
            capabilities,
            region,
        })
    }

    async fn chat_completion(
        &self,
        messages: &[Message],
        tools: Option<&[ToolDefinition]>,
    ) -> ProviderResult<ProviderResponse> {
        // Check if this is a Claude model
        if self.model_name.contains("claude") {
            self.claude_bedrock_completion(messages, tools).await
        } else {
            Err(ModelProviderError::UnsupportedProvider)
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
            provider: "AWS Bedrock".to_string(),
            max_tokens: self.capabilities.max_tokens,
            supports_function_calling: self.capabilities.supports_function_calling,
            supports_streaming: self.capabilities.supports_streaming,
            supports_vision: self.capabilities.supports_vision,
            supports_images: self.capabilities.supports_images,
        }
    }

    fn is_available(&self) -> bool {
        // Check if AWS credentials are available
        // For now, we'll assume it's available and handle errors at runtime
        true
    }
}

impl BedrockProvider {
    /// Handle Claude models on Bedrock
    async fn claude_bedrock_completion(
        &self,
        messages: &[Message],
        tools: Option<&[ToolDefinition]>,
    ) -> ProviderResult<ProviderResponse> {
        // Convert messages to Claude Bedrock format
        let (claude_messages, system_message) = self.format_claude_messages(messages);

        let mut body = json!({
            "anthropic_version": "bedrock-2023-05-31",
            "max_tokens": 4096,
            "messages": claude_messages,
        });

        // Add system message if present
        if let Some(system) = system_message {
            body["system"] = json!(system);
        }

        // Add tools if provided
        if let Some(tools) = tools {
            body["tools"] = json!(self.format_tools(tools));
        }

        // Construct the Bedrock endpoint
        let endpoint = format!(
            "https://bedrock-runtime.{}.amazonaws.com/model/{}/invoke",
            self.region, self.model_name
        );

        let mut request = self.client.post(&endpoint);

        // Set up AWS Signature v4 authentication
        // This is a simplified version - in production, you'd want to use proper AWS SDK
        if let (Some(access_key), Some(secret_key)) = (&self.config.api_key, &self.config.api_base) {
            // For now, we'll use api_key as access_key and api_base as secret_key (temporary solution)
            // In a proper implementation, you'd use AWS credentials chain
            let aws_region = &self.region;
            let service = "bedrock";

            // Note: This is a simplified approach. For production use, you should
            // use the AWS SDK for Rust or implement proper AWS SigV4 signing
            request = request.header("X-Amz-Target", "BedrockRuntime.InvokeModel");

            // Add AWS headers
            if let Some(session_token) = self.config.extra_params.get("aws_session_token") {
                if let Some(token_str) = session_token.as_str() {
                    request = request.header("X-Amz-Security-Token", token_str);
                }
            }

            // Add content type
            request = request.header("content-type", "application/json");
        }

        let response = request
            .json(&body)
            .send()
            .await
            .map_err(|e| ModelProviderError::NetworkError(e.to_string()))?;

        if response.status().is_success() {
            let response_body: Value = response
                .json()
                .await
                .map_err(|e| ModelProviderError::InvalidResponseFormat(e.to_string()))?;

            self.parse_claude_response(response_body)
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

    /// Convert messages to Claude Bedrock format
    /// Returns (messages, system_message) where system_message is optional
    fn format_claude_messages(&self, messages: &[Message]) -> (Vec<Value>, Option<String>) {
        let mut claude_messages = Vec::new();
        let mut system_message = None;

        for msg in messages {
            match msg.role {
                MessageRole::System => {
                    system_message = Some(msg.content.clone());
                }
                MessageRole::User => {
                    claude_messages.push(json!({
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

                            claude_messages.push(json!({
                                "role": "assistant",
                                "content": content,
                            }));
                        } else {
                            claude_messages.push(json!({
                                "role": "assistant",
                                "content": msg.content.clone(),
                            }));
                        }
                    } else {
                        claude_messages.push(json!({
                            "role": "assistant",
                            "content": msg.content.clone(),
                        }));
                    }
                }
                MessageRole::Tool => {
                    // For tool responses, we need to create a user message with tool_result content
                    if let Some(tool_call_id) = msg.metadata.get("tool_call_id") {
                        claude_messages.push(json!({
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

        (claude_messages, system_message)
    }

    /// Parse Claude response from Bedrock
    fn parse_claude_response(&self, response: Value) -> ProviderResult<ProviderResponse> {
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

        // Note: Bedrock doesn't return token usage in the same way
        let usage = None;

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
    async fn test_bedrock_provider_creation() {
        let config = ModelProviderConfig::new()
            .api_key("test-access-key")
            .region("us-west-2");

        let provider = BedrockProvider::new("anthropic.claude-3-5-sonnet-20241022-v2:0", &config);
        assert!(provider.is_ok());
    }

    #[tokio::test]
    async fn test_claude_message_formatting() {
        let config = ModelProviderConfig::new();
        let provider = BedrockProvider::new("anthropic.claude-3-5-sonnet-20241022-v2:0", &config).unwrap();

        let messages = vec![
            Message::new(MessageRole::System, "You are a helpful assistant."),
            Message::new(MessageRole::User, "Hello, world!"),
        ];

        let (formatted, system) = provider.format_claude_messages(&messages);
        assert_eq!(formatted.len(), 1);
        assert_eq!(formatted[0]["role"], "user");
        assert_eq!(formatted[0]["content"], "Hello, world!");
        assert_eq!(system.unwrap(), "You are a helpful assistant.");
    }

    #[tokio::test]
    async fn test_tool_formatting() {
        let config = ModelProviderConfig::new();
        let provider = BedrockProvider::new("anthropic.claude-3-5-sonnet-20241022-v2:0", &config).unwrap();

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