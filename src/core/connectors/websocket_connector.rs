//! WebSocket Network Connector
//!
//! Provides WebSocket-based network connectivity using tokio-tungstenite.

use async_trait::async_trait;
use anyhow::{Result, anyhow};
use tokio_tungstenite::{connect_async, tungstenite::Message, WebSocketStream};
use tokio::net::TcpStream;
// TLS connector is now handled internally by connect_async
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use serde_json::Value;
use tokio::sync::{mpsc, Mutex};
use std::sync::Arc;
use url::Url;

use super::{NetworkConnector, NetworkConnectorConfig, ConnectorStatus, ConnectorStats};
use crate::models::{Event, EventResponse};

/// WebSocket network connector implementation
pub struct WebSocketConnector {
    /// Base connector functionality
    base: super::BaseNetworkConnector,
    /// WebSocket stream
    websocket: Option<Arc<Mutex<WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>>>>,
    /// Event receiver channel
    event_receiver: Option<Arc<Mutex<mpsc::Receiver<Event>>>>,
    /// Event sender channel
    event_sender: Option<mpsc::Sender<Event>>,
    /// WebSocket URL
    websocket_url: String,
}

impl WebSocketConnector {
    /// Create a new WebSocket connector
    pub fn new(config: NetworkConnectorConfig) -> Result<Self> {
        let base = super::BaseNetworkConnector::new("websocket".to_string(), config.clone());

        let scheme = if config.tls { "wss" } else { "ws" };
        let websocket_url = format!("{}://{}:{}/ws", scheme, config.host, config.port);

        Ok(Self {
            base,
            websocket: None,
            event_receiver: None,
            event_sender: None,
            websocket_url,
        })
    }

    /// Get the WebSocket stream
    async fn get_websocket(&self) -> Result<Arc<Mutex<WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>>>> {
        self.websocket.as_ref()
            .cloned()
            .ok_or_else(|| anyhow!("WebSocket not connected - call connect() first"))
    }

    /// Send event via WebSocket
    async fn send_event_websocket(&self, event: &Event) -> Result<EventResponse> {
        let websocket = self.get_websocket().await?;
        let event_json = serde_json::to_value(event)?;
        let message = Message::Text(event_json.to_string());

        let mut ws = websocket.lock().await;
        ws.send(message).await?;

        // Wait for response (simplified - in reality we'd need correlation)
        if let Some(response_msg) = ws.next().await {
            match response_msg {
                Ok(Message::Text(text)) => {
                    let response_value: Value = serde_json::from_str(&text)?;
                    Ok(EventResponse::from_json(response_value)?)
                }
                Ok(Message::Binary(data)) => {
                    let response_value: Value = serde_json::from_slice(&data)?;
                    Ok(EventResponse::from_json(response_value)?)
                }
                Ok(_) => Err(anyhow!("Unexpected message type received")),
                Err(e) => Err(anyhow!("WebSocket error: {}", e)),
            }
        } else {
            Err(anyhow!("WebSocket closed before response received"))
        }
    }

    /// Start listening for incoming events
    async fn start_listening_task(&mut self) -> Result<()> {
        let (tx, rx) = mpsc::channel::<Event>(100);
        self.event_sender = Some(tx.clone());
        self.event_receiver = Some(Arc::new(Mutex::new(rx)));

        let websocket = self.get_websocket().await?.clone();

        tokio::spawn(async move {
            let mut ws = websocket.lock().await;

            while let Some(message) = ws.next().await {
                match message {
                    Ok(Message::Text(text)) => {
                        match serde_json::from_str::<Event>(&text) {
                            Ok(event) => {
                                // Send event to channel (ignore if receiver is dropped)
                                let _ = tx.send(event).await;
                            }
                            Err(e) => {
                                eprintln!("Error parsing event: {}", e);
                            }
                        }
                    }
                    Ok(Message::Binary(data)) => {
                        match serde_json::from_slice::<Event>(&data) {
                            Ok(event) => {
                                let _ = tx.send(event).await;
                            }
                            Err(e) => {
                                eprintln!("Error parsing event from binary data: {}", e);
                            }
                        }
                    }
                    Ok(Message::Close(_)) => {
                        eprintln!("WebSocket connection closed");
                        break;
                    }
                    Ok(Message::Ping(data)) => {
                        // Respond to ping with pong
                        let _ = ws.send(Message::Pong(data)).await;
                    }
                    Ok(Message::Pong(_)) => {
                        // Ignore pong messages
                    }
                    Ok(Message::Frame(_)) => {
                        // Ignore raw frame messages
                    }
                    Err(e) => {
                        eprintln!("WebSocket error: {}", e);
                        break;
                    }
                }
            }
        });

        Ok(())
    }
}

#[async_trait]
impl NetworkConnector for WebSocketConnector {
    fn connector_type(&self) -> &'static str {
        "websocket"
    }

    fn status(&self) -> ConnectorStatus {
        self.base.status()
    }

    async fn connect(&mut self) -> Result<()> {
        self.base.set_status(ConnectorStatus::Connecting);

        let url = Url::parse(&self.websocket_url)?;

        let (ws_stream, _) = connect_async(url).await?;

        self.websocket = Some(Arc::new(Mutex::new(ws_stream)));
        self.base.set_status(ConnectorStatus::Connected);
        self.base.update_uptime();

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.base.set_status(ConnectorStatus::Disconnected);

        if let Some(websocket) = &self.websocket {
            let mut ws = websocket.lock().await;
            let _ = ws.close(None).await;
        }

        self.websocket = None;
        self.event_sender = None;
        self.event_receiver = None;
        self.base.update_uptime();
        Ok(())
    }

    async fn send_event(&self, event: Event) -> Result<EventResponse> {
        self.send_event_websocket(&event).await
    }

    async fn send_message(&self, message: &[u8]) -> Result<()> {
        let websocket = self.get_websocket().await?;
        let msg = Message::Binary(message.to_vec());

        let mut ws = websocket.lock().await;
        ws.send(msg).await?;
        Ok(())
    }

    async fn receive_event(&self) -> Result<Event> {
        let mut receiver = self.event_receiver.as_ref()
            .ok_or_else(|| anyhow!("Event receiver not initialized - call start_listening() first"))?
            .lock().await;

        receiver.recv().await
            .ok_or_else(|| anyhow!("Event channel closed"))
    }

    async fn receive_message(&self) -> Result<Vec<u8>> {
        let websocket = self.get_websocket().await?;
        let mut ws = websocket.lock().await;

        match ws.next().await {
            Some(Ok(Message::Binary(data))) => Ok(data),
            Some(Ok(Message::Text(text))) => Ok(text.into_bytes()),
            Some(Ok(_)) => Err(anyhow!("Received non-binary message")),
            Some(Err(e)) => Err(anyhow!("WebSocket error: {}", e)),
            None => Err(anyhow!("WebSocket closed")),
        }
    }

    async fn start_listening(&mut self) -> Result<()> {
        if !self.is_connected() {
            return Err(anyhow!("Connector not connected"));
        }

        self.start_listening_task().await
    }

    async fn stop_listening(&mut self) -> Result<()> {
        self.event_sender = None;
        self.event_receiver = None;
        Ok(())
    }

    fn config(&self) -> &NetworkConnectorConfig {
        self.base.config()
    }

    fn update_config(&mut self, config: NetworkConnectorConfig) {
        self.base.update_config(config);

        // Update WebSocket URL
        let scheme = if self.base.config().tls { "wss" } else { "ws" };
        self.websocket_url = format!(
            "{}://{}:{}/ws",
            scheme,
            self.base.config().host,
            self.base.config().port
        );
    }

    fn stats(&self) -> ConnectorStats {
        self.base.stats()
    }

    fn reset_stats(&mut self) {
        self.base.reset_stats();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_websocket_connector_creation() {
        let config = NetworkConnectorConfig::new("localhost".to_string(), 8080);
        let connector = WebSocketConnector::new(config);
        assert!(connector.is_ok());

        let connector = connector.unwrap();
        assert_eq!(connector.connector_type(), "websocket");
        assert_eq!(connector.status(), ConnectorStatus::Disconnected);
    }

    #[test]
    fn test_websocket_url_generation() {
        let config = NetworkConnectorConfig::new("example.com".to_string(), 8080)
            .tls(true);
        let connector = WebSocketConnector::new(config).unwrap();

        assert_eq!(connector.websocket_url, "wss://example.com:8080/ws");

        let config = NetworkConnectorConfig::new("localhost".to_string(), 9000);
        let connector = WebSocketConnector::new(config).unwrap();

        assert_eq!(connector.websocket_url, "ws://localhost:9000/ws");
    }
}