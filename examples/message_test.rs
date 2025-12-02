//! Simple Message Test Example
//!
//! This example demonstrates:
//! - Creating a test client that can send messages to agents
//! - Testing bidirectional communication with the OpenAgents network
//! - Verifying that agents can receive and process messages

use openagents_rs::core::client::AgentClient;
use openagents_rs::models::messages::Message;
use serde_json::Value;
use std::collections::HashMap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🧪 Simple Message Test");
    println!("=====================");

    // Create test client
    let mut test_client = AgentClient::new("test-client".to_string());

    // Connect to the OpenAgents network
    println!("\n📡 Connecting to OpenAgents network...");
    match test_client.connect("127.0.0.1", 8700, None).await {
        Ok(_) => {
            println!("✅ Test client connected successfully!");
        }
        Err(e) => {
            eprintln!("❌ Failed to connect test client: {}", e);
            return Err(e);
        }
    }

    // Register the test client
    println!("\n📋 Registering test client...");
    match test_client.register_agent().await {
        Ok(_) => {
            println!("✅ Test client registered successfully!");
        }
        Err(e) => {
            eprintln!("❌ Failed to register test client: {}", e);
            // Continue anyway as registration might not be required
        }
    }

    // Wait a moment for agents to settle
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    // Send a test message to the general channel
    println!("\n📨 Sending test message to general channel...");
    let message_text = "hello from test client";

    match test_client.send_channel_message("general", message_text, None).await {
        Ok(response) => {
            println!("✅ Message sent successfully!");
            println!("   Response: {:?}", response);
        }
        Err(e) => {
            eprintln!("❌ Failed to send message: {}", e);
        }
    }

    // Send another test message
    println!("\n📨 Sending another test message...");
    let message_text = "help test";

    match test_client.send_channel_message("general", message_text, None).await {
        Ok(response) => {
            println!("✅ Second message sent successfully!");
            println!("   Response: {:?}", response);
        }
        Err(e) => {
            eprintln!("❌ Failed to send second message: {}", e);
        }
    }

    // Wait for messages to be processed
    println!("\n⏳ Waiting for agent to process messages...");
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

    // Check event history
    println!("\n📋 Checking event history...");
    let events = test_client.get_event_history().await;
    println!("   Total events in history: {}", events.len());

    for (i, event) in events.iter().enumerate() {
        println!("   Event {}: {} from {} at {}",
            i + 1,
            event.event_name,
            event.source_id,
            event.timestamp.format("%H:%M:%S")
        );
    }

    // Test direct message to greeter agent
    println!("\n📨 Sending direct message to greeter agent...");

    // Create a direct message event
    let mut direct_message_event = openagents_rs::models::event::Event::new(
        "direct.message".to_string(),
        "test-client".to_string()
    );

    direct_message_event = direct_message_event
        .to("greeter".to_string())
        .add_payload("message".to_string(), serde_json::json!({
            "text": "Hello greeter agent!",
            "timestamp": chrono::Utc::now().to_rfc3339()
        }));

    match test_client.send_event(direct_message_event).await {
        Ok(response) => {
            println!("✅ Direct message sent successfully!");
            println!("   Response: {:?}", response);
        }
        Err(e) => {
            eprintln!("❌ Failed to send direct message: {}", e);
        }
    }

    // Wait for processing
    println!("\n⏳ Waiting for final message processing...");
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

    // Final event history check
    println!("\n📋 Final event history...");
    let events = test_client.get_event_history().await;
    println!("   Total events in history: {}", events.len());

    // Disconnect
    println!("\n🔌 Disconnecting test client...");
    if let Err(e) = test_client.disconnect().await {
        eprintln!("⚠️  Warning: Failed to disconnect cleanly: {}", e);
    }

    println!("\n✅ Message test completed!");
    println!("💡 Check the agent demo output to see if messages were received and processed.");

    Ok(())
}