//! Agent Client Implementation
//!
//! This module provides the AgentClient that can connect to an existing
//! OpenAgents network server as a client.

use std::collections::HashMap;
use std::sync::Arc;
use anyhow::{Result, anyhow};
use tokio::sync::{RwLock, Mutex};
use serde_json::Value;
use reqwest;

use crate::models::{Event, EventResponse};
use crate::core::connectors::{NetworkConnector, HttpConnector};

#[cfg(feature = "grpc")]
use crate::core::connectors::GrpcConnector;

/// Detected network profile from health check
#[derive(Debug, Clone)]
pub struct DetectedNetworkProfile {
    pub network_name: String,
    pub network_id: String,
    pub recommended_transport: String,
    pub transports: Vec<TransportInfo>,
}

/// Transport information
#[derive(Debug, Clone)]
pub struct TransportInfo {
    pub transport_type: String,
    pub host: String,
    pub port: u16,
}

/// Agent Client for connecting to OpenAgents network servers
pub struct AgentClient {
    /// Agent ID
    agent_id: String,

    /// Network connector for communication
    connector: Option<Arc<dyn NetworkConnector + Send + Sync>>,

    /// Event handlers
    event_handlers: Arc<RwLock<Vec<Box<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>>>>,

    /// Connection state
    is_connected: Arc<RwLock<bool>>,

    /// Server information
    server_host: Arc<RwLock<String>>,
    server_port: Arc<RwLock<u16>>,

    /// Event history
    event_history: Arc<RwLock<Vec<Event>>>,
}

impl AgentClient {
    /// Create a new agent client
    pub fn new(agent_id: String) -> Self {
        Self {
            agent_id,
            connector: None,
            event_handlers: Arc::new(RwLock::new(Vec::new())),
            is_connected: Arc::new(RwLock::new(false)),
            server_host: Arc::new(RwLock::new("127.0.0.1".to_string())),
            server_port: Arc::new(RwLock::new(8700)),
            event_history: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Detect network profile by calling health check endpoint
    pub async fn detect_network_profile(&self, host: &str, port: u16) -> Result<DetectedNetworkProfile> {
        let health_url = format!("http://{}:{}/api/health", host, port);
        tracing::debug!("Attempting HTTP health check on {}", health_url);

        let client = reqwest::Client::new();
        let response = client
            .get(&health_url)
            .timeout(std::time::Duration::from_secs(5))
            .send()
            .await?;

        if response.status() == 200 {
            let health_data: serde_json::Value = response.json().await?;
            tracing::info!("✅ Successfully retrieved health check from {}", health_url);

            // Extract data if wrapped
            let health_data = if let Some(data) = health_data.get("data") {
                data.clone()
            } else {
                health_data
            };

            // Create network profile from health data
            let network_name = health_data.get("network_name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            let network_id = health_data.get("network_id")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            let recommended_transport = health_data.get("recommended_transport")
                .and_then(|v| v.as_str())
                .unwrap_or("http")
                .to_string();

            // Extract transports
            let transports = if let Some(transports_array) = health_data.get("transports") {
                if let Some(transports_vec) = transports_array.as_array() {
                    transports_vec.iter().filter_map(|t| {
                        let transport_type = t.get("type").and_then(|v| v.as_str());
                        let transport_port = t.get("config")
                            .and_then(|config| config.get("port"))
                            .and_then(|v| v.as_u64());

                        if let Some(transport_type) = transport_type {
                            Some(TransportInfo {
                                transport_type: transport_type.to_string(),
                                host: host.to_string(),
                                port: if let Some(port) = transport_port {
                                    port as u16
                                } else {
                                    // Default to original port if not specified in config
                                    port
                                },
                            })
                        } else {
                            None
                        }
                    }).collect()
                } else {
                    Vec::new()
                }
            } else {
                // Default to HTTP transport
                vec![TransportInfo {
                    transport_type: "http".to_string(),
                    host: host.to_string(),
                    port,
                }]
            };

            Ok(DetectedNetworkProfile {
                network_name,
                network_id,
                recommended_transport,
                transports,
            })
        } else {
            Err(anyhow!("Health check failed with status: {}", response.status()))
        }
    }

    /// Connect to an OpenAgents network server with proper discovery
    pub async fn connect(
        &mut self,
        host: &str,
        port: u16,
        transport_type: Option<&str>,
    ) -> Result<()> {
        tracing::info!("AgentClient {} connecting to {}:{} using {}",
            self.agent_id, host, port,
            transport_type.unwrap_or("auto-discover"));

        // First detect the network profile
        let profile = self.detect_network_profile(host, port).await?;

        tracing::info!("Detected network: {} ({})", profile.network_name, profile.network_id);
        tracing::info!("Recommended transport: {}", profile.recommended_transport);

        // Select transport
        let selected_transport = if let Some(transport_type) = transport_type {
            profile.transports.iter()
                .find(|t| t.transport_type == transport_type)
                .ok_or_else(|| anyhow!("Transport type '{}' not available", transport_type))?
        } else {
            profile.transports.first()
                .ok_or_else(|| anyhow!("No transports available"))?
        };

        tracing::info!("Selected transport: {} at {}:{}",
            selected_transport.transport_type, selected_transport.host, selected_transport.port);

        // Update server info
        {
            let mut server_host = self.server_host.write().await;
            *server_host = selected_transport.host.clone();
        }
        {
            let mut server_port = self.server_port.write().await;
            *server_port = selected_transport.port;
        }

        // Create network connector based on transport type
        let connector_config = crate::core::connectors::NetworkConnectorConfig {
            host: selected_transport.host.clone(),
            port: selected_transport.port,
            agent_id: self.agent_id.clone(),
            ..Default::default()
        };

        let connector: Arc<dyn NetworkConnector + Send + Sync> = match selected_transport.transport_type.as_str() {
            "grpc" => {
                #[cfg(feature = "grpc")]
                {
                    let mut grpc_connector = crate::core::connectors::GrpcConnector::new(connector_config)?;
                    grpc_connector.connect().await?;
                    Arc::new(grpc_connector)
                }
                #[cfg(not(feature = "grpc"))]
                {
                    return Err(anyhow!("gRPC feature not enabled. Compile with --features grpc"));
                }
            }
            "http" | _ => {
                let mut http_connector = HttpConnector::new(connector_config)?;
                http_connector.connect().await?;
                Arc::new(http_connector)
            }
        };

        // Store the connector
        self.connector = Some(connector);

        // Update connection state
        {
            let mut is_connected = self.is_connected.write().await;
            *is_connected = true;
        }

        tracing::info!("AgentClient {} connected successfully", self.agent_id);
        Ok(())
    }

    /// Disconnect from the server
    pub async fn disconnect(&mut self) -> Result<()> {
        tracing::info!("AgentClient {} disconnecting", self.agent_id);

        // Note: Currently NetworkConnector trait doesn't have a shutdown method
        // This will be implemented later
        self.connector = None;

        // Update connection state
        {
            let mut is_connected = self.is_connected.write().await;
            *is_connected = false;
        }

        tracing::info!("AgentClient {} disconnected", self.agent_id);
        Ok(())
    }

    /// Send an event to the server
    pub async fn send_event(&self, event: Event) -> Result<EventResponse> {
        if !self.is_connected().await {
            return Err(anyhow!("Not connected to server"));
        }

        if let Some(connector) = &self.connector {
            // Store event in history
            {
                let mut history = self.event_history.write().await;
                history.push(event.clone());
                // Keep only last 100 events
                if history.len() > 100 {
                    history.remove(0);
                }
            }

            // Send event
            connector.send_event(event).await
        } else {
            Err(anyhow!("No connector available"))
        }
    }

    /// Send a message to a channel
    pub async fn send_channel_message(
        &self,
        channel: &str,
        message: &str,
        metadata: Option<HashMap<String, Value>>,
    ) -> Result<EventResponse> {
        let event = Event::new("channel.post".to_string(), self.agent_id.clone())
            .add_payload("channel".to_string(), serde_json::json!(channel))
            .add_payload("message".to_string(), serde_json::json!({
                "text": message,
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "metadata": metadata.unwrap_or_default()
            }));

        self.send_event(event).await
    }

    /// Send a reply message
    pub async fn send_reply(
        &self,
        reply_to: &str,
        message: &str,
        channel: Option<&str>,
    ) -> Result<EventResponse> {
        let mut event = Event::new("channel.reply".to_string(), self.agent_id.clone())
            .add_payload("reply_to".to_string(), serde_json::json!(reply_to))
            .add_payload("message".to_string(), serde_json::json!({
                "text": message,
                "timestamp": chrono::Utc::now().to_rfc3339()
            }));

        if let Some(ch) = channel {
            event = event.add_payload("channel".to_string(), serde_json::json!(ch));
        }

        self.send_event(event).await
    }

    /// Register an event handler
    pub async fn register_event_handler<F>(&self, handler: F)
    where
        F: Fn(Event) -> Result<EventResponse> + Send + Sync + 'static,
    {
        let mut handlers = self.event_handlers.write().await;
        handlers.push(Box::new(handler));
    }

    /// Receive an event from the server (polling based)
    pub async fn receive_event(&self) -> Result<Option<Event>> {
        if let Some(connector) = &self.connector {
            // Try to receive an event from the connector
            match connector.receive_event().await {
                Ok(event) => {
                    // Store event in history
                    let mut history = self.event_history.write().await;
                    history.push(event.clone());

                    // Keep only last 1000 events
                    if history.len() > 1000 {
                        history.remove(0);
                    }

                    Ok(Some(event))
                }
                Err(e) => {
                    // Check if this is a "no event available" error vs actual error
                    if e.to_string().contains("no event") || e.to_string().contains("timeout") {
                        Ok(None)
                    } else {
                        Err(anyhow!("Failed to receive event: {}", e))
                    }
                }
            }
        } else {
            Ok(None)
        }
    }

    /// Process received event
    async fn process_event(&self, event: Event) -> Result<EventResponse> {
        tracing::info!("📥 RECEIVED EVENT: {} | Source: {} | Target: {}",
            event.event_name, event.source_id,
            event.destination_id.as_ref().unwrap_or(&"None".to_string()));

        let handlers = self.event_handlers.read().await;

        for handler in handlers.iter() {
            if let Ok(response) = handler(event.clone()) {
                return Ok(response);
            }
        }

        // Default response if no handler processed the event
        Ok(EventResponse::success(format!("Event {} processed", event.event_name)))
    }

    /// Register agent with the server
    pub async fn register_agent(&self) -> Result<EventResponse> {
        let register_event = Event::new("system.agent.register".to_string(), self.agent_id.clone())
            .add_payload("agent_id".to_string(), serde_json::json!(self.agent_id))
            .add_payload("capabilities".to_string(), serde_json::json!(["messaging"]));

        if let Some(connector) = &self.connector {
            connector.send_event(register_event).await
        } else {
            Err(anyhow!("No connector available"))
        }
    }

    /// Subscribe to events
    pub async fn subscribe_events(&self, event_patterns: Vec<String>) -> Result<EventResponse> {
        let subscribe_event = Event::new("system.event.subscribe".to_string(), self.agent_id.clone())
            .add_payload("event_patterns".to_string(), serde_json::json!(event_patterns));

        if let Some(connector) = &self.connector {
            connector.send_event(subscribe_event).await
        } else {
            Err(anyhow!("No connector available"))
        }
    }

    /// Start message polling loop
    pub async fn start_message_polling(&self) -> Result<()> {
        tracing::info!("🔧 Starting message polling for agent {}", self.agent_id);

        let connector = self.connector.clone();
        let agent_id = self.agent_id.clone();

        tokio::spawn(async move {
            let mut poll_count = 0;
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                poll_count += 1;

                if let Some(ref conn) = connector {
                    // Here we would implement actual message polling
                    // For now, we simulate it by checking connection status
                    tracing::debug!("🔧 Polling attempt #{} for agent {}", poll_count, agent_id);
                } else {
                    tracing::info!("🔧 Stopping polling for agent {} - connector not available", agent_id);
                    break;
                }
            }
        });

        Ok(())
    }

    /// Check if connected to server
    pub async fn is_connected(&self) -> bool {
        *self.is_connected.read().await
    }

    /// Get agent ID
    pub fn agent_id(&self) -> &str {
        &self.agent_id
    }

    /// Get server host
    pub async fn server_host(&self) -> String {
        self.server_host.read().await.clone()
    }

    /// Get server port
    pub async fn server_port(&self) -> u16 {
        *self.server_port.read().await
    }

    /// Get event history
    pub async fn get_event_history(&self) -> Vec<Event> {
        self.event_history.read().await.clone()
    }

    /// Get workspace interface (for compatibility)
    pub fn workspace(&self) -> ClientWorkspace {
        ClientWorkspace {
            agent_id: self.agent_id.clone(),
            client: self as *const AgentClient as *mut AgentClient,
        }
    }
}

/// Workspace interface for AgentClient (simulates Python workspace)
pub struct ClientWorkspace {
    agent_id: String,
    client: *mut AgentClient,
}

impl ClientWorkspace {
    /// Get a channel reference
    pub fn channel(&self, channel_name: &str) -> ClientChannel {
        ClientChannel {
            channel_name: channel_name.to_string(),
            agent_id: self.agent_id.clone(),
            client: self.client,
        }
    }
}

/// Channel interface for AgentClient
pub struct ClientChannel {
    channel_name: String,
    agent_id: String,
    client: *mut AgentClient,
}

impl ClientChannel {
    /// Send a message to the channel
    pub async fn send_message(&self, message: &str) -> anyhow::Result<()> {
        // Safety: This is a hack to make the API work for now
        // In a proper implementation, we'd use proper async-safe references
        let client = unsafe { &*self.client };

        client.send_channel_message(&self.channel_name, message, None).await?;
        Ok(())
    }

    /// Send a reply message
    pub async fn send_reply(&self, reply_to: &str, message: &str) -> anyhow::Result<()> {
        let client = unsafe { &*self.client };

        client.send_reply(reply_to, message, Some(&self.channel_name)).await?;
        Ok(())
    }
}