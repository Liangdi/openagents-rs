//! Network Connector Trait and Base Implementation
//!
//! Provides the base NetworkConnector trait that all protocol-specific
//! connectors must implement.

use async_trait::async_trait;
use anyhow::Result;
use std::collections::HashMap;
use serde_json::Value;
use crate::models::{Event, EventResponse};

/// Configuration for a network connector
#[derive(Debug, Clone)]
pub struct NetworkConnectorConfig {
    /// Hostname or IP address to connect to
    pub host: String,
    /// Port number to connect to
    pub port: u16,
    /// Agent ID for this connector
    pub agent_id: String,
    /// Protocol-specific configuration options
    pub options: HashMap<String, Value>,
    /// Connection timeout in seconds
    pub timeout: u64,
    /// Whether to use TLS/SSL
    pub tls: bool,
}

impl Default for NetworkConnectorConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 8080,
            agent_id: "default_agent".to_string(),
            options: HashMap::new(),
            timeout: 30,
            tls: false,
        }
    }
}

impl NetworkConnectorConfig {
    /// Create a new configuration
    pub fn new(host: String, port: u16) -> Self {
        Self {
            host,
            port,
            agent_id: "default_agent".to_string(),
            ..Default::default()
        }
    }

    /// Set agent ID
    pub fn agent_id(mut self, agent_id: String) -> Self {
        self.agent_id = agent_id;
        self
    }

    /// Set connection timeout
    pub fn timeout(mut self, timeout: u64) -> Self {
        self.timeout = timeout;
        self
    }

    /// Enable/disable TLS
    pub fn tls(mut self, tls: bool) -> Self {
        self.tls = tls;
        self
    }

    /// Add a configuration option
    pub fn option(mut self, key: String, value: Value) -> Self {
        self.options.insert(key, value);
        self
    }
}

/// Status of a network connector
#[derive(Debug, Clone, PartialEq)]
pub enum ConnectorStatus {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Failed(String),
}

/// Trait that all network connectors must implement
#[async_trait]
pub trait NetworkConnector: Send + Sync {
    /// Get the connector type identifier
    fn connector_type(&self) -> &'static str;

    /// Get current connection status
    fn status(&self) -> ConnectorStatus;

    /// Connect to the remote network
    async fn connect(&mut self) -> Result<()>;

    /// Disconnect from the remote network
    async fn disconnect(&mut self) -> Result<()>;

    /// Check if the connector is currently connected
    fn is_connected(&self) -> bool {
        matches!(self.status(), ConnectorStatus::Connected)
    }

    /// Send an event to the remote network
    async fn send_event(&self, event: Event) -> Result<EventResponse>;

    /// Send a raw message to the remote network
    async fn send_message(&self, message: &[u8]) -> Result<()>;

    /// Receive an event from the remote network (blocking)
    async fn receive_event(&self) -> Result<Event>;

    /// Receive raw data from the remote network (blocking)
    async fn receive_message(&self) -> Result<Vec<u8>>;

    /// Start listening for incoming events (non-blocking)
    async fn start_listening(&mut self) -> Result<()>;

    /// Stop listening for incoming events
    async fn stop_listening(&mut self) -> Result<()>;

    /// Get connector configuration
    fn config(&self) -> &NetworkConnectorConfig;

    /// Update connector configuration
    fn update_config(&mut self, config: NetworkConnectorConfig);

    /// Get connection statistics
    fn stats(&self) -> ConnectorStats;

    /// Reset connection statistics
    fn reset_stats(&mut self);
}

/// Connection statistics
#[derive(Debug, Clone, Default)]
pub struct ConnectorStats {
    /// Number of events sent
    pub events_sent: u64,
    /// Number of events received
    pub events_received: u64,
    /// Number of bytes sent
    pub bytes_sent: u64,
    /// Number of bytes received
    pub bytes_received: u64,
    /// Number of connection attempts
    pub connection_attempts: u64,
    /// Number of successful connections
    pub successful_connections: u64,
    /// Number of connection failures
    pub connection_failures: u64,
    /// Total uptime in seconds
    pub uptime_seconds: u64,
    /// Last activity timestamp (UNIX epoch seconds)
    pub last_activity: Option<u64>,
}

impl ConnectorStats {
    /// Create new empty statistics
    pub fn new() -> Self {
        Self::default()
    }

    /// Reset all statistics to zero
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Update activity timestamp
    pub fn update_activity(&mut self) {
        self.last_activity = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        );
    }
}

/// Base implementation for network connectors
pub struct BaseNetworkConnector {
    /// Connector type identifier
    connector_type: String,
    /// Connection configuration
    config: NetworkConnectorConfig,
    /// Current connection status
    status: ConnectorStatus,
    /// Connection statistics
    stats: ConnectorStats,
    /// Connection start time
    connection_time: Option<std::time::Instant>,
}

impl BaseNetworkConnector {
    /// Create a new base connector
    pub fn new(connector_type: String, config: NetworkConnectorConfig) -> Self {
        Self {
            connector_type,
            config,
            status: ConnectorStatus::Disconnected,
            stats: ConnectorStats::new(),
            connection_time: None,
        }
    }

    /// Update connection status
    pub fn set_status(&mut self, status: ConnectorStatus) {
        self.status = status;
        match &self.status {
            ConnectorStatus::Connected => {
                self.connection_time = Some(std::time::Instant::now());
                self.stats.successful_connections += 1;
            }
            ConnectorStatus::Failed(_) => {
                self.stats.connection_failures += 1;
            }
            ConnectorStatus::Connecting => {
                self.stats.connection_attempts += 1;
            }
            _ => {}
        }
    }

    /// Update uptime statistics
    pub fn update_uptime(&mut self) {
        if let Some(connection_time) = self.connection_time {
            self.stats.uptime_seconds = connection_time.elapsed().as_secs();
        }
    }

    /// Get connector type
    pub fn connector_type(&self) -> &str {
        &self.connector_type
    }

    /// Get current status
    pub fn status(&self) -> ConnectorStatus {
        self.status.clone()
    }

    /// Get configuration
    pub fn config(&self) -> &NetworkConnectorConfig {
        &self.config
    }

    /// Update configuration
    pub fn update_config(&mut self, config: NetworkConnectorConfig) {
        self.config = config;
    }

    /// Get statistics
    pub fn stats(&self) -> ConnectorStats {
        self.stats.clone()
    }

    /// Reset statistics
    pub fn reset_stats(&mut self) {
        self.stats.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_connector_config() {
        let config = NetworkConnectorConfig::new("example.com".to_string(), 8080)
            .timeout(60)
            .tls(true)
            .option("test".to_string(), serde_json::json!("value"));

        assert_eq!(config.host, "example.com");
        assert_eq!(config.port, 8080);
        assert_eq!(config.timeout, 60);
        assert!(config.tls);
        assert_eq!(config.options.get("test"), Some(&serde_json::json!("value")));
    }

    #[test]
    fn test_connector_stats() {
        let mut stats = ConnectorStats::new();
        assert_eq!(stats.events_sent, 0);
        assert_eq!(stats.events_received, 0);

        stats.events_sent = 10;
        stats.events_received = 5;
        stats.update_activity();

        assert_eq!(stats.events_sent, 10);
        assert_eq!(stats.events_received, 5);
        assert!(stats.last_activity.is_some());

        stats.reset();
        assert_eq!(stats.events_sent, 0);
        assert_eq!(stats.events_received, 0);
        assert!(stats.last_activity.is_none());
    }

    #[test]
    fn test_base_network_connector() {
        let config = NetworkConnectorConfig::new("localhost".to_string(), 8080);
        let mut connector = BaseNetworkConnector::new("test".to_string(), config);

        assert_eq!(connector.connector_type(), "test");
        assert_eq!(connector.status(), ConnectorStatus::Disconnected);

        connector.set_status(ConnectorStatus::Connecting);
        assert_eq!(connector.status(), ConnectorStatus::Connecting);
        assert_eq!(connector.stats.connection_attempts, 1);

        connector.set_status(ConnectorStatus::Connected);
        assert_eq!(connector.status(), ConnectorStatus::Connected);
        assert_eq!(connector.stats.successful_connections, 1);
        assert!(connector.connection_time.is_some());
    }
}