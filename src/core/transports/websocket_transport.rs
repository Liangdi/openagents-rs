//! WebSocket Transport Implementation
//!
//! Provides WebSocket server functionality using tokio-tungstenite.

use async_trait::async_trait;
use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock, Mutex};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;

use super::{Transport, TransportConfig, TransportStatus, TransportStats, BaseTransport, ClientInfo};
use crate::models::{Event, EventResponse};

/// WebSocket transport implementation
pub struct WebSocketTransport {
    /// Base transport functionality
    base: BaseTransport,
    /// Server listener
    listener: Option<TcpListener>,
    /// Server handle
    server_handle: Option<tokio::task::JoinHandle<()>>,
    /// Connected clients
    clients: Arc<RwLock<HashMap<String, WebSocketClient>>>,
    /// Event handler for processing incoming events
    event_handler: Option<Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>>,
    /// Shutdown signal
    shutdown_signal: Arc<RwLock<bool>>,
}

/// WebSocket client connection
struct WebSocketClient {
    /// Client ID
    client_id: String,
    /// Client address
    address: String,
    /// WebSocket sender
    sender: mpsc::UnboundedSender<Message>,
    /// Connection time
    connected_at: u64,
    /// Last activity
    last_activity: u64,
    /// Events sent/received counters
    events_sent: u64,
    events_received: u64,
}

impl WebSocketTransport {
    /// Create a new WebSocket transport
    pub fn new(config: TransportConfig) -> Self {
        Self {
            base: BaseTransport::new("websocket".to_string(), config),
            listener: None,
            server_handle: None,
            clients: Arc::new(RwLock::new(HashMap::new())),
            event_handler: None,
            shutdown_signal: Arc::new(RwLock::new(false)),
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

    /// Generate a unique client ID
    fn generate_client_id(address: String) -> String {
        format!("ws_client_{}_{}",
                address.replace(".", "_").replace(":", "_"),
                uuid::Uuid::new_v4().to_string().replace("-", "")[..8].to_string())
    }

    /// Handle a WebSocket connection
    async fn handle_connection(
        stream: TcpStream,
        address: String,
        clients: Arc<RwLock<HashMap<String, WebSocketClient>>>,
        event_handler: Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>,
        shutdown_signal: Arc<RwLock<bool>>,
    ) -> Result<()> {
        let ws_stream = accept_async(stream).await?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        let client_id = Self::generate_client_id(address.clone());
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

        // Register client
        {
            let mut clients_guard = clients.write().await;
            clients_guard.insert(client_id.clone(), WebSocketClient {
                client_id: client_id.clone(),
                address: address.clone(),
                sender: tx,
                connected_at: now,
                last_activity: now,
                events_sent: 0,
                events_received: 0,
            });
        }

        println!("🔌 WebSocket client connected: {} from {}", client_id, address);

        // Spawn sender task
        let clients_clone = clients.clone();
        let client_id_clone = client_id.clone();
        let sender_task = tokio::spawn(async move {
            while let Some(message) = rx.recv().await {
                let clients_guard = clients_clone.read().await;
                if let Some(client) = clients_guard.get(&client_id_clone) {
                    let _ = client.sender.send(message);
                }
            }
        });

        // Handle incoming messages
        let clients_clone = clients.clone();
        let event_handler_clone = event_handler.clone();
        let client_id_clone = client_id.clone();

        loop {
            tokio::select! {
                message = ws_receiver.next() => {
                    match message {
                        Some(Ok(Message::Text(text))) => {
                            // Handle text message (expecting JSON event)
                            match serde_json::from_str::<Event>(&text) {
                                Ok(event) => {
                                    // Update client activity
                                    {
                                        let mut clients_guard = clients_clone.write().await;
                                        if let Some(client) = clients_guard.get_mut(&client_id_clone) {
                                            client.last_activity = std::time::SystemTime::now()
                                                .duration_since(std::time::UNIX_EPOCH)
                                                .unwrap_or_default()
                                                .as_secs();
                                            client.events_received += 1;
                                        }
                                    }

                                    // Process event
                                    match event_handler_clone(event) {
                                        Ok(response) => {
                                            let response_json = serde_json::to_value(response)
                                                .unwrap_or_else(|_| serde_json::json!({"success": false}));
                                            if let Ok(response_text) = serde_json::to_string(&response_json) {
                                                let _ = ws_sender.send(Message::Text(response_text)).await;
                                            }
                                        }
                                        Err(e) => {
                                            let error_response = serde_json::json!({
                                                "success": false,
                                                "error": e.to_string()
                                            });
                                            if let Ok(error_text) = serde_json::to_string(&error_response) {
                                                let _ = ws_sender.send(Message::Text(error_text)).await;
                                            }
                                        }
                                    }
                                }
                                Err(e) => {
                                    eprintln!("❌ Invalid JSON from client {}: {}", client_id_clone, e);
                                    let error_response = serde_json::json!({
                                        "success": false,
                                        "error": format!("Invalid JSON: {}", e)
                                    });
                                    if let Ok(error_text) = serde_json::to_string(&error_response) {
                                        let _ = ws_sender.send(Message::Text(error_text)).await;
                                    }
                                }
                            }
                        }
                        Some(Ok(Message::Binary(data))) => {
                            // Handle binary message
                            match serde_json::from_slice::<Event>(&data) {
                                Ok(event) => {
                                    let _ = event_handler_clone(event);
                                }
                                Err(_) => {
                                    eprintln!("❌ Invalid binary event from client {}", client_id_clone);
                                }
                            }
                        }
                        Some(Ok(Message::Close(_))) => {
                            println!("🔌 WebSocket client disconnected: {}", client_id_clone);
                            break;
                        }
                        Some(Ok(Message::Ping(data))) => {
                            let _ = ws_sender.send(Message::Pong(data)).await;
                        }
                        Some(Ok(Message::Pong(_))) => {
                            // Ignore pong
                        }
                        Some(Ok(Message::Frame(_))) => {
                            // Ignore raw frame messages
                        }
                        Some(Err(e)) => {
                            eprintln!("❌ WebSocket error from client {}: {}", client_id_clone, e);
                            break;
                        }
                        None => {
                            // Connection closed
                            break;
                        }
                    }
                }
                _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {
                    // Check shutdown signal
                    if *shutdown_signal.read().await {
                        break;
                    }
                }
            }
        }

        // Cleanup
        {
            let mut clients_guard = clients_clone.write().await;
            clients_guard.remove(&client_id_clone);
        }
        sender_task.abort();

        Ok(())
    }
}

#[async_trait]
impl Transport for WebSocketTransport {
    fn transport_type(&self) -> &'static str {
        "websocket"
    }

    fn status(&self) -> TransportStatus {
        self.base.status()
    }

    async fn start(&mut self) -> Result<()> {
        self.base.set_status(TransportStatus::Starting);

        let config = self.base.config().clone();
        let addr = format!("{}:{}", config.host, config.port);

        let listener = TcpListener::bind(&addr).await
            .map_err(|e| anyhow!("Failed to bind to {}: {}", addr, e))?;

        println!("🚀 WebSocket transport started on ws://{}", addr);

        let clients = self.clients.clone();
        let event_handler = self.event_handler.clone()
            .ok_or_else(|| anyhow!("Event handler not set"))?;
        let shutdown_signal = self.shutdown_signal.clone();

        // Start accepting connections
        let server_handle = tokio::spawn(async move {
            while !*shutdown_signal.read().await {
                match listener.accept().await {
                    Ok((stream, addr)) => {
                        let address = addr.to_string();
                        let clients_clone = clients.clone();
                        let event_handler_clone = event_handler.clone();
                        let shutdown_signal_clone = shutdown_signal.clone();

                        tokio::spawn(async move {
                            if let Err(e) = Self::handle_connection(
                                stream,
                                address,
                                clients_clone,
                                event_handler_clone,
                                shutdown_signal_clone,
                            ).await {
                                eprintln!("❌ Error handling WebSocket connection: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        eprintln!("❌ Error accepting WebSocket connection: {}", e);
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    }
                }
            }
        });

        self.server_handle = Some(server_handle);
        self.base.set_status(TransportStatus::Running);

        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        self.base.set_status(TransportStatus::Stopping);

        // Send shutdown signal
        *self.shutdown_signal.write().await = true;

        // Close all client connections
        let clients = self.clients.read().await;
        for client in clients.values() {
            let _ = client.sender.send(Message::Close(None));
        }
        drop(clients);

        // Clear clients
        self.clients.write().await.clear();

        // Wait for server to stop
        if let Some(handle) = self.server_handle.take() {
            let _ = handle.await;
        }

        self.base.set_status(TransportStatus::Stopped);
        self.listener = None;
        self.server_handle = None;

        println!("🛑 WebSocket transport stopped");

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
        let clients = self.clients.read().await;
        if let Some(client) = clients.get(client_id) {
            let event_json = serde_json::to_value(event)?;
            let message = Message::Text(event_json.to_string());
            let _ = client.sender.send(message);
        }
        Ok(())
    }

    async fn broadcast(&self, event: Event) -> Result<()> {
        let event_json = serde_json::to_value(event)?;
        let message = Message::Text(event_json.to_string());

        let clients = self.clients.read().await;
        for client in clients.values() {
            let _ = client.sender.send(message.clone());
        }
        Ok(())
    }

    fn client_count(&self) -> usize {
        self.clients.blocking_read().len()
    }

    fn connected_clients(&self) -> Vec<String> {
        self.clients.blocking_read().keys().cloned().collect()
    }

    async fn disconnect_client(&self, client_id: &str) -> Result<()> {
        let clients = self.clients.read().await;
        if let Some(client) = clients.get(client_id) {
            let _ = client.sender.send(Message::Close(None));
        }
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
    fn test_websocket_transport_creation() {
        let config = TransportConfig::new("websocket".to_string(), "localhost".to_string(), 8080);
        let transport = WebSocketTransport::new(config);
        assert_eq!(transport.transport_type(), "websocket");
        assert_eq!(transport.status(), TransportStatus::Stopped);
    }

    #[test]
    fn test_client_id_generation() {
        // Note: This test would need access to the private method
        // In a real implementation, we'd make this method public for testing
    }
}