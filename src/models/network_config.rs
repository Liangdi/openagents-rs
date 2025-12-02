//! Network configuration models

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Network mode
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkMode {
    Centralized,
    Decentralized,
}

impl Default for NetworkMode {
    fn default() -> Self {
        NetworkMode::Centralized
    }
}

/// Transport types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransportType {
    Http,
    WebSocket,
    Grpc,
    Mcp,
    Libp2p,
}

impl std::fmt::Display for TransportType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransportType::Http => write!(f, "http"),
            TransportType::WebSocket => write!(f, "websocket"),
            TransportType::Grpc => write!(f, "grpc"),
            TransportType::Mcp => write!(f, "mcp"),
            TransportType::Libp2p => write!(f, "libp2p"),
        }
    }
}

/// Transport configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportConfig {
    /// Transport type
    pub transport_type: TransportType,
    /// Port for this transport
    pub port: u16,
    /// Host for this transport
    #[serde(default = "default_host")]
    pub host: String,
    /// Whether this transport is enabled
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Additional transport-specific configuration
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub config: HashMap<String, serde_json::Value>,
}

/// Agent group configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentGroupConfig {
    /// Group name
    pub name: String,
    /// Group description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Password hash for group authentication
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_hash: Option<String>,
    /// Maximum number of agents in this group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_agents: Option<usize>,
    /// Group metadata
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Network profile configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkProfile {
    /// Network display name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Network description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Network tags
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Network category
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Network visibility
    #[serde(default)]
    pub public: bool,
    /// Network website
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// README content for the network
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readme: Option<String>,
    /// Network discovery server URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_discovery_server: Option<String>,
    /// Management token for discovery server operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub management_token: Option<String>,
    /// Network ID for discovery server
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// Additional profile metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// External access configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalAccessConfig {
    /// Whether external access is enabled
    #[serde(default)]
    pub enabled: bool,
    /// List of allowed external domains
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_domains: Vec<String>,
    /// CORS configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cors: Option<CorsConfig>,
    /// Rate limiting configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit: Option<RateLimitConfig>,
}

/// CORS configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorsConfig {
    /// Allowed origins
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_origins: Vec<String>,
    /// Allowed methods
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_methods: Vec<String>,
    /// Allowed headers
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_headers: Vec<String>,
    /// Allow credentials
    #[serde(default)]
    pub allow_credentials: bool,
}

/// Rate limiting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    /// Maximum requests per window
    pub max_requests: u32,
    /// Time window in seconds
    pub window_seconds: u32,
    /// Burst size
    #[serde(skip_serializing_if = "Option::is_none")]
    pub burst_size: Option<u32>,
}

/// Mod configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModConfig {
    /// Mod name
    pub name: String,
    /// Mod path (for dynamically loaded mods)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Whether this mod is enabled
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Mod configuration
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub config: HashMap<String, serde_json::Value>,
}

/// Network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// Network name
    pub name: String,

    /// Network mode
    #[serde(default)]
    pub mode: NetworkMode,

    /// Node identifier (auto-generated if not provided)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<String>,

    /// Coordinator URL for centralized client mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinator_url: Option<String>,

    /// Network transports configuration
    #[serde(default = "default_transports")]
    pub transports: Vec<TransportConfig>,

    /// HTTP transport configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<TransportConfig>,

    /// Agent groups configuration
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub agent_groups: HashMap<String, AgentGroupConfig>,

    /// Default agent group
    #[serde(default = "default_agent_group")]
    pub default_agent_group: String,

    /// Whether password is required for network registration
    #[serde(default)]
    pub requires_password: bool,

    /// Maximum number of connections
    #[serde(default = "default_max_connections")]
    pub max_connections: usize,

    /// Network profile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_profile: Option<NetworkProfile>,

    /// External access configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_access: Option<ExternalAccessConfig>,

    /// Network mods configuration
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<ModConfig>,

    /// Manifest transport
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest_transport: Option<String>,

    /// Recommended transport
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_transport: Option<String>,

    /// Whether to disable agent secret verification
    #[serde(default)]
    pub disable_agent_secret_verification: bool,

    /// Additional network metadata
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Errors related to network configuration
#[derive(Error, Debug)]
pub enum NetworkConfigError {
    #[error("Network name must be a non-empty string")]
    EmptyNetworkName,

    #[error("Invalid port number: {0}")]
    InvalidPort(u16),

    #[error("Invalid host: {0}")]
    InvalidHost(String),

    #[error("Configuration file not found: {0}")]
    FileNotFound(String),

    #[error("Invalid YAML configuration: {0}")]
    InvalidYaml(#[from] serde_yaml::Error),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

impl NetworkConfig {
    /// Create a new network config
    pub fn new(name: String) -> Self {
        Self {
            name,
            mode: NetworkMode::Centralized,
            node_id: None,
            coordinator_url: None,
            transports: default_transports(),
            network: None,
            agent_groups: HashMap::new(),
            default_agent_group: default_agent_group(),
            requires_password: false,
            max_connections: default_max_connections(),
            network_profile: None,
            external_access: None,
            mods: Vec::new(),
            manifest_transport: None,
            recommended_transport: None,
            disable_agent_secret_verification: false,
            metadata: HashMap::new(),
        }
    }

    /// Load configuration from a YAML file
    pub fn from_yaml_file(file_path: &str) -> Result<Self, NetworkConfigError> {
        let content = std::fs::read_to_string(file_path)
            .map_err(|e| NetworkConfigError::FileNotFound(format!("{}: {}", file_path, e)))?;

        let data: serde_yaml::Value = serde_yaml::from_str(&content)?;

        // Extract network configuration
        let network_data = data.get("network")
            .ok_or_else(|| NetworkConfigError::InvalidConfig("Missing 'network' section".to_string()))?;

        let mut config: NetworkConfig = serde_yaml::from_value(network_data.clone())
            .map_err(NetworkConfigError::InvalidYaml)?;

        // Extract network profile and external_access from root level if present
        if let Some(profile) = data.get("network_profile") {
            config.network_profile = Some(serde_yaml::from_value(profile.clone())
                .map_err(NetworkConfigError::InvalidYaml)?);
        }

        if let Some(external_access) = data.get("external_access") {
            config.external_access = Some(serde_yaml::from_value(external_access.clone())
                .map_err(NetworkConfigError::InvalidYaml)?);
        }

        Ok(config)
    }

    /// Save configuration to a YAML file
    pub fn to_yaml_file(&self, file_path: &str) -> Result<(), NetworkConfigError> {
        let mut map = serde_yaml::Mapping::new();

        map.insert(
            serde_yaml::Value::String("network".to_string()),
            serde_yaml::to_value(self).map_err(NetworkConfigError::InvalidYaml)?,
        );

        if let Some(profile) = &self.network_profile {
            map.insert(
                serde_yaml::Value::String("network_profile".to_string()),
                serde_yaml::to_value(profile).map_err(NetworkConfigError::InvalidYaml)?,
            );
        }

        if let Some(external_access) = &self.external_access {
            map.insert(
                serde_yaml::Value::String("external_access".to_string()),
                serde_yaml::to_value(external_access).map_err(NetworkConfigError::InvalidYaml)?,
            );
        }

        let yaml_string = serde_yaml::to_string(&serde_yaml::Value::Mapping(map))
            .map_err(NetworkConfigError::InvalidYaml)?;

        std::fs::write(file_path, yaml_string)
            .map_err(|e| NetworkConfigError::FileNotFound(format!("{}: {}", file_path, e)))?;

        Ok(())
    }

    /// Get the default transport configuration
    pub fn get_default_transport(&self) -> Option<&TransportConfig> {
        if let Some(transport_name) = &self.recommended_transport {
            self.transports.iter()
                .find(|t| t.transport_type.to_string().to_lowercase() == transport_name.to_lowercase())
        } else {
            self.transports.first()
        }
    }

    /// Get a transport by type
    pub fn get_transport(&self, transport_type: &TransportType) -> Option<&TransportConfig> {
        self.transports.iter()
            .find(|t| std::mem::discriminant(&t.transport_type) == std::mem::discriminant(transport_type))
    }

    /// Add an agent group
    pub fn add_agent_group(&mut self, group: AgentGroupConfig) {
        self.agent_groups.insert(group.name.clone(), group);
    }

    /// Remove an agent group
    pub fn remove_agent_group(&mut self, group_name: &str) -> Option<AgentGroupConfig> {
        self.agent_groups.remove(group_name)
    }

    /// Add a transport
    pub fn add_transport(&mut self, transport: TransportConfig) {
        self.transports.push(transport);
    }

    /// Remove a transport by type
    pub fn remove_transport(&mut self, transport_type: &TransportType) -> Option<TransportConfig> {
        let index = self.transports.iter()
            .position(|t| std::mem::discriminant(&t.transport_type) == std::mem::discriminant(transport_type));

        if let Some(index) = index {
            Some(self.transports.remove(index))
        } else {
            None
        }
    }
}

impl TransportConfig {
    /// Create a new transport configuration
    pub fn new(transport_type: TransportType, host: String, port: u16) -> Self {
        Self {
            transport_type,
            host,
            port,
            enabled: true,
            config: HashMap::new(),
        }
    }
}

// Helper functions for defaults
fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_true() -> bool {
    true
}

fn default_transports() -> Vec<TransportConfig> {
    let mut transports = vec![
        TransportConfig {
            transport_type: TransportType::Http,
            port: 8700,
            host: default_host(),
            enabled: true,
            config: HashMap::new(),
        },
        TransportConfig {
            transport_type: TransportType::WebSocket,
            port: 8701,
            host: default_host(),
            enabled: true,
            config: HashMap::new(),
        },
    ];

    // Only add gRPC transport if the feature is enabled
    #[cfg(feature = "grpc")]
    transports.push(TransportConfig {
        transport_type: TransportType::Grpc,
        port: 8600,
        host: default_host(),
        enabled: true,
        config: HashMap::new(),
    });

    transports
}

fn default_agent_group() -> String {
    "default".to_string()
}

fn default_max_connections() -> usize {
    1000
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            name: "default-network".to_string(),
            mode: NetworkMode::Centralized,
            node_id: None,
            coordinator_url: None,
            transports: default_transports(),
            network: None,
            agent_groups: HashMap::new(),
            default_agent_group: default_agent_group(),
            requires_password: false,
            max_connections: default_max_connections(),
            network_profile: None,
            mods: Vec::new(),
            manifest_transport: None,
            recommended_transport: None,
            disable_agent_secret_verification: false,
            external_access: None,
            metadata: HashMap::new(),
        }
    }
}

impl Default for NetworkProfile {
    fn default() -> Self {
        Self {
            display_name: None,
            description: None,
            tags: Vec::new(),
            category: None,
            public: false,
            website: None,
            readme: None,
            network_discovery_server: None,
            management_token: None,
            network_id: None,
            metadata: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_config_creation() {
        let config = NetworkConfig::new("test-network".to_string());

        assert_eq!(config.name, "test-network");
        assert_eq!(config.mode, NetworkMode::Centralized);
        assert_eq!(config.default_agent_group, "default");
        assert_eq!(config.max_connections, 1000);
        assert!(!config.requires_password);
        assert_eq!(config.transports.len(), 3);
    }

    #[test]
    fn test_agent_group_management() {
        let mut config = NetworkConfig::new("test".to_string());

        let group = AgentGroupConfig {
            name: "test-group".to_string(),
            description: Some("Test group".to_string()),
            password_hash: None,
            max_agents: Some(10),
            metadata: HashMap::new(),
        };

        config.add_agent_group(group.clone());
        assert!(config.agent_groups.contains_key("test-group"));

        let removed = config.remove_agent_group("test-group");
        assert!(removed.is_some());
        assert!(!config.agent_groups.contains_key("test-group"));
    }

    #[test]
    fn test_transport_management() {
        let mut config = NetworkConfig::new("test".to_string());

        let transport = TransportConfig {
            transport_type: TransportType::Mcp,
            port: 8800,
            host: "localhost".to_string(),
            enabled: true,
            config: HashMap::new(),
        };

        config.add_transport(transport.clone());
        assert_eq!(config.transports.len(), 4);

        let removed = config.remove_transport(&TransportType::Mcp);
        assert!(removed.is_some());
        assert_eq!(config.transports.len(), 3);
    }
}