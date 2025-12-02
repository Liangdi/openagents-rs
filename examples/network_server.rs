//! Example: Simple Network Server
//!
//! This example demonstrates how to create a simple OpenAgents network server
//! that agents can connect to.

use openagents_rs::core::AgentNetwork;
use openagents_rs::models::{TransportConfig, TransportType, NetworkConfig, NetworkMode};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    println!("🚀 Starting OpenAgents Network Server");
    println!("====================================");

    // Create a network configuration without default transports
    let mut network_config = NetworkConfig {
        name: "demo-network".to_string(),
        mode: NetworkMode::Centralized,
        node_id: None,
        transports: Vec::new(), // Start with empty transports
        network: None,
        agent_groups: HashMap::new(),
        default_agent_group: "default".to_string(),
        requires_password: false,
        max_connections: 1000,
        network_profile: None,
        external_access: None,
        mods: Vec::new(),
        manifest_transport: None,
        recommended_transport: None,
        disable_agent_secret_verification: false,
        metadata: HashMap::new(),
    };

    // Add HTTP transport on port 8703
    network_config.add_transport(TransportConfig {
        transport_type: TransportType::Http,
        host: "127.0.0.1".to_string(),
        port: 8703,
        enabled: true,
        config: HashMap::new(),
    });

    // Add WebSocket transport on port 8704
    network_config.add_transport(TransportConfig {
        transport_type: TransportType::WebSocket,
        host: "127.0.0.1".to_string(),
        port: 8704,
        enabled: true,
        config: HashMap::new(),
    });

    // Create the network
    println!("📡 Creating network with HTTP transport on port 8703 and WebSocket on port 8704...");
    let network = AgentNetwork::create(network_config, None).await?;

    // Initialize the network (this starts the transports)
    println!("🔧 Initializing network...");
    network.initialize().await?;

    println!("✅ Network started successfully!");
    println!();
    println!("📊 Network Information:");
    println!("  - Network ID: {}", network.network_id());
    println!("  - Network Name: {}", network.network_name());
    println!("  - Status: {}", if network.is_running().await { "Running" } else { "Stopped" });
    println!();
    println!("🌐 Available Endpoints:");
    println!("  - HTTP: http://127.0.0.1:8703/events");
    println!("  - WebSocket: ws://127.0.0.1:8704/events");
    println!();
    println!("💡 Agent clients can now connect using:");
    println!("  - HTTP: Host=127.0.0.1, Port=8700, Transport=http");
    println!("  - WebSocket: Host=127.0.0.1, Port=8701, Transport=websocket");
    println!();
    println!("⏹️  Press Ctrl+C to stop the server");
    println!();

    // Wait for shutdown signal
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::mpsc::unbounded_channel::<()>();

    // Handle Ctrl+C
    tokio::spawn(async move {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{signal, SignalKind};
            let mut sigint = signal(SignalKind::interrupt()).unwrap();
            sigint.recv().await;
            let _ = shutdown_tx.send(());
        }

        #[cfg(not(unix))]
        {
            tokio::signal::ctrl_c().await.expect("Failed to install Ctrl+C handler");
            let _ = shutdown_tx.send(());
        }
    });

    // Wait for shutdown
    shutdown_rx.recv().await;

    println!();
    println!("🛑 Shutting down network...");
    network.shutdown().await?;

    println!("✅ Network server stopped successfully");
    Ok(())
}