//! Model provider implementations for different AI services

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use async_trait::async_trait;

// LMS-specific message structures for language model APIs

/// Message role for language model interactions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

/// Message for language model interactions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Message {
    pub fn new(role: MessageRole, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            metadata: HashMap::new(),
        }
    }

    pub fn add_content(mut self, content: impl Into<String>) -> Self {
        self.content = format!("{}\n{}", self.content, content.into());
        self
    }

    pub fn with_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }
}

/// Model provider error types
#[derive(Debug, thiserror::Error)]
pub enum ModelProviderError {
    #[error("Model provider not supported")]
    UnsupportedProvider,
    #[error("Failed to call API: {0}")]
    ApiError(String),
    #[error("Authentication error: {0}")]
    AuthenticationError(String),
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    #[error("Rate limit exceeded")]
    RateLimitError,
    #[error("Invalid response format: {0}")]
    InvalidResponseFormat(String),
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Tool error: {0}")]
    ToolError(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Result type for model provider operations
pub type ProviderResult<T> = Result<T, ModelProviderError>;

/// Message in standardized format for model providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderMessage {
    pub role: MessageRole,
    pub content: String,
    pub tool_calls: Option<Vec<ToolCall>>,
}

/// Tool call information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// Response from model providers in standardized format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub usage: Option<TokenUsage>,
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Abstract base trait for model providers
#[async_trait]
pub trait BaseModelProvider: Send + Sync {
    /// Create a new model provider instance
    fn new(model_name: &str, config: &ModelProviderConfig) -> ProviderResult<Self>
    where
        Self: Sized;

    /// Generate a chat completion
    async fn chat_completion(
        &self,
        messages: &[Message],
        tools: Option<&[ToolDefinition]>,
    ) -> ProviderResult<ProviderResponse>;

    /// Format tools for this provider
    fn format_tools(&self, tools: &[ToolDefinition]) -> Vec<Value>;

    /// Get provider capabilities
    fn capabilities(&self) -> ProviderCapabilities;

    /// Check if provider supports function calling
    fn supports_function_calling(&self) -> bool {
        self.capabilities().supports_function_calling
    }

    /// Get model information
    fn model_info(&self) -> ModelInfo;

    /// Check if provider is available (has required dependencies)
    fn is_available(&self) -> bool;
}

/// Model provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProviderConfig {
    pub api_key: Option<String>,
    pub api_base: Option<String>,
    pub api_version: Option<String>,
    pub region: Option<String>,
    pub timeout_seconds: u64,
    pub max_retries: u32,
    pub extra_params: HashMap<String, serde_json::Value>,
}

impl Default for ModelProviderConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            api_base: None,
            api_version: None,
            region: None,
            timeout_seconds: 60,
            max_retries: 3,
            extra_params: HashMap::new(),
        }
    }
}

impl ModelProviderConfig {
    /// Create a new configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Set API key
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Set API base URL
    pub fn api_base(mut self, url: impl Into<String>) -> Self {
        self.api_base = Some(url.into());
        self
    }

    /// Set API version
    pub fn api_version(mut self, version: impl Into<String>) -> Self {
        self.api_version = Some(version.into());
        self
    }

    /// Set region
    pub fn region(mut self, region: impl Into<String>) -> Self {
        self.region = Some(region.into());
        self
    }

    /// Set timeout in seconds
    pub fn timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = seconds;
        self
    }

    /// Set max retries
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// Add extra parameter
    pub fn extra_param(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.extra_params.insert(key.into(), value);
        self
    }
}

/// Provider capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub supports_function_calling: bool,
    pub supports_streaming: bool,
    pub supports_vision: bool,
    pub supports_images: bool,
    pub max_tokens: u32,
    pub max_input_length: u32,
    pub supported_models: Vec<String>,
}

/// Model information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    pub provider: String,
    pub max_tokens: u32,
    pub supports_function_calling: bool,
    pub supports_streaming: bool,
    pub supports_vision: bool,
    pub supports_images: bool,
}

/// Tool definition for function calling
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: ToolParameters,
}

/// Tool parameters schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParameters {
    #[serde(rename = "type")]
    pub param_type: String,
    pub properties: HashMap<String, ToolProperty>,
    pub required: Vec<String>,
}

/// Tool property definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolProperty {
    #[serde(rename = "type")]
    pub param_type: String,
    pub description: Option<String>,
    pub enum_values: Option<Vec<serde_json::Value>>,
}

#[cfg(feature = "lms")]
pub mod openai;
#[cfg(feature = "lms")]
pub use openai::OpenAIProvider;

#[cfg(feature = "lms")]
pub mod anthropic;
#[cfg(feature = "lms")]
pub use anthropic::AnthropicProvider;

#[cfg(feature = "lms")]
pub mod bedrock;
#[cfg(feature = "lms")]
pub use bedrock::BedrockProvider;

#[cfg(feature = "lms")]
pub mod gemini;
#[cfg(feature = "lms")]
pub use gemini::GeminiProvider;

pub mod generic;
pub use generic::SimpleGenericProvider;