//! Network profile models for OpenAgents

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use serde_json::json;

/// Network profile (re-export from network_config for convenience)
pub use crate::models::network_config::NetworkProfile;

/// Network statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStats {
    /// Network ID
    pub network_id: String,

    /// Network name
    pub network_name: String,

    /// Whether the network is currently running
    pub is_running: bool,

    /// Network uptime in seconds
    pub uptime_seconds: f64,

    /// Number of connected agents
    pub agent_count: usize,

    /// Agent information
    pub agents: HashMap<String, AgentStats>,

    /// Agent groups
    pub groups: HashMap<String, Vec<String>>,

    /// Group configuration
    pub group_config: Vec<GroupConfigInfo>,

    /// Default agent group
    pub default_agent_group: String,

    /// Whether password is required
    pub requires_password: bool,

    /// Network mods
    pub mods: Vec<ModInfo>,

    /// Dynamic mods information
    pub dynamic_mods: DynamicModsInfo,

    /// Topology mode
    pub topology_mode: String,

    /// Available transports
    pub transports: Vec<TransportInfo>,

    /// Manifest transport
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest_transport: Option<String>,

    /// Recommended transport
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_transport: Option<String>,

    /// Maximum connections
    pub max_connections: usize,

    /// Network README content
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readme: Option<String>,

    /// Network profile data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_profile: Option<NetworkProfile>,
}

/// Agent statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStats {
    /// Agent capabilities
    pub capabilities: Vec<String>,

    /// Last seen timestamp
    pub last_seen: chrono::DateTime<chrono::Utc>,

    /// Transport type
    pub transport_type: crate::models::transport::TransportType,

    /// Agent address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,

    /// Agent group
    pub group: String,
}

/// Group configuration information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupConfigInfo {
    /// Group name
    pub name: String,

    /// Group description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Number of agents in the group
    pub agent_count: usize,

    /// Group metadata
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,

    /// Whether group has password
    pub has_password: bool,
}

/// Mod information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModInfo {
    /// Mod name
    pub name: String,

    /// Mod path
    pub path: String,

    /// Whether mod is enabled
    pub enabled: bool,

    /// Mod configuration
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub config: HashMap<String, serde_json::Value>,
}

/// Dynamic mods information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicModsInfo {
    /// List of loaded mod IDs
    pub loaded: Vec<String>,

    /// Number of loaded mods
    pub count: usize,

    /// Detailed mod information
    pub details: HashMap<String, DynamicModInfo>,
}

/// Dynamic mod information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicModInfo {
    /// Mod ID
    pub mod_id: String,

    /// Mod path
    pub mod_path: String,

    /// When the mod was loaded
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loaded_at: Option<f64>,
}

/// Transport information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportInfo {
    /// Transport type
    pub transport_type: crate::models::transport::TransportType,

    /// Port
    pub port: u16,

    /// Host
    pub host: String,

    /// Whether transport is enabled
    pub enabled: bool,

    /// Active connections
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_connections: Option<usize>,
}

impl NetworkStats {
    /// Create new network stats
    pub fn new(network_id: String, network_name: String) -> Self {
        Self {
            network_id,
            network_name,
            is_running: false,
            uptime_seconds: 0.0,
            agent_count: 0,
            agents: HashMap::new(),
            groups: HashMap::new(),
            group_config: Vec::new(),
            default_agent_group: "default".to_string(),
            requires_password: false,
            mods: Vec::new(),
            dynamic_mods: DynamicModsInfo {
                loaded: Vec::new(),
                count: 0,
                details: HashMap::new(),
            },
            topology_mode: "centralized".to_string(),
            transports: Vec::new(),
            manifest_transport: None,
            recommended_transport: None,
            max_connections: 1000,
            readme: None,
            network_profile: None,
        }
    }

    /// Add an agent to the stats
    pub fn add_agent(&mut self, agent_id: String, agent_stats: AgentStats) {
        self.agents.insert(agent_id.clone(), agent_stats);
        self.agent_count = self.agents.len();

        // Update group counts
        if let Some(agent_info) = self.agents.get(&agent_id) {
            let group = agent_info.group.clone();
            self.groups.entry(group).or_insert_with(Vec::new).push(agent_id);
        }
    }

    /// Remove an agent from the stats
    pub fn remove_agent(&mut self, agent_id: &str) {
        if let Some(agent_info) = self.agents.remove(agent_id) {
            self.agent_count = self.agents.len();

            // Remove from groups
            if let Some(group_agents) = self.groups.get_mut(&agent_info.group) {
                group_agents.retain(|id| id != agent_id);
                if group_agents.is_empty() {
                    self.groups.remove(&agent_info.group);
                }
            }
        }
    }

    /// Update agent information
    pub fn update_agent<F>(&mut self, agent_id: &str, updater: F)
    where
        F: FnOnce(&mut AgentStats),
    {
        if let Some(agent_stats) = self.agents.get_mut(agent_id) {
            updater(agent_stats);
        }
    }

    /// Get agents in a specific group
    pub fn get_agents_in_group(&self, group: &str) -> Vec<&AgentStats> {
        self.groups
            .get(group)
            .map(|agent_ids| {
                agent_ids.iter()
                    .filter_map(|id| self.agents.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Check if a group exists
    pub fn has_group(&self, group: &str) -> bool {
        self.groups.contains_key(group)
    }

    /// Get group agent count
    pub fn get_group_agent_count(&self, group: &str) -> usize {
        self.groups.get(group).map(|agents| agents.len()).unwrap_or(0)
    }

    /// Update uptime
    pub fn update_uptime(&mut self, uptime_seconds: f64) {
        self.uptime_seconds = uptime_seconds;
    }

    /// Set running status
    pub fn set_running(&mut self, is_running: bool) {
        self.is_running = is_running;
    }
}

impl GroupConfigInfo {
    /// Create new group config info
    pub fn new(name: String) -> Self {
        Self {
            name,
            description: None,
            agent_count: 0,
            metadata: HashMap::new(),
            has_password: false,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// Set agent count
    pub fn with_agent_count(mut self, agent_count: usize) -> Self {
        self.agent_count = agent_count;
        self
    }

    /// Set has password
    pub fn with_has_password(mut self, has_password: bool) -> Self {
        self.has_password = has_password;
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

impl DynamicModsInfo {
    /// Create new dynamic mods info
    pub fn new() -> Self {
        Self {
            loaded: Vec::new(),
            count: 0,
            details: HashMap::new(),
        }
    }

    /// Add a loaded mod
    pub fn add_loaded_mod(&mut self, mod_id: String, mod_info: DynamicModInfo) {
        if !self.loaded.contains(&mod_id) {
            self.loaded.push(mod_id.clone());
            self.details.insert(mod_id, mod_info);
            self.count = self.loaded.len();
        }
    }

    /// Remove a loaded mod
    pub fn remove_loaded_mod(&mut self, mod_id: &str) {
        if let Some(index) = self.loaded.iter().position(|id| id == mod_id) {
            self.loaded.remove(index);
            self.details.remove(mod_id);
            self.count = self.loaded.len();
        }
    }

    /// Check if a mod is loaded
    pub fn is_mod_loaded(&self, mod_id: &str) -> bool {
        self.loaded.contains(&mod_id.to_string())
    }

    /// Get mod info
    pub fn get_mod_info(&self, mod_id: &str) -> Option<&DynamicModInfo> {
        self.details.get(mod_id)
    }
}

impl DynamicModInfo {
    /// Create new dynamic mod info
    pub fn new(mod_id: String, mod_path: String) -> Self {
        Self {
            mod_id,
            mod_path,
            loaded_at: Some(chrono::Utc::now().timestamp() as f64),
        }
    }

    /// Set loaded timestamp
    pub fn with_loaded_at(mut self, loaded_at: f64) -> Self {
        self.loaded_at = Some(loaded_at);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::transport::{TransportType, AgentMetadata};

    #[test]
    fn test_network_stats_creation() {
        let stats = NetworkStats::new(
            "network1".to_string(),
            "Test Network".to_string(),
        );

        assert_eq!(stats.network_id, "network1");
        assert_eq!(stats.network_name, "Test Network");
        assert!(!stats.is_running);
        assert_eq!(stats.agent_count, 0);
        assert_eq!(stats.default_agent_group, "default");
    }

    #[test]
    fn test_adding_and_removing_agents() {
        let mut stats = NetworkStats::new(
            "network1".to_string(),
            "Test Network".to_string(),
        );

        let agent_stats = AgentStats {
            capabilities: vec!["chat".to_string()],
            last_seen: chrono::Utc::now(),
            transport_type: TransportType::Http,
            address: Some("127.0.0.1:8080".to_string()),
            group: "default".to_string(),
        };

        stats.add_agent("agent1".to_string(), agent_stats);
        assert_eq!(stats.agent_count, 1);
        assert!(stats.has_group("default"));
        assert_eq!(stats.get_group_agent_count("default"), 1);

        stats.remove_agent("agent1");
        assert_eq!(stats.agent_count, 0);
        assert!(!stats.has_group("default"));
    }

    #[test]
    fn test_group_config_info() {
        let group_config = GroupConfigInfo::new("team1".to_string())
            .with_description("Team 1".to_string())
            .with_agent_count(5)
            .with_has_password(true)
            .with_metadata("team_lead".to_string(), json!("alice"));

        assert_eq!(group_config.name, "team1");
        assert_eq!(group_config.description, Some("Team 1".to_string()));
        assert_eq!(group_config.agent_count, 5);
        assert!(group_config.has_password);
        assert_eq!(
            group_config.metadata.get("team_lead"),
            Some(&json!("alice"))
        );
    }

    #[test]
    fn test_dynamic_mods_info() {
        let mut dynamic_mods = DynamicModsInfo::new();

        let mod_info = DynamicModInfo::new(
            "mod1".to_string(),
            "path.to.mod1".to_string(),
        );

        dynamic_mods.add_loaded_mod("mod1".to_string(), mod_info);
        assert_eq!(dynamic_mods.count, 1);
        assert!(dynamic_mods.is_mod_loaded("mod1"));

        dynamic_mods.remove_loaded_mod("mod1");
        assert_eq!(dynamic_mods.count, 0);
        assert!(!dynamic_mods.is_mod_loaded("mod1"));
    }
}