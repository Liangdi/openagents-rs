//! Event gateway for OpenAgents

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use crate::models::{Event, EventResponse};

/// Event gateway for processing events in the network
pub struct EventGateway {
    /// Event queues for each agent
    agent_queues: Arc<RwLock<HashMap<String, Vec<Event>>>>,
    /// Registered agents information
    registered_agents: Arc<RwLock<HashMap<String, AgentInfo>>>,
}

/// Agent information stored in the event gateway
#[derive(Debug, Clone)]
pub struct AgentInfo {
    pub agent_id: String,
    pub secret: String,
    pub connected_at: u64,
    pub last_activity: u64,
    pub group: Option<String>,
}

impl EventGateway {
    /// Create a new event gateway
    pub fn new() -> Self {
        Self {
            agent_queues: Arc::new(RwLock::new(HashMap::new())),
            registered_agents: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register an agent with the event gateway
    pub async fn register_agent(&self, agent_id: &str, secret: String) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let mut queues = self.agent_queues.write().await;
        let mut agents = self.registered_agents.write().await;

        queues.entry(agent_id.to_string()).or_insert_with(Vec::new);

        agents.insert(agent_id.to_string(), AgentInfo {
            agent_id: agent_id.to_string(),
            secret,
            connected_at: now,
            last_activity: now,
            group: None,
        });

        info!("Registered agent {} with event gateway", agent_id);
    }

    /// Cleanup an agent from the event gateway
    pub async fn cleanup_agent(&self, agent_id: &str) {
        let mut queues = self.agent_queues.write().await;
        let mut agents = self.registered_agents.write().await;

        queues.remove(agent_id);
        agents.remove(agent_id);

        info!("Cleaned up agent {} from event gateway", agent_id);
    }

    /// Validate agent credentials
    pub async fn validate_agent(&self, agent_id: &str, secret: &str) -> bool {
        let agents = self.registered_agents.read().await;
        if let Some(agent_info) = agents.get(agent_id) {
            agent_info.secret == secret
        } else {
            false
        }
    }

    /// Update agent last activity
    pub async fn update_agent_activity(&self, agent_id: &str) {
        let mut agents = self.registered_agents.write().await;
        if let Some(agent_info) = agents.get_mut(agent_id) {
            agent_info.last_activity = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
        }
    }

    /// Process an event
    pub async fn process_event(&self, event: Event) -> anyhow::Result<EventResponse> {
        info!("Processing event: {} from {} to {}",
              event.event_name, event.source_id,
              event.destination_id.as_ref().unwrap_or(&"all".to_string()));

        match event.event_name.as_str() {
            "system.agent.register" => self.handle_agent_register(event).await,
            "system.agent.unregister" => self.handle_agent_unregister(event).await,
            "channel.post" | "channel.reply" | "agent.message" => self.handle_message_event(event).await,
            _ => {
                // Default event processing
                info!("Unhandled event type: {}", event.event_name);
                Ok(EventResponse::success(format!("Processed event: {}", event.event_name)))
            }
        }
    }

    /// Handle agent registration event
    async fn handle_agent_register(&self, event: Event) -> anyhow::Result<EventResponse> {
        let agent_id = event.source_id.clone();

        // Extract metadata from the event
        let metadata = event.get_payload::<serde_json::Value>("metadata")
            .unwrap_or(serde_json::json!({}));

        // Generate a secret for the agent
        let secret = format!("secret_{}", uuid::Uuid::new_v4().to_string().replace("-", "")[..8].to_string());

        // Register the agent
        self.register_agent(&agent_id, secret.clone()).await;

        info!("✅ Agent {} registered successfully", agent_id);

        Ok(EventResponse::success_with_data("Agent registered".to_string(), serde_json::json!({
            "agent_id": agent_id,
            "secret": secret,
            "network_id": "rust-network",
            "network_name": "OpenAgents Rust Network"
        })))
    }

    /// Handle agent unregistration event
    async fn handle_agent_unregister(&self, event: Event) -> anyhow::Result<EventResponse> {
        let agent_id = event.source_id.clone();

        self.cleanup_agent(&agent_id).await;

        info!("✅ Agent {} unregistered successfully", agent_id);

        Ok(EventResponse::success("Agent unregistered".to_string()))
    }

    /// Handle message events (channel.post, channel.reply, agent.message)
    async fn handle_message_event(&self, event: Event) -> anyhow::Result<EventResponse> {
        info!("📨 Processing message event: {}", event.event_name);

        // For now, just acknowledge receipt
        // In a full implementation, this would route messages to specific agents
        Ok(EventResponse::success(format!("Message {} processed", event.event_name)))
    }

    /// Get events for an agent
    pub async fn get_events_for_agent(&self, agent_id: &str) -> Vec<Event> {
        let queues = self.agent_queues.read().await;
        queues.get(agent_id).cloned().unwrap_or_default()
    }

    /// Add an event to an agent's queue
    pub async fn add_event_for_agent(&self, agent_id: &str, event: Event) {
        let mut queues = self.agent_queues.write().await;
        if let Some(queue) = queues.get_mut(agent_id) {
            queue.push(event);
            info!("Added event to queue for agent: {}", agent_id);
        }
    }

    /// Clear events for an agent
    pub async fn clear_events_for_agent(&self, agent_id: &str) {
        let mut queues = self.agent_queues.write().await;
        if let Some(events) = queues.get_mut(agent_id) {
            events.clear();
        }
    }

    /// Get registered agents count
    pub async fn get_agent_count(&self) -> usize {
        let agents = self.registered_agents.read().await;
        agents.len()
    }

    /// Get list of registered agents
    pub async fn get_registered_agents(&self) -> Vec<AgentInfo> {
        let agents = self.registered_agents.read().await;
        agents.values().cloned().collect()
    }
}

impl Default for EventGateway {
    fn default() -> Self {
        Self::new()
    }
}