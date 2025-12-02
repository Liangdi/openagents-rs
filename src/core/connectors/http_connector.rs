//! HTTP Network Connector
//!
//! Provides HTTP-based network connectivity using reqwest client.

#[cfg(feature = "http")]
use async_trait::async_trait;
#[cfg(feature = "http")]
use anyhow::{Result, anyhow};
#[cfg(feature = "http")]
use reqwest::{Client, Method, Response};
use std::collections::HashMap;
use serde_json::Value;
#[cfg(feature = "http")]
use tokio::sync::{mpsc, Mutex};
use std::sync::Arc;

#[cfg(feature = "http")]
use super::{NetworkConnector, NetworkConnectorConfig, ConnectorStatus, ConnectorStats};
use crate::models::{Event, EventResponse, ServerEvent};

/// HTTP network connector implementation
#[cfg(feature = "http")]
pub struct HttpConnector {
    /// Base connector functionality
    base: super::BaseNetworkConnector,
    /// HTTP client
    client: Option<Client>,
    /// Agent ID for this connector
    agent_id: String,
    /// Secret returned from server after registration
    secret: Option<String>,
    /// Event receiver channel
    event_receiver: Option<Arc<Mutex<mpsc::Receiver<Event>>>>,
    /// Event sender channel
    event_sender: Option<mpsc::Sender<Event>>,
    /// Base URL for the HTTP endpoint
    base_url: String,
}

impl HttpConnector {
    /// Create a new HTTP connector
    pub fn new(config: NetworkConnectorConfig) -> Result<Self> {
        let base = super::BaseNetworkConnector::new("http".to_string(), config.clone());

        let base_url = format!(
            "{}://{}:{}/api",
            if config.tls { "https" } else { "http" },
            config.host,
            config.port
        );

        Ok(Self {
            base,
            client: None,
            agent_id: config.agent_id.clone(),
            secret: None,
            event_receiver: None,
            event_sender: None,
            base_url,
        })
    }

    /// Get the HTTP client
    fn get_client(&self) -> Result<&Client> {
        self.client.as_ref()
            .ok_or_else(|| anyhow!("HTTP client not initialized - call connect() first"))
    }

    /// Register agent with the server
    async fn register_agent(&mut self) -> Result<()> {
        let client = self.get_client()?;

        let register_data = serde_json::json!({
            "agent_id": self.agent_id,
            "metadata": {
                "transport_type": "http",
                "client_version": "openagents-rs",
            }
        });

        let url = format!("{}/register", self.base_url);
        println!("📝 Registering agent {} with server at {}", self.agent_id, url);

        let response = client
            .post(&url)
            .json(&register_data)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await?;

        if response.status().is_success() {
            let response_data: Value = response.json().await?;

            if let Some(success) = response_data.get("success").and_then(|s| s.as_bool()) {
                if success {
                    // Extract secret from response
                    if let Some(secret) = response_data.get("secret").and_then(|s| s.as_str()) {
                        self.secret = Some(secret.to_string());
                        println!("✅ Agent {} registered successfully", self.agent_id);
                        println!("🔐 Secret assigned: {}", secret);
                        return Ok(());
                    }
                }
            }

            let error_msg = response_data.get("error_message")
                .and_then(|e| e.as_str())
                .unwrap_or("Unknown error");

            Err(anyhow!("Agent registration failed: {}", error_msg))
        } else {
            Err(anyhow!("Agent registration failed: HTTP {}", response.status()))
        }
    }

    /// Send event via HTTP POST
    async fn send_event_http(&self, event: &Event) -> Result<EventResponse> {
        let client = self.get_client()?;

        let url = format!("{}/send_event", self.base_url);

        // Create a mutable copy of the event to add the secret
        let mut event_json = serde_json::to_value(event)?;

        // Add secret to the event if we have one
        if let Some(secret) = &self.secret {
            if let Some(obj) = event_json.as_object_mut() {
                obj.insert("secret".to_string(), serde_json::Value::String(secret.clone()));
            }
        }

        let response = client
            .post(&url)
            .json(&event_json)
            .timeout(std::time::Duration::from_secs(self.base.config().timeout))
            .send()
            .await?;

        if response.status().is_success() {
            let response_json: Value = response.json().await?;
            Ok(EventResponse::from_json(response_json)?)
        } else {
            Err(anyhow!("HTTP request failed: {}", response.status()))
        }
    }

    /// Start polling for events
    async fn start_polling(&mut self) -> Result<()> {
        let (tx, rx) = mpsc::channel::<Event>(100);
        self.event_sender = Some(tx.clone());
        self.event_receiver = Some(Arc::new(Mutex::new(rx)));

        // Check if we have a secret (agent must be registered first)
        let secret = self.secret.clone()
            .ok_or_else(|| anyhow!("Cannot start polling: agent not registered (no secret)"))?;

        // Start polling task
        let base_url = self.base_url.clone();
        let agent_id = self.agent_id.clone();
        let timeout = self.base.config().timeout;
        let client = self.get_client()?.clone();

        tokio::spawn(async move {
            loop {
                // Use the correct polling endpoint with authentication
                let url = format!("{}/poll?agent_id={}&secret={}", base_url, agent_id, secret);

                match client
                    .get(&url)
                    .timeout(std::time::Duration::from_secs(timeout))
                    .send()
                    .await
                {
                    Ok(response) => {
                        if response.status().is_success() {
                            match response.json::<serde_json::Value>().await {
                                Ok(response_data) => {
                                    if let Some(success) = response_data.get("success").and_then(|s| s.as_bool()) {
                                        if success {
                                            // Extract messages from response
                                            if let Some(messages) = response_data.get("messages").and_then(|m| m.as_array()) {
                                                if messages.len() > 0 {
                                                    println!("📨 Received {} messages from server", messages.len());
                                                    for (i, message_data) in messages.iter().enumerate() {
                                                        println!("📬 Message {}: {}", i + 1, serde_json::to_string_pretty(message_data).unwrap_or_default());
                                                        // First try to parse as ServerEvent (server format with extra fields)
                                                        match serde_json::from_value::<ServerEvent>(message_data.clone()) {
                                                            Ok(server_event) => {
                                                                println!("✅ Parsed server event {}: {} from {}", i + 1, server_event.event_name, server_event.source_id);

                                                                // Convert ServerEvent to Event for compatibility
                                                                let event = Event {
                                                                    event_id: server_event.event_id,
                                                                    event_name: server_event.event_name,
                                                                    source_id: server_event.source_id,
                                                                    destination_id: server_event.destination_id,
                                                                    payload: server_event.payload,
                                                                    timestamp: server_event.timestamp,
                                                                    visibility: server_event.visibility,
                                                                    secret: server_event.secret,
                                                                    group: server_event.group,
                                                                    metadata: server_event.metadata,
                                                                };

                                                                println!("✅ Successfully converted ServerEvent to Event");
                                                                // Send event to channel (ignore if receiver is dropped)
                                                                let _ = tx.send(event).await;
                                                            }
                                                            Err(e) => {
                                                                println!("⚠️  ServerEvent parsing failed: {}, trying Event...", e);
                                                                // Fallback: try to parse as regular Event (for backward compatibility)
                                                                match serde_json::from_value::<Event>(message_data.clone()) {
                                                                    Ok(event) => {
                                                                        println!("✅ Parsed event {}: {} from {}", i + 1, event.event_name, event.source_id);
                                                                        // Send event to channel (ignore if receiver is dropped)
                                                                        let _ = tx.send(event).await;
                                                                    }
                                                                    Err(e2) => {
                                                                        println!("❌ Failed to parse message {} as ServerEvent: {}", i + 1, e);
                                                                        println!("❌ Failed to parse message {} as Event: {}", i + 1, e2);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            let error_msg = response_data.get("error_message")
                                                .and_then(|e| e.as_str())
                                                .unwrap_or("Unknown error");
                                            eprintln!("❌ Polling error: {}", error_msg);
                                        }
                                    } else {
                                        eprintln!("❌ Invalid response format from poll endpoint - missing success field");
                                    }
                                }
                                Err(e) => {
                                    eprintln!("❌ Error parsing poll response: {}", e);
                                }
                            }
                        } else {
                            eprintln!("❌ HTTP polling error: {} - URL: {}", response.status(), url);
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ HTTP polling error: {} - URL: {}", e, url);
                    }
                }

                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
        });

        println!("🔄 Started polling for agent {}", self.agent_id);
        Ok(())
    }
}

#[async_trait]
impl NetworkConnector for HttpConnector {
    fn connector_type(&self) -> &'static str {
        "http"
    }

    fn status(&self) -> ConnectorStatus {
        self.base.status()
    }

    async fn connect(&mut self) -> Result<()> {
        self.base.set_status(ConnectorStatus::Connecting);

        // Create HTTP client
        let mut client_builder = Client::builder()
            .timeout(std::time::Duration::from_secs(self.base.config().timeout));

        // Configure TLS if enabled
        if self.base.config().tls {
            // Use default TLS configuration
            client_builder = client_builder.danger_accept_invalid_certs(false);
        }

        let client = client_builder.build()?;

        // Test connection
        let health_url = format!("{}/health", self.base_url);
        let response = client.get(&health_url).send().await?;

        if !response.status().is_success() {
            return Err(anyhow!("Health check failed: {}", response.status()));
        }

        self.client = Some(client);
        self.base.set_status(ConnectorStatus::Connected);
        self.base.update_uptime();

        // Register with the server
        self.register_agent().await?;

        // Start listening for events (this sets up the polling loop)
        self.start_listening().await?;

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.base.set_status(ConnectorStatus::Disconnected);
        self.client = None;
        self.event_sender = None;
        self.event_receiver = None;
        self.base.update_uptime();
        Ok(())
    }

    async fn send_event(&self, event: Event) -> Result<EventResponse> {
        let response = self.send_event_http(&event).await?;

        // Update stats (note: this is a simplified approach)
        // In a real implementation, we'd need mutable access or atomic counters
        Ok(response)
    }

    async fn send_message(&self, message: &[u8]) -> Result<()> {
        let client = self.get_client()?;

        let url = format!("{}/messages", self.base_url);
        let response = client
            .post(&url)
            .body(message.to_vec())
            .timeout(std::time::Duration::from_secs(self.base.config().timeout))
            .send()
            .await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(anyhow!("Failed to send message: {}", response.status()))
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
        // For HTTP connector, we receive events, not raw messages
        // This is a placeholder implementation
        Err(anyhow!("HTTP connector doesn't support raw message receiving"))
    }

    async fn start_listening(&mut self) -> Result<()> {
        if !self.is_connected() {
            return Err(anyhow!("Connector not connected"));
        }

        self.start_polling().await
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

        // Update base URL
        let new_base_url = format!(
            "{}://{}:{}/api",
            if self.base.config().tls { "https" } else { "http" },
            self.base.config().host,
            self.base.config().port
        );
        self.base_url = new_base_url;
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
    fn test_http_connector_creation() {
        let config = NetworkConnectorConfig::new("localhost".to_string(), 8080);
        let connector = HttpConnector::new(config);
        assert!(connector.is_ok());

        let connector = connector.unwrap();
        assert_eq!(connector.connector_type(), "http");
        assert_eq!(connector.status(), ConnectorStatus::Disconnected);
    }

    #[test]
    fn test_base_url_generation() {
        let config = NetworkConnectorConfig::new("example.com".to_string(), 443)
            .tls(true);
        let connector = HttpConnector::new(config).unwrap();

        // Access base_url through internal structure
        // In a real test, we'd need a getter method
        // This is just to illustrate the concept
        assert_eq!(connector.base_url, "https://example.com:443");
    }
}