//! Event response models

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Event response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventResponse {
    /// Whether the event was processed successfully
    pub success: bool,

    /// Response message
    pub message: String,

    /// Response data (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,

    /// Response timestamp
    #[serde(default = "default_timestamp")]
    pub timestamp: DateTime<Utc>,

    /// Error details (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EventError>,

    /// Additional response metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Error information for failed event processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventError {
    /// Error code
    pub code: String,

    /// Error message
    pub message: String,

    /// Error details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,

    /// Stack trace (for debugging)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack_trace: Option<String>,
}

impl EventResponse {
    /// Create a successful response
    pub fn success(message: String) -> Self {
        Self {
            success: true,
            message,
            data: None,
            timestamp: Utc::now(),
            error: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a successful response with data
    pub fn success_with_data(message: String, data: serde_json::Value) -> Self {
        Self {
            success: true,
            message,
            data: Some(data),
            timestamp: Utc::now(),
            error: None,
            metadata: HashMap::new(),
        }
    }

    /// Create an error response
    pub fn error(message: String) -> Self {
        Self {
            success: false,
            message,
            data: None,
            timestamp: Utc::now(),
            error: None,
            metadata: HashMap::new(),
        }
    }

    /// Create an error response with error details
    pub fn error_with_details(
        message: String,
        code: String,
        error_details: Option<String>,
    ) -> Self {
        let message_clone = message.clone();
        Self {
            success: false,
            message,
            data: None,
            timestamp: Utc::now(),
            error: Some(EventError {
                code,
                message: message_clone,
                details: error_details,
                stack_trace: None,
            }),
            metadata: HashMap::new(),
        }
    }

    /// Set the data
    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = Some(data);
        self
    }

    /// Add metadata
    pub fn add_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Get data as specific type
    pub fn get_data<T>(&self) -> Option<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.data.as_ref()
            .and_then(|d| serde_json::from_value(d.clone()).ok())
    }

    /// Get metadata value
    pub fn get_metadata<T>(&self, key: &str) -> Option<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.metadata.get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Create EventResponse from JSON value
    pub fn from_json(value: serde_json::Value) -> anyhow::Result<Self> {
        serde_json::from_value(value)
            .map_err(|e| anyhow::anyhow!("Failed to parse EventResponse: {}", e))
    }
}

// Helper function for default timestamp
fn default_timestamp() -> DateTime<Utc> {
    Utc::now()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_success_response() {
        let response = EventResponse::success("Operation completed".to_string());

        assert!(response.success);
        assert_eq!(response.message, "Operation completed");
        assert!(response.data.is_none());
        assert!(response.error.is_none());
    }

    #[test]
    fn test_success_response_with_data() {
        let data = json!({"result": "success", "count": 42});
        let response = EventResponse::success_with_data("Operation completed".to_string(), data.clone());

        assert!(response.success);
        assert_eq!(response.message, "Operation completed");
        assert_eq!(response.data, Some(data));
    }

    #[test]
    fn test_error_response() {
        let response = EventResponse::error("Operation failed".to_string());

        assert!(!response.success);
        assert_eq!(response.message, "Operation failed");
        assert!(response.data.is_none());
        assert!(response.error.is_none());
    }

    #[test]
    fn test_error_response_with_details() {
        let response = EventResponse::error_with_details(
            "Operation failed".to_string(),
            "VALIDATION_ERROR".to_string(),
            Some("Invalid input format".to_string()),
        );

        assert!(!response.success);
        assert_eq!(response.message, "Operation failed");

        if let Some(error) = response.error {
            assert_eq!(error.code, "VALIDATION_ERROR");
            assert_eq!(error.message, "Operation failed");
            assert_eq!(error.details, Some("Invalid input format".to_string()));
        } else {
            panic!("Expected error details");
        }
    }

    #[test]
    fn test_response_builder_methods() {
        let data = json!({"status": "ok"});
        let response = EventResponse::success("Test".to_string())
            .with_data(data.clone())
            .add_metadata("trace_id".to_string(), json!("12345"));

        assert!(response.success);
        assert_eq!(response.data, Some(data));
        assert_eq!(response.get_metadata::<String>("trace_id"), Some("12345".to_string()));
    }

    #[test]
    fn test_get_data() {
        let data = json!({"user_id": "user123", "permissions": ["read", "write"]});
        let response = EventResponse::success_with_data("User loaded".to_string(), data);

        let user_data: serde_json::Value = response.get_data().unwrap();
        assert_eq!(user_data["user_id"], "user123");

        if let Some(permissions) = user_data["permissions"].as_array() {
            let permission_strings: Vec<String> = permissions
                .iter()
                .filter_map(|p| p.as_str().map(|s| s.to_string()))
                .collect();
            assert_eq!(permission_strings, vec!["read", "write"]);
        }
    }
}