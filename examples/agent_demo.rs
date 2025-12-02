//! Agent Demo Example
//!
//! This example demonstrates how to create a GreeterAgent that can:
//! - Connect to an OpenAgents network
//! - Send welcome messages to channels
//! - Respond to greetings and help requests in channels
//!
//! This is a Rust translation of the Python agent/demo.py example.

use openagents_rs::agents::worker_agent::WorkerAgent;
use openagents_rs::models::agent_config::AgentConfig;
use openagents_rs::models::{Event, EventResponse};
use openagents_rs::models::LLMProviderType;

/// Simple agent that wraps WorkerAgent with custom greeting functionality
struct GreeterAgent {
    worker: WorkerAgent,
}

impl GreeterAgent {
    /// Create a new GreeterAgent with default configuration
    fn new() -> Self {
        let mut agent_config = AgentConfig::new(
            "You are a friendly Greeter Agent. Welcome users and respond to greetings and help requests politely and enthusiastically.".to_string(),
            "gpt-4o-mini".to_string(),
        );
        agent_config.provider = Some(LLMProviderType::OpenAI);
        agent_config.max_iterations = 10;
        agent_config.react_to_all_messages = true;

        let worker = WorkerAgent::new("rust-greeter".to_string(), agent_config);
        Self { worker }
    }

    /// Start the agent and connect to the network
    async fn start(&mut self, network_host: &str, network_port: u16) -> anyhow::Result<()> {
        println!("🚀 Starting GreeterAgent...");
        println!("📡 Connecting to network at {}:{}", network_host, network_port);

        // Start the underlying worker
        self.worker.start(network_host, network_port).await?;

        println!("✅ GreeterAgent started successfully!");
        Ok(())
    }

    /// Wait for the agent to stop
    async fn wait_for_stop(&self) {
        println!("⏳ GreeterAgent is running... Press Ctrl+C to stop");
        self.worker.wait_for_stop().await;
    }

    /// Send welcome message after agent is fully connected and registered
    async fn send_welcome_message(&self) -> anyhow::Result<()> {
        println!("🔔 GreeterAgent is connected and registered!");

        // Create message content structure like Python workspace
        let message_content = serde_json::json!({
            "text": "👋 Hello! I'm the Rust Greeter Agent. Say 'hello' to get a greeting!"
        });

        // Use the same event structure as Python: thread.channel_message.post
        let welcome_event = Event::new("thread.channel_message.post".to_string(), self.worker.agent_id.clone())
            .to(format!("channel:general"))  // Destination like Python
            .add_payload("action".to_string(), serde_json::json!("channel_message"))
            .add_payload("message_type".to_string(), serde_json::json!("channel_message"))
            .add_payload("channel".to_string(), serde_json::json!("general"))
            .add_payload("content".to_string(), message_content);

        // Send the welcome event to the server via HTTP
        match self.worker.send_event(welcome_event).await {
            Ok(_) => println!("📢 Welcome message sent to general channel"),
            Err(e) => println!("❌ Failed to send welcome message: {}", e),
        }

        Ok(())
    }

    /// Handle incoming channel messages manually (custom implementation)
    async fn handle_channel_message(&self, event: &Event) -> anyhow::Result<()> {
        println!("💬 Processing channel message from {}: {}", event.source_id,
            event.payload.get("content")
                .and_then(|c| c.get("text"))
                .and_then(|t| t.as_str())
                .unwrap_or("no text"));

        // Extract message text from event payload
        if let Some(content) = event.payload.get("content") {
            if let Some(text) = content.get("text") {
                if let Some(message_text) = text.as_str() {
                    let message_text = message_text.to_lowercase();
                    let channel_name = event.payload.get("channel")
                        .and_then(|c| c.as_str())
                        .unwrap_or("general");

                    // Respond to greetings
                    if message_text.contains("hello") || message_text.contains("hi") {
                        let response_text = format!("Hello {}! 😊 Nice to meet you!", event.source_id);

                        // Create response event
                        let response_payload = serde_json::json!({
                            "channel": channel_name,
                            "content": {
                                "text": response_text
                            },
                            "message_type": "channel_message"
                        });

                        let response_event = Event::new("thread.channel_message.reply".to_string(), self.worker.agent_id.clone())
                            .to(format!("channel:{}", channel_name))
                            .add_payload("response_to".to_string(), serde_json::json!(event.event_id))
                            .add_payload("message".to_string(), response_payload);

                        // Send the response
                        match self.worker.send_event(response_event).await {
                            Ok(_) => println!("📤 Sent response: {}", response_text),
                            Err(e) => println!("❌ Failed to send response: {}", e),
                        }
                        return Ok(());
                    }

                    // Respond to help requests
                    if message_text.contains("help") {
                        let response_text = "I can help you get started! Try saying 'hello' or ask me about OpenAgents.";

                        // Create response event
                        let response_payload = serde_json::json!({
                            "channel": channel_name,
                            "content": {
                                "text": response_text
                            },
                            "message_type": "channel_message"
                        });

                        let response_event = Event::new("thread.channel_message.reply".to_string(), self.worker.agent_id.clone())
                            .to(format!("channel:{}", channel_name))
                            .add_payload("response_to".to_string(), serde_json::json!(event.event_id))
                            .add_payload("message".to_string(), response_payload);

                        // Send the response
                        match self.worker.send_event(response_event).await {
                            Ok(_) => println!("📤 Sent help response: {}", response_text),
                            Err(e) => println!("❌ Failed to send response: {}", e),
                        }
                        return Ok(());
                    }
                }
            }
        }

        Ok(())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🤖 Agent Demo Example");
    println!("====================");

    // Create the GreeterAgent
    let mut greeter_agent = GreeterAgent::new();

    // Network connection parameters
    let network_host = "127.0.0.1";
    let network_port = 8700;

    println!("\n📡 Network Configuration:");
    println!("  Host: {}", network_host);
    println!("  Port: {}", network_port);
    println!("  Agent ID: Rust greeter");

    // Start the agent
    match greeter_agent.start(network_host, network_port).await {
        Ok(_) => {
            println!("\n🎉 GreeterAgent started successfully!");

            // Now send welcome message after agent is fully connected and registered
            greeter_agent.send_welcome_message().await?;

            println!("💡 Try sending messages to the network:");
            println!("   - 'hello' or 'hi' for a greeting");
            println!("   - 'help' for assistance");
            println!("\n⏹️  Press Ctrl+C to stop the agent");

            // Wait for the agent to stop (or Ctrl+C)
            greeter_agent.wait_for_stop().await;
        }
        Err(e) => {
            eprintln!("❌ Failed to start GreeterAgent: {}", e);
            eprintln!("\n💡 Make sure an OpenAgents network is running:");
            eprintln!("   openagents network start --port {}", network_port);
            return Err(e);
        }
    }

    println!("\n👋 GreeterAgent stopped. Goodbye!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greeting_detection() {
        // Test message contains hello
        let message = "hello world";
        assert!(message.contains("hello") || message.contains("hi"));

        // Test message contains hi
        let message = "Hi there!";
        assert!(message.contains("hello") || message.contains("hi"));

        // Test message without greeting
        let message = "goodbye";
        assert!(!(message.contains("hello") || message.contains("hi")));
    }

    #[test]
    fn test_agent_creation() {
        let agent = GreeterAgent::new();
        assert_eq!(agent.worker.agent_id, "rust-greeter");
    }
}