//! Message Context Models
//!
//! Provides rich context objects for different types of events and messages,
//! similar to the Python OpenAgents implementation.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use super::{Event, event_context::EventContext};

/// Channel message context for handling channel posts and replies
#[derive(Debug, Clone)]
pub struct ChannelMessageContext {
    /// Base event context
    pub base: EventContext,

    /// Channel information
    pub channel: ChannelInfo,

    /// Message content
    pub message: ContextMessageContent,

    /// Sender information
    pub sender: SenderInfo,

    /// Message metadata
    pub metadata: MessageMetadata,
}

/// Reply message context for handling replies to channel messages
#[derive(Debug, Clone)]
pub struct ReplyMessageContext {
    /// Base event context
    pub base: EventContext,

    /// Channel information
    pub channel: ChannelInfo,

    /// Reply message content
    pub message: ContextMessageContent,

    /// Original message being replied to
    pub original_message: ContextMessageContent,

    /// Sender information
    pub sender: SenderInfo,

    /// Reply metadata
    pub metadata: ReplyMetadata,
}

/// Direct message context for handling private messages
#[derive(Debug, Clone)]
pub struct DirectMessageContext {
    /// Base event context
    pub base: EventContext,

    /// Message content
    pub message: ContextMessageContent,

    /// Sender information
    pub sender: SenderInfo,

    /// Direct message metadata
    pub metadata: DirectMessageMetadata,
}

/// File context for handling file uploads and downloads
#[derive(Debug, Clone)]
pub struct FileContext {
    /// Base event context
    pub base: EventContext,

    /// File information
    pub file: FileInfo,

    /// Channel or direct message context
    pub context_type: FileContextType,

    /// Sender information
    pub sender: SenderInfo,
}

/// Reaction context for handling emoji reactions
#[derive(Debug, Clone)]
pub struct ReactionContext {
    /// Base event context
    pub base: EventContext,

    /// Reaction information
    pub reaction: ReactionInfo,

    /// Message being reacted to
    pub message: ContextMessageContent,

    /// Channel information (if applicable)
    pub channel: Option<ChannelInfo>,

    /// Reactor information
    pub reactor: SenderInfo,
}

/// Channel information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelInfo {
    /// Channel ID
    pub channel_id: String,

    /// Channel name
    pub channel_name: String,

    /// Channel type
    pub channel_type: ChannelType,

    /// Channel description
    pub description: Option<String>,

    /// Channel members
    pub members: Vec<String>,

    /// Channel metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Channel types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelType {
    /// General channel
    General,
    /// Direct message channel
    Direct,
    /// Group channel
    Group,
    /// Project channel
    Project,
    /// System channel
    System,
}

/// Message content for context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMessageContent {
    /// Message ID
    pub message_id: String,

    /// Message text content
    pub text: String,

    /// Message type
    pub message_type: MessageType,

    /// Attachments (files, images, etc.)
    pub attachments: Vec<Attachment>,

    /// Mentions (@users, #channels)
    pub mentions: Vec<Mention>,

    /// Message timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Thread information (if threaded)
    pub thread: Option<ThreadInfo>,

    /// Reaction counts
    pub reactions: HashMap<String, u32>,
}

/// Message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageType {
    /// Text message
    Text,
    /// File upload
    File,
    /// Image message
    Image,
    /// System message
    System,
    /// Embed message
    Embed,
}

/// Attachment information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    /// Attachment ID
    pub attachment_id: String,

    /// File name
    pub filename: String,

    /// File MIME type
    pub mime_type: String,

    /// File size in bytes
    pub size: u64,

    /// File URL
    pub url: String,

    /// Thumbnail URL (for images)
    pub thumbnail_url: Option<String>,

    /// Download URL
    pub download_url: Option<String>,
}

/// Mention information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mention {
    /// Mention type
    pub mention_type: MentionType,

    /// Mention ID (user ID, channel ID, etc.)
    pub id: String,

    /// Mention name
    pub name: String,

    /// Position in text (start, end)
    pub position: (usize, usize),
}

/// Mention types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MentionType {
    /// User mention (@user)
    User,
    /// Channel mention (#channel)
    Channel,
    /// Role mention (@role)
    Role,
    /// Everyone mention (@everyone)
    Everyone,
    /// Here mention (@here)
    Here,
}

/// Thread information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadInfo {
    /// Thread ID
    pub thread_id: String,

    /// Parent message ID
    pub parent_message_id: String,

    /// Thread title (if set)
    pub title: Option<String>,

    /// Number of replies in thread
    pub reply_count: u32,

    /// Thread participants
    pub participants: Vec<String>,
}

/// Sender information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SenderInfo {
    /// Agent ID
    pub agent_id: String,

    /// Agent name
    pub agent_name: String,

    /// Agent type
    pub agent_type: AgentType,

    /// Agent status
    pub status: AgentStatus,

    /// Agent avatar URL
    pub avatar_url: Option<String>,

    /// Agent metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Agent types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentType {
    /// Human user
    User,
    /// Bot agent
    Bot,
    /// System agent
    System,
    /// Service agent
    Service,
}

/// Agent status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentStatus {
    /// Online
    Online,
    /// Away
    Away,
    /// Busy
    Busy,
    /// Offline
    Offline,
    /// Invisible
    Invisible,
}

/// Message metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    /// Message priority
    pub priority: Option<MessagePriority>,

    /// Tags
    pub tags: Vec<String>,

    /// Custom metadata
    pub custom: HashMap<String, serde_json::Value>,

    /// Edit history
    pub edit_history: Vec<EditInfo>,

    /// Pinned status
    pub is_pinned: bool,
}

/// Reply metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplyMetadata {
    /// Base message metadata
    pub base: MessageMetadata,

    /// Reply type
    pub reply_type: ReplyType,

    /// Whether this is a thread reply
    pub is_thread_reply: bool,

    /// Thread information (if applicable)
    pub thread_info: Option<ThreadInfo>,
}

/// Direct message metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectMessageMetadata {
    /// Base message metadata
    pub base: MessageMetadata,

    /// Conversation ID
    pub conversation_id: String,

    /// Whether this is a group direct message
    pub is_group: bool,

    /// Group participants (if group message)
    pub participants: Vec<String>,
}

/// Message priority levels
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessagePriority {
    /// Low priority
    Low,
    /// Normal priority (default)
    Normal,
    /// High priority
    High,
    /// Urgent priority
    Urgent,
}

/// Edit information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditInfo {
    /// Edit timestamp
    pub edited_at: chrono::DateTime<chrono::Utc>,

    /// Edit reason
    pub reason: Option<String>,

    /// Edit version
    pub version: u32,
}

/// Reply types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplyType {
    /// Direct reply to message
    Direct,
    /// Thread reply
    Thread,
    /// Quote reply
    Quote,
    /// Forward reply
    Forward,
}

/// File information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    /// File ID
    pub file_id: String,

    /// File name
    pub filename: String,

    /// File MIME type
    pub mime_type: String,

    /// File size in bytes
    pub size: u64,

    /// File URL
    pub url: String,

    /// Thumbnail URL (for images)
    pub thumbnail_url: Option<String>,

    /// Download URL
    pub download_url: Option<String>,

    /// Upload status
    pub upload_status: FileUploadStatus,

    /// File metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// File upload status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileUploadStatus {
    /// Upload in progress
    Uploading,
    /// Upload completed
    Completed,
    /// Upload failed
    Failed(String),
    /// Upload cancelled
    Cancelled,
}

/// File context type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileContextType {
    /// Channel file upload
    Channel,
    /// Direct message file upload
    Direct,
    /// System file upload
    System,
}

/// Reaction information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactionInfo {
    /// Reaction emoji
    pub emoji: String,

    /// Reaction type
    pub reaction_type: ReactionType,

    /// Reactor count
    pub count: u32,

    /// Whether current user reacted
    pub user_reacted: bool,
}

/// Reaction types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReactionType {
    /// Emoji reaction
    Emoji,
    /// Custom emoji reaction
    CustomEmoji(String),
}

// Implement conversion traits
impl From<Event> for ChannelMessageContext {
    fn from(event: Event) -> Self {
        // Extract channel, message, and sender information from event
        // This is a simplified implementation - in a real scenario,
        // you'd parse the event payload more thoroughly
        Self {
            base: EventContext::new(event.clone(), "unknown".to_string()),
            channel: ChannelInfo {
                channel_id: event.get_payload("channel_id").unwrap_or_default(),
                channel_name: event.get_payload("channel_name").unwrap_or_default(),
                channel_type: ChannelType::General,
                description: None,
                members: vec![],
                metadata: HashMap::new(),
            },
            message: ContextMessageContent {
                message_id: event.event_id.clone().unwrap_or_default(),
                text: event.get_payload("text").unwrap_or_default(),
                message_type: MessageType::Text,
                attachments: vec![],
                mentions: vec![],
                timestamp: event.timestamp,
                thread: None,
                reactions: HashMap::new(),
            },
            sender: SenderInfo {
                agent_id: event.source_id.clone(),
                agent_name: event.get_payload("sender_name").unwrap_or_default(),
                agent_type: AgentType::User,
                status: AgentStatus::Online,
                avatar_url: None,
                metadata: HashMap::new(),
            },
            metadata: MessageMetadata {
                priority: None,
                tags: vec![],
                custom: HashMap::new(),
                edit_history: vec![],
                is_pinned: false,
            },
        }
    }
}

impl From<Event> for DirectMessageContext {
    fn from(event: Event) -> Self {
        Self {
            base: EventContext::new(event.clone(), "unknown".to_string()),
            message: ContextMessageContent {
                message_id: event.event_id.clone().unwrap_or_default(),
                text: event.get_payload("text").unwrap_or_default(),
                message_type: MessageType::Text,
                attachments: vec![],
                mentions: vec![],
                timestamp: event.timestamp,
                thread: None,
                reactions: HashMap::new(),
            },
            sender: SenderInfo {
                agent_id: event.source_id.clone(),
                agent_name: event.get_payload("sender_name").unwrap_or_default(),
                agent_type: AgentType::User,
                status: AgentStatus::Online,
                avatar_url: None,
                metadata: HashMap::new(),
            },
            metadata: DirectMessageMetadata {
                base: MessageMetadata {
                    priority: None,
                    tags: vec![],
                    custom: HashMap::new(),
                    edit_history: vec![],
                    is_pinned: false,
                },
                conversation_id: event.get_payload("conversation_id").unwrap_or_default(),
                is_group: false,
                participants: vec![],
            },
        }
    }
}

impl From<Event> for FileContext {
    fn from(event: Event) -> Self {
        Self {
            base: EventContext::new(event.clone(), "unknown".to_string()),
            file: FileInfo {
                file_id: event.get_payload("file_id").unwrap_or_default(),
                filename: event.get_payload("filename").unwrap_or_default(),
                mime_type: event.get_payload("mime_type").unwrap_or_default(),
                size: event.get_payload("size").unwrap_or(0),
                url: event.get_payload("url").unwrap_or_default(),
                thumbnail_url: event.get_payload("thumbnail_url"),
                download_url: event.get_payload("download_url"),
                upload_status: FileUploadStatus::Completed,
                metadata: HashMap::new(),
            },
            context_type: FileContextType::Channel,
            sender: SenderInfo {
                agent_id: event.source_id.clone(),
                agent_name: event.get_payload("sender_name").unwrap_or_default(),
                agent_type: AgentType::User,
                status: AgentStatus::Online,
                avatar_url: None,
                metadata: HashMap::new(),
            },
        }
    }
}

impl From<Event> for ReplyMessageContext {
    fn from(event: Event) -> Self {
        Self {
            base: EventContext::new(event.clone(), "unknown".to_string()),
            channel: ChannelInfo {
                channel_id: event.get_payload("channel_id").unwrap_or_default(),
                channel_name: event.get_payload("channel_name").unwrap_or_default(),
                channel_type: ChannelType::General,
                description: None,
                members: vec![],
                metadata: HashMap::new(),
            },
            message: ContextMessageContent {
                message_id: event.event_id.clone().unwrap_or_default(),
                text: event.get_payload("text").unwrap_or_default(),
                message_type: MessageType::Text,
                attachments: vec![],
                mentions: vec![],
                timestamp: event.timestamp,
                thread: None,
                reactions: HashMap::new(),
            },
            original_message: ContextMessageContent {
                message_id: event.get_payload("original_message_id").unwrap_or_default(),
                text: event.get_payload("original_text").unwrap_or_default(),
                message_type: MessageType::Text,
                attachments: vec![],
                mentions: vec![],
                timestamp: event.timestamp,
                thread: None,
                reactions: HashMap::new(),
            },
            sender: SenderInfo {
                agent_id: event.source_id.clone(),
                agent_name: event.get_payload("sender_name").unwrap_or_default(),
                agent_type: AgentType::User,
                status: AgentStatus::Online,
                avatar_url: None,
                metadata: HashMap::new(),
            },
            metadata: ReplyMetadata {
                base: MessageMetadata {
                    priority: None,
                    tags: vec![],
                    custom: HashMap::new(),
                    edit_history: vec![],
                    is_pinned: false,
                },
                reply_type: ReplyType::Direct,
                is_thread_reply: false,
                thread_info: None,
            },
        }
    }
}

impl From<Event> for ReactionContext {
    fn from(event: Event) -> Self {
        Self {
            base: EventContext::new(event.clone(), "unknown".to_string()),
            reaction: ReactionInfo {
                emoji: event.get_payload("emoji").unwrap_or_default(),
                reaction_type: ReactionType::Emoji,
                count: event.get_payload("count").unwrap_or(1),
                user_reacted: false,
            },
            message: ContextMessageContent {
                message_id: event.get_payload("message_id").unwrap_or_default(),
                text: event.get_payload("message_text").unwrap_or_default(),
                message_type: MessageType::Text,
                attachments: vec![],
                mentions: vec![],
                timestamp: event.timestamp,
                thread: None,
                reactions: HashMap::new(),
            },
            channel: Some(ChannelInfo {
                channel_id: event.get_payload("channel_id").unwrap_or_default(),
                channel_name: event.get_payload("channel_name").unwrap_or_default(),
                channel_type: ChannelType::General,
                description: None,
                members: vec![],
                metadata: HashMap::new(),
            }),
            reactor: SenderInfo {
                agent_id: event.source_id.clone(),
                agent_name: event.get_payload("reactor_name").unwrap_or_default(),
                agent_type: AgentType::User,
                status: AgentStatus::Online,
                avatar_url: None,
                metadata: HashMap::new(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::event::Event;
    use serde_json::json;

    #[test]
    fn test_channel_message_context_conversion() {
        let mut event = Event::new("channel.post".to_string(), "user1".to_string());
        event = event.add_payload("channel_id".to_string(), json!("general"));
        event = event.add_payload("text".to_string(), json!("Hello, world!"));

        let context = ChannelMessageContext::from(event);
        assert_eq!(context.channel.channel_id, "general");
        assert_eq!(context.message.text, "Hello, world!");
    }

    #[test]
    fn test_direct_message_context_conversion() {
        let mut event = Event::new("direct.message".to_string(), "user1".to_string());
        event = event.add_payload("text".to_string(), json!("Private message"));

        let context = DirectMessageContext::from(event);
        assert_eq!(context.message.text, "Private message");
    }

    #[test]
    fn test_file_context_conversion() {
        let mut event = Event::new("file.upload".to_string(), "user1".to_string());
        event = event.add_payload("filename".to_string(), json!("document.pdf"));
        event = event.add_payload("mime_type".to_string(), json!("application/pdf"));

        let context = FileContext::from(event);
        assert_eq!(context.file.filename, "document.pdf");
        assert_eq!(context.file.mime_type, "application/pdf");
    }
}