//! Simple agent implementation for OpenAgents

use crate::models::event_context::EventContext;

/// Simple agent implementation
pub struct SimpleAutoAgent {
    /// Agent ID
    agent_id: String,
}

impl SimpleAutoAgent {
    /// Create a new simple auto agent
    pub fn new(agent_id: String) -> Self {
        Self { agent_id }
    }

    /// Get agent ID
    pub fn agent_id(&self) -> &str {
        &self.agent_id
    }

    /// React to an event
    pub async fn react(&self, context: EventContext) -> anyhow::Result<()> {
        // TODO: Implement agent reaction logic
        tracing::info!("Agent {} reacting to event {}", self.agent_id, context.event.event_name);
        Ok(())
    }
}