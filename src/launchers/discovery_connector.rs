//! OpenAgents Network Discovery Connector
//!
//! This module provides functionality for automatically publishing, maintaining,
//! and unpublishing network profiles to a discovery server.

use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;
use tokio::sync::RwLock;
use tokio::time::{sleep, timeout};
use tracing::{info, warn, error, debug};
use anyhow::{Result, anyhow};
use serde_json::json;

use crate::core::network::AgentNetwork;
use crate::models::network_profile::NetworkProfile;

/// Default discovery server URL
const DEFAULT_DISCOVERY_SERVER: &str = "https://discovery.openagents.org";

/// Default heartbeat interval in seconds (5 minutes)
const DEFAULT_HEARTBEAT_INTERVAL: u64 = 300;

/// Connector for automatically managing a network's presence in a discovery service.
///
/// This struct handles:
/// 1. Publishing the network profile when the network starts
/// 2. Sending periodic heartbeats to maintain the network's active status
/// 3. Unpublishing the network when it shuts down
#[derive(Clone)]
pub struct NetworkDiscoveryConnector {
    /// The agent network server instance
    network: Arc<AgentNetwork>,

    /// The network profile to publish
    network_profile: Arc<NetworkProfile>,

    /// Discovery server URL
    discovery_server_url: Arc<String>,

    /// Interval between heartbeats in seconds
    heartbeat_interval: Arc<Duration>,

    /// Management token for publish/unpublish operations
    management_token: Arc<RwLock<Option<String>>>,

    /// Whether the network has been published
    published: Arc<RwLock<bool>>,

    /// Heartbeat task handle
    heartbeat_task: Arc<RwLock<Option<tokio::task::JoinHandle<()>>>>,

    /// Stop signal
    stop_signal: Arc<RwLock<bool>>,

    /// HTTP client
    http_client: Arc<reqwest::Client>,
}

impl NetworkDiscoveryConnector {
    /// Create a new NetworkDiscoveryConnector
    pub fn new(
        network: Arc<AgentNetwork>,
        network_profile: NetworkProfile,
        heartbeat_interval: Option<u64>,
    ) -> Self {
        let discovery_server_url = network_profile.network_discovery_server
            .clone()
            .unwrap_or_else(|| DEFAULT_DISCOVERY_SERVER.to_string());

        // Ensure the URL ends with /apis
        let discovery_server_url = if discovery_server_url.ends_with("/apis") {
            discovery_server_url
        } else {
            format!("{}/apis", discovery_server_url)
        };

        let heartbeat_interval = Duration::from_secs(
            heartbeat_interval.unwrap_or(DEFAULT_HEARTBEAT_INTERVAL)
        );

        Self {
            network,
            network_profile: Arc::new(network_profile),
            discovery_server_url: Arc::new(discovery_server_url),
            heartbeat_interval: Arc::new(heartbeat_interval),
            management_token: Arc::new(RwLock::new(None)),
            published: Arc::new(RwLock::new(false)),
            heartbeat_task: Arc::new(RwLock::new(None)),
            stop_signal: Arc::new(RwLock::new(false)),
            http_client: Arc::new(reqwest::Client::new()),
        }
    }

    /// Publish the network profile to the discovery server
    pub async fn publish(&self) -> Result<bool> {
        let network_id = self.get_network_id();
        info!(
            "Publishing network {} to {}",
            network_id,
            self.discovery_server_url
        );

        // Convert network profile to dict for JSON serialization
        let mut profile_dict = serde_json::to_value(&*self.network_profile)?;

        // Get installed protocols from the network
        let installed_protocols = self.get_installed_protocols().await;

        // For required adapters, we'll use the same list as installed protocols
        // since typically clients need adapters for all protocols the network supports
        let required_adapters = installed_protocols.clone();

        // Add these to the profile dict
        profile_dict["installed_protocols"] = serde_json::Value::Array(
            installed_protocols.into_iter()
                .map(serde_json::Value::String)
                .collect()
        );
        profile_dict["required_adapters"] = serde_json::Value::Array(
            required_adapters.into_iter()
                .map(serde_json::Value::String)
                .collect()
        );

        // If we have a stored management token from a previous publish, use it as the management code
        let management_token = self.management_token.read().await;
        if let Some(ref token) = *management_token {
            if profile_dict.get("management_code").is_none() {
                profile_dict["management_code"] = serde_json::Value::String(token.clone());
                debug!("Using stored management token as management code");
            }
        }
        drop(management_token);

        debug!("Publishing with installed_protocols: {:?}", profile_dict["installed_protocols"]);
        debug!("Publishing with required_adapters: {:?}", profile_dict["required_adapters"]);

        let response = self.http_client
            .post(&format!("{}/publish", &*self.discovery_server_url))
            .header("Content-Type", "application/json")
            .json(&profile_dict)
            .send()
            .await?;

        if response.status() == 200 {
            let response_data: serde_json::Value = response.json().await?;
            if response_data.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                *self.published.write().await = true;

                // Store the management token
                if let Some(token) = response_data.get("management_token").and_then(|v| v.as_str()) {
                    *self.management_token.write().await = Some(token.to_string());
                } else {
                    warn!("No management token received from server");
                }

                info!("Successfully published network {}", network_id);
                return Ok(true);
            } else {
                let error_msg = response_data.get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown error");
                error!("Failed to publish network: {}", error_msg);
            }
        } else {
            error!("Failed to publish network: HTTP {}", response.status());

            // Try to get more detailed error information
            if let Ok(text) = response.text().await {
                error!("Error details: {}", text);
            }
        }

        Ok(false)
    }

    /// Unpublish the network from the discovery server
    pub async fn unpublish(&self) -> Result<bool> {
        let network_id = self.get_network_id();
        let published = *self.published.read().await;
        if !published {
            info!(
                "Network {} was not published, skipping unpublish",
                network_id
            );
            return Ok(true);
        }

        info!("Unpublishing network {}", network_id);

        let management_token = self.management_token.read().await;
        let token = management_token.as_ref()
            .ok_or_else(|| anyhow!("No management token available for unpublishing"))?
            .clone();
        drop(management_token);

        let request_body = json!({
            "network_id": network_id,
            "management_token": token,
        });

        let response = self.http_client
            .post(&format!("{}/unpublish", &*self.discovery_server_url))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if response.status() == 200 {
            let response_data: serde_json::Value = response.json().await?;
            if response_data.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                *self.published.write().await = false;
                *self.management_token.write().await = None; // Clear the token
                info!("Successfully unpublished network {}", network_id);
                return Ok(true);
            } else {
                let error_msg = response_data.get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown error");
                error!("Failed to unpublish network: {}", error_msg);
            }
        } else {
            error!("Failed to unpublish network: HTTP {}", response.status());
        }

        Ok(false)
    }

    /// Send a heartbeat to the discovery server
    pub async fn send_heartbeat(&self) -> Result<bool> {
        let network_id = self.get_network_id();
        let published = *self.published.read().await;
        if !published {
            warn!(
                "Network {} is not published, cannot send heartbeat",
                network_id
            );
            return Ok(false);
        }

        let management_token = self.management_token.read().await;
        let token = management_token.as_ref()
            .ok_or_else(|| anyhow!("No management token available for heartbeat"))?
            .clone();
        drop(management_token);

        // Get the current number of connected agents
        let num_agents = self.get_connected_agent_count().await;

        debug!(
            "Sending heartbeat for network {} with {} agents",
            network_id,
            num_agents
        );

        let request_body = json!({
            "network_id": network_id,
            "num_agents": num_agents,
            "management_token": token,
        });

        let response = self.http_client
            .post(&format!("{}/heartbeat", &*self.discovery_server_url))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if response.status() == 200 {
            let response_data: serde_json::Value = response.json().await?;
            if response_data.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                debug!("Heartbeat successful for network {}", network_id);
                return Ok(true);
            } else {
                let error_msg = response_data.get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown error");
                error!("Failed to send heartbeat: {}", error_msg);
            }
        } else {
            error!("Failed to send heartbeat: HTTP {}", response.status());
        }

        Ok(false)
    }

    /// Run the heartbeat loop to periodically send heartbeats
    async fn heartbeat_loop(&self) {
        loop {
            {
                let stop_signal = self.stop_signal.read().await;
                if *stop_signal {
                    break;
                }
            }

            if let Err(e) = self.send_heartbeat().await {
                error!("Error in heartbeat loop: {}", e);
            }

            // Wait for the next heartbeat interval or until stopped
            let heartbeat_duration = *self.heartbeat_interval;
            let stop_signal = self.stop_signal.clone();
            let result = timeout(heartbeat_duration, async {
                loop {
                    let stop_signal = stop_signal.read().await;
                    if *stop_signal {
                        break;
                    }
                    drop(stop_signal);
                    sleep(Duration::from_millis(100)).await;
                }
            }).await;

            if result.is_ok() {
                // Stop signal was received
                break;
            }
            // Timeout means we should continue with next heartbeat
        }
    }

    /// Start the connector by publishing the network and starting the heartbeat loop
    pub async fn start(&self) -> Result<bool> {
        // Publish the network
        if !self.publish().await? {
            return Ok(false);
        }

        // Start the heartbeat loop
        *self.stop_signal.write().await = false;
        let connector_clone = self.clone();
        let task = tokio::spawn(async move {
            connector_clone.heartbeat_loop().await;
        });
        *self.heartbeat_task.write().await = Some(task);

        Ok(true)
    }

    /// Stop the connector by stopping the heartbeat loop and unpublishing the network
    pub async fn stop(&self) -> Result<()> {
        // Stop the heartbeat loop
        *self.stop_signal.write().await = true;

        let mut heartbeat_task = self.heartbeat_task.write().await;
        if let Some(task) = heartbeat_task.take() {
            if let Err(e) = timeout(Duration::from_secs(5), task).await {
                warn!("Heartbeat task did not stop gracefully, cancelling: {}", e);
                // Note: task has been consumed by timeout, no need to abort
            }
        }

        // Unpublish the network
        self.unpublish().await?;

        Ok(())
    }

    /// Get the list of installed protocols from the network
    async fn get_installed_protocols(&self) -> Vec<String> {
        // This is a placeholder - in a real implementation, you would
        // query the network for its installed protocols/mods
        // For now, return a default list
        vec![
            "openagents.mods.communication.simple_messaging".to_string(),
        ]
    }

    /// Get the current number of connected agents
    async fn get_connected_agent_count(&self) -> usize {
        // This is a placeholder - in a real implementation, you would
        // query the network for its connected agents
        // For now, return 0
        0
    }

    /// Get the current published status
    pub async fn is_published(&self) -> bool {
        *self.published.read().await
    }

    /// Get the network ID (generates one if not set)
    fn get_network_id(&self) -> String {
        self.network_profile.network_id
            .clone()
            .unwrap_or_else(|| format!("network-{}", Uuid::new_v4()))
    }

  /// Get the discovery server URL
    pub fn discovery_server_url(&self) -> &str {
        &self.discovery_server_url
    }
}

/// Synchronous wrapper for NetworkDiscoveryConnector.
///
/// This struct provides a synchronous interface to the asynchronous NetworkDiscoveryConnector,
/// making it easier to use in synchronous contexts.
pub struct SyncNetworkDiscoveryConnector {
    connector: NetworkDiscoveryConnector,
}

impl SyncNetworkDiscoveryConnector {
    /// Create a new SyncNetworkDiscoveryConnector
    pub fn new(
        network: Arc<AgentNetwork>,
        network_profile: NetworkProfile,
        heartbeat_interval: Option<u64>,
    ) -> Self {
        Self {
            connector: NetworkDiscoveryConnector::new(network, network_profile, heartbeat_interval),
        }
    }

    /// Start the connector by publishing the network and starting the heartbeat loop
    pub fn start(&self) -> Result<bool> {
        // Use tokio::runtime::Handle::current() or create a new runtime
        let rt = tokio::runtime::Handle::try_current()
            .or_else(|_| tokio::runtime::Runtime::new().map(|rt| rt.handle().clone()))?;

        rt.block_on(self.connector.start())
    }

    /// Stop the connector by stopping the heartbeat loop and unpublishing the network
    pub fn stop(&self) -> Result<()> {
        // Use tokio::runtime::Handle::current() or create a new runtime
        let rt = tokio::runtime::Handle::try_current()
            .or_else(|_| tokio::runtime::Runtime::new().map(|rt| rt.handle().clone()))?;

        rt.block_on(self.connector.stop())
    }

    /// Get the underlying async connector
    pub fn async_connector(&self) -> &NetworkDiscoveryConnector {
        &self.connector
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_discovery_connector_creation() {
        // This is a basic test - more comprehensive tests would require
        // mocking the network and HTTP client
        let config = crate::models::NetworkConfig::default();
        let network = Arc::new(AgentNetwork::create(config, None).await.unwrap());
        let profile = NetworkProfile::default();

        let connector = NetworkDiscoveryConnector::new(
            network,
            profile,
            Some(60), // 1 minute for testing
        );

        assert_eq!(connector.discovery_server_url(), "https://discovery.openagents.org/apis");
        assert!(!connector.is_published().await);
    }
}