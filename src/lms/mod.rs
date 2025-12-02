//! Language Model Service (LMS) module for OpenAgents
//!
//! This module provides model provider abstractions for different AI services.

pub mod providers;

#[cfg(feature = "lms")]
pub use providers::{
    BaseModelProvider,
    OpenAIProvider,
    AnthropicProvider,
    BedrockProvider,
    GeminiProvider,
    SimpleGenericProvider,
    ModelProviderError,
    Message,
    MessageRole,
    ToolDefinition,
    ToolParameters,
    TokenUsage,
    ModelProviderConfig,
    ProviderCapabilities,
    ModelInfo,
};

#[cfg(feature = "lms")]
pub mod prelude {
    pub use super::{
        BaseModelProvider,
        OpenAIProvider,
        AnthropicProvider,
        BedrockProvider,
        GeminiProvider,
        SimpleGenericProvider,
    };
}