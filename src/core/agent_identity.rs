//! Agent identity management for OpenAgents

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Agent identity manager
pub struct AgentIdentityManager {
    /// Agent certificates
    certificates: Arc<RwLock<HashMap<String, String>>>,
}

impl AgentIdentityManager {
    /// Create a new agent identity manager
    pub fn new() -> Self {
        Self {
            certificates: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register an agent certificate
    pub async fn register_agent(&mut self, agent_id: String, certificate: String) {
        let mut certificates = self.certificates.write().await;
        certificates.insert(agent_id, certificate);
    }

    /// Validate an agent's certificate
    pub fn validate_agent(&self, agent_id: &str, certificate: &str) -> bool {
        // TODO: Implement actual certificate validation
        // For now, just check that both are non-empty
        !agent_id.is_empty() && !certificate.is_empty()
    }

    /// Remove an agent's certificate
    pub async fn remove_agent(&mut self, agent_id: &str) {
        let mut certificates = self.certificates.write().await;
        certificates.remove(agent_id);
    }

    /// Check if an agent is registered
    pub async fn is_agent_registered(&self, agent_id: &str) -> bool {
        let certificates = self.certificates.read().await;
        certificates.contains_key(agent_id)
    }
}

impl Default for AgentIdentityManager {
    fn default() -> Self {
        Self::new()
    }
}