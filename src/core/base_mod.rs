//! Base mod implementation for OpenAgents

use std::collections::HashMap;
use async_trait::async_trait;
use serde_json::Value;

/// Base mod trait for all OpenAgents mods
#[async_trait]
pub trait BaseMod: Send + Sync {
    /// Get the mod name
    fn name(&self) -> &str;

    /// Initialize the mod
    async fn initialize(&mut self) -> anyhow::Result<()>;

    /// Shutdown the mod
    async fn shutdown(&mut self);

    /// Bind the mod to a network
    fn bind_network(&mut self, network: crate::core::AgentNetwork);

    /// Handle an event
    async fn handle_event(&self, event: crate::models::Event) -> anyhow::Result<crate::models::EventResponse>;

    /// Update mod configuration
    fn update_config(&mut self, config: HashMap<String, Value>);

    /// Get mod configuration
    fn get_config(&self) -> HashMap<String, Value>;
}

/// Base mod implementation
pub struct BaseModImpl {
    /// Mod name
    mod_name: String,

    /// Mod configuration
    config: HashMap<String, Value>,

    /// Network reference
    network: Option<crate::core::AgentNetwork>,

    /// Whether the mod is initialized
    initialized: bool,
}

impl BaseModImpl {
    /// Create a new base mod
    pub fn new(mod_name: String) -> Self {
        Self {
            mod_name,
            config: HashMap::new(),
            network: None,
            initialized: false,
        }
    }

    /// Check if the mod is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Get the mod name
    pub fn mod_name(&self) -> &str {
        &self.mod_name
    }
}

#[async_trait]
impl BaseMod for BaseModImpl {
    fn name(&self) -> &str {
        &self.mod_name
    }

    async fn initialize(&mut self) -> anyhow::Result<()> {
        self.initialized = true;
        Ok(())
    }

    async fn shutdown(&mut self) {
        self.initialized = false;
    }

    fn bind_network(&mut self, network: crate::core::AgentNetwork) {
        self.network = Some(network);
    }

    async fn handle_event(&self, event: crate::models::Event) -> anyhow::Result<crate::models::EventResponse> {
        // Default implementation - just acknowledge the event
        Ok(crate::models::EventResponse::success(format!(
            "Mod {} processed event {}",
            self.mod_name, event.event_name
        )))
    }

    fn update_config(&mut self, config: HashMap<String, Value>) {
        self.config = config;
    }

    fn get_config(&self) -> HashMap<String, Value> {
        self.config.clone()
    }
}