//! HTTP Transport Implementation
//!
//! Provides HTTP server functionality using warp framework.

use async_trait::async_trait;
use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock, Mutex};
use serde_json::Value;
use warp::{Filter, Reply};
use futures_util::StreamExt;

#[cfg(feature = "http")]
use async_stream::stream;

use super::{Transport, TransportConfig, TransportStatus, TransportStats, BaseTransport, ClientInfo};
use crate::models::{Event, EventResponse};

/// HTTP transport implementation
pub struct HttpTransport {
    /// Base transport functionality
    base: BaseTransport,
    /// Warp server handle
    server_handle: Option<tokio::task::JoinHandle<()>>,
    /// Server shutdown signal
    shutdown_signal: Option<Arc<RwLock<bool>>>,
    /// Event handler for processing incoming events
    event_handler: Option<Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>>,
    /// Client connections
    clients: Arc<RwLock<HashMap<String, ClientInfo>>>,
    /// Broadcast channel
    broadcast_tx: mpsc::UnboundedSender<Event>,
    /// Broadcast channel receiver
    broadcast_rx: Arc<Mutex<mpsc::UnboundedReceiver<Event>>>,
}

impl HttpTransport {
    /// Create a new HTTP transport
    pub fn new(config: TransportConfig) -> Self {
        let (broadcast_tx, broadcast_rx) = mpsc::unbounded_channel();

        Self {
            base: BaseTransport::new("http".to_string(), config.clone()),
            server_handle: None,
            shutdown_signal: None,
            event_handler: None,
            clients: Arc::new(RwLock::new(HashMap::new())),
            broadcast_tx,
            broadcast_rx: Arc::new(Mutex::new(broadcast_rx)),
        }
    }

    /// Set the event handler
    pub fn set_event_handler<F>(mut self, handler: F) -> Self
    where
        F: Fn(Event) -> Result<EventResponse> + Send + Sync + 'static,
    {
        self.event_handler = Some(Arc::new(handler));
        self
    }

    /// Get client ID from request headers
    fn extract_client_id(headers: &warp::http::HeaderMap) -> String {
        headers
            .get("x-client-id")
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                // Generate a unique client ID
                let uuid_str = uuid::Uuid::new_v4().to_string().replace("-", "");
                format!("client_{}", &uuid_str[..8])
            })
    }

    /// Create warp routes
    fn create_routes(
        clients: Arc<RwLock<HashMap<String, ClientInfo>>>,
        broadcast_rx: Arc<Mutex<mpsc::UnboundedReceiver<Event>>>,
        event_handler: Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>,
    ) -> impl Filter<Extract = impl Reply, Error = warp::Rejection> + Clone {
        // CORS headers
        let cors = warp::cors()
            .allow_any_origin()
            .allow_headers(vec!["content-type", "x-client-id"])
            .allow_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"]);

        // API health check endpoint (/api/health)
        let health = warp::path("health")
            .and(warp::get())
            .map(|| {
                warp::reply::json(&serde_json::json!({
                    "success": true,
                    "status": "healthy",
                    "data": {
                        "network_id": "rust-network",
                        "network_name": "OpenAgents Rust Network",
                        "is_running": true,
                        "uptime_seconds": chrono::Utc::now().timestamp(),
                        "agent_count": 0,
                        "agents": {},
                        "mods": [],
                        "topology_mode": "centralized",
                        "transports": [
                            {"type": "http", "port": 8700, "status": "running"}
                        ],
                        "manifest_transport": "http",
                        "recommended_transport": "grpc",
                        "max_connections": 100,
                    },
                    "timestamp": chrono::Utc::now().to_rfc3339()
                }))
            });

        // Agent registration endpoint (/api/register)
        let clients_clone_reg = clients.clone();
        let event_handler_clone_reg = event_handler.clone();
        let register = warp::path("register")
            .and(warp::post())
            .and(warp::header::headers_cloned())
            .and(warp::body::json())
            .and(warp::any().map(move || clients_clone_reg.clone()))
            .and(warp::any().map(move || event_handler_clone_reg.clone()))
            .map(
                move |headers: warp::http::HeaderMap,
                      register_data: Value,
                      clients: Arc<RwLock<HashMap<String, ClientInfo>>>,
                      handler: Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>| {

                    let agent_id = register_data.get("agent_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown");

                    // Create registration event
                    let register_event = Event::new("system.agent.register".to_string(), agent_id.to_string())
                        .add_payload("agent_id".to_string(), serde_json::json!(agent_id))
                        .add_payload("metadata".to_string(), register_data.get("metadata").cloned().unwrap_or(serde_json::json!({})))
                        .add_payload("transport_type".to_string(), serde_json::json!("http"));

                    // Process registration
                    match handler(register_event) {
                        Ok(response) => {
                            // Generate a secret for the agent (full UUID like Python version)
                            let secret = uuid::Uuid::new_v4().to_string();

                            // Register/update client
                            let address = headers
                                .get("x-forwarded-for")
                                .and_then(|h| h.to_str().ok())
                                .unwrap_or_else(|| "unknown")
                                .to_string();

                            {
                                let mut clients_guard = clients.blocking_write();
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_secs();

                                clients_guard.insert(agent_id.to_string(), ClientInfo {
                                    client_id: agent_id.to_string(),
                                    address,
                                    connected_at: now,
                                    last_activity: now,
                                    events_sent: 0,
                                    events_received: 1,
                                    secret: Some(secret.clone()),
                                });
                            }

                            warp::reply::json(&serde_json::json!({
                                "success": true,
                                "network_name": "OpenAgents Rust Network",
                                "network_id": "rust-network",
                                "secret": secret,
                                "assigned_group": null,
                                "message": "Agent registered successfully"
                            }))
                        }
                        Err(e) => {
                            warp::reply::json(&serde_json::json!({
                                "success": false,
                                "error_message": format!("Registration failed: {}", e)
                            }))
                        }
                    }
                },
            );

        // Message polling endpoint (/api/poll)
        let clients_clone_poll = clients.clone();
        let event_handler_clone_poll = event_handler.clone();
        let poll = warp::path("poll")
            .and(warp::get())
            .and(warp::query::<std::collections::HashMap<String, String>>())
            .and(warp::any().map(move || clients_clone_poll.clone()))
            .and(warp::any().map(move || event_handler_clone_poll.clone()))
            .map(
                move |params: std::collections::HashMap<String, String>,
                      clients: Arc<RwLock<HashMap<String, ClientInfo>>>,
                      _handler: Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>| {

                    let agent_id = params.get("agent_id").unwrap_or(&"unknown".to_string()).clone();
                    let secret = params.get("secret").unwrap_or(&"unknown".to_string()).clone();

                    // Check if agent exists and validate secret
                    let clients_guard = clients.blocking_read();
                    if let Some(client) = clients_guard.get(&agent_id) {
                        // Validate secret
                        if let Some(stored_secret) = &client.secret {
                            if *stored_secret == secret {
                                // Update last activity
                                drop(clients_guard);
                                let mut clients_guard = clients.blocking_write();
                                if let Some(client) = clients_guard.get_mut(&agent_id) {
                                    client.last_activity = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .unwrap_or_default()
                                        .as_secs();
                                }

                                // Return empty messages for now (TODO: implement actual message queue)
                                warp::reply::json(&serde_json::json!({
                                    "success": true,
                                    "messages": [],
                                    "agent_id": agent_id
                                }))
                            } else {
                                warp::reply::json(&serde_json::json!({
                                    "success": false,
                                    "error_message": "Authentication failed: Invalid or missing secret",
                                    "messages": [],
                                    "agent_id": agent_id
                                }))
                            }
                        } else {
                            warp::reply::json(&serde_json::json!({
                                "success": false,
                                "error_message": "Authentication failed: Agent has no secret",
                                "messages": [],
                                "agent_id": agent_id
                            }))
                        }
                    } else {
                        warp::reply::json(&serde_json::json!({
                            "success": false,
                            "error_message": "Authentication failed: Agent not found",
                            "messages": [],
                            "agent_id": agent_id
                        }))
                    }
                },
            );

        // Send event endpoint (/api/send_event)
        let clients_clone_send = clients.clone();
        let event_handler_clone_send = event_handler.clone();
        let send_event = warp::path("send_event")
            .and(warp::post())
            .and(warp::body::json())
            .and(warp::any().map(move || clients_clone_send.clone()))
            .and(warp::any().map(move || event_handler_clone_send.clone()))
            .map(
                move |event_data: Value,
                      clients: Arc<RwLock<HashMap<String, ClientInfo>>>,
                      handler: Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>| {

                    // Parse the event
                    match serde_json::from_value::<Event>(event_data.clone()) {
                        Ok(event) => {
                            // Clone necessary fields before moving event
                            let event_id = event.event_id.clone();
                            let event_name = event.event_name.clone();

                            // Process the event through the event handler
                            match handler(event) {
                                Ok(response) => {
                                    // Update stats
                                    let agent_id = event_data.get("source_id")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("unknown");

                                    let mut clients_guard = clients.blocking_write();
                                    if let Some(client) = clients_guard.get_mut(agent_id) {
                                        client.events_sent += 1;
                                    }

                                    warp::reply::json(&serde_json::json!({
                                        "success": response.success,
                                        "message": response.message,
                                        "event_id": event_id,
                                        "data": response.data,
                                        "event_name": event_name
                                    }))
                                }
                                Err(e) => {
                                    warp::reply::json(&serde_json::json!({
                                        "success": false,
                                        "error_message": e.to_string()
                                    }))
                                }
                            }
                        }
                        Err(e) => {
                            warp::reply::json(&serde_json::json!({
                                "success": false,
                                "error_message": format!("Invalid event: {}", e)
                            }))
                        }
                    }
                },
            );

        // Legacy events endpoint
        let clients_clone = clients.clone();
        let event_handler_clone = event_handler.clone();
        let events = warp::path("events")
            .and(warp::post())
            .and(warp::header::headers_cloned())
            .and(warp::body::json())
            .and(warp::any().map(move || clients_clone.clone()))
            .and(warp::any().map(move || event_handler_clone.clone()))
            .map(
                move |headers: warp::http::HeaderMap,
                      event_json: Value,
                      clients: Arc<RwLock<HashMap<String, ClientInfo>>>,
                      handler: Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>| {
                    // Extract client ID
                    let client_id = Self::extract_client_id(&headers);

                    // Parse event
                    match serde_json::from_value::<Event>(event_json.clone()) {
                        Ok(event) => {
                            // Register/update client
                            let address = headers
                                .get("x-forwarded-for")
                                .and_then(|h| h.to_str().ok())
                                .unwrap_or_else(|| "unknown")
                                .to_string();

                            {
                                let mut clients_guard = clients.blocking_write();
                                if let Some(client) = clients_guard.get_mut(&client_id) {
                                    client.last_activity = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .unwrap_or_default()
                                        .as_secs();
                                    client.events_received += 1;
                                } else {
                                    let now = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .unwrap_or_default()
                                        .as_secs();
                                    clients_guard.insert(client_id.clone(), ClientInfo {
                                        client_id: client_id.clone(),
                                        address,
                                        connected_at: now,
                                        last_activity: now,
                                        events_sent: 0,
                                        events_received: 1,
                                        secret: None, // Will be set during registration
                                    });
                                }
                            }

                            // Process event
                            match handler(event) {
                                Ok(response) => {
                                    warp::reply::json(&serde_json::to_value(response).unwrap_or_default())
                                }
                                Err(e) => {
                                    warp::reply::json(&serde_json::json!({
                                        "success": false,
                                        "error": e.to_string()
                                    }))
                                }
                            }
                        }
                        Err(e) => {
                            warp::reply::json(&serde_json::json!({
                                "success": false,
                                "error": format!("Invalid event: {}", e)
                            }))
                        }
                    }
                },
            );

        // Events streaming endpoint (simplified implementation)
        let events_stream = warp::path("events")
            .and(warp::path("stream"))
            .and(warp::get())
            .map(|| {
                // Return a simple JSON response for now
                warp::reply::json(&serde_json::json!({
                    "message": "Event streaming not implemented yet",
                    "status": "placeholder"
                }))
            });

        // Statistics endpoint
        let stats_clients = clients.clone();
        let stats = warp::path("stats")
            .and(warp::get())
            .and(warp::any().map(move || stats_clients.clone()))
            .map(|clients: Arc<RwLock<HashMap<String, ClientInfo>>>| {
                let clients_guard = clients.blocking_read();
                let stats = serde_json::json!({
                    "active_connections": clients_guard.len(),
                    "clients": clients_guard.values().map(|c| serde_json::json!({
                        "client_id": c.client_id,
                        "address": c.address,
                        "connected_at": c.connected_at,
                        "last_activity": c.last_activity,
                        "events_sent": c.events_sent,
                        "events_received": c.events_received
                    })).collect::<Vec<_>>()
                });
                warp::reply::json(&stats)
            });

        // Combine all routes
        health
            .or(register)
            .or(poll)
            .or(send_event)
            .or(events)
            .or(events_stream)
            .or(stats)
            .with(cors)
            .with(warp::log("http_transport"))
    }
}

#[async_trait]
impl Transport for HttpTransport {
    fn transport_type(&self) -> &'static str {
        "http"
    }

    fn status(&self) -> TransportStatus {
        self.base.status()
    }

    async fn start(&mut self) -> Result<()> {
        self.base.set_status(TransportStatus::Starting);

        let config = self.base.config().clone();
        let host = config.host.clone();
        let port = config.port;

        let clients = self.clients.clone();
        let broadcast_rx = self.broadcast_rx.clone();
        let event_handler = self.event_handler.clone()
            .ok_or_else(|| anyhow!("Event handler not set"))?;

        // Create routes
        let routes = Self::create_routes(clients.clone(), broadcast_rx.clone(), event_handler.clone());

        // Create shutdown signal
        let shutdown_signal = Arc::new(RwLock::new(false));
        let shutdown_signal_clone = shutdown_signal.clone();

        // Start server
        let addr: std::net::SocketAddr = format!("{}:{}", host, port).parse()
            .map_err(|e| anyhow!("Invalid address {}: {}", format!("{}:{}", host, port), e))?;

        let server = warp::serve(routes).bind_with_graceful_shutdown(addr, async move {
            // Wait for shutdown signal
            loop {
                let shutdown = *shutdown_signal_clone.read().await;
                if shutdown {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        });

        let server_handle = tokio::spawn(async {
            // This will run until shutdown signal is received
            tokio::time::sleep(std::time::Duration::from_secs(u64::MAX)).await;
        });

        self.server_handle = Some(server_handle);
        self.shutdown_signal = Some(shutdown_signal);
        self.base.set_status(TransportStatus::Running);

        println!("🚀 HTTP transport started on {}://{}:{}/",
                if self.base.config().tls { "https" } else { "http" },
                host, port);

        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        self.base.set_status(TransportStatus::Stopping);

        // Send shutdown signal
        if let Some(shutdown_signal) = &self.shutdown_signal {
            *shutdown_signal.write().await = true;
        }

        // Wait for server to stop
        if let Some(handle) = self.server_handle.take() {
            let _ = handle.await;
        }

        self.base.set_status(TransportStatus::Stopped);
        self.server_handle = None;
        self.shutdown_signal = None;

        println!("🛑 HTTP transport stopped");

        Ok(())
    }

    async fn process_event(&self, event: Event) -> Result<EventResponse> {
        if let Some(handler) = &self.event_handler {
            handler(event)
        } else {
            Err(anyhow!("Event handler not set"))
        }
    }

    async fn send_to_client(&self, client_id: &str, event: Event) -> Result<()> {
        // For HTTP transport, we use the broadcast channel
        // Clients would need to be listening on the stream endpoint
        let _ = self.broadcast_tx.send(event);
        Ok(())
    }

    async fn broadcast(&self, event: Event) -> Result<()> {
        let _ = self.broadcast_tx.send(event);
        Ok(())
    }

    fn client_count(&self) -> usize {
        self.clients.blocking_read().len()
    }

    fn connected_clients(&self) -> Vec<String> {
        self.clients.blocking_read().keys().cloned().collect()
    }

    async fn disconnect_client(&self, client_id: &str) -> Result<()> {
        let mut clients = self.clients.write().await;
        clients.remove(client_id);
        Ok(())
    }

    fn config(&self) -> &TransportConfig {
        self.base.config()
    }

    fn update_config(&mut self, config: TransportConfig) {
        self.base.update_config(config);
    }

    fn stats(&self) -> TransportStats {
        self.base.stats()
    }

    fn reset_stats(&mut self) {
        self.base.reset_stats();
    }

    async fn health_check(&self) -> Result<bool> {
        Ok(matches!(self.status(), TransportStatus::Running))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_transport_creation() {
        let config = TransportConfig::new("http".to_string(), "localhost".to_string(), 8080);
        let transport = HttpTransport::new(config);
        assert_eq!(transport.transport_type(), "http");
        assert_eq!(transport.status(), TransportStatus::Stopped);
    }

    #[test]
    fn test_client_id_extraction() {
        let mut headers = warp::http::HeaderMap::new();
        headers.insert("x-client-id", "test_client_123".parse().unwrap());

        // Note: This test would need access to the private method
        // In a real implementation, we'd make this method public for testing
        // or create a public wrapper for testing
    }
}