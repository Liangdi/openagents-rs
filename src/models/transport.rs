//! Transport models for OpenAgents

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Transport type definitions (re-export from network_config for convenience)
pub use crate::models::network_config::TransportType;

/// Transport configuration (re-export from network_config for convenience)
pub use crate::models::network_config::TransportConfig;

/// Agent connection information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConnection {
    /// Agent ID
    pub agent_id: String,

    /// Agent metadata including capabilities
    pub metadata: AgentMetadata,

    /// Last seen timestamp
    pub last_seen: chrono::DateTime<chrono::Utc>,

    /// Transport type used by this agent
    pub transport_type: TransportType,

    /// Network address of the agent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,

    /// Connection status
    #[serde(default)]
    pub status: ConnectionStatus,

    /// Additional connection metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub connection_metadata: HashMap<String, serde_json::Value>,
}

/// Agent metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMetadata {
    /// Agent display name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    /// Agent description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Agent capabilities
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,

    /// Agent version
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    /// Agent type (e.g., "llm", "tool", "mod")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_type: Option<String>,

    /// Agent group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,

    /// Additional metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Connection status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionStatus {
    /// Agent is connected and active
    Connected,
    /// Agent is disconnected
    #[default]
    Disconnected,
    /// Agent connection is pending
    Pending,
    /// Agent connection failed
    Failed,
    /// Agent is temporarily away
    Away,
}

/// Transport metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportMetrics {
    /// Transport type
    pub transport_type: TransportType,

    /// Number of active connections
    pub active_connections: usize,

    /// Total connections since start
    pub total_connections: u64,

    /// Messages sent
    pub messages_sent: u64,

    /// Messages received
    pub messages_received: u64,

    /// Bytes transferred
    pub bytes_transferred: u64,

    /// Average message size
    pub average_message_size: f64,

    /// Last activity timestamp
    pub last_activity: chrono::DateTime<chrono::Utc>,

    /// Error count
    pub error_count: u64,

    /// Transport-specific metrics
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub transport_metrics: HashMap<String, serde_json::Value>,
}

/// Network topology information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTopology {
    /// Network ID
    pub network_id: String,

    /// Network mode
    pub mode: crate::models::network_config::NetworkMode,

    /// Total number of nodes in the network
    pub total_nodes: usize,

    /// Active connections
    pub active_connections: usize,

    /// Transport types in use
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transport_types: Vec<TransportType>,

    /// Network topology metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub topology_metadata: HashMap<String, serde_json::Value>,
}

impl AgentConnection {
    /// Create a new agent connection
    pub fn new(
        agent_id: String,
        metadata: AgentMetadata,
        transport_type: TransportType,
    ) -> Self {
        Self {
            agent_id,
            metadata,
            last_seen: chrono::Utc::now(),
            transport_type,
            address: None,
            status: ConnectionStatus::Pending,
            connection_metadata: HashMap::new(),
        }
    }

    /// Update the last seen timestamp
    pub fn update_last_seen(&mut self) {
        self.last_seen = chrono::Utc::now();
    }

    /// Set the connection status
    pub fn set_status(&mut self, status: ConnectionStatus) {
        self.status = status;
        self.update_last_seen();
    }

    /// Check if the agent is currently connected
    pub fn is_connected(&self) -> bool {
        self.status == ConnectionStatus::Connected
    }

    /// Check if the agent has a specific capability
    pub fn has_capability(&self, capability: &str) -> bool {
        self.metadata.capabilities.contains(&capability.to_string())
    }

    /// Get the time since the agent was last seen (in seconds)
    pub fn seconds_since_last_seen(&self) -> i64 {
        chrono::Utc::now()
            .signed_duration_since(self.last_seen)
            .num_seconds()
    }
}

impl AgentMetadata {
    /// Create new agent metadata
    pub fn new() -> Self {
        Self {
            display_name: None,
            description: None,
            capabilities: Vec::new(),
            version: None,
            agent_type: None,
            group: None,
            metadata: HashMap::new(),
        }
    }

    /// Create agent metadata with basic information
    pub fn with_basic_info(
        display_name: Option<String>,
        description: Option<String>,
        agent_type: Option<String>,
    ) -> Self {
        Self {
            display_name,
            description,
            capabilities: Vec::new(),
            version: None,
            agent_type,
            group: None,
            metadata: HashMap::new(),
        }
    }

    /// Add a capability
    pub fn add_capability(mut self, capability: String) -> Self {
        self.capabilities.push(capability);
        self
    }

    /// Add multiple capabilities
    pub fn with_capabilities(mut self, capabilities: Vec<String>) -> Self {
        self.capabilities = capabilities;
        self
    }

    /// Set the agent version
    pub fn with_version(mut self, version: String) -> Self {
        self.version = Some(version);
        self
    }

    /// Set the agent group
    pub fn with_group(mut self, group: String) -> Self {
        self.group = Some(group);
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Check if the agent has any capabilities
    pub fn has_capabilities(&self) -> bool {
        !self.capabilities.is_empty()
    }
}

impl Default for AgentMetadata {
    fn default() -> Self {
        Self::new()
    }
}

impl TransportMetrics {
    /// Create new transport metrics
    pub fn new(transport_type: TransportType) -> Self {
        Self {
            transport_type,
            active_connections: 0,
            total_connections: 0,
            messages_sent: 0,
            messages_received: 0,
            bytes_transferred: 0,
            average_message_size: 0.0,
            last_activity: chrono::Utc::now(),
            error_count: 0,
            transport_metrics: HashMap::new(),
        }
    }

    /// Increment message count
    pub fn increment_messages_sent(&mut self, bytes: u64) {
        self.messages_sent += 1;
        self.bytes_transferred += bytes;
        self.update_average_message_size();
        self.update_activity();
    }

    /// Increment message received count
    pub fn increment_messages_received(&mut self, bytes: u64) {
        self.messages_received += 1;
        self.bytes_transferred += bytes;
        self.update_average_message_size();
        self.update_activity();
    }

    /// Increment connection count
    pub fn increment_connections(&mut self) {
        self.total_connections += 1;
        self.active_connections += 1;
        self.update_activity();
    }

    /// Decrement active connections
    pub fn decrement_connections(&mut self) {
        if self.active_connections > 0 {
            self.active_connections -= 1;
        }
        self.update_activity();
    }

    /// Increment error count
    pub fn increment_errors(&mut self) {
        self.error_count += 1;
        self.update_activity();
    }

    /// Update the average message size
    fn update_average_message_size(&mut self) {
        let total_messages = self.messages_sent + self.messages_received;
        if total_messages > 0 {
            self.average_message_size = self.bytes_transferred as f64 / total_messages as f64;
        }
    }

    /// Update the last activity timestamp
    fn update_activity(&mut self) {
        self.last_activity = chrono::Utc::now();
    }

    /// Get the total message count
    pub fn total_messages(&self) -> u64 {
        self.messages_sent + self.messages_received
    }

    /// Get the success rate (0.0 to 1.0)
    pub fn success_rate(&self) -> f64 {
        let total_attempts = self.total_messages() + self.error_count;
        if total_attempts == 0 {
            1.0
        } else {
            self.total_messages() as f64 / total_attempts as f64
        }
    }
}

impl NetworkTopology {
    /// Create new network topology
    pub fn new(
        network_id: String,
        mode: crate::models::network_config::NetworkMode,
    ) -> Self {
        Self {
            network_id,
            mode,
            total_nodes: 0,
            active_connections: 0,
            transport_types: Vec::new(),
            topology_metadata: HashMap::new(),
        }
    }

    /// Add a transport type
    pub fn add_transport_type(&mut self, transport_type: TransportType) {
        if !self.transport_types.contains(&transport_type) {
            self.transport_types.push(transport_type);
        }
    }

    /// Update node counts
    pub fn update_node_counts(&mut self, total_nodes: usize, active_connections: usize) {
        self.total_nodes = total_nodes;
        self.active_connections = active_connections;
    }

    /// Check if the network has any active connections
    pub fn has_active_connections(&self) -> bool {
        self.active_connections > 0
    }

    /// Get the connection density (active connections / total nodes)
    pub fn connection_density(&self) -> f64 {
        if self.total_nodes == 0 {
            0.0
        } else {
            self.active_connections as f64 / self.total_nodes as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::network_config::NetworkMode;

    #[test]
    fn test_agent_connection_creation() {
        let metadata = AgentMetadata::with_basic_info(
            Some("Test Agent".to_string()),
            Some("A test agent".to_string()),
            Some("llm".to_string()),
        ).add_capability("text_generation".to_string());

        let connection = AgentConnection::new(
            "agent1".to_string(),
            metadata,
            TransportType::Http,
        );

        assert_eq!(connection.agent_id, "agent1");
        assert_eq!(connection.transport_type, TransportType::Http);
        assert_eq!(connection.status, ConnectionStatus::Pending);
        assert!(connection.has_capability("text_generation"));
    }

    #[test]
    fn test_agent_metadata() {
        let metadata = AgentMetadata::with_basic_info(
            Some("Test Agent".to_string()),
            Some("A test agent".to_string()),
            Some("llm".to_string()),
        )
            .add_capability("text_generation".to_string())
            .add_capability("chat".to_string())
            .with_version("1.0.0".to_string())
            .with_group("default".to_string());

        assert_eq!(metadata.display_name, Some("Test Agent".to_string()));
        assert_eq!(metadata.capabilities.len(), 2);
        assert_eq!(metadata.version, Some("1.0.0".to_string()));
        assert_eq!(metadata.group, Some("default".to_string()));
    }

    #[test]
    fn test_transport_metrics() {
        let mut metrics = TransportMetrics::new(TransportType::WebSocket);

        metrics.increment_connections();
        metrics.increment_messages_sent(1024);
        metrics.increment_messages_received(512);

        assert_eq!(metrics.active_connections, 1);
        assert_eq!(metrics.messages_sent, 1);
        assert_eq!(metrics.messages_received, 1);
        assert_eq!(metrics.bytes_transferred, 1536);
        assert_eq!(metrics.total_messages(), 2);
        assert!(metrics.average_message_size > 0.0);
        assert_eq!(metrics.success_rate(), 1.0);

        metrics.increment_errors();
        assert_eq!(metrics.error_count, 1);
        assert!(metrics.success_rate() < 1.0);
    }

    #[test]
    fn test_network_topology() {
        let mut topology = NetworkTopology::new(
            "network1".to_string(),
            NetworkMode::Centralized,
        );

        topology.add_transport_type(TransportType::Http);
        topology.add_transport_type(TransportType::WebSocket);
        topology.add_transport_type(TransportType::Http); // Duplicate should be ignored

        assert_eq!(topology.transport_types.len(), 2);
        assert!(topology.transport_types.contains(&TransportType::Http));
        assert!(topology.transport_types.contains(&TransportType::WebSocket));

        topology.update_node_counts(10, 5);
        assert_eq!(topology.total_nodes, 10);
        assert_eq!(topology.active_connections, 5);
        assert_eq!(topology.connection_density(), 0.5);
    }
}