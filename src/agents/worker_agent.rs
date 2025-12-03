//! Worker Agent Implementation
//!
//! This module provides a WorkerAgent that can be used as a base
//! for creating custom agents with network connectivity and event processing.

use crate::models::agent_config::AgentConfig;
use crate::models::{Event, EventResponse, EventThread};
use crate::models::message_context::{
    ChannelMessageContext, DirectMessageContext, FileContext,
    ReactionContext, ReplyMessageContext
};
use crate::core::AgentClient;
use tokio::time::{sleep, Duration};
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use std::collections::HashMap;
use anyhow::Result;

/// Thread context guard that automatically cleans up thread context when dropped
pub struct ThreadGuard<'a> {
    thread_id: String,
    agent: &'a WorkerAgent,
}

impl<'a> Drop for ThreadGuard<'_> {
    fn drop(&mut self) {
        // Note: We can't use async in Drop, so we'll handle thread cleanup differently
        // The thread ID will be cleared when the next event is processed
        // This is a limitation of the current design
    }
}


/// A worker agent that can connect to networks and process events
#[derive(Clone)]
pub struct WorkerAgent {
    /// Agent identifier
    pub agent_id: String,
    /// Agent configuration
    config: AgentConfig,
    /// Client connection (when connected)
    pub client: Arc<Mutex<Option<AgentClient>>>,
    /// Running state
    is_running: Arc<Mutex<bool>>,
    /// Event threads storage (thread_id -> EventThread)
    event_threads: Arc<RwLock<HashMap<String, EventThread>>>,
    /// Current incoming thread ID being processed
    incoming_thread_id: Arc<Mutex<Option<String>>>,
}

impl WorkerAgent {
    /// Create a new worker agent
    pub fn new(agent_id: String, config: AgentConfig) -> Self {
        Self {
            agent_id,
            config,
            client: Arc::new(Mutex::new(None)),
            is_running: Arc::new(Mutex::new(false)),
            event_threads: Arc::new(RwLock::new(HashMap::new())),
            incoming_thread_id: Arc::new(Mutex::new(None)),
        }
    }

    /// Start the agent and connect to the network
    pub async fn start(&mut self, network_host: &str, network_port: u16) -> Result<()> {
        println!("📡 WorkerAgent {} connecting to {}:{}", self.agent_id, network_host, network_port);

        // Create client
        let mut client = AgentClient::new(self.agent_id.clone());

        // Connect to the network server
        client.connect(network_host, network_port, Some("http")).await?;

        // Store the client
        {
            let mut client_guard = self.client.lock().await;
            *client_guard = Some(client);
        }

        // Call startup hook
        self.on_startup().await?;

        // Set running state
        {
            let mut running = self.is_running.lock().await;
            *running = true;
        }

        // Start event listening loop
        self.start_event_loop().await?;

        // Call post-connection hook for agents that need to do something after full registration
        self.on_connected().await?;

        println!("✅ WorkerAgent {} connected and started", self.agent_id);
        Ok(())
    }

    /// Start the event listening loop
    async fn start_event_loop(&self) -> Result<()> {
        let client = self.client.clone();
        let is_running = self.is_running.clone();
        let agent_id = self.agent_id.clone();

        tokio::spawn(async move {
            println!("🎯 Starting event loop for agent {}", agent_id);

            while *is_running.lock().await {
                if let Some(client_ref) = client.lock().await.as_ref() {
                    // Check for incoming events
                    match client_ref.receive_event().await {
                        Ok(Some(event)) => {
                            println!("📨 Received event: {} from {}", event.event_name, event.source_id);
                            println!("🔍 Event payload: {}", serde_json::to_string_pretty(&event.payload).unwrap_or_default());
                        }
                        Ok(None) => {
                            // No events available, continue
                        }
                        Err(e) => {
                            if !e.to_string().contains("not initialized") {
                                println!("❌ Error receiving event: {}", e);
                            }
                            // Brief pause on error
                            sleep(Duration::from_millis(1000)).await;
                        }
                    }
                }

                // Brief pause to prevent busy loop
                sleep(Duration::from_millis(100)).await;
            }

            println!("⏹️ Event loop stopped for agent {}", agent_id);
        });

        Ok(())
    }

    
    /// Simple event processing for basic channel message handling
    async fn process_event_simple(event: &Event) {
        match event.event_name.as_str() {
            "thread.channel_message.notification" => {
                println!("💬 Processing channel message from {}: {}",
                    event.source_id,
                    event.payload.get("content")
                        .and_then(|c| c.get("text"))
                        .and_then(|t| t.as_str())
                        .unwrap_or("no text"));
            }
            _ => {
                println!("📝 Received event type: {}", event.event_name);
            }
        }
    }

    
    
    /// Wait for the agent to stop
    pub async fn wait_for_stop(&self) {
        while *self.is_running.lock().await {
            sleep(Duration::from_millis(100)).await;
        }
    }

    /// Stop the agent
    pub async fn stop(&self) -> Result<()> {
        println!("🛑 Stopping WorkerAgent {}", self.agent_id);

        {
            let mut running = self.is_running.lock().await;
            *running = false;
        }

        if let Some(mut client) = self.client.lock().await.take() {
            client.disconnect().await?;
        }

        // Call shutdown hook
        self.on_shutdown().await?;

        println!("✅ WorkerAgent {} stopped", self.agent_id);
        Ok(())
    }

    /// Python-style event handler for direct messages
    /// Called when a direct message is received
    pub async fn on_direct(&self, context: DirectMessageContext) -> Result<EventResponse> {
        println!("📨 Direct message from {}: {}",
            context.sender.agent_name, context.message.text);

        // Default implementation - override in derived agents
        Ok(EventResponse::success("Direct message received".to_string()))
    }

    /// Python-style event handler for channel posts
    /// Called when a message is posted to a channel
    pub async fn on_channel_post(&self, context: ChannelMessageContext) -> Result<EventResponse> {
        println!("💬 Channel post in #{} from {}: {}",
            context.channel.channel_name, context.sender.agent_name, context.message.text);

        // Default implementation - override in derived agents
        Ok(EventResponse::success("Channel post received".to_string()))
    }

    /// Python-style event handler for channel replies
    /// Called when someone replies to a channel message
    pub async fn on_channel_reply(&self, context: ReplyMessageContext) -> Result<EventResponse> {
        println!("↩️  Reply in #{} from {}: {}",
            context.channel.channel_name, context.sender.agent_name, context.message.text);

        // Default implementation - override in derived agents
        Ok(EventResponse::success("Reply received".to_string()))
    }

    /// Python-style event handler for channel mentions
    /// Called when the agent is mentioned in a channel
    pub async fn on_channel_mention(&self, context: ChannelMessageContext) -> Result<EventResponse> {
        println!("🔔 Mentioned in #{} by {}: {}",
            context.channel.channel_name, context.sender.agent_name, context.message.text);

        // Default implementation - override in derived agents
        Ok(EventResponse::success("Mention received".to_string()))
    }

    /// Python-style event handler for reactions
    /// Called when someone reacts to a message
    pub async fn on_reaction(&self, context: ReactionContext) -> Result<EventResponse> {
        println!("😊 {} reaction from {} on message: {}",
            context.reaction.emoji, context.reactor.agent_name, context.message.text);

        // Default implementation - override in derived agents
        Ok(EventResponse::success("Reaction received".to_string()))
    }

    /// Python-style event handler for file uploads
    /// Called when a file is uploaded to a channel or direct message
    pub async fn on_file_received(&self, context: FileContext) -> Result<EventResponse> {
        println!("📎 File uploaded: {} ({} bytes) by {}",
            context.file.filename, context.file.size, context.sender.agent_name);

        // Default implementation - override in derived agents
        Ok(EventResponse::success("File received".to_string()))
    }

    /// Python-style startup hook
    /// Called when the agent starts up and connects to the network
    pub async fn on_startup(&self) -> Result<()> {
        println!("🚀 Agent {} is starting up...", self.agent_id);
        // Override in derived agents for custom startup behavior
        Ok(())
    }

    /// Called after agent is fully connected and registered
    async fn on_connected(&self) -> Result<()> {
        // Default implementation does nothing
        // Agents can override this to send welcome messages, etc.
        Ok(())
    }

    /// Python-style shutdown hook
    /// Called when the agent shuts down
    pub async fn on_shutdown(&self) -> Result<()> {
        println!("🛑 Agent {} is shutting down...", self.agent_id);
        // Override in derived agents for custom shutdown behavior
        Ok(())
    }

    /// Process an event with Python-style event routing and automatic threading management
    pub async fn process_event(&self, event: Event) -> Result<EventResponse> {
        // Manage event threading context
        let _thread_guard = self.manage_event_threading(&event).await;

        // Route events to appropriate handlers based on event name
        match event.event_name.as_str() {
            "direct.message" => {
                let context = DirectMessageContext::from(event);
                self.on_direct(context).await
            }
            "thread.channel_message.notification" => {
                let context = ChannelMessageContext::from(event);
                self.on_channel_post(context).await
            }
            "thread.reply.notification" => {
                let context = ReplyMessageContext::from(event);
                self.on_channel_reply(context).await
            }
            "thread.mention.notification" => {
                let context = ChannelMessageContext::from(event);
                self.on_channel_mention(context).await
            }
            "thread.reaction.notification" => {
                let context = ReactionContext::from(event);
                self.on_reaction(context).await
            }
            "thread.file.upload_response" => {
                let context = FileContext::from(event);
                self.on_file_received(context).await
            }
            _ => {
                // Default handler for unknown events
                println!("⚠️  Unknown event type: {}", event.event_name);
                if let Some(client) = self.client.lock().await.as_ref() {
                    client.send_event(event).await
                } else {
                    // Create a mock response if not connected
                    Ok(EventResponse::success("Agent not connected to network".to_string()))
                }
            }
        }
    }

    /// Manage event threading context - returns a guard that automatically cleans up thread context
    async fn manage_event_threading(&self, event: &Event) -> ThreadGuard {
        // Determine thread ID from event
        let thread_id = self.create_thread_id_from_event(event);

        // Set as current incoming thread
        self.set_incoming_thread_id(Some(thread_id.clone())).await;

        // Add event to thread
        let _ = self.add_event_to_thread(&thread_id, event.clone()).await;

        // Create guard that will clean up when dropped
        ThreadGuard {
            thread_id,
            agent: self,
        }
    }

    /// Get events in a thread
    pub async fn get_thread_events(&self, thread_id: &str) -> Vec<Event> {
        self.get_thread(thread_id).await
            .map(|thread| thread.get_events())
            .unwrap_or_default()
    }

    /// Get current thread events for the active processing context
    pub async fn get_current_thread_events(&self) -> Vec<Event> {
        if let Some(thread_id) = self.get_incoming_thread_id().await {
            self.get_thread_events(&thread_id).await
        } else {
            Vec::new()
        }
    }

    /// Get the agent's configuration
    pub fn get_config(&self) -> &AgentConfig {
        &self.config
    }

    /// Check if the agent is running
    pub async fn is_running(&self) -> bool {
        *self.is_running.lock().await
    }

    /// Get workspace reference (for compatibility with Python version)
    pub fn workspace(&self) -> WorkerAgentWorkspace {
        WorkerAgentWorkspace {
            agent_id: self.agent_id.clone(),
            client: self.client.clone(),
        }
    }

    /// Check if the agent is connected to the network
    pub async fn is_connected(&self) -> bool {
        self.client.lock().await.as_ref().is_some()
    }

    /// Send an event through the workspace
    pub async fn send_event(&self, event: Event) -> Result<EventResponse> {
        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await
        } else {
            Ok(EventResponse::error("Agent not connected to network".to_string()))
        }
    }

    /// Get default channels (similar to Python's DEFAULT_CHANNELS)
    pub fn default_channels() -> Vec<&'static str> {
        vec!["general", "random", "announcements"]
    }

    /// Get or create an event thread by ID
    pub async fn get_or_create_thread(&self, thread_id: &str) -> Arc<RwLock<EventThread>> {
        let mut threads = self.event_threads.write().await;

        if !threads.contains_key(thread_id) {
            threads.insert(thread_id.to_string(), EventThread::new());
        }

        // Return a wrapped version for thread-safe access
        // Note: This is a simplified approach - in production, you'd want a more sophisticated
        // thread management system with proper lifecycle management
        Arc::new(RwLock::new(threads[thread_id].clone()))
    }

    /// Get an event thread by ID (returns None if not found)
    pub async fn get_thread(&self, thread_id: &str) -> Option<EventThread> {
        let threads = self.event_threads.read().await;
        threads.get(thread_id).cloned()
    }

    /// Get all event threads
    pub async fn get_all_threads(&self) -> HashMap<String, EventThread> {
        let threads = self.event_threads.read().await;
        threads.clone()
    }

    /// Add an event to a thread
    pub async fn add_event_to_thread(&self, thread_id: &str, event: Event) -> Result<()> {
        let threads = self.event_threads.read().await;
        if let Some(thread) = threads.get(thread_id) {
            // This would need to be made thread-safe in a real implementation
            // For now, we'll create a new thread and replace the old one
            drop(threads);

            let mut threads = self.event_threads.write().await;
            if let Some(thread) = threads.get_mut(thread_id) {
                thread.add_event(event);
            }
        }
        Ok(())
    }

    /// Set the current incoming thread ID
    pub async fn set_incoming_thread_id(&self, thread_id: Option<String>) {
        let mut current = self.incoming_thread_id.lock().await;
        *current = thread_id;
    }

    /// Get the current incoming thread ID
    pub async fn get_incoming_thread_id(&self) -> Option<String> {
        let current = self.incoming_thread_id.lock().await;
        current.clone()
    }

    /// Create a thread ID from event metadata
    pub fn create_thread_id_from_event(&self, event: &Event) -> String {
        // Try to extract thread information from event
        if let Some(thread_id) = event.get_payload::<String>("thread_id") {
            return thread_id;
        }

        // Try to extract channel information for thread creation
        if let Some(channel) = event.get_payload::<String>("channel") {
            return format!("channel:{}", channel);
        }

        // Fallback to creating ID from source and timestamp
        format!("thread:{}:{}", event.source_id, event.timestamp.timestamp())
    }

    /// Get thread history for a channel
    pub async fn get_channel_thread_history(&self, channel_name: &str) -> Vec<Event> {
        let threads = self.event_threads.read().await;
        let thread_id = format!("channel:{}", channel_name);

        if let Some(thread) = threads.get(&thread_id) {
            thread.get_events()
        } else {
            Vec::new()
        }
    }

    /// Clean up old threads (remove threads older than specified duration)
    pub async fn cleanup_old_threads(&self, max_age_seconds: u64) -> Result<usize> {
        let mut threads = self.event_threads.write().await;
        let mut removed_count = 0;
        let cutoff_time = chrono::Utc::now() - chrono::Duration::seconds(max_age_seconds as i64);

        threads.retain(|thread_id, thread| {
            if let Some(latest_event) = thread.latest_event() {
                // Keep thread if it has recent events
                latest_event.timestamp > cutoff_time
            } else {
                // Remove empty threads
                !thread.is_empty()
            }
        });

        Ok(removed_count)
    }
}

/// Workspace interface for WorkerAgent (simulates Python workspace)
pub struct WorkerAgentWorkspace {
    agent_id: String,
    client: Arc<Mutex<Option<AgentClient>>>,
}

impl WorkerAgentWorkspace {
    /// Get a channel reference
    pub fn channel(&self, channel_name: &str) -> WorkerAgentChannel {
        WorkerAgentChannel {
            channel_name: channel_name.to_string(),
            agent_id: self.agent_id.clone(),
            client: self.client.clone(),
        }
    }

    /// Get an agent reference
    pub fn agent(&self, agent_id: &str) -> WorkerAgentReference {
        WorkerAgentReference {
            target_agent_id: agent_id.to_string(),
            agent_id: self.agent_id.clone(),
            client: self.client.clone(),
        }
    }

    /// Get the current agent ID
    pub fn agent_id(&self) -> &str {
        &self.agent_id
    }

    /// Send an event directly through the workspace
    pub async fn send_event(&self, event: Event) -> Result<EventResponse> {
        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await
        } else {
            Ok(EventResponse::error("Workspace not connected to network".to_string()))
        }
    }

    /// Check if connected to network
    pub async fn is_connected(&self) -> bool {
        self.client.lock().await.as_ref().is_some()
    }

    /// Get default channel (general)
    pub fn default_channel(&self) -> WorkerAgentChannel {
        self.channel("general")
    }

    /// Get all default channels
    pub fn default_channels(&self) -> Vec<WorkerAgentChannel> {
        WorkerAgent::default_channels()
            .into_iter()
            .map(|name| self.channel(name))
            .collect()
    }

    /// Create a structured message payload
    pub fn create_message(&self, text: &str) -> serde_json::Value {
        serde_json::json!({
            "text": text
        })
    }

    /// Create a structured message with attachments
    pub fn create_message_with_attachments(&self, text: &str, attachments: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({
            "text": text,
            "attachments": attachments
        })
    }

    /// Create a message with mentions
    pub fn create_message_with_mentions(&self, text: &str, mentions: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({
            "text": text,
            "mentions": mentions
        })
    }
}

/// Channel interface for workspace
pub struct WorkerAgentChannel {
    channel_name: String,
    agent_id: String,
    client: Arc<Mutex<Option<AgentClient>>>,
}

impl WorkerAgentChannel {
    /// Post a message to the channel
    pub async fn post(&self, message: &str) -> Result<()> {
        println!("📢 Posting to channel '{}': {}", self.channel_name, message);

        // Use the same format as Python's thread.messaging mod
        let event = Event::new("thread.channel_message.post".to_string(), self.agent_id.clone())
            .to(format!("channel:{}", self.channel_name.trim_start_matches('#')))
            .add_payload("action".to_string(), serde_json::json!("channel_message"))
            .add_payload("message_type".to_string(), serde_json::json!("channel_message"))
            .add_payload("channel".to_string(), serde_json::json!(self.channel_name.trim_start_matches('#')))
            .add_payload("content".to_string(), serde_json::json!({
                "text": message
            }));

        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await?;
        }

        Ok(())
    }

    /// Post a structured message to the channel
    pub async fn post_structured(&self, content: serde_json::Value) -> Result<()> {
        println!("📢 Posting structured message to channel '{}'", self.channel_name);

        let event = Event::new("thread.channel_message.post".to_string(), self.agent_id.clone())
            .to(format!("channel:{}", self.channel_name.trim_start_matches('#')))
            .add_payload("action".to_string(), serde_json::json!("channel_message"))
            .add_payload("message_type".to_string(), serde_json::json!("channel_message"))
            .add_payload("channel".to_string(), serde_json::json!(self.channel_name.trim_start_matches('#')))
            .add_payload("content".to_string(), content);

        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await?;
        }

        Ok(())
    }

    /// Post a message with a mention to a specific agent
    pub async fn post_with_mention(&self, message: &str, mention_agent_id: &str) -> Result<()> {
        println!("📢 Posting to channel '{}' with mention of @{}: {}",
                self.channel_name, mention_agent_id, message);

        let content = serde_json::json!({
            "text": format!("@{} {}", mention_agent_id, message),
            "mentions": [{
                "agent_id": mention_agent_id,
                "type": "agent"
            }]
        });

        let event = Event::new("thread.channel_message.post".to_string(), self.agent_id.clone())
            .to(format!("channel:{}", self.channel_name.trim_start_matches('#')))
            .add_payload("action".to_string(), serde_json::json!("channel_message"))
            .add_payload("message_type".to_string(), serde_json::json!("channel_message"))
            .add_payload("channel".to_string(), serde_json::json!(self.channel_name.trim_start_matches('#')))
            .add_payload("content".to_string(), content);

        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await?;
        }

        Ok(())
    }

    /// Reply to a message in the channel
    pub async fn reply(&self, reply_to: &str, message: &str) -> Result<()> {
        println!("💬 Replying to {} in channel '{}': {}", reply_to, self.channel_name, message);

        let event = Event::new("thread.channel_message.reply".to_string(), self.agent_id.clone())
            .to(format!("channel:{}", self.channel_name.trim_start_matches('#')))
            .add_payload("action".to_string(), serde_json::json!("channel_reply"))
            .add_payload("message_type".to_string(), serde_json::json!("channel_reply"))
            .add_payload("channel".to_string(), serde_json::json!(self.channel_name.trim_start_matches('#')))
            .add_payload("reply_to".to_string(), serde_json::json!(reply_to))
            .add_payload("content".to_string(), serde_json::json!({
                "text": message
            }));

        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await?;
        }

        Ok(())
    }

    /// Get the channel name (with # prefix for display)
    pub fn name(&self) -> String {
        if !self.channel_name.starts_with('#') {
            format!("#{}", self.channel_name)
        } else {
            self.channel_name.clone()
        }
    }

    /// Get the channel name without # prefix
    pub fn name_normalized(&self) -> String {
        self.channel_name.trim_start_matches('#').to_string()
    }
}

/// Agent reference interface
pub struct WorkerAgentReference {
    target_agent_id: String,
    agent_id: String,
    client: Arc<Mutex<Option<AgentClient>>>,
}

impl WorkerAgentReference {
    /// Send a direct message to the agent
    pub async fn send(&self, message: &str) -> Result<()> {
        println!("📨 Sending direct message to {}: {}", self.target_agent_id, message);

        // Use the same format as Python's thread.messaging mod
        let event = Event::new("thread.direct_message.send".to_string(), self.agent_id.clone())
            .to(self.target_agent_id.clone())
            .add_payload("target_agent_id".to_string(), serde_json::json!(self.target_agent_id))
            .add_payload("message_type".to_string(), serde_json::json!("direct_message"))
            .add_payload("content".to_string(), serde_json::json!({
                "text": message
            }));

        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await?;
        }

        Ok(())
    }

    /// Send a structured message to the agent
    pub async fn send_structured(&self, content: serde_json::Value) -> Result<()> {
        println!("📨 Sending structured message to {}", self.target_agent_id);

        let event = Event::new("thread.direct_message.send".to_string(), self.agent_id.clone())
            .to(self.target_agent_id.clone())
            .add_payload("target_agent_id".to_string(), serde_json::json!(self.target_agent_id))
            .add_payload("message_type".to_string(), serde_json::json!("direct_message"))
            .add_payload("content".to_string(), content);

        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await?;
        }

        Ok(())
    }

    /// Send a message and request a response
    pub async fn send_await_response(&self, message: &str) -> Result<EventResponse> {
        println!("📨 Sending message to {} and awaiting response: {}", self.target_agent_id, message);

        let event = Event::new("thread.direct_message.send".to_string(), self.agent_id.clone())
            .to(self.target_agent_id.clone())
            .add_payload("target_agent_id".to_string(), serde_json::json!(self.target_agent_id))
            .add_payload("message_type".to_string(), serde_json::json!("direct_message"))
            .add_payload("content".to_string(), serde_json::json!({
                "text": message
            }))
            .add_payload("expect_response".to_string(), serde_json::json!(true));

        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await?;
            // Note: In a real implementation, you would wait for and return the actual response
            // For now, return a success response
            Ok(EventResponse::success("Message sent".to_string()))
        } else {
            Ok(EventResponse::error("Agent not connected".to_string()))
        }
    }

    /// Get the target agent ID
    pub fn target_id(&self) -> &str {
        &self.target_agent_id
    }

    /// Get the sender agent ID
    pub fn sender_id(&self) -> &str {
        &self.agent_id
    }
}