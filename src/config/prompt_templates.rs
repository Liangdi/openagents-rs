//! Prompt templates for OpenAgents

/// Default LLM user prompt template
pub const DEFAULT_LLM_USER_PROMPT_TEMPLATE: &str = "User: {message}\nAssistant:";

/// Default system prompt template
pub const DEFAULT_SYSTEM_PROMPT_TEMPLATE: &str = "You are a helpful AI assistant.";

/// Default agent user prompt template
pub const DEFAULT_AGENT_USER_PROMPT_TEMPLATE: &str = "User: {message}\nAssistant:";