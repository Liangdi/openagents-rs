//! Example: Simple Agent Client
//!
//! This example demonstrates how to create a simple agent client
//! that connects to an OpenAgents network server.

use openagents_rs::core::AgentClient;
use openagents_rs::models::{Event, EventResponse};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    println!("🤖 Simple Agent Client Example");
    println!("=============================");

    // Create an agent client
    let mut client = AgentClient::new("simple-client".to_string());

    // Connect to the network server
    println!("📡 Connecting to network server at 127.0.0.1:8703...");
    match client.connect("127.0.0.1", 8703, Some("http")).await {
        Ok(()) => println!("✅ Connected successfully!"),
        Err(e) => {
            println!("❌ Failed to connect: {}", e);
            println!();
            println!("💡 Make sure the network server is running:");
            println!("   cargo run --example network_server --features http,websocket");
            return Err(e);
        }
    }

    println!("📊 Client Information:");
    println!("  - Agent ID: {}", client.agent_id());
    println!("  - Server Host: {}", client.server_host().await);
    println!("  - Server Port: {}", client.server_port().await);
    println!("  - Connected: {}", client.is_connected().await);
    println!();

    // Send a test event
    println!("📤 Sending test event...");
    let test_event = Event::new("agent.ping".to_string(), client.agent_id().to_string())
        .add_payload("message".to_string(), serde_json::json!("Hello from simple client!"));

    match client.send_event(test_event).await {
        Ok(response) => {
            println!("✅ Event sent successfully!");
            println!("📥 Response: {}", response.success);
            if let Some(data) = response.data {
                println!("📝 Data: {}", data);
            }
        }
        Err(e) => {
            println!("❌ Failed to send event: {}", e);
        }
    }

    println!();
    println!("💡 Try running the agent_demo example to see real interaction:");
    println!("   cargo run --example agent_demo --features http,websocket");
    println!();

    // Disconnect
    println!("📡 Disconnecting from server...");
    client.disconnect().await?;
    println!("✅ Disconnected successfully");

    Ok(())
}