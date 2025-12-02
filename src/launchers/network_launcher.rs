//! Enhanced OpenAgents Network Launcher for Milestone 1
//!
//! This module provides functionality for launching enhanced agent networks
//! with transport and topology abstractions.

use std::path::Path;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{error, info, warn};
use anyhow::{Result, Context};
use clap::Parser;

use crate::core::network::AgentNetwork;
use crate::models::network_config::{NetworkConfig, NetworkMode, TransportType};

/// Command line arguments for network launcher
#[derive(Parser, Debug)]
#[command(name = "network-launcher")]
#[command(about = "Enhanced OpenAgents Network Launcher")]
pub struct NetworkLauncherArgs {
    /// Path to network configuration file
    #[arg(short, long)]
    pub config: Option<String>,

    /// Path to workspace directory for persistent storage
    #[arg(long)]
    pub workspace: Option<String>,

    /// Runtime in seconds (default: run indefinitely)
    #[arg(long)]
    pub runtime: Option<u64>,

    /// Create example configuration files
    #[arg(long)]
    pub create_examples: bool,
}

/// Network launcher for launching OpenAgents networks
pub struct NetworkLauncher {
    config_path: Option<String>,
    workspace_path: Option<String>,
    runtime: Option<Duration>,
}

impl NetworkLauncher {
    /// Create a new network launcher
    pub fn new(
        config_path: Option<String>,
        workspace_path: Option<String>,
        runtime: Option<u64>,
    ) -> Self {
        Self {
            config_path,
            workspace_path,
            runtime: runtime.map(Duration::from_secs),
        }
    }

    /// Create a network launcher from command line arguments
    pub fn from_args(args: NetworkLauncherArgs) -> Self {
        Self::new(args.config, args.workspace, args.runtime)
    }

    /// Launch a network
    pub async fn launch(&self) -> Result<()> {
        // Validate arguments
        if self.config_path.is_none() && self.workspace_path.is_none() {
            return Err(anyhow::anyhow!("Either --config or --workspace must be provided"));
        }

        // Set up signal handlers
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();

        tokio::spawn(async move {
            #[cfg(unix)]
            {
                use tokio::signal::unix::{signal, SignalKind};
                let mut sigterm = signal(SignalKind::terminate()).expect("Failed to setup SIGTERM handler");
                let mut sigint = signal(SignalKind::interrupt()).expect("Failed to setup SIGINT handler");

                tokio::select! {
                    _ = sigterm.recv() => {
                        info!("Received SIGTERM signal");
                    }
                    _ = sigint.recv() => {
                        info!("Received SIGINT signal");
                    }
                }
            }

            #[cfg(not(unix))]
            {
                let _ = signal::ctrl_c().await;
                info!("Received Ctrl+C signal");
            }

            let _ = shutdown_tx.send(());
        });

        let mut network = None;
        let result: Result<()> = {
            // Create network with workspace support
            if let Some(ref workspace_path) = self.workspace_path {
                info!("Using workspace directory: {}", workspace_path);
                let config = self.load_config().await.context("Failed to load configuration")?;
                network = Some(AgentNetwork::create(config, Some(workspace_path.clone())).await
                    .context("Failed to create network with workspace")?);
            } else {
                info!("Creating network with temporary workspace");
                let config = self.load_config().await.context("Failed to load configuration")?;
                network = Some(AgentNetwork::create(config, None).await
                    .context("Failed to create network")?);
            }

            let network = network.as_ref().unwrap();

            info!("Created network: {}", network.network_name());

            // Note: get_loaded_mods() not available in current implementation
            // TODO: Implement mod tracking when available
            info!("Network mods loaded (placeholder)");

            // Log workspace information
            if let Some(workspace_manager) = network.workspace_manager() {
                info!("Workspace manager available");
            } else {
                info!("No workspace manager (temporary workspace)");
            }

            // Initialize network
            network.initialize().await
                .context("Failed to initialize network")?;

            let network_name = network.network_name();
            info!("Network '{}' started successfully", network_name);

            // Log network mode and transport information
            let config = network.config();
            info!("Network mode: {:?}", config.mode);

            // Log transport information
            for transport in &config.transports {
                let transport_type = &transport.transport_type;
                let port = transport.port;
                let host = &transport.host;
                info!("Transport {}: {}:{}", transport_type, host, port);
            }

            // Print network statistics
            match network.get_network_stats().await {
                Ok(stats) => info!("Network statistics: {:?}", stats),
                Err(e) => warn!("Failed to get network statistics: {}", e),
            }

            // Run network
            if let Some(runtime) = self.runtime {
                info!("Running network for {} seconds", runtime.as_secs());
                let sleep_fut = sleep(runtime);
                tokio::select! {
                    _ = sleep_fut => {
                        info!("Runtime completed");
                    }
                    _ = &mut shutdown_rx => {
                        info!("Received shutdown signal");
                    }
                }
            } else {
                info!("Running network indefinitely (Ctrl+C to stop)");
                tokio::select! {
                    _ = &mut shutdown_rx => {
                        info!("Received shutdown signal");
                    }
                }
            }
            Ok(())
        };

        // Cleanup
        if let Some(network) = network {
            info!("Shutting down network...");
            if let Err(e) = network.shutdown().await {
                error!("Error during shutdown: {}", e);
            } else {
                info!("Network shutdown complete");
            }
        }

        result
    }

    /// Load network configuration from file
    async fn load_config(&self) -> Result<NetworkConfig> {
        if let Some(ref config_path) = self.config_path {
            self.load_config_from_file(config_path).await
        } else if let Some(ref workspace_path) = self.workspace_path {
            // Try to auto-discover config in workspace
            let config_path = format!("{}/network.yaml", workspace_path);
            if Path::new(&config_path).exists() {
                self.load_config_from_file(&config_path).await
            } else {
                // Create default config if none found
                warn!("No config file found in workspace, creating default configuration");
                Ok(NetworkConfig::default())
            }
        } else {
            Ok(NetworkConfig::default())
        }
    }

    /// Load network configuration from a YAML file
    async fn load_config_from_file(&self, config_path: &str) -> Result<NetworkConfig> {
        let config_content = tokio::fs::read_to_string(config_path)
            .await
            .with_context(|| format!("Failed to read configuration file: {}", config_path))?;

        let config: NetworkConfig = serde_yaml::from_str(&config_content)
            .with_context(|| format!("Failed to parse configuration file: {}", config_path))?;

        Ok(config)
    }

    /// Create example configuration files for different network modes
    pub async fn create_example_configs() -> Result<()> {
        // Centralized server config
        let server_config = create_centralized_server_config(
            "CentralizedServer".to_string(),
            "0.0.0.0".to_string(),
            8570,
        );

        let server_yaml = serde_yaml::to_string(&server_config)
            .context("Failed to serialize centralized server config")?;
        tokio::fs::write("centralized_server.yaml", server_yaml)
            .await
            .context("Failed to write centralized_server.yaml")?;
        info!("Created centralized_server.yaml");

        // Centralized client config
        let client_config = create_centralized_client_config(
            "CentralizedClient".to_string(),
            "ws://localhost:8570".to_string(),
        );

        let client_yaml = serde_yaml::to_string(&client_config)
            .context("Failed to serialize centralized client config")?;
        tokio::fs::write("centralized_client.yaml", client_yaml)
            .await
            .context("Failed to write centralized_client.yaml")?;
        info!("Created centralized_client.yaml");

        // Decentralized config
        let p2p_config = create_decentralized_config(
            "DecentralizedP2P".to_string(),
            "0.0.0.0".to_string(),
            0, // Random port
            vec![
                "/ip4/127.0.0.1/tcp/4001/p2p/QmBootstrap1".to_string(),
                "/ip4/127.0.0.1/tcp/4002/p2p/QmBootstrap2".to_string(),
            ],
            TransportType::Libp2p,
        );

        let p2p_yaml = serde_yaml::to_string(&p2p_config)
            .context("Failed to serialize decentralized config")?;
        tokio::fs::write("decentralized_p2p.yaml", p2p_yaml)
            .await
            .context("Failed to write decentralized_p2p.yaml")?;
        info!("Created decentralized_p2p.yaml");

        Ok(())
    }
}

/// Create a centralized server configuration
pub fn create_centralized_server_config(
    network_name: String,
    host: String,
    port: u16,
) -> NetworkConfig {
    NetworkConfig {
        name: network_name,
        mode: NetworkMode::Centralized,
        transports: vec![
            crate::models::network_config::TransportConfig {
                transport_type: TransportType::Http,
                port,
                host,
                enabled: true,
                config: std::collections::HashMap::new(),
            },
        ],
        ..Default::default()
    }
}

/// Create a centralized client configuration
pub fn create_centralized_client_config(
    network_name: String,
    coordinator_url: String,
) -> NetworkConfig {
    NetworkConfig {
        name: network_name,
        mode: NetworkMode::Centralized,
        coordinator_url: Some(coordinator_url),
        transports: vec![],
        ..Default::default()
    }
}

/// Create a decentralized configuration
pub fn create_decentralized_config(
    network_name: String,
    host: String,
    port: u16,
    bootstrap_nodes: Vec<String>,
    transport_type: TransportType,
) -> NetworkConfig {
    let mut config = std::collections::HashMap::new();
    config.insert("bootstrap_nodes".to_string(), serde_json::Value::Array(
        bootstrap_nodes.into_iter()
            .map(serde_json::Value::String)
            .collect()
    ));

    NetworkConfig {
        name: network_name,
        mode: NetworkMode::Decentralized,
        transports: vec![
            crate::models::network_config::TransportConfig {
                transport_type,
                port,
                host,
                enabled: true,
                config,
            },
        ],
        ..Default::default()
    }
}

/// Default host for transports
fn default_host() -> String {
    "0.0.0.0".to_string()
}

/// Default enabled value
fn default_true() -> bool {
    true
}

/// Main function to run the network launcher
pub async fn run_network_launcher() -> Result<()> {
    let args = NetworkLauncherArgs::parse();

    if args.create_examples {
        NetworkLauncher::create_example_configs().await?;
        return Ok(());
    }

    let launcher = NetworkLauncher::from_args(args);
    launcher.launch().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_network_launcher_creation() {
        let launcher = NetworkLauncher::new(
            Some("test.yaml".to_string()),
            Some("/tmp/workspace".to_string()),
            Some(60),
        );

        assert_eq!(launcher.config_path, Some("test.yaml".to_string()));
        assert_eq!(launcher.workspace_path, Some("/tmp/workspace".to_string()));
        assert_eq!(launcher.runtime.unwrap().as_secs(), 60);
    }

    #[tokio::test]
    async fn test_create_example_configs() {
        // Create example configs in a temporary directory
        let temp_dir = tempfile::TempDir::new().unwrap();
        let current_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(&temp_dir).unwrap();

        let result = NetworkLauncher::create_example_configs().await;
        assert!(result.is_ok());

        // Check that files were created
        assert!(temp_dir.path().join("centralized_server.yaml").exists());
        assert!(temp_dir.path().join("centralized_client.yaml").exists());
        assert!(temp_dir.path().join("decentralized_p2p.yaml").exists());

        std::env::set_current_dir(current_dir).unwrap();
    }

    #[test]
    fn test_create_centralized_server_config() {
        let config = create_centralized_server_config(
            "TestServer".to_string(),
            "127.0.0.1".to_string(),
            8080,
        );

        assert_eq!(config.name, "TestServer");
        assert_eq!(config.mode, NetworkMode::Centralized);
        assert_eq!(config.transports.len(), 1);
        assert_eq!(config.transports[0].port, 8080);
        assert_eq!(config.transports[0].host, "127.0.0.1");
        assert_eq!(config.transports[0].transport_type, TransportType::Http);
    }

    #[test]
    fn test_create_decentralized_config() {
        let config = create_decentralized_config(
            "TestP2P".to_string(),
            "0.0.0.0".to_string(),
            4001,
            vec!["/ip4/127.0.0.1/tcp/4001/p2p/QmTest".to_string()],
            TransportType::Libp2p,
        );

        assert_eq!(config.name, "TestP2P");
        assert_eq!(config.mode, NetworkMode::Decentralized);
        assert_eq!(config.transports.len(), 1);
        assert_eq!(config.transports[0].port, 4001);
        assert_eq!(config.transports[0].transport_type, TransportType::Libp2p);
    }
}