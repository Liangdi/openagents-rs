//! Agent Demo Example (Simple Version)
//!
//! This example demonstrates a basic agent that can connect to a network
//! and respond to simple events. This is a simplified version that focuses
//! on core functionality without complex dependencies.

use openagents_rs::agents::worker_agent::WorkerAgent;
use openagents_rs::models::agent_config::AgentConfig;
use openagents_rs::models::{Event, EventResponse};
use tokio::time::{sleep, Duration};
use anyhow::Result;

/// A simple agent that can connect to a network and process events
struct SimpleAgent {
    /// The underlying worker agent
    agent: WorkerAgent,
    /// Agent ID
    agent_id: String,
}

impl SimpleAgent {
    /// Create a new SimpleAgent
    fn new(agent_id: &str) -> Self {
        let mut agent_config = AgentConfig::new(
            "You are a simple agent that can process basic events and respond to messages.".to_string(),
            "gpt-4o-mini".to_string(),
        );
        agent_config.provider = Some(openagents_rs::models::LLMProviderType::OpenAI);
        agent_config.max_iterations = 5;
        agent_config.react_to_all_messages = true;

        let agent = WorkerAgent::new(agent_id.to_string(), agent_config);

        Self {
            agent,
            agent_id: agent_id.to_string(),
        }
    }

    /// Start the agent and connect to the network
    async fn start(&mut self, network_host: &str, network_port: u16) -> Result<()> {
        println!("🤖 {} starting up...", self.agent_id);

        // Start the underlying agent
        self.agent.start(network_host, network_port).await?;

        println!("✅ {} started successfully!", self.agent_id);
        Ok(())
    }

    /// Wait for the agent to stop
    async fn wait_for_stop(&self) {
        println!("⏳ {} is running... Press Ctrl+C to stop", self.agent_id);
        self.agent.wait_for_stop().await;
    }

    /// Process a simple event
    async fn process_event(&self, event: Event) -> Result<EventResponse> {
        println!("📨 Processing event: {}", event.event_name);

        // Extract message if present
        if let Some(message_value) = event.payload.get("message") {
            if let Some(message_text) = message_value.as_str() {
                println!("💬 Message: {}", message_text);

                // Simple response logic
                if message_text.to_lowercase().contains("hello") {
                    return Ok(EventResponse::success(format!("Hello back from {}! 👋", self.agent_id)));
                } else if message_text.to_lowercase().contains("help") {
                    return Ok(EventResponse::success(format!("I'm {}! I can respond to simple messages.", self.agent_id)));
                }
            }
        }

        Ok(EventResponse::success(format!("{} processed the event", self.agent_id)))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🤖 Simple Agent Demo");
    println!("====================");

    // Create the agent
    let mut agent = SimpleAgent::new("simple_demo");

    // Network connection parameters
    let network_host = "localhost";
    let network_port = 8700;

    println!("\n📡 Network Configuration:");
    println!("  Host: {}", network_host);
    println!("  Port: {}", network_port);
    println!("  Agent ID: simple_demo");

    // Start the agent
    match agent.start(network_host, network_port).await {
        Ok(_) => {
            println!("\n🎉 Simple agent started successfully!");
            println!("💡 Try sending events to the agent:");
            println!("   - Messages containing 'hello'");
            println!("   - Messages containing 'help'");
            println!("\n⏹️  Press Ctrl+C to stop the agent");

            // Wait for the agent to stop (or Ctrl+C)
            agent.wait_for_stop().await;
        }
        Err(e) => {
            eprintln!("❌ Failed to start agent: {}", e);
            eprintln!("\n💡 Make sure an OpenAgents network is running:");
            eprintln!("   openagents network start --port {}", network_port);
            return Err(e);
        }
    }

    println!("\n👋 Simple agent stopped. Goodbye!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use openagents_rs::models::{Event};

    #[test]
    fn test_agent_creation() {
        let agent = SimpleAgent::new("test_agent");
        assert_eq!(agent.agent_id, "test_agent");
    }

    #[tokio::test]
    async fn test_hello_response() {
        let agent = SimpleAgent::new("test_agent");

        let event = Event::new("message.test".to_string(), "user".to_string())
            .add_payload("message".to_string(), serde_json::json!("hello world"));

        let response = agent.process_event(event).await.unwrap();
        assert!(response.success);
        assert!(response.message.contains("Hello back"));
    }

    #[tokio::test]
    async fn test_help_response() {
        let agent = SimpleAgent::new("test_agent");

        let event = Event::new("message.test".to_string(), "user".to_string())
            .add_payload("message".to_string(), serde_json::json!("I need help"));

        let response = agent.process_event(event).await.unwrap();
        assert!(response.success);
        assert!(response.message.contains("help"));
    }

    #[tokio::test]
    async fn test_generic_response() {
        let agent = SimpleAgent::new("test_agent");

        let event = Event::new("message.test".to_string(), "user".to_string())
            .add_payload("message".to_string(), serde_json::json!("random message"));

        let response = agent.process_event(event).await.unwrap();
        assert!(response.success);
        assert!(response.message.contains("processed the event"));
    }
}