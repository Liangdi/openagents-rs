//! Configuration models for OpenAgents agents

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// LLM Provider types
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

impl std::fmt::Display for LLMProviderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LLMProviderType::OpenAI => write!(f, "openai"),
            LLMProviderType::Claude => write!(f, "claude"),
            LLMProviderType::Gemini => write!(f, "gemini"),
            LLMProviderType::DeepSeek => write!(f, "deepseek"),
            LLMProviderType::Qwen => write!(f, "qwen"),
            LLMProviderType::Grok => write!(f, "grok"),
            LLMProviderType::Mistral => write!(f, "mistral"),
            LLMProviderType::Cohere => write!(f, "cohere"),
            LLMProviderType::Together => write!(f, "together"),
            LLMProviderType::Perplexity => write!(f, "perplexity"),
            LLMProviderType::Bedrock => write!(f, "bedrock"),
            LLMProviderType::Azure => write!(f, "azure"),
        }
    }
}

/// Trigger for an agent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTriggerConfigItem {
    /// Event name to trigger the agent
    pub event: String,
    /// Instruction on how to respond to the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction: Option<String>,
}

/// Configuration for a SimpleAgentRunner instance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// System instruction/prompt for the agent
    pub instruction: String,

    /// Name of the model to use
    pub model_name: String,

    /// Model provider (auto-detected if not specified)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<LLMProviderType>,

    /// Custom API base URL (overrides provider defaults)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_base: Option<String>,

    /// API key (if not provided, will use environment variables)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,

    /// Triggers for the agent
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triggers: Vec<AgentTriggerConfigItem>,

    /// Whether to react to all messages
    #[serde(default)]
    pub react_to_all_messages: bool,

    /// Maximum number of iterations for the agent to respond
    #[serde(default = "default_max_iterations")]
    pub max_iterations: usize,

    /// Custom system prompt template (uses instruction if not provided)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_prompt_template: Option<String>,

    /// Custom user prompt template for conversation formatting
    #[serde(default = "default_user_prompt_template")]
    pub user_prompt_template: String,

    /// Custom user prompt template for LLM conversation formatting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_user_prompt_template: Option<String>,

    /// MCP servers to connect to for additional tools and capabilities
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcps: Vec<MCPServerConfig>,

    /// List of custom tools to make available to this agent
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<AgentToolConfig>,

    /// Delay before reacting to messages
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaction_delay: Option<ReactionDelay>,

    /// Additional provider-specific configuration
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub provider_config: HashMap<String, serde_json::Value>,
}

/// Reaction delay configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReactionDelay {
    /// Fixed delay in seconds
    Fixed(f64),
    /// Random delay within range
    Random { min: f64, max: f64 },
}

impl ReactionDelay {
    /// Compute the reaction delay in seconds
    pub fn compute(&self) -> f64 {
        match self {
            ReactionDelay::Fixed(seconds) => *seconds,
            ReactionDelay::Random { min, max } => {
                use rand::Rng;
                let mut rng = rand::thread_rng();
                rng.gen_range(*min..=*max)
            }
        }
    }
}

/// MCP (Model Context Protocol) server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPServerConfig {
    /// Server name or identifier
    pub name: String,
    /// Server type (e.g., "filesystem", "github", etc.)
    pub server_type: String,
    /// Server configuration
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub config: HashMap<String, serde_json::Value>,
    /// Whether this server is enabled
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// Agent tool configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentToolConfig {
    /// Tool name
    pub name: String,
    /// Tool type (e.g., "function", "api", etc.)
    pub tool_type: String,
    /// Tool configuration
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub config: HashMap<String, serde_json::Value>,
    /// Tool description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Errors related to agent configuration
#[derive(Error, Debug)]
pub enum AgentConfigError {
    #[error("Model name must be a non-empty string")]
    EmptyModelName,

    #[error("API base must be a valid HTTP/HTTPS URL")]
    InvalidApiBase,

    #[error("System prompt template must be a non-empty string")]
    EmptySystemPromptTemplate,

    #[error("User prompt template must be a non-empty string")]
    EmptyUserPromptTemplate,

    #[error("Configuration file not found: {0}")]
    FileNotFound(String),

    #[error("Invalid YAML configuration: {0}")]
    InvalidYaml(#[from] serde_yaml::Error),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

impl AgentConfig {
    /// Create a new agent config
    pub fn new(instruction: String, model_name: String) -> Self {
        Self {
            instruction,
            model_name,
            provider: None,
            api_base: None,
            api_key: None,
            triggers: Vec::new(),
            react_to_all_messages: false,
            max_iterations: 10,
            system_prompt_template: None,
            user_prompt_template: default_user_prompt_template(),
            llm_user_prompt_template: None,
            mcps: Vec::new(),
            tools: Vec::new(),
            reaction_delay: None,
            provider_config: HashMap::new(),
        }
    }

    /// Load configuration from a YAML file
    pub fn from_yaml_file(file_path: &str) -> Result<Self, AgentConfigError> {
        let content = std::fs::read_to_string(file_path)
            .map_err(|e| AgentConfigError::FileNotFound(format!("{}: {}", file_path, e)))?;

        let data: serde_yaml::Value = serde_yaml::from_str(&content)?;

        // Extract config section if present
        let config_data = if let Some(config) = data.get("config") {
            config.clone()
        } else {
            data
        };

        serde_yaml::from_value(config_data)
            .map_err(AgentConfigError::InvalidYaml)
    }

    /// Save configuration to a YAML file
    pub fn to_yaml_file(&self, file_path: &str, include_type: bool) -> Result<(), AgentConfigError> {
        if include_type {
            let mut map = serde_yaml::Mapping::new();
            map.insert(
                serde_yaml::Value::String("type".to_string()),
                serde_yaml::Value::String("simple".to_string()),
            );
            map.insert(
                serde_yaml::Value::String("config".to_string()),
                serde_yaml::to_value(self).map_err(AgentConfigError::InvalidYaml)?,
            );

            let output = serde_yaml::Value::Mapping(map);

            let yaml_string = serde_yaml::to_string(&output)
                .map_err(AgentConfigError::InvalidYaml)?;

            std::fs::write(file_path, yaml_string)
                .map_err(|e| AgentConfigError::FileNotFound(format!("{}: {}", file_path, e)))?;
        } else {
            let yaml_string = serde_yaml::to_string(self)
                .map_err(AgentConfigError::InvalidYaml)?;

            std::fs::write(file_path, yaml_string)
                .map_err(|e| AgentConfigError::FileNotFound(format!("{}: {}", file_path, e)))?;
        }

        Ok(())
    }

    /// Determine the model provider based on configuration
    pub fn determine_provider(&self) -> LLMProviderType {
        if let Some(provider) = &self.provider {
            return provider.clone();
        }

        // Auto-detect provider based on API base
        if let Some(api_base) = &self.api_base {
            if api_base.contains("azure.com") {
                return LLMProviderType::Azure;
            } else if api_base.contains("deepseek.com") {
                return LLMProviderType::DeepSeek;
            } else if api_base.contains("aliyuncs.com") {
                return LLMProviderType::Qwen;
            } else if api_base.contains("x.ai") {
                return LLMProviderType::Grok;
            } else if api_base.contains("anthropic.com") {
                return LLMProviderType::Claude;
            } else if api_base.contains("googleapis.com") {
                return LLMProviderType::Gemini;
            }
        }

        // Auto-detect based on model name
        let model_lower = self.model_name.to_lowercase();
        if model_lower.contains("gpt") || model_lower.contains("openai") {
            LLMProviderType::OpenAI
        } else if model_lower.contains("claude") {
            LLMProviderType::Claude
        } else if model_lower.contains("gemini") {
            LLMProviderType::Gemini
        } else if model_lower.contains("deepseek") {
            LLMProviderType::DeepSeek
        } else if model_lower.contains("qwen") {
            LLMProviderType::Qwen
        } else if model_lower.contains("grok") {
            LLMProviderType::Grok
        } else if model_lower.contains("mistral") || model_lower.contains("mixtral") {
            LLMProviderType::Mistral
        } else if model_lower.contains("command") {
            LLMProviderType::Cohere
        } else if model_lower.contains("llama") || model_lower.contains("meta-") {
            LLMProviderType::Together
        } else if model_lower.contains("sonar") {
            LLMProviderType::Perplexity
        } else if self.model_name.contains("anthropic.") {
            LLMProviderType::Bedrock
        } else {
            LLMProviderType::OpenAI
        }
    }

    /// Get the effective system prompt template (custom or instruction)
    pub fn get_effective_system_prompt_template(&self) -> &str {
        self.system_prompt_template.as_ref().unwrap_or(&self.instruction)
    }
}

// Helper functions for defaults
fn default_max_iterations() -> usize {
    10
}

fn default_user_prompt_template() -> String {
    "User: {message}\nAssistant:".to_string()
}

fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_config_creation() {
        let config = AgentConfig::new(
            "You are a helpful assistant.".to_string(),
            "gpt-4".to_string(),
        );

        assert_eq!(config.instruction, "You are a helpful assistant.");
        assert_eq!(config.model_name, "gpt-4");
        assert_eq!(config.max_iterations, 10);
        assert!(!config.react_to_all_messages);
    }

    #[test]
    fn test_provider_detection() {
        let mut config = AgentConfig::new(
            "Test instruction".to_string(),
            "gpt-4".to_string(),
        );

        // Test auto-detection from model name
        assert_eq!(config.determine_provider(), LLMProviderType::OpenAI);

        config.model_name = "claude-3-sonnet".to_string();
        assert_eq!(config.determine_provider(), LLMProviderType::Claude);

        // Test explicit provider
        config.provider = Some(LLMProviderType::Gemini);
        assert_eq!(config.determine_provider(), LLMProviderType::Gemini);

        // Test auto-detection from API base
        config.provider = None;
        config.api_base = Some("https://api.anthropic.com".to_string());
        assert_eq!(config.determine_provider(), LLMProviderType::Claude);
    }

    #[test]
    fn test_reaction_delay() {
        let fixed_delay = ReactionDelay::Fixed(2.5);
        assert_eq!(fixed_delay.compute(), 2.5);

        let random_delay = ReactionDelay::Random { min: 1.0, max: 3.0 };
        let computed = random_delay.compute();
        assert!(computed >= 1.0 && computed <= 3.0);
    }
}