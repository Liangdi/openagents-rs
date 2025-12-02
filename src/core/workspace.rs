//! Workspace abstraction for OpenAgents

use crate::core::{AgentNetwork, client::AgentClient};

/// Workspace for agent collaboration
pub struct Workspace {
    /// Workspace client
    client: AgentClient,

    /// Network reference
    network: Option<AgentNetwork>,

    /// Auto-connect configuration
    auto_connect_config: Option<AutoConnectConfig>,
}

/// Auto-connect configuration
#[derive(Debug, Clone)]
pub struct AutoConnectConfig {
    /// Host to connect to
    pub host: String,
    /// Port to connect to
    pub port: u16,
}

impl Workspace {
    /// Create a new workspace
    pub fn new(client: AgentClient, network: Option<AgentNetwork>) -> Self {
        Self {
            client,
            network,
            auto_connect_config: None,
        }
    }

    /// Get workspace client
    pub fn client(&self) -> &AgentClient {
        &self.client
    }

    /// Get network reference
    pub fn network(&self) -> Option<&AgentNetwork> {
        self.network.as_ref()
    }

    /// Set auto-connect configuration
    pub fn with_auto_connect_config(mut self, config: AutoConnectConfig) -> Self {
        self.auto_connect_config = Some(config);
        self
    }
}