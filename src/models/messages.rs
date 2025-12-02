//! Message models for OpenAgents

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Message structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Unique message identifier
    pub message_id: String,

    /// Sender agent ID
    pub sender_id: String,

    /// Receiver agent ID (None for broadcast)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_id: Option<String>,

    /// Message content
    pub content: MessageContent,

    /// Message timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Message metadata
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Message content
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MessageContent {
    /// Text message
    Text {
        content: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        format: Option<TextFormat>,
    },

    /// Binary data message
    Binary {
        data: String, // Base64 encoded
        mime_type: String,
        filename: Option<String>,
    },

    /// Event message
    Event {
        event_name: String,
        payload: HashMap<String, serde_json::Value>,
    },

    /// File message
    File {
        file_path: String,
        file_type: String,
        size: u64,
    },

    /// Custom message type
    Custom {
        custom_type: String,
        data: HashMap<String, serde_json::Value>,
    },
}

/// Text format options
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextFormat {
    Plain,
    Markdown,
    Html,
    Json,
}

/// Message thread information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageThread {
    /// Thread ID
    pub thread_id: String,

    /// Thread participants
    pub participants: Vec<String>,

    /// Messages in the thread
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<Message>,

    /// Thread metadata
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Message delivery status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageDelivery {
    /// Message ID
    pub message_id: String,

    /// Receiver ID
    pub receiver_id: String,

    /// Delivery status
    pub status: DeliveryStatus,

    /// Timestamp when status was recorded
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Additional status information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

/// Delivery status enum
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeliveryStatus {
    /// Message is pending delivery
    Pending,
    /// Message has been delivered
    Delivered,
    /// Message delivery failed
    Failed,
    /// Message has been read
    Read,
}

impl Message {
    /// Create a new text message
    pub fn text(
        sender_id: String,
        receiver_id: Option<String>,
        content: String,
    ) -> Self {
        use uuid::Uuid;

        Self {
            message_id: format!("msg_{}", Uuid::new_v4()),
            sender_id,
            receiver_id,
            content: MessageContent::Text {
                content,
                format: Some(TextFormat::Plain),
            },
            timestamp: chrono::Utc::now(),
            metadata: HashMap::new(),
        }
    }

    /// Create a new markdown message
    pub fn markdown(
        sender_id: String,
        receiver_id: Option<String>,
        content: String,
    ) -> Self {
        use uuid::Uuid;

        Self {
            message_id: format!("msg_{}", Uuid::new_v4()),
            sender_id,
            receiver_id,
            content: MessageContent::Text {
                content,
                format: Some(TextFormat::Markdown),
            },
            timestamp: chrono::Utc::now(),
            metadata: HashMap::new(),
        }
    }

    /// Create a new binary message
    pub fn binary(
        sender_id: String,
        receiver_id: Option<String>,
        data: Vec<u8>,
        mime_type: String,
        filename: Option<String>,
    ) -> Self {
        use uuid::Uuid;
        use base64::{Engine as _, engine::general_purpose};

        Self {
            message_id: format!("msg_{}", Uuid::new_v4()),
            sender_id,
            receiver_id,
            content: MessageContent::Binary {
                data: general_purpose::STANDARD.encode(&data),
                mime_type,
                filename,
            },
            timestamp: chrono::Utc::now(),
            metadata: HashMap::new(),
        }
    }

    /// Create a new event message
    pub fn event(
        sender_id: String,
        receiver_id: Option<String>,
        event_name: String,
        payload: HashMap<String, serde_json::Value>,
    ) -> Self {
        use uuid::Uuid;

        Self {
            message_id: format!("msg_{}", Uuid::new_v4()),
            sender_id,
            receiver_id,
            content: MessageContent::Event {
                event_name,
                payload,
            },
            timestamp: chrono::Utc::now(),
            metadata: HashMap::new(),
        }
    }

    /// Add metadata to the message
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Check if this is a targeted message (has specific receiver)
    pub fn is_targeted(&self) -> bool {
        self.receiver_id.is_some()
    }

    /// Check if this is a broadcast message
    pub fn is_broadcast(&self) -> bool {
        self.receiver_id.is_none()
    }

    /// Get the text content if it's a text message
    pub fn get_text_content(&self) -> Option<&str> {
        match &self.content {
            MessageContent::Text { content, .. } => Some(content),
            _ => None,
        }
    }

    /// Get the text format if it's a text message
    pub fn get_text_format(&self) -> Option<&TextFormat> {
        match &self.content {
            MessageContent::Text { format, .. } => format.as_ref(),
            _ => None,
        }
    }
}

impl MessageThread {
    /// Create a new message thread
    pub fn new(thread_id: String, participants: Vec<String>) -> Self {
        Self {
            thread_id,
            participants,
            messages: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Add a message to the thread
    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
    }

    /// Get messages from a specific sender
    pub fn get_messages_from(&self, sender_id: &str) -> Vec<&Message> {
        self.messages
            .iter()
            .filter(|m| m.sender_id == sender_id)
            .collect()
    }

    /// Get messages sent to a specific receiver
    pub fn get_messages_to(&self, receiver_id: &str) -> Vec<&Message> {
        self.messages
            .iter()
            .filter(|m| m.receiver_id.as_ref().map_or(false, |r| r == receiver_id))
            .collect()
    }

    /// Get the latest message
    pub fn get_latest_message(&self) -> Option<&Message> {
        self.messages.last()
    }

    /// Get the message count
    pub fn message_count(&self) -> usize {
        self.messages.len()
    }
}

impl MessageDelivery {
    /// Create a new message delivery status
    pub fn new(
        message_id: String,
        receiver_id: String,
        status: DeliveryStatus,
    ) -> Self {
        Self {
            message_id,
            receiver_id,
            status,
            timestamp: chrono::Utc::now(),
            details: None,
        }
    }

    /// Create a delivery status with details
    pub fn with_details(
        message_id: String,
        receiver_id: String,
        status: DeliveryStatus,
        details: String,
    ) -> Self {
        Self {
            message_id,
            receiver_id,
            status,
            timestamp: chrono::Utc::now(),
            details: Some(details),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_text_message_creation() {
        let message = Message::text(
            "agent1".to_string(),
            Some("agent2".to_string()),
            "Hello World".to_string(),
        );

        assert!(message.is_targeted());
        assert!(!message.is_broadcast());
        assert_eq!(message.get_text_content(), Some("Hello World"));
        assert_eq!(message.get_text_format(), Some(&TextFormat::Plain));
    }

    #[test]
    fn test_markdown_message() {
        let message = Message::markdown(
            "agent1".to_string(),
            None,
            "**Bold text**".to_string(),
        );

        assert!(message.is_broadcast());
        assert_eq!(message.get_text_content(), Some("**Bold text**"));
        assert_eq!(message.get_text_format(), Some(&TextFormat::Markdown));
    }

    #[test]
    fn test_binary_message() {
        let data = b"Hello, World!".to_vec();
        let message = Message::binary(
            "agent1".to_string(),
            Some("agent2".to_string()),
            data.clone(),
            "text/plain".to_string(),
            Some("hello.txt".to_string()),
        );

        match &message.content {
            MessageContent::Binary { data: encoded_data, mime_type, filename } => {
                assert_eq!(mime_type, "text/plain");
                assert_eq!(filename, &Some("hello.txt".to_string()));

                use base64::{Engine as _, engine::general_purpose};
                let decoded = general_purpose::STANDARD.decode(encoded_data).unwrap();
                assert_eq!(decoded, data);
            }
            _ => panic!("Expected binary message"),
        }
    }

    #[test]
    fn test_event_message() {
        let mut payload = HashMap::new();
        payload.insert("key".to_string(), json!("value"));

        let message = Message::event(
            "agent1".to_string(),
            Some("agent2".to_string()),
            "test.event".to_string(),
            payload,
        );

        match &message.content {
            MessageContent::Event { event_name, payload: msg_payload } => {
                assert_eq!(event_name, "test.event");
                assert_eq!(msg_payload.get("key"), Some(&json!("value")));
            }
            _ => panic!("Expected event message"),
        }
    }

    #[test]
    fn test_message_thread() {
        let mut thread = MessageThread::new(
            "thread1".to_string(),
            vec!["agent1".to_string(), "agent2".to_string()],
        );

        let message1 = Message::text(
            "agent1".to_string(),
            Some("agent2".to_string()),
            "Hello".to_string(),
        );

        let message2 = Message::text(
            "agent2".to_string(),
            Some("agent1".to_string()),
            "Hi there!".to_string(),
        );

        thread.add_message(message1);
        thread.add_message(message2);

        assert_eq!(thread.message_count(), 2);
        assert_eq!(thread.get_messages_from("agent1").len(), 1);
        assert_eq!(thread.get_messages_from("agent2").len(), 1);
    }

    #[test]
    fn test_message_delivery() {
        let delivery = MessageDelivery::new(
            "msg1".to_string(),
            "agent1".to_string(),
            DeliveryStatus::Delivered,
        );

        assert_eq!(delivery.message_id, "msg1");
        assert_eq!(delivery.receiver_id, "agent1");
        assert_eq!(delivery.status, DeliveryStatus::Delivered);

        let delivery_with_details = MessageDelivery::with_details(
            "msg2".to_string(),
            "agent2".to_string(),
            DeliveryStatus::Failed,
            "Network error".to_string(),
        );

        assert_eq!(delivery_with_details.status, DeliveryStatus::Failed);
        assert_eq!(delivery_with_details.details, Some("Network error".to_string()));
    }
}