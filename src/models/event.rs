//! Event models for OpenAgents

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Event visibility levels
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum EventVisibility {
    /// Visible to all agents (for public announcements)
    #[default]
    Public,
    /// All connected agents can see (default)
    Network,
    /// Only agents in specific channel
    Channel,
    /// Only source and target agents
    Direct,
    /// Only specific allowed agents
    Restricted,
    /// Only specific mod can process
    ModOnly,
}

/// Event structure
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// Unique event identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,

    /// Event name/type
    pub event_name: String,

    /// Source agent ID
    pub source_id: String,

    /// Destination agent ID (None for broadcast)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_id: Option<String>,

    /// Event payload
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub payload: HashMap<String, serde_json::Value>,

    /// Event timestamp
    #[serde(default = "default_timestamp")]
    pub timestamp: DateTime<Utc>,

    /// Event visibility
    #[serde(default)]
    pub visibility: EventVisibility,

    /// Authentication secret for the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,

    /// Event group (for group-level events)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,

    /// Additional event metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Event structure for server responses (more permissive)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerEvent {
    /// Unique event identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,

    /// Event name/type
    pub event_name: String,

    /// Source agent ID
    pub source_id: String,

    /// Destination agent ID (None for broadcast)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_id: Option<String>,

    /// Event payload
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub payload: HashMap<String, serde_json::Value>,

    /// Event timestamp
    #[serde(deserialize_with = "deserialize_timestamp")]
    pub timestamp: DateTime<Utc>,

    /// Event visibility
    #[serde(default)]
    pub visibility: EventVisibility,

    /// Authentication secret for the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,

    /// Event group (for group-level events)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,

    /// Additional event metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,

    /// Allowed agents for this event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_agents: Option<serde_json::Value>,

    /// Relevant mod for this event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevant_mod: Option<String>,

    /// Whether this event requires a response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_response: Option<bool>,

    /// Event this is responding to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_to: Option<String>,

    /// Source type (agent, user, system, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<String>,

    /// Text representation for debugging
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_representation: Option<String>,

    /// Thread name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_name: Option<String>,
}

/// System event names
pub mod system_events {
    pub const REGISTER_AGENT: &str = "system.agent.register";
    pub const UNREGISTER_AGENT: &str = "system.agent.unregister";
    pub const POLL_MESSAGES: &str = "system.agent.poll_messages";
    pub const NOTIFICATION_REGISTER_AGENT: &str = "system.notification.agent.register";
    pub const NOTIFICATION_UNREGISTER_AGENT: &str = "system.notification.agent.unregister";
    pub const MOD_LOAD: &str = "system.mod.load";
    pub const MOD_UNLOAD: &str = "system.mod.unload";
}

impl Event {
    /// Create a new event
    pub fn new(event_name: String, source_id: String) -> Self {
        Self {
            event_id: Some(Uuid::new_v4().to_string()),
            event_name,
            source_id,
            destination_id: None,
            payload: HashMap::new(),
            timestamp: Utc::now(),
            visibility: EventVisibility::Public,
            secret: None,
            group: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a new event with payload
    pub fn with_payload(
        event_name: String,
        source_id: String,
        payload: HashMap<String, serde_json::Value>,
    ) -> Self {
        Self {
            event_id: Some(Uuid::new_v4().to_string()),
            event_name,
            source_id,
            destination_id: None,
            payload,
            timestamp: Utc::now(),
            visibility: EventVisibility::Public,
            secret: None,
            group: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a targeted event
    pub fn targeted(
        event_name: String,
        source_id: String,
        destination_id: String,
    ) -> Self {
        Self {
            event_id: Some(Uuid::new_v4().to_string()),
            event_name,
            source_id,
            destination_id: Some(destination_id),
            payload: HashMap::new(),
            timestamp: Utc::now(),
            visibility: EventVisibility::Direct,
            secret: None,
            group: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a group event
    pub fn group_event(
        event_name: String,
        source_id: String,
        group: String,
    ) -> Self {
        Self {
            event_id: Some(Uuid::new_v4().to_string()),
            event_name,
            source_id,
            destination_id: None,
            payload: HashMap::new(),
            timestamp: Utc::now(),
            visibility: EventVisibility::Channel,
            secret: None,
            group: Some(group),
            metadata: HashMap::new(),
        }
    }

    /// Set the event ID
    pub fn with_event_id(mut self, event_id: String) -> Self {
        self.event_id = Some(event_id);
        self
    }

    /// Set the destination
    pub fn to(mut self, destination_id: String) -> Self {
        self.destination_id = Some(destination_id);
        self.visibility = EventVisibility::Direct;
        self
    }

    /// Set the visibility
    pub fn with_visibility(mut self, visibility: EventVisibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// Set the group
    pub fn with_group(mut self, group: String) -> Self {
        self.group = Some(group);
        self.visibility = EventVisibility::Channel;
        self
    }

    /// Set the secret
    pub fn with_secret(mut self, secret: String) -> Self {
        self.secret = Some(secret);
        self
    }

    /// Add payload data
    pub fn add_payload(mut self, key: String, value: serde_json::Value) -> Self {
        self.payload.insert(key, value);
        self
    }

    /// Add metadata
    pub fn add_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Get payload value
    pub fn get_payload<T>(&self, key: &str) -> Option<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.payload.get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Get metadata value
    pub fn get_metadata<T>(&self, key: &str) -> Option<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.metadata.get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Check if this event is targeted to a specific agent
    pub fn is_targeted(&self) -> bool {
        self.destination_id.is_some()
    }

    /// Check if this is a system event
    pub fn is_system_event(&self) -> bool {
        self.event_name.starts_with("system.")
    }

    /// Check if this is a group event
    pub fn is_group_event(&self) -> bool {
        self.group.is_some() && self.visibility == EventVisibility::Channel
    }

    /// Check if this event is from the system agent
    pub fn is_from_system(&self, system_agent_id: &str) -> bool {
        self.source_id == system_agent_id
    }
}

// Helper function for default timestamp
fn default_timestamp() -> DateTime<Utc> {
    Utc::now()
}

/// Custom deserializer for timestamp field that accepts both Unix timestamps and RFC 3339 strings
fn deserialize_timestamp<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{Error, Unexpected};
    use serde_json::Value;

    // Deserialize as a JSON value first to check the type
    let value = Value::deserialize(deserializer)?;

    match value {
        Value::Number(num) => {
            if let Some(timestamp_i64) = num.as_i64() {
                match DateTime::from_timestamp(timestamp_i64, 0) {
                    Some(dt) => Ok(dt),
                    None => Err(D::Error::custom(format!("Invalid Unix timestamp: {}", timestamp_i64))),
                }
            } else if let Some(timestamp_f64) = num.as_f64() {
                match DateTime::from_timestamp(timestamp_f64 as i64, 0) {
                    Some(dt) => Ok(dt),
                    None => Err(D::Error::custom(format!("Invalid Unix timestamp: {}", timestamp_f64))),
                }
            } else {
                Err(D::Error::custom("Invalid number format for timestamp"))
            }
        }
        Value::String(timestamp_str) => {
            match DateTime::parse_from_rfc3339(&timestamp_str) {
                Ok(dt) => Ok(dt.with_timezone(&Utc)),
                Err(e) => Err(D::Error::custom(format!("Invalid RFC 3339 timestamp '{}': {}", timestamp_str, e))),
            }
        }
        _ => {
            Err(D::Error::invalid_type(Unexpected::Other("value"), &"Unix timestamp number or RFC 3339 string"))
        }
    }
}

/// Event thread - maintains a list of events in a conversation thread
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventThread {
    /// List of events in the thread
    #[serde(default)]
    pub events: Vec<Event>,
}

impl EventThread {
    /// Create a new empty event thread
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
        }
    }

    /// Add an event to the thread (deduplicates by event_id)
    pub fn add_event(&mut self, event: Event) {
        // Skip if event with same ID already exists
        if let Some(event_id) = &event.event_id {
            if self.events.iter().any(|e| e.event_id.as_ref() == Some(event_id)) {
                return;
            }
        }
        self.events.push(event);
    }

    /// Get events sorted by timestamp
    pub fn get_events(&self) -> Vec<Event> {
        let mut events = self.events.clone();
        events.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        events
    }

    /// Get the latest event
    pub fn latest_event(&self) -> Option<&Event> {
        self.events.iter().max_by(|a, b| a.timestamp.cmp(&b.timestamp))
    }

    /// Get event count
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Check if thread is empty
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

impl Default for EventThread {
    fn default() -> Self {
        Self::new()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_event_creation() {
        let event = Event::new("test.event".to_string(), "agent1".to_string());

        assert_eq!(event.event_name, "test.event");
        assert_eq!(event.source_id, "agent1");
        assert!(event.destination_id.is_none());
        assert_eq!(event.visibility, EventVisibility::Public);
        assert!(event.payload.is_empty());
    }

    #[test]
    fn test_event_with_payload() {
        let mut payload = HashMap::new();
        payload.insert("message".to_string(), json!("Hello World"));

        let event = Event::with_payload(
            "message.send".to_string(),
            "agent1".to_string(),
            payload,
        );

        assert_eq!(event.event_name, "message.send");
        assert_eq!(event.get_payload::<String>("message"), Some("Hello World".to_string()));
    }

    #[test]
    fn test_targeted_event() {
        let event = Event::targeted(
            "direct.message".to_string(),
            "agent1".to_string(),
            "agent2".to_string(),
        );

        assert!(event.is_targeted());
        assert_eq!(event.destination_id, Some("agent2".to_string()));
        assert_eq!(event.visibility, EventVisibility::Private);
    }

    #[test]
    fn test_group_event() {
        let event = Event::group_event(
            "group.message".to_string(),
            "agent1".to_string(),
            "team1".to_string(),
        );

        assert!(event.is_group_event());
        assert_eq!(event.group, Some("team1".to_string()));
        assert_eq!(event.visibility, EventVisibility::Group);
    }

    #[test]
    fn test_event_builder_methods() {
        let event = Event::new("test.event".to_string(), "agent1".to_string())
            .to("agent2".to_string())
            .with_secret("secret123".to_string())
            .add_payload("data".to_string(), json!("test"))
            .add_metadata("meta".to_string(), json!("value"));

        assert_eq!(event.destination_id, Some("agent2".to_string()));
        assert_eq!(event.secret, Some("secret123".to_string()));
        assert_eq!(event.get_payload::<String>("data"), Some("test".to_string()));
        assert_eq!(event.get_metadata::<String>("meta"), Some("value".to_string()));
    }

    #[test]
    fn test_system_event_detection() {
        let system_event = Event::new("system.agent.register".to_string(), "system".to_string());
        assert!(system_event.is_system_event());

        let user_event = Event::new("user.message".to_string(), "agent1".to_string());
        assert!(!user_event.is_system_event());
    }
}