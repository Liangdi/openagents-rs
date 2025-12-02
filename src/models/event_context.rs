//! Event context models

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::models::event::Event;

/// Event processing context
#[derive(Debug, Clone)]
pub struct EventContext {
    /// The event being processed
    pub event: Event,

    /// Agent ID that's processing this event
    pub agent_id: String,

    /// Context data for processing
    pub context_data: HashMap<String, serde_json::Value>,

    /// Processing metadata
    pub metadata: EventContextMetadata,
}

/// Metadata for event processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventContextMetadata {
    /// Timestamp when context was created
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// Number of times this event has been processed
    pub process_count: u32,

    /// Processing timeout in seconds
    pub timeout_seconds: Option<u64>,

    /// Whether this is a retry
    pub is_retry: bool,

    /// Original event ID (for retries)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_event_id: Option<String>,

    /// Processing chain (agent IDs that have processed this event)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processing_chain: Vec<String>,
}

impl EventContext {
    /// Create a new event context
    pub fn new(event: Event, agent_id: String) -> Self {
        Self {
            event,
            agent_id,
            context_data: HashMap::new(),
            metadata: EventContextMetadata {
                created_at: chrono::Utc::now(),
                process_count: 1,
                timeout_seconds: None,
                is_retry: false,
                original_event_id: None,
                processing_chain: Vec::new(),
            },
        }
    }

    /// Create a context for retrying an event
    pub fn for_retry(original_context: &EventContext) -> Self {
        let mut event = original_context.event.clone();

        // Generate new event ID if it exists
        if let Some(_) = event.event_id {
            use uuid::Uuid;
            event.event_id = Some(format!("evt_{}", Uuid::new_v4()));
        }

        Self {
            event,
            agent_id: original_context.agent_id.clone(),
            context_data: original_context.context_data.clone(),
            metadata: EventContextMetadata {
                created_at: chrono::Utc::now(),
                process_count: original_context.metadata.process_count + 1,
                timeout_seconds: original_context.metadata.timeout_seconds,
                is_retry: true,
                original_event_id: original_context.event.event_id.clone(),
                processing_chain: original_context.metadata.processing_chain.clone(),
            },
        }
    }

    /// Add context data
    pub fn add_data(mut self, key: String, value: serde_json::Value) -> Self {
        self.context_data.insert(key, value);
        self
    }

    /// Get context data
    pub fn get_data<T>(&self, key: &str) -> Option<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.context_data.get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Set timeout in seconds
    pub fn with_timeout(mut self, timeout_seconds: u64) -> Self {
        self.metadata.timeout_seconds = Some(timeout_seconds);
        self
    }

    /// Add agent to processing chain
    pub fn add_to_processing_chain(mut self, agent_id: String) -> Self {
        if !self.metadata.processing_chain.contains(&agent_id) {
            self.metadata.processing_chain.push(agent_id);
        }
        self
    }

    /// Check if the context has timed out
    pub fn is_timed_out(&self) -> bool {
        if let Some(timeout_seconds) = self.metadata.timeout_seconds {
            let elapsed = chrono::Utc::now()
                .signed_duration_since(self.metadata.created_at);
            elapsed.num_seconds() > timeout_seconds as i64
        } else {
            false
        }
    }

    /// Get the processing time in seconds
    pub fn processing_time_seconds(&self) -> f64 {
        let elapsed = chrono::Utc::now()
            .signed_duration_since(self.metadata.created_at);
        elapsed.num_milliseconds() as f64 / 1000.0
    }

    /// Get the maximum number of retries based on configuration
    pub fn max_retries() -> u32 {
        // This could be made configurable
        3
    }

    /// Check if this is the last retry attempt
    pub fn is_last_retry(&self) -> bool {
        self.metadata.process_count >= Self::max_retries()
    }

    /// Create a response event
    pub fn create_response_event(&self, response_event_name: String, payload: HashMap<String, serde_json::Value>) -> Event {
        Event::with_payload(
            response_event_name,
            self.agent_id.clone(),
            payload,
        )
        .to(self.event.source_id.clone())
        .add_metadata("in_reply_to".to_string(),
            serde_json::Value::String(self.event.event_name.clone()))
    }

    /// Create a response event with no payload
    pub fn create_response(&self, response_event_name: String) -> Event {
        self.create_response_event(response_event_name, HashMap::new())
    }
}

impl Default for EventContextMetadata {
    fn default() -> Self {
        Self {
            created_at: chrono::Utc::now(),
            process_count: 1,
            timeout_seconds: None,
            is_retry: false,
            original_event_id: None,
            processing_chain: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::event::Event;
    use serde_json::json;

    #[test]
    fn test_event_context_creation() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());
        let context = EventContext::new(event, "agent2".to_string());

        assert_eq!(context.event.event_name, "test.event");
        assert_eq!(context.agent_id, "agent2");
        assert_eq!(context.metadata.process_count, 1);
        assert!(!context.metadata.is_retry);
    }

    #[test]
    fn test_context_data() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());
        let context = EventContext::new(event, "agent2".to_string())
            .add_data("key1".to_string(), json!("value1"))
            .add_data("key2".to_string(), json!(42));

        assert_eq!(context.get_data::<String>("key1"), Some("value1".to_string()));
        assert_eq!(context.get_data::<i32>("key2"), Some(42));
    }

    #[test]
    fn test_retry_context() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());
        let original_context = EventContext::new(event, "agent2".to_string())
            .add_data("data".to_string(), json!("test"));

        let retry_context = EventContext::for_retry(&original_context);

        assert!(retry_context.metadata.is_retry);
        assert_eq!(retry_context.metadata.process_count, 2);
        assert_eq!(retry_context.agent_id, "agent2");
        assert_eq!(retry_context.get_data::<String>("data"), Some("test".to_string()));
    }

    #[test]
    fn test_timeout() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());
        let context = EventContext::new(event, "agent2".to_string())
            .with_timeout(1);

        assert!(!context.is_timed_out());

        // Simulate time passing (this is just for testing)
        // In real usage, you'd need to mock time
    }

    #[test]
    fn test_processing_chain() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());
        let context = EventContext::new(event, "agent2".to_string())
            .add_to_processing_chain("agent3".to_string())
            .add_to_processing_chain("agent4".to_string());

        assert_eq!(context.metadata.processing_chain.len(), 2);
        assert!(context.metadata.processing_chain.contains(&"agent3".to_string()));
        assert!(context.metadata.processing_chain.contains(&"agent4".to_string()));

        // Test duplicate prevention
        let context = context.add_to_processing_chain("agent3".to_string());
        assert_eq!(context.metadata.processing_chain.len(), 2);
    }

    #[test]
    fn test_response_creation() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());
        let context = EventContext::new(event, "agent2".to_string());

        let response = context.create_response("test.response".to_string());

        assert_eq!(response.event_name, "test.response");
        assert_eq!(response.source_id, "agent2");
        assert_eq!(response.destination_id, Some("agent1".to_string()));
    }

    #[test]
    fn test_response_with_payload() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());
        let context = EventContext::new(event, "agent2".to_string());

        let mut payload = HashMap::new();
        payload.insert("result".to_string(), json!("success"));

        let response = context.create_response_event("test.response".to_string(), payload);

        assert_eq!(response.event_name, "test.response");
        assert_eq!(response.source_id, "agent2");
        assert_eq!(response.destination_id, Some("agent1".to_string()));
        assert_eq!(response.get_payload::<String>("result"), Some("success".to_string()));
    }
}