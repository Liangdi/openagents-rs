//! Agent action models for OpenAgents

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Agent action definitions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAction {
    /// Action name
    pub name: String,

    /// Action description
    pub description: Option<String>,

    /// Action parameters
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<ActionParameter>,

    /// Action type
    pub action_type: ActionType,

    /// Whether this action is enabled
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// Action parameter definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionParameter {
    /// Parameter name
    pub name: String,

    /// Parameter description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Parameter type
    pub parameter_type: ParameterType,

    /// Whether this parameter is required
    #[serde(default)]
    pub required: bool,

    /// Default value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<serde_json::Value>,
}

/// Action type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionType {
    /// Function call action
    Function,
    /// API request action
    Api,
    /// Tool execution action
    Tool,
    /// Message sending action
    Message,
    /// Custom action type
    Custom(String),
}

/// Parameter type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterType {
    /// String parameter
    String,
    /// Integer parameter
    Integer,
    /// Float parameter
    Float,
    /// Boolean parameter
    Boolean,
    /// Array parameter
    Array,
    /// Object parameter
    Object,
    /// Custom parameter type
    Custom(String),
}

/// Agent action execution request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionExecutionRequest {
    /// Action name
    pub action_name: String,

    /// Action parameters
    pub parameters: HashMap<String, serde_json::Value>,

    /// Request ID
    pub request_id: String,

    /// Agent ID making the request
    pub agent_id: String,

    /// Execution context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<ExecutionContext>,
}

/// Agent action execution response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionExecutionResponse {
    /// Request ID
    pub request_id: String,

    /// Whether execution was successful
    pub success: bool,

    /// Execution result
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,

    /// Error message (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,

    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

/// Execution context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionContext {
    /// Context ID
    pub context_id: String,

    /// Context variables
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub variables: HashMap<String, serde_json::Value>,

    /// Execution timeout in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,
}

impl AgentAction {
    /// Create a new action
    pub fn new(name: String, action_type: ActionType) -> Self {
        Self {
            name,
            description: None,
            parameters: Vec::new(),
            action_type,
            enabled: true,
        }
    }

    /// Add a parameter to the action
    pub fn with_parameter(mut self, parameter: ActionParameter) -> Self {
        self.parameters.push(parameter);
        self
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// Set enabled status
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl ActionParameter {
    /// Create a new parameter
    pub fn new(name: String, parameter_type: ParameterType) -> Self {
        Self {
            name,
            description: None,
            parameter_type,
            required: false,
            default_value: None,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// Set required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set default value
    pub fn with_default_value(mut self, default_value: serde_json::Value) -> Self {
        self.default_value = Some(default_value);
        self
    }
}

impl ActionExecutionRequest {
    /// Create a new execution request
    pub fn new(
        action_name: String,
        parameters: HashMap<String, serde_json::Value>,
        agent_id: String,
    ) -> Self {
        use uuid::Uuid;

        Self {
            action_name,
            parameters,
            request_id: format!("req_{}", Uuid::new_v4()),
            agent_id,
            context: None,
        }
    }

    /// Set execution context
    pub fn with_context(mut self, context: ExecutionContext) -> Self {
        self.context = Some(context);
        self
    }
}

impl ActionExecutionResponse {
    /// Create a successful response
    pub fn success(request_id: String, result: serde_json::Value, execution_time_ms: u64) -> Self {
        Self {
            request_id,
            success: true,
            result: Some(result),
            error: None,
            execution_time_ms,
        }
    }

    /// Create an error response
    pub fn error(request_id: String, error: String, execution_time_ms: u64) -> Self {
        Self {
            request_id,
            success: false,
            result: None,
            error: Some(error),
            execution_time_ms,
        }
    }
}

// Helper function for default values
fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_agent_action_creation() {
        let action = AgentAction::new("test_action".to_string(), ActionType::Function)
            .with_description("A test action".to_string())
            .with_parameter(
                ActionParameter::new("param1".to_string(), ParameterType::String)
                    .with_required(true)
                    .with_description("Test parameter".to_string())
            )
            .with_enabled(true);

        assert_eq!(action.name, "test_action");
        assert_eq!(action.action_type, ActionType::Function);
        assert_eq!(action.description, Some("A test action".to_string()));
        assert_eq!(action.parameters.len(), 1);
        assert!(action.enabled);
    }

    #[test]
    fn test_action_parameter() {
        let param = ActionParameter::new("count".to_string(), ParameterType::Integer)
            .with_required(false)
            .with_default_value(json!(42))
            .with_description("Number of items".to_string());

        assert_eq!(param.name, "count");
        assert_eq!(param.parameter_type, ParameterType::Integer);
        assert!(!param.required);
        assert_eq!(param.default_value, Some(json!(42)));
    }

    #[test]
    fn test_action_execution_request() {
        let mut parameters = HashMap::new();
        parameters.insert("message".to_string(), json!("Hello World"));

        let request = ActionExecutionRequest::new(
            "send_message".to_string(),
            parameters,
            "agent1".to_string(),
        );

        assert_eq!(request.action_name, "send_message");
        assert_eq!(request.agent_id, "agent1");
        assert_eq!(request.parameters.get("message"), Some(&json!("Hello World")));
    }

    #[test]
    fn test_action_execution_response() {
        let success_response = ActionExecutionResponse::success(
            "req123".to_string(),
            json!({"status": "ok"}),
            150,
        );

        assert!(success_response.success);
        assert_eq!(success_response.request_id, "req123");
        assert_eq!(success_response.result, Some(json!({"status": "ok"})));
        assert_eq!(success_response.execution_time_ms, 150);

        let error_response = ActionExecutionResponse::error(
            "req456".to_string(),
            "Invalid parameters".to_string(),
            75,
        );

        assert!(!error_response.success);
        assert_eq!(error_response.error, Some("Invalid parameters".to_string()));
    }
}