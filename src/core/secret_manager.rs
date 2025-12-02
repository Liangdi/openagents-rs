//! Secret management for OpenAgents

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Secret manager for agent authentication
pub struct SecretManager {
    /// Agent secrets
    secrets: Arc<RwLock<HashMap<String, String>>>,
}

impl SecretManager {
    /// Create a new secret manager
    pub fn new() -> Self {
        Self {
            secrets: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Generate a secret for an agent
    pub fn generate_secret(&self, agent_id: &str) -> String {
        let secret = format!("secret_{}", Uuid::new_v4());

        // Store the secret
        let secrets = self.secrets.clone();
        let agent_id = agent_id.to_string();
        let secret_clone = secret.clone();

        tokio::spawn(async move {
            let mut secrets_guard = secrets.write().await;
            secrets_guard.insert(agent_id, secret_clone);
        });

        secret
    }

    /// Validate an agent's secret
    pub async fn validate_secret(&self, agent_id: &str, secret: &str) -> bool {
        let secrets = self.secrets.read().await;
        secrets.get(agent_id).map_or(false, |stored_secret| stored_secret == secret)
    }

    /// Remove an agent's secret
    pub async fn remove_secret(&self, agent_id: &str) {
        let mut secrets = self.secrets.write().await;
        secrets.remove(agent_id);
    }

    /// Check if an agent has a secret
    pub async fn has_secret(&self, agent_id: &str) -> bool {
        let secrets = self.secrets.read().await;
        secrets.contains_key(agent_id)
    }
}

impl Default for SecretManager {
    fn default() -> Self {
        Self::new()
    }
}