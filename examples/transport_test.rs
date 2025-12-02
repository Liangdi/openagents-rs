//! Example: Testing transport management in AgentNetwork

use openagents_rs::core::network::AgentNetwork;
use openagents_rs::models::{NetworkConfig, TransportConfig, NetworkMode, TransportType};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Create a network configuration with HTTP and WebSocket transports
    let mut network_config = NetworkConfig::new("test-network".to_string());

    // Add HTTP transport
    let http_transport = TransportConfig {
        transport_type: TransportType::Http,
        host: "127.0.0.1".to_string(),
        port: 8080,
        enabled: true,
        config: HashMap::new(),
    };

    // Add WebSocket transport
    let ws_transport = TransportConfig {
        transport_type: TransportType::WebSocket,
        host: "127.0.0.1".to_string(),
        port: 8081,
        enabled: true,
        config: HashMap::new(),
    };

    network_config.transports.push(http_transport);
    network_config.transports.push(ws_transport);

    // Create the network
    println!("Creating network with 2 transports...");
    let network = AgentNetwork::create(network_config, None).await?;

    // Initialize the network (this should create and start transports)
    println!("Initializing network...");
    network.initialize().await?;

    // Check network status
    println!("Network status: {}", network.is_running().await);
    println!("Network ID: {}", network.network_id());
    println!("Network name: {}", network.network_name());

    // Get transports
    let transports = network.get_transports().await;
    println!("Active transports: {}", transports.len());

    for transport in transports.iter() {
        let t = transport.lock().unwrap();
        println!("  - {} transport (status: {:?})", t.transport_type(), t.status());
    }

    // Get specific transport
    if let Some(http_transport) = network.get_transport_by_type(TransportType::Http).await {
        let t = http_transport.lock().unwrap();
        println!("HTTP transport found with {} clients", t.client_count());
    }

    // Test agent registration
    println!("Testing agent registration...");
    let metadata = openagents_rs::models::AgentMetadata::with_basic_info(
        Some("Test Agent".to_string()),
        Some("A test agent".to_string()),
        Some("llm".to_string()),
    );

    let response = network.register_agent(
        "test-agent".to_string(),
        TransportType::Http,
        metadata,
        "test-cert".to_string(),
        false,
    ).await;

    println!("Agent registration result: {}", response.success);

    // Shutdown
    println!("Shutting down network...");
    network.shutdown().await?;
    println!("Network status after shutdown: {}", network.is_running().await);

    Ok(())
}