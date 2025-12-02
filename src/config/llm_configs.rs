//! LLM configuration for OpenAgents

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// LLM provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    /// Provider name
    pub provider: String,
    /// API base URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_base: Option<String>,
    /// Available models
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<String>,
}

/// Model configurations
pub type MODEL_CONFIGS = HashMap<String, LLMConfig>;

/// LLM provider type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LLMProviderType {
    OpenAI,
    Claude,
    Gemini,
    DeepSeek,
    Qwen,
    Grok,
    Mistral,
    Cohere,
    Together,
    Perplexity,
    Bedrock,
    Azure,
}

impl Default for LLMProviderType {
    fn default() -> Self {
        LLMProviderType::OpenAI
    }
}