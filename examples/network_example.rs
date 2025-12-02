//! Network Example
//!
//! This example demonstrates how to create and manage an OpenAgents network
//! with multiple agents using different transports.

use openagents_rs::*;
use openagents_rs::models::{NetworkConfig, TransportType, AgentMetadata};
use openagents_rs::models::event::{Event, EventVisibility};
use openagents_rs::core::{AgentNetwork, WorkspaceManager};
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🌐 Network Example");
    println!("==================");

    // Create a network configuration
    let mut network_config = NetworkConfig::new("ExampleNetwork".to_string());

    // Add transport configurations
    network_config.add_transport(openagents_rs::models::TransportConfig {
        transport_type: TransportType::Http,
        port: 8700,
        host: "localhost".to_string(),
        enabled: true,
        config: std::collections::HashMap::new(),
    });

    network_config.add_transport(openagents_rs::models::TransportConfig {
        transport_type: TransportType::WebSocket,
        port: 8701,
        host: "localhost".to_string(),
        enabled: true,
        config: std::collections::HashMap::new(),
    });

    println!("✅ Created network configuration with HTTP and WebSocket transports");

    // Create and initialize the network
    let network = AgentNetwork::create(network_config, None).await?;

    println!("🚀 Initializing network...");
    network.initialize().await?;

    println!("✅ Network '{}' started successfully!", network.network_name());

    // Create agent metadata for different types of agents
    let chat_agent_metadata = AgentMetadata::with_basic_info(
        Some("ChatBot".to_string()),
        Some("A conversational AI agent".to_string()),
        Some("llm".to_string()),
    )
        .add_capability("text_generation".to_string())
        .add_capability("conversation".to_string())
        .with_group("chat".to_string());

    let data_agent_metadata = AgentMetadata::with_basic_info(
        Some("DataProcessor".to_string()),
        Some("Data analysis and processing agent".to_string()),
        Some("tool".to_string()),
    )
        .add_capability("data_analysis".to_string())
        .add_capability("csv_processing".to_string())
        .with_group("data".to_string());

    println!("✅ Created agent metadata for ChatBot and DataProcessor");

    // Register agents with the network
    println!("\n🤖 Registering agents...");

    // Register chat agent
    let chat_response = network.register_agent(
        "chatbot".to_string(),
        TransportType::Http,
        chat_agent_metadata,
        "cert_chatbot_123".to_string(),
        false,
    ).await;

    if chat_response.success {
        println!("✅ ChatBot agent registered successfully");
    } else {
        println!("❌ Failed to register ChatBot: {}", chat_response.message);
    }

    // Register data processor agent
    let data_response = network.register_agent(
        "dataprocessor".to_string(),
        TransportType::WebSocket,
        data_agent_metadata,
        "cert_data_456".to_string(),
        false,
    ).await;

    if data_response.success {
        println!("✅ DataProcessor agent registered successfully");
    } else {
        println!("❌ Failed to register DataProcessor: {}", data_response.message);
    }

    // Simulate network activity
    println!("\n📊 Network statistics:");
    let network_stats = network.get_network_stats().await?;

    println!("  - Network ID: {}", network_stats.network_id);
    println!("  - Agent Count: {}", network_stats.agent_count);
    println!("  - Is Running: {}", network_stats.is_running);
    println!("  - Uptime: {:.2} seconds", network_stats.uptime_seconds);

    // List registered agents
    println!("\n🤖 Registered agents:");
    let agents = network.get_agents().await;
    for (agent_id, connection) in agents.iter() {
        println!("  - {}: {} (transport: {:?})",
                 agent_id,
                 connection.metadata.display_name.as_ref().unwrap_or(&agent_id.clone()),
                 connection.transport_type
        );
    }

    // Simulate inter-agent communication
    println!("\n💬 Simulating inter-agent communication...");

    // Create a message from chatbot to dataprocessor
    let message_event = Event::new("message.send".to_string(), "chatbot".to_string())
        .to("dataprocessor".to_string())
        .add_payload("message".to_string(), serde_json::json!("Please analyze this dataset"))
        .add_payload("data".to_string(), serde_json::json!({
            "type": "sales_data",
            "records": 1500,
            "format": "csv"
        }));

    let response = network.process_external_event(message_event).await?;
    if response.success {
        println!("✅ Message sent from ChatBot to DataProcessor");
    }

    // Create a broadcast announcement
    let broadcast_event = Event::new("system.announcement".to_string(), "system".to_string())
        .with_visibility(EventVisibility::Public)
        .add_payload("message".to_string(), serde_json::json!("Welcome to the network!"));

    let broadcast_response = network.process_external_event(broadcast_event).await?;
    if broadcast_response.success {
        println!("✅ Broadcast announcement sent to all agents");
    }

    // Wait a bit to show the network running
    println!("\n⏳ Network running for 3 seconds...");
    sleep(Duration::from_secs(3)).await;

    // Shutdown the network gracefully
    println!("\n🛑 Shutting down network...");
    network.shutdown().await?;

    println!("✅ Network shutdown completed successfully!");
    println!("🎉 Network example completed!");

    Ok(())
}