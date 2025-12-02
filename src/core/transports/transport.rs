//! Transport Trait and Base Implementation
//!
//! Provides the base Transport trait that all protocol-specific
//! transports must implement.

use async_trait::async_trait;
use anyhow::Result;
use std::collections::HashMap;
use serde_json::Value;
use crate::models::{Event, EventResponse};

/// Configuration for a network transport
#[derive(Debug, Clone)]
pub struct TransportConfig {
    /// Transport type identifier
    pub transport_type: String,
    /// Host address to bind to
    pub host: String,
    /// Port number to bind to
    pub port: u16,
    /// Protocol-specific configuration options
    pub options: HashMap<String, Value>,
    /// Whether to use TLS/SSL
    pub tls: bool,
    /// Path to TLS certificate file (if using custom cert)
    pub tls_cert_path: Option<String>,
    /// Path to TLS private key file (if using custom key)
    pub tls_key_path: Option<String>,
    /// Maximum number of concurrent connections
    pub max_connections: Option<usize>,
    /// Connection timeout in seconds
    pub timeout: u64,
    /// Request timeout in seconds
    pub request_timeout: u64,
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            transport_type: "http".to_string(),
            host: "0.0.0.0".to_string(),
            port: 8080,
            options: HashMap::new(),
            tls: false,
            tls_cert_path: None,
            tls_key_path: None,
            max_connections: Some(1000),
            timeout: 30,
            request_timeout: 60,
        }
    }
}

impl TransportConfig {
    /// Create a new configuration
    pub fn new(transport_type: String, host: String, port: u16) -> Self {
        Self {
            transport_type,
            host,
            port,
            ..Default::default()
        }
    }

    /// Set TLS configuration
    pub fn tls(mut self, enabled: bool, cert_path: Option<String>, key_path: Option<String>) -> Self {
        self.tls = enabled;
        self.tls_cert_path = cert_path;
        self.tls_key_path = key_path;
        self
    }

    /// Set connection limits
    pub fn max_connections(mut self, max: usize) -> Self {
        self.max_connections = Some(max);
        self
    }

    /// Set timeouts
    pub fn timeouts(mut self, connection: u64, request: u64) -> Self {
        self.timeout = connection;
        self.request_timeout = request;
        self
    }

    /// Add a configuration option
    pub fn option(mut self, key: String, value: Value) -> Self {
        self.options.insert(key, value);
        self
    }
}

/// Status of a network transport
#[derive(Debug, Clone, PartialEq)]
pub enum TransportStatus {
    Stopped,
    Starting,
    Running,
    Stopping,
    Failed(String),
}

/// Trait that all network transports must implement
#[async_trait]
pub trait Transport: Send + Sync {
    /// Get the transport type identifier
    fn transport_type(&self) -> &'static str;

    /// Get current transport status
    fn status(&self) -> TransportStatus;

    /// Start the transport server
    async fn start(&mut self) -> Result<()>;

    /// Stop the transport server
    async fn stop(&mut self) -> Result<()>;

    /// Check if the transport is currently running
    fn is_running(&self) -> bool {
        matches!(self.status(), TransportStatus::Running)
    }

    /// Process an incoming event
    async fn process_event(&self, event: Event) -> Result<EventResponse>;

    /// Send an event to a connected client
    async fn send_to_client(&self, client_id: &str, event: Event) -> Result<()>;

    /// Broadcast an event to all connected clients
    async fn broadcast(&self, event: Event) -> Result<()>;

    /// Get number of connected clients
    fn client_count(&self) -> usize;

    /// Get list of connected client IDs
    fn connected_clients(&self) -> Vec<String>;

    /// Disconnect a specific client
    async fn disconnect_client(&self, client_id: &str) -> Result<()>;

    /// Get transport configuration
    fn config(&self) -> &TransportConfig;

    /// Update transport configuration
    fn update_config(&mut self, config: TransportConfig);

    /// Get transport statistics
    fn stats(&self) -> TransportStats;

    /// Reset transport statistics
    fn reset_stats(&mut self);

    /// Perform health check
    async fn health_check(&self) -> Result<bool>;
}

/// Transport statistics
#[derive(Debug, Clone, Default)]
pub struct TransportStats {
    /// Total number of connections handled
    pub total_connections: u64,
    /// Number of currently active connections
    pub active_connections: u64,
    /// Number of events received
    pub events_received: u64,
    /// Number of events sent
    pub events_sent: u64,
    /// Number of bytes received
    pub bytes_received: u64,
    /// Number of bytes sent
    pub bytes_sent: u64,
    /// Number of errors encountered
    pub errors: u64,
    /// Server start time (UNIX epoch seconds)
    pub start_time: Option<u64>,
    /// Last activity timestamp (UNIX epoch seconds)
    pub last_activity: Option<u64>,
    /// Average request processing time in milliseconds
    pub avg_request_time_ms: f64,
    /// Maximum request processing time in milliseconds
    pub max_request_time_ms: u64,
    /// Minimum request processing time in milliseconds
    pub min_request_time_ms: u64,
}

impl TransportStats {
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

    /// Update request timing statistics
    pub fn update_request_time(&mut self, duration_ms: u64) {
        // Update average
        let total_requests = self.events_received;
        if total_requests > 0 {
            let current_total = self.avg_request_time_ms * total_requests as f64;
            self.avg_request_time_ms = (current_total + duration_ms as f64) / (total_requests + 1) as f64;
        } else {
            self.avg_request_time_ms = duration_ms as f64;
        }

        // Update min/max
        self.max_request_time_ms = self.max_request_time_ms.max(duration_ms);
        self.min_request_time_ms = if self.min_request_time_ms == 0 {
            duration_ms
        } else {
            self.min_request_time_ms.min(duration_ms)
        };
    }

    /// Get uptime in seconds
    pub fn uptime_seconds(&self) -> u64 {
        self.start_time
            .map(|start| {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
                    .saturating_sub(start)
            })
            .unwrap_or(0)
    }
}

/// Base implementation for network transports
pub struct BaseTransport {
    /// Transport type identifier
    transport_type: String,
    /// Transport configuration
    config: TransportConfig,
    /// Current transport status
    status: TransportStatus,
    /// Transport statistics
    stats: TransportStats,
    /// Connected clients
    clients: HashMap<String, ClientInfo>,
}

/// Information about a connected client
#[derive(Debug, Clone)]
pub struct ClientInfo {
    /// Unique client identifier
    pub client_id: String,
    /// Client address
    pub address: String,
    /// Connection time (UNIX epoch seconds)
    pub connected_at: u64,
    /// Last activity time (UNIX epoch seconds)
    pub last_activity: u64,
    /// Number of events sent to this client
    pub events_sent: u64,
    /// Number of events received from this client
    pub events_received: u64,
    /// Authentication secret for this client
    pub secret: Option<String>,
}

impl BaseTransport {
    /// Create a new base transport
    pub fn new(transport_type: String, config: TransportConfig) -> Self {
        Self {
            transport_type,
            config,
            status: TransportStatus::Stopped,
            stats: TransportStats::new(),
            clients: HashMap::new(),
        }
    }

    /// Update transport status
    pub fn set_status(&mut self, status: TransportStatus) {
        self.status = status;
        match &self.status {
            TransportStatus::Running => {
                self.stats.start_time = Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                );
            }
            TransportStatus::Failed(_) => {
                self.stats.errors += 1;
            }
            _ => {}
        }
    }

    /// Register a new client
    pub fn register_client(&mut self, client_id: String, address: String) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let client_info = ClientInfo {
            client_id: client_id.clone(),
            address,
            connected_at: now,
            last_activity: now,
            events_sent: 0,
            events_received: 0,
            secret: None,
        };

        self.clients.insert(client_id.clone(), client_info);
        self.stats.total_connections += 1;
        self.stats.active_connections = self.clients.len() as u64;
    }

    /// Unregister a client
    pub fn unregister_client(&mut self, client_id: &str) {
        self.clients.remove(client_id);
        self.stats.active_connections = self.clients.len() as u64;
    }

    /// Update client activity
    pub fn update_client_activity(&mut self, client_id: &str, received: bool, sent: bool) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        if let Some(client) = self.clients.get_mut(client_id) {
            client.last_activity = now;
            if received {
                client.events_received += 1;
                self.stats.events_received += 1;
            }
            if sent {
                client.events_sent += 1;
                self.stats.events_sent += 1;
            }
        }

        self.stats.update_activity();
    }

    /// Get connected clients
    pub fn connected_clients(&self) -> Vec<String> {
        self.clients.keys().cloned().collect()
    }

    /// Get transport type
    pub fn transport_type(&self) -> &str {
        &self.transport_type
    }

    /// Get current status
    pub fn status(&self) -> TransportStatus {
        self.status.clone()
    }

    /// Get configuration
    pub fn config(&self) -> &TransportConfig {
        &self.config
    }

    /// Update configuration
    pub fn update_config(&mut self, config: TransportConfig) {
        self.config = config;
    }

    /// Get statistics
    pub fn stats(&self) -> TransportStats {
        self.stats.clone()
    }

    /// Reset statistics
    pub fn reset_stats(&mut self) {
        self.stats.reset();
    }

    /// Get client count
    pub fn client_count(&self) -> usize {
        self.clients.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transport_config() {
        let config = TransportConfig::new("http".to_string(), "0.0.0.0".to_string(), 8080)
            .tls(true, Some("cert.pem".to_string()), Some("key.pem".to_string()))
            .max_connections(500)
            .timeouts(30, 60)
            .option("test".to_string(), serde_json::json!("value"));

        assert_eq!(config.transport_type, "http");
        assert_eq!(config.host, "0.0.0.0");
        assert_eq!(config.port, 8080);
        assert!(config.tls);
        assert_eq!(config.tls_cert_path, Some("cert.pem".to_string()));
        assert_eq!(config.tls_key_path, Some("key.pem".to_string()));
        assert_eq!(config.max_connections, Some(500));
        assert_eq!(config.timeout, 30);
        assert_eq!(config.request_timeout, 60);
        assert_eq!(config.options.get("test"), Some(&serde_json::json!("value")));
    }

    #[test]
    fn test_transport_stats() {
        let mut stats = TransportStats::new();
        assert_eq!(stats.total_connections, 0);
        assert_eq!(stats.events_received, 0);

        stats.total_connections = 10;
        stats.events_received = 5;
        stats.update_activity();

        assert_eq!(stats.total_connections, 10);
        assert_eq!(stats.events_received, 5);
        assert!(stats.last_activity.is_some());

        stats.update_request_time(100);
        assert_eq!(stats.avg_request_time_ms, 100.0);
        assert_eq!(stats.max_request_time_ms, 100);
        assert_eq!(stats.min_request_time_ms, 100);

        stats.update_request_time(200);
        assert!(stats.avg_request_time_ms > 100.0);
        assert_eq!(stats.max_request_time_ms, 200);
        assert_eq!(stats.min_request_time_ms, 100);

        stats.reset();
        assert_eq!(stats.total_connections, 0);
        assert_eq!(stats.events_received, 0);
        assert!(stats.last_activity.is_none());
    }

    #[test]
    fn test_base_transport() {
        let config = TransportConfig::new("test".to_string(), "localhost".to_string(), 8080);
        let mut transport = BaseTransport::new("test".to_string(), config);

        assert_eq!(transport.transport_type, "test");
        assert_eq!(transport.status(), TransportStatus::Stopped);

        transport.register_client("client1".to_string(), "127.0.0.1:12345".to_string());
        assert_eq!(transport.client_count(), 1);
        assert_eq!(transport.connected_clients().len(), 1);
        assert_eq!(transport.connected_clients()[0], "client1");

        transport.unregister_client("client1");
        assert_eq!(transport.client_count(), 0);
    }
}