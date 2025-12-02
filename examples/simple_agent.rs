//! Simple Agent Example
//!
//! This example demonstrates how to create a basic agent using OpenAgents-Rs
//! that can send and receive messages.

use openagents_rs::*;
use openagents_rs::agents::simple_agent::SimpleAutoAgent;
use openagents_rs::models::agent_config::AgentConfig;
use openagents_rs::models::{Event, EventContext, EventResponse};
use openagents_rs::config::prompt_templates::*;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🤖 Simple Agent Example");
    println!("=====================");

    // Create a simple agent configuration
    let agent_config = AgentConfig::new(
        "You are a friendly AI assistant named Alex. Respond to messages politely and helpfully.".to_string(),
        "gpt-4".to_string(),
    );

    println!("✅ Created agent configuration for Alex");

    // Create a simple agent
    let mut agent = SimpleAutoAgent::new("alex".to_string());

    println!("✅ Created simple agent: {}", agent.agent_id());

    // Simulate receiving and processing events
    println!("\n📨 Processing messages...");

    // Example 1: Direct message
    let direct_event = Event::new("message.direct".to_string(), "user1".to_string())
        .to("alex".to_string())
        .add_payload("message".to_string(), serde_json::json!("Hello, how are you?"));

    let context = EventContext::new(direct_event, "alex".to_string());

    println!("📨 Received direct message: {:?}", context.event.get_payload::<String>("message"));

    // Process the event
    agent.react(context).await?;

    // Example 2: Channel message
    let channel_event = Event::new("message.channel".to_string(), "user2".to_string())
        .add_payload("channel".to_string(), serde_json::json!("general"))
        .add_payload("message".to_string(), serde_json::json!("Good morning everyone!"));

    let channel_context = EventContext::new(channel_event, "alex".to_string());

    println!("📨 Received channel message: {:?}", channel_context.event.get_payload::<String>("message"));

    // Process the channel message
    agent.react(channel_context).await?;

    // Example 3: System event
    let system_event = Event::new("system.broadcast".to_string(), "system".to_string())
        .add_payload("announcement".to_string(), serde_json::json!("System maintenance at 2 AM"));

    let system_context = EventContext::new(system_event, "alex".to_string());

    println!("📨 Received system message: {:?}", system_context.event.get_payload::<String>("announcement"));

    // Process the system event
    agent.react(system_context).await?;

    println!("\n✅ All messages processed successfully!");
    println!("🎉 Simple agent example completed!");

    Ok(())
}