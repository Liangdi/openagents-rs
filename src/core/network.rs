//! Agent network implementation for OpenAgents

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::RwLock;
use tracing::{info, warn, error, debug};
use uuid::Uuid;

use crate::models::{
    NetworkConfig, NetworkMode, TransportType,
    Event, EventResponse, AgentMetadata,
    event::system_events,
};
use crate::core::{
    event_gateway::EventGateway,
    agent_identity::AgentIdentityManager,
    secret_manager::SecretManager,
    topology::{create_topology, Topology, TopologyImpl},
    workspace_manager::WorkspaceManager,
};
use crate::models::transport::{AgentConnection};
use crate::core::transports::{Transport, TransportConfig};

/// Agent network implementation using transport and topology abstractions
#[derive(Clone)]
pub struct AgentNetwork {
    /// Network configuration
    config: Arc<NetworkConfig>,

    /// Network name
    network_name: String,

    /// Network ID
    network_id: String,

    /// Network topology
    topology: Arc<RwLock<TopologyImpl>>,

    /// Event gateway
    event_gateway: Arc<EventGateway>,

    /// Agent identity manager
    identity_manager: Arc<AgentIdentityManager>,

    /// Secret manager
    secret_manager: Arc<SecretManager>,

    /// Workspace manager
    workspace_manager: Option<Arc<WorkspaceManager>>,

    /// Network transports
    transports: Arc<RwLock<Vec<Arc<Mutex<dyn Transport + Send + Sync>>>>>,

    /// Network state
    is_running: Arc<RwLock<bool>>,

    /// Start time
    start_time: Arc<RwLock<Option<chrono::DateTime<chrono::Utc>>>>,

    /// Network metadata
    metadata: Arc<RwLock<HashMap<String, serde_json::Value>>>,
}

impl AgentNetwork {
    /// Create a new agent network
    pub async fn create(
        config: NetworkConfig,
        workspace_path: Option<String>,
    ) -> anyhow::Result<Self> {
        let network_id = config.node_id.clone()
            .unwrap_or_else(|| format!("network-{}", Uuid::new_v4().to_string().chars().take(8).collect::<String>()));

        let network_name = config.name.clone();

        // Create topology
        let topology_mode = match config.mode {
            NetworkMode::Centralized => crate::core::topology::NetworkMode::Centralized,
            NetworkMode::Decentralized => crate::core::topology::NetworkMode::Decentralized,
        };

        let topology = create_topology(topology_mode, network_id.clone(), config.clone());

        // Create workspace manager if workspace path is provided
        let workspace_manager = workspace_path.map(|path| {
            Arc::new(WorkspaceManager::new(&path))
        });

        // Create core components
        let event_gateway = Arc::new(EventGateway::new());
        let identity_manager = Arc::new(AgentIdentityManager::new());
        let secret_manager = Arc::new(SecretManager::new());

        let network = Self {
            config: Arc::new(config),
            network_name,
            network_id,
            topology: Arc::new(RwLock::new(topology)),
            event_gateway,
            identity_manager,
            secret_manager,
            workspace_manager,
            transports: Arc::new(RwLock::new(Vec::new())),
            is_running: Arc::new(RwLock::new(false)),
            start_time: Arc::new(RwLock::new(None)),
            metadata: Arc::new(RwLock::new(HashMap::new())),
        };

        Ok(network)
    }

    /// Load network from configuration file
    pub async fn load(
        config_path: &str,
        port_override: Option<u16>,
    ) -> anyhow::Result<Self> {
        let mut config = NetworkConfig::from_yaml_file(config_path)?;

        // Apply port override if provided
        if let Some(port) = port_override {
            if let Some(network_config) = &mut config.network {
                network_config.port = port;
            }

            // Also update the corresponding transport
            for transport in &mut config.transports {
                if transport.transport_type == TransportType::Http {
                    transport.port = port;
                }
            }
        }

        // Extract workspace path from config file directory
        let workspace_path = std::path::Path::new(config_path)
            .parent()
            .map(|p| p.to_string_lossy().to_string());

        Self::create(config, workspace_path).await
    }

    /// Create from network configuration
    pub async fn from_config(
        config: NetworkConfig,
        port_override: Option<u16>,
    ) -> anyhow::Result<Self> {
        let mut final_config = config;

        // Apply port override if provided
        if let Some(port) = port_override {
            if let Some(network_config) = &mut final_config.network {
                network_config.port = port;
            }

            for transport in &mut final_config.transports {
                if transport.transport_type == TransportType::Http {
                    transport.port = port;
                }
            }
        }

        Self::create(final_config, None).await
    }

    /// Initialize the network
    pub async fn initialize(&self) -> anyhow::Result<()> {
        info!("Initializing agent network '{}'", self.network_name);

        // Create and start transports
        self.create_transports().await?;
        self.start_transports().await?;

        {
            let mut topology = self.topology.write().await;
            topology.initialize().await?;
        }

        // Set network state
        {
            let mut is_running = self.is_running.write().await;
            *is_running = true;
        }

        {
            let mut start_time = self.start_time.write().await;
            *start_time = Some(chrono::Utc::now());
        }

        info!("Agent network '{}' initialized successfully", self.network_name);
        Ok(())
    }

    /// Shutdown the network
    pub async fn shutdown(&self) -> anyhow::Result<()> {
        info!("Shutting down agent network '{}'", self.network_name);

        // Set network state
        {
            let mut is_running = self.is_running.write().await;
            *is_running = false;
        }

        // Stop transports
        self.stop_transports().await?;

        // Shutdown topology
        {
            let mut topology = self.topology.write().await;
            topology.shutdown().await?;
        }

        info!("Agent network '{}' shutdown successfully", self.network_name);
        Ok(())
    }

    /// Register an agent with the network
    pub async fn register_agent(
        &self,
        agent_id: String,
        transport_type: TransportType,
        metadata: AgentMetadata,
        certificate: String,
        force_reconnect: bool,
    ) -> EventResponse {
        let agent_info = AgentConnection::new(
            agent_id.clone(),
            metadata.clone(),
            transport_type.clone(),
        );

        // Check if agent is already registered
        let topology = self.topology.read().await;
        if topology.is_agent_registered(&agent_id).await {
            if !force_reconnect && !self.identity_manager.validate_agent(&agent_id, &certificate) {
                return EventResponse::error(format!("Agent {} already registered with network", agent_id));
            }

            // Force reconnect or valid certificate, unregister first
            drop(topology);
            let mut topology = self.topology.write().await;
            topology.unregister_agent(&agent_id).await;
        }

        // Register with topology
        let mut topology = self.topology.write().await;
        let success = topology.register_agent(agent_info).await;

        if success {
            // Generate authentication secret
            let secret = self.secret_manager.generate_secret(&agent_id);
            let secret_clone = secret.clone();

            // Register agent with event gateway
            self.event_gateway.register_agent(&agent_id, secret).await;

            // Notify about agent registration
            let notification = Event::new(
                system_events::NOTIFICATION_REGISTER_AGENT.to_string(),
                "system".to_string(),
            )
            .add_payload("agent_id".to_string(), serde_json::json!(agent_id))
            .add_payload("metadata".to_string(), serde_json::json!(metadata));

            if let Err(e) = self.process_external_event(notification).await {
                warn!("Failed to send agent registration notification: {}", e);
            }

            info!("Registered agent {} with network", agent_id);

            EventResponse::success_with_data(
                format!("Registered agent {} with network", agent_id),
                serde_json::json!({
                    "secret": secret_clone,
                }),
            )
        } else {
            error!("Failed to register agent {} with network", agent_id);
            EventResponse::error(format!("Failed to register agent {} with network", agent_id))
        }
    }

    /// Unregister an agent from the network
    pub async fn unregister_agent(&self, agent_id: &str) -> EventResponse {
        let mut topology = self.topology.write().await;
        let success = topology.unregister_agent(agent_id).await;

        if success {
            // Remove authentication secret
            self.secret_manager.remove_secret(agent_id).await;

            // Cleanup agent from event gateway
            self.event_gateway.cleanup_agent(agent_id).await;

            info!("Unregistered agent {} from network", agent_id);

            EventResponse::success(format!("Unregistered agent {} from network", agent_id))
        } else {
            error!("Failed to unregister agent {} from network", agent_id);
            EventResponse::error(format!("Failed to unregister agent {} from network", agent_id))
        }
    }

    /// Process external events (with authentication)
    pub async fn process_external_event(&self, event: Event) -> anyhow::Result<EventResponse> {
        // Validate authentication secret for non-system events
        if !self.config.disable_agent_secret_verification {
            if let Some(secret) = &event.secret {
                if !self.secret_manager.validate_secret(&event.source_id, secret).await {
                    return Ok(EventResponse::error("Authentication failed".to_string()));
                }
            } else if !event.is_system_event() {
                return Ok(EventResponse::error("Missing authentication secret".to_string()));
            }
        }

        self.event_gateway.process_event(event).await
    }

    /// Process internal events (bypass authentication)
    pub async fn process_internal_event(&self, event: Event) -> anyhow::Result<EventResponse> {
        self.event_gateway.process_event(event).await
    }

    /// Get network statistics
    pub async fn get_network_stats(&self) -> anyhow::Result<crate::models::network_profile::NetworkStats> {
        let topology = self.topology.read().await;
        let agent_registry = topology.get_agent_registry().await;

        let uptime = {
            let start_time = self.start_time.read().await;
            if let Some(start) = *start_time {
                (chrono::Utc::now() - start).num_seconds() as f64
            } else {
                0.0
            }
        };

        let agents: HashMap<String, crate::models::network_profile::AgentStats> = agent_registry
            .into_iter()
            .map(|(id, conn)| {
                (id.clone(), crate::models::network_profile::AgentStats {
                    capabilities: conn.metadata.capabilities,
                    last_seen: conn.last_seen,
                    transport_type: conn.transport_type,
                    address: conn.address,
                    group: conn.metadata.group.unwrap_or_else(|| "default".to_string()),
                })
            })
            .collect();

        let is_running = *self.is_running.read().await;
        let metadata = self.metadata.read().await;

        Ok(crate::models::network_profile::NetworkStats {
            network_id: self.network_id.clone(),
            network_name: self.network_name.clone(),
            is_running,
            uptime_seconds: uptime,
            agent_count: agents.len(),
            agents,
            groups: HashMap::new(), // TODO: Implement group tracking
            group_config: Vec::new(), // TODO: Implement group config
            default_agent_group: self.config.default_agent_group.clone(),
            requires_password: self.config.requires_password,
            mods: Vec::new(), // TODO: Implement mod tracking
            dynamic_mods: crate::models::network_profile::DynamicModsInfo::new(),
            topology_mode: format!("{:?}", self.config.mode).to_lowercase(),
            transports: Vec::new(), // TODO: Implement transport info
            manifest_transport: self.config.manifest_transport.clone(),
            recommended_transport: self.config.recommended_transport.clone(),
            max_connections: self.config.max_connections,
            readme: None, // TODO: Implement README support
            network_profile: self.config.network_profile.clone(),
        })
    }

    /// Get network name
    pub fn network_name(&self) -> &str {
        &self.network_name
    }

    /// Get network ID
    pub fn network_id(&self) -> &str {
        &self.network_id
    }

    /// Get network configuration
    pub fn config(&self) -> &NetworkConfig {
        &self.config
    }

    /// Get event gateway
    pub fn event_gateway(&self) -> &EventGateway {
        &self.event_gateway
    }

    /// Check if network is running
    pub async fn is_running(&self) -> bool {
        *self.is_running.read().await
    }

    /// Get agent information
    pub async fn get_agent(&self, agent_id: &str) -> Option<AgentConnection> {
        let topology = self.topology.read().await;
        topology.get_agent_connection(agent_id).await
    }

    /// Get all agents in the network
    pub async fn get_agents(&self) -> HashMap<String, AgentConnection> {
        let topology = self.topology.read().await;
        topology.get_agent_registry().await
    }

    /// Get workspace manager
    pub fn workspace_manager(&self) -> Option<&Arc<WorkspaceManager>> {
        self.workspace_manager.as_ref()
    }

    /// Create transports from configuration
    async fn create_transports(&self) -> anyhow::Result<()> {
        let mut transports = self.transports.write().await;

        for transport_config in &self.config.transports {
            if !transport_config.enabled {
                continue;
            }

            info!("Creating {} transport on {}:{}",
                  transport_config.transport_type,
                  transport_config.host,
                  transport_config.port);

            let transport: Arc<Mutex<dyn Transport + Send + Sync>> = match transport_config.transport_type {
                TransportType::Http => {
                    #[cfg(feature = "http")]
                    {
                        use crate::core::transports::HttpTransport;
                        let config = TransportConfig::new(
                            transport_config.transport_type.to_string(),
                            transport_config.host.clone(),
                            transport_config.port,
                        ).tls(
                            transport_config.config.get("tls").and_then(|v| v.as_bool()).unwrap_or(false),
                            None, None
                        );

                        Arc::new(Mutex::new(HttpTransport::new(config)
                            .set_event_handler({
                                let event_gateway = self.event_gateway.clone();
                                move |event| {
                                    let event_gateway = event_gateway.clone();
                                    // Use a simple synchronous response for now
                                    // TODO: Make this async or use a channel
                                    Ok(EventResponse::success(format!("Event processed: {}", event.event_name)))
                                }
                            })))
                    }
                    #[cfg(not(feature = "http"))]
                    {
                        return Err(anyhow::anyhow!("HTTP transport not enabled"));
                    }
                }
                TransportType::WebSocket => {
                    #[cfg(feature = "websocket")]
                    {
                        use crate::core::transports::WebSocketTransport;
                        let config = TransportConfig::new(
                            transport_config.transport_type.to_string(),
                            transport_config.host.clone(),
                            transport_config.port,
                        ).tls(
                            transport_config.config.get("tls").and_then(|v| v.as_bool()).unwrap_or(false),
                            None, None
                        );

                        Arc::new(Mutex::new(WebSocketTransport::new(config)
                            .set_event_handler({
                                let event_gateway = self.event_gateway.clone();
                                move |event| {
                                    // Use a simple synchronous response for now
                                    Ok(EventResponse::success(format!("Event processed: {}", event.event_name)))
                                }
                            })))
                    }
                    #[cfg(not(feature = "websocket"))]
                    {
                        return Err(anyhow::anyhow!("WebSocket transport not enabled"));
                    }
                }
                TransportType::Mcp => {
                    #[cfg(feature = "grpc")] // MCP might be grouped with gRPC for now
                    {
                        use crate::core::transports::McpTransport;
                        let config = crate::core::transports::transport::TransportConfig::new(
                            transport_config.transport_type.to_string(),
                            transport_config.host.clone(),
                            transport_config.port,
                        );

                        Arc::new(Mutex::new(McpTransport::new(config)
                            .set_event_handler(|event| {
                                Ok(EventResponse::success(format!("Event processed: {}", event.event_name)))
                            })))
                    }
                    #[cfg(not(feature = "grpc"))]
                    {
                        return Err(anyhow::anyhow!("MCP transport not enabled"));
                    }
                }
                TransportType::Grpc => {
                    #[cfg(feature = "grpc")]
                    {
                        use crate::core::transports::GrpcTransport;
                        let config = crate::core::transports::transport::TransportConfig::new(
                            transport_config.transport_type.to_string(),
                            transport_config.host.clone(),
                            transport_config.port,
                        );

                        Arc::new(Mutex::new(GrpcTransport::new(config)
                            .set_event_handler(|event| {
                                Ok(EventResponse::success(format!("Event processed: {}", event.event_name)))
                            })))
                    }
                    #[cfg(not(feature = "grpc"))]
                    {
                        return Err(anyhow::anyhow!("gRPC transport not enabled"));
                    }
                }
                TransportType::Libp2p => {
                    #[cfg(feature = "p2p")]
                    {
                        return Err(anyhow::anyhow!("Libp2p transport not yet implemented"));
                    }
                    #[cfg(not(feature = "p2p"))]
                    {
                        return Err(anyhow::anyhow!("Libp2p transport not enabled"));
                    }
                }
            };

            transports.push(transport);
        }

        info!("Created {} transports", transports.len());
        Ok(())
    }

    /// Start all transports
    async fn start_transports(&self) -> anyhow::Result<()> {
        let transports = self.transports.read().await;

        for transport in transports.iter() {
            let mut t = transport.lock().unwrap();
            info!("Starting {} transport", t.transport_type());

            t.start().await?;
            info!("Started {} transport", t.transport_type());
        }

        Ok(())
    }

    /// Stop all transports
    async fn stop_transports(&self) -> anyhow::Result<()> {
        let transports = self.transports.read().await;

        for transport in transports.iter() {
            let mut t = transport.lock().unwrap();
            info!("Stopping {} transport", t.transport_type());
            if let Err(e) = t.stop().await {
                warn!("Error stopping {} transport: {}", t.transport_type(), e);
            } else {
                info!("Stopped {} transport", t.transport_type());
            }
        }

        Ok(())
    }

    /// Get all transports
    pub async fn get_transports(&self) -> Vec<Arc<Mutex<dyn Transport + Send + Sync>>> {
        self.transports.read().await.clone()
    }

    /// Get transport by type
    pub async fn get_transport_by_type(&self, transport_type: TransportType) -> Option<Arc<Mutex<dyn Transport + Send + Sync>>> {
        let transports = self.transports.read().await;
        transports.iter().find(|t| {
            let t = t.lock().unwrap();
            t.transport_type() == transport_type.to_string().as_str()
        }).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{NetworkConfig, TransportConfig, AgentMetadata};

    #[tokio::test]
    async fn test_network_creation() {
        let config = NetworkConfig::new("test-network".to_string());
        let network = AgentNetwork::create(config, None).await.unwrap();

        assert_eq!(network.network_name(), "test-network");
        assert!(!network.is_running().await);
    }

    #[tokio::test]
    async fn test_network_initialization() {
        let config = NetworkConfig::new("test-network".to_string());
        let network = AgentNetwork::create(config, None).await.unwrap();

        network.initialize().await.unwrap();
        assert!(network.is_running().await);

        network.shutdown().await.unwrap();
        assert!(!network.is_running().await);
    }

    #[tokio::test]
    async fn test_agent_registration() {
        let config = NetworkConfig::new("test-network".to_string());
        let network = AgentNetwork::create(config, None).await.unwrap();

        network.initialize().await.unwrap();

        let metadata = AgentMetadata::with_basic_info(
            Some("Test Agent".to_string()),
            Some("A test agent".to_string()),
            Some("llm".to_string()),
        );

        let response = network.register_agent(
            "agent1".to_string(),
            TransportType::Http,
            metadata,
            "cert123".to_string(),
            false,
        ).await;

        assert!(response.success);

        let agent = network.get_agent("agent1").await;
        assert!(agent.is_some());
        assert_eq!(agent.unwrap().agent_id, "agent1");
    }
}