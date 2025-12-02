//! Network topology abstraction for OpenAgents

use std::collections::HashMap;
use std::sync::Arc;
use async_trait::async_trait;

use crate::models::{
    NetworkConfig, TransportType,
    transport::{AgentConnection, NetworkTopology},
};

/// Network topology mode
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkMode {
    Centralized,
    Decentralized,
}

/// Topology trait for different network topologies
#[async_trait]
pub trait Topology: Send + Sync {
    /// Initialize the topology
    async fn initialize(&mut self) -> anyhow::Result<()>;

    /// Shutdown the topology
    async fn shutdown(&mut self) -> anyhow::Result<()>;

    /// Register an agent with the topology
    async fn register_agent(&mut self, agent: AgentConnection) -> bool;

    /// Unregister an agent from the topology
    async fn unregister_agent(&mut self, agent_id: &str) -> bool;

    /// Check if an agent is registered
    async fn is_agent_registered(&self, agent_id: &str) -> bool;

    /// Get agent connection information
    async fn get_agent_connection(&self, agent_id: &str) -> Option<AgentConnection>;

    /// Get all registered agents
    async fn get_agent_registry(&self) -> HashMap<String, AgentConnection>;
}

/// Topology enum wrapper
pub enum TopologyImpl {
    Centralized(CentralizedTopology),
    Decentralized(DecentralizedTopology),
}

#[async_trait]
impl Topology for TopologyImpl {
    async fn initialize(&mut self) -> anyhow::Result<()> {
        match self {
            TopologyImpl::Centralized(topology) => topology.initialize().await,
            TopologyImpl::Decentralized(topology) => topology.initialize().await,
        }
    }

    async fn shutdown(&mut self) -> anyhow::Result<()> {
        match self {
            TopologyImpl::Centralized(topology) => topology.shutdown().await,
            TopologyImpl::Decentralized(topology) => topology.shutdown().await,
        }
    }

    async fn register_agent(&mut self, agent: AgentConnection) -> bool {
        match self {
            TopologyImpl::Centralized(topology) => topology.register_agent(agent).await,
            TopologyImpl::Decentralized(topology) => topology.register_agent(agent).await,
        }
    }

    async fn unregister_agent(&mut self, agent_id: &str) -> bool {
        match self {
            TopologyImpl::Centralized(topology) => topology.unregister_agent(agent_id).await,
            TopologyImpl::Decentralized(topology) => topology.unregister_agent(agent_id).await,
        }
    }

    async fn is_agent_registered(&self, agent_id: &str) -> bool {
        match self {
            TopologyImpl::Centralized(topology) => topology.is_agent_registered(agent_id).await,
            TopologyImpl::Decentralized(topology) => topology.is_agent_registered(agent_id).await,
        }
    }

    async fn get_agent_connection(&self, agent_id: &str) -> Option<AgentConnection> {
        match self {
            TopologyImpl::Centralized(topology) => topology.get_agent_connection(agent_id).await,
            TopologyImpl::Decentralized(topology) => topology.get_agent_connection(agent_id).await,
        }
    }

    async fn get_agent_registry(&self) -> HashMap<String, AgentConnection> {
        match self {
            TopologyImpl::Centralized(topology) => topology.get_agent_registry().await,
            TopologyImpl::Decentralized(topology) => topology.get_agent_registry().await,
        }
    }
}

/// Create a topology based on the mode
pub fn create_topology(
    mode: NetworkMode,
    network_id: String,
    config: NetworkConfig,
) -> TopologyImpl {
    match mode {
        NetworkMode::Centralized => {
            TopologyImpl::Centralized(CentralizedTopology::new(network_id, config))
        }
        NetworkMode::Decentralized => {
            TopologyImpl::Decentralized(DecentralizedTopology::new(network_id, config))
        }
    }
}

/// Centralized topology implementation
pub struct CentralizedTopology {
    network_id: String,
    config: NetworkConfig,
    agents: HashMap<String, AgentConnection>,
}

impl CentralizedTopology {
    pub fn new(network_id: String, config: NetworkConfig) -> Self {
        Self {
            network_id,
            config,
            agents: HashMap::new(),
        }
    }
}

#[async_trait]
impl Topology for CentralizedTopology {
    async fn initialize(&mut self) -> anyhow::Result<()> {
        Ok(())
    }

    async fn shutdown(&mut self) -> anyhow::Result<()> {
        self.agents.clear();
        Ok(())
    }

    async fn register_agent(&mut self, agent: AgentConnection) -> bool {
        self.agents.insert(agent.agent_id.clone(), agent);
        true
    }

    async fn unregister_agent(&mut self, agent_id: &str) -> bool {
        self.agents.remove(agent_id).is_some()
    }

    async fn is_agent_registered(&self, agent_id: &str) -> bool {
        self.agents.contains_key(agent_id)
    }

    async fn get_agent_connection(&self, agent_id: &str) -> Option<AgentConnection> {
        self.agents.get(agent_id).cloned()
    }

    async fn get_agent_registry(&self) -> HashMap<String, AgentConnection> {
        self.agents.clone()
    }
}

/// Decentralized topology implementation
pub struct DecentralizedTopology {
    network_id: String,
    config: NetworkConfig,
    agents: HashMap<String, AgentConnection>,
}

impl DecentralizedTopology {
    pub fn new(network_id: String, config: NetworkConfig) -> Self {
        Self {
            network_id,
            config,
            agents: HashMap::new(),
        }
    }
}

#[async_trait]
impl Topology for DecentralizedTopology {
    async fn initialize(&mut self) -> anyhow::Result<()> {
        Ok(())
    }

    async fn shutdown(&mut self) -> anyhow::Result<()> {
        self.agents.clear();
        Ok(())
    }

    async fn register_agent(&mut self, agent: AgentConnection) -> bool {
        self.agents.insert(agent.agent_id.clone(), agent);
        true
    }

    async fn unregister_agent(&mut self, agent_id: &str) -> bool {
        self.agents.remove(agent_id).is_some()
    }

    async fn is_agent_registered(&self, agent_id: &str) -> bool {
        self.agents.contains_key(agent_id)
    }

    async fn get_agent_connection(&self, agent_id: &str) -> Option<AgentConnection> {
        self.agents.get(agent_id).cloned()
    }

    async fn get_agent_registry(&self) -> HashMap<String, AgentConnection> {
        self.agents.clone()
    }
}