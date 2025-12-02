    //! gRPC Network Connector
//!
//! Provides gRPC-based network connectivity using tonic.

use async_trait::async_trait;
use anyhow::{Result, anyhow};
use std::collections::HashMap;
use serde_json::Value;
use tokio::sync::{mpsc, Mutex};
use std::sync::Arc;

use super::{NetworkConnector, NetworkConnectorConfig, ConnectorStatus, ConnectorStats};
use crate::models::{Event, EventResponse};

/// gRPC network connector implementation
pub struct GrpcConnector {
    /// Base connector functionality
    base: super::BaseNetworkConnector,
    /// gRPC client channel
    channel: Option<tonic::transport::Channel>,
    /// Event receiver channel
    event_receiver: Option<Arc<Mutex<mpsc::Receiver<Event>>>>,
    /// Event sender channel
    event_sender: Option<mpsc::Sender<Event>>,
    /// gRPC server address
    server_address: String,
}

impl GrpcConnector {
    /// Create a new gRPC connector
    pub fn new(config: NetworkConnectorConfig) -> Result<Self> {
        let base = super::BaseNetworkConnector::new("grpc".to_string(), config.clone());

        let server_address = format!("{}:{}", config.host, config.port);

        Ok(Self {
            base,
            channel: None,
            event_receiver: None,
            event_sender: None,
            server_address,
        })
    }

    /// Get the gRPC channel
    fn get_channel(&self) -> Result<&tonic::transport::Channel> {
        self.channel.as_ref()
            .ok_or_else(|| anyhow!("gRPC channel not initialized - call connect() first"))
    }

    /// Send event via gRPC
    async fn send_event_grpc(&self, event: &Event) -> Result<EventResponse> {
        // This is a simplified implementation
        // In a real implementation, we'd have generated gRPC client code

        // Convert event to protobuf message (simplified)
        let event_json = serde_json::to_value(event)?;
        let event_bytes = serde_json::to_vec(&event_json)?;

        // Create HTTP request to gRPC-Web endpoint (fallback implementation)
        let url = format!("http://{}/events", self.server_address);

        let client = reqwest::Client::new();
        let response = client
            .post(&url)
            .header("Content-Type", "application/json")
            .body(event_bytes)
            .timeout(std::time::Duration::from_secs(self.base.config().timeout))
            .send()
            .await?;

        if response.status().is_success() {
            let response_json: Value = response.json().await?;
            Ok(EventResponse::from_json(response_json)?)
        } else {
            Err(anyhow!("gRPC request failed: {}", response.status()))
        }
    }

    /// Start streaming events from gRPC server
    async fn start_grpc_streaming(&mut self) -> Result<()> {
        let (tx, rx) = mpsc::channel::<Event>(100);
        self.event_sender = Some(tx.clone());
        self.event_receiver = Some(Arc::new(Mutex::new(rx)));

        // This is a simplified implementation using HTTP streaming
        // In a real implementation, we'd use proper gRPC streaming
        let server_address = self.server_address.clone();
        let timeout = self.base.config().timeout;

        tokio::spawn(async move {
            let client = reqwest::Client::new();
            let url = format!("http://{}/events/stream", server_address);

            let mut last_event_id: Option<String> = None;

            loop {
                let request = if let Some(ref id) = last_event_id {
                    client.get(&url).query(&[("since", id)])
                } else {
                    client.get(&url)
                };

                match request
                    .timeout(std::time::Duration::from_secs(timeout))
                    .send()
                    .await
                {
                    Ok(response) => {
                        if response.status().is_success() {
                            match response.json::<Vec<Event>>().await {
                                Ok(events) => {
                                    for event in events {
                                        if let Some(ref id) = event.event_id {
                                            last_event_id = Some(id.clone());
                                        }
                                        let _ = tx.send(event).await;
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Error parsing gRPC events: {}", e);
                                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                                }
                            }
                        } else {
                            eprintln!("gRPC streaming error: {}", response.status());
                            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                        }
                    }
                    Err(e) => {
                        eprintln!("gRPC streaming error: {}", e);
                        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    }
                }

                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        });

        Ok(())
    }
}

#[async_trait]
impl NetworkConnector for GrpcConnector {
    fn connector_type(&self) -> &'static str {
        "grpc"
    }

    fn status(&self) -> ConnectorStatus {
        self.base.status()
    }

    async fn connect(&mut self) -> Result<()> {
        self.base.set_status(ConnectorStatus::Connecting);

        // Create tonic channel
        let endpoint = tonic::transport::Channel::from_shared(self.server_address.clone())?
            .timeout(std::time::Duration::from_secs(self.base.config().timeout));

        // Configure TLS if enabled
        let channel = if self.base.config().tls {
            // For now, just connect without custom TLS config
            // In a real implementation, proper TLS configuration would be needed
            endpoint.connect().await?
        } else {
            endpoint.connect().await?
        };

        // Test connection (simplified - in real implementation we'd call a gRPC health check)
        self.channel = Some(channel);
        self.base.set_status(ConnectorStatus::Connected);
        self.base.update_uptime();

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.base.set_status(ConnectorStatus::Disconnected);
        self.channel = None;
        self.event_sender = None;
        self.event_receiver = None;
        self.base.update_uptime();
        Ok(())
    }

    async fn send_event(&self, event: Event) -> Result<EventResponse> {
        self.send_event_grpc(&event).await
    }

    async fn send_message(&self, message: &[u8]) -> Result<()> {
        // This is a simplified implementation
        // In a real implementation, we'd use proper gRPC message sending
        let url = format!("http://{}/messages", self.server_address);

        let client = reqwest::Client::new();
        let response = client
            .post(&url)
            .body(message.to_vec())
            .header("Content-Type", "application/octet-stream")
            .timeout(std::time::Duration::from_secs(self.base.config().timeout))
            .send()
            .await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(anyhow!("Failed to send gRPC message: {}", response.status()))
        }
    }

    async fn receive_event(&self) -> Result<Event> {
        let mut receiver = self.event_receiver.as_ref()
            .ok_or_else(|| anyhow!("Event receiver not initialized - call start_listening() first"))?
            .lock().await;

        receiver.recv().await
            .ok_or_else(|| anyhow!("Event channel closed"))
    }

    async fn receive_message(&self) -> Result<Vec<u8>> {
        // For gRPC connector, we primarily work with structured events
        // This is a placeholder implementation
        Err(anyhow!("gRPC connector doesn't support raw message receiving in this simplified implementation"))
    }

    async fn start_listening(&mut self) -> Result<()> {
        if !self.is_connected() {
            return Err(anyhow!("Connector not connected"));
        }

        self.start_grpc_streaming().await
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
        self.server_address = format!("{}:{}", self.base.config().host, self.base.config().port);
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
    fn test_grpc_connector_creation() {
        let config = NetworkConnectorConfig::new("localhost".to_string(), 50051);
        let connector = GrpcConnector::new(config);
        assert!(connector.is_ok());

        let connector = connector.unwrap();
        assert_eq!(connector.connector_type(), "grpc");
        assert_eq!(connector.status(), ConnectorStatus::Disconnected);
    }

    #[test]
    fn test_grpc_address_formatting() {
        let config = NetworkConnectorConfig::new("example.com".to_string(), 9090);
        let connector = GrpcConnector::new(config).unwrap();

        assert_eq!(connector.server_address, "example.com:9090");

        let config = NetworkConnectorConfig::new("127.0.0.1".to_string(), 50051);
        let connector = GrpcConnector::new(config).unwrap();

        assert_eq!(connector.server_address, "127.0.0.1:50051");
    }
}