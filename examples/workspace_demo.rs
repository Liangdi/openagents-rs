//! Workspace Demo Example
//!
//! This example demonstrates the enhanced WorkerAgent workspace functionality,
//! showing how to use Python-style workspace APIs for channel and agent communication.

use openagents_rs::agents::worker_agent::WorkerAgent;
use openagents_rs::models::agent_config::AgentConfig;
use anyhow::Result;

/// Enhanced Workspace Demo Agent
struct WorkspaceDemoAgent {
    base_agent: WorkerAgent,
}

impl WorkspaceDemoAgent {
    fn new() -> Self {
        let config = AgentConfig::new(
            "You are a workspace demo agent that demonstrates enhanced workspace APIs. You can send messages to channels, communicate with other agents, and showcase Python-style workspace functionality.".to_string(),
            "gpt-4o-mini".to_string(),
        );

        Self {
            base_agent: WorkerAgent::new("workspace-demo".to_string(), config),
        }
    }

    async fn demonstrate_workspace_apis(&self) -> Result<()> {
        println!("🚀 Demonstrating Enhanced Workspace APIs");
        println!("===========================================");

        let workspace = self.base_agent.workspace();

        // Test channel operations
        println!("\n📢 Testing Channel Operations:");

        let general_channel = workspace.channel("general");
        let random_channel = workspace.channel("#random"); // With # prefix

        // Post messages to channels
        general_channel.post("Hello from enhanced workspace! 🎉").await?;
        random_channel.post("Testing channel with # prefix").await?;

        // Post structured messages
        let structured_message = workspace.create_message_with_attachments(
            "Check out this structured message!",
            vec![
                serde_json::json!({
                    "type": "image",
                    "url": "https://example.com/image.png",
                    "caption": "Demo image"
                })
            ]
        );

        general_channel.post_structured(structured_message).await?;

        // Post with mentions
        general_channel.post_with_mention("This mentions another agent!", "test-agent").await?;

        // Test agent communication
        println!("\n📨 Testing Agent Communication:");

        let test_agent = workspace.agent("test-agent");
        test_agent.send("Hello from workspace demo! 👋").await?;

        // Send structured message
        let structured_dm = workspace.create_message_with_mentions(
            "Structured direct message",
            vec![
                serde_json::json!({
                    "agent_id": "test-agent",
                    "type": "agent"
                })
            ]
        );
        test_agent.send_structured(structured_dm).await?;

        // Test default channels
        println!("\n📋 Testing Default Channels:");

        let default_channels = workspace.default_channels();
        for channel in &default_channels {
            println!("  - Available default channel: {}", channel.name());
        }

        // Workspace info
        println!("\n🔍 Workspace Information:");
        println!("  - Current agent ID: {}", workspace.agent_id());
        println!("  - Connected to network: {}", workspace.is_connected().await);

        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("🤖 Enhanced Workspace Demo Example");
    println!("==================================");
    println!();
    println!("📡 Network Configuration:");
    println!("  Host: 127.0.0.1");
    println!("  Port: 8700");
    println!("  Agent ID: workspace-demo");
    println!();

    let mut agent = WorkspaceDemoAgent::new();

    println!("🚀 Starting WorkspaceDemoAgent...");

    // Start the agent
    match agent.base_agent.start("127.0.0.1", 8700).await {
        Ok(_) => {
            println!("✅ WorkspaceDemoAgent started successfully!");
            println!();

            // Demonstrate workspace APIs
            if let Err(e) = agent.demonstrate_workspace_apis().await {
                println!("❌ Error during workspace demo: {}", e);
            }

            println!();
            println!("🎉 Workspace demonstration completed!");
            println!("💡 The agent showcases enhanced workspace APIs:");
            println!("   - Channel communication (post, reply, structured messages)");
            println!("   - Agent communication (direct messages, mentions)");
            println!("   - Default channels management");
            println!("   - Python-style workspace interface");
            println!();
            println!("⏹️  Press Ctrl+C to stop the agent");
            println!("⏳ Agent is running... Press Ctrl+C to stop");

            // Wait for interrupt
            tokio::signal::ctrl_c().await?;
            println!("\n🛑 Shutting down...");
        }
        Err(e) => {
            println!("❌ Failed to start WorkspaceDemoAgent: {}", e);
            println!();
            println!("💡 Make sure an OpenAgents network is running:");
            println!("   openagents network start --port 8700");
            return Err(e);
        }
    }

    // Stop the agent
    if let Err(e) = agent.base_agent.stop().await {
        println!("❌ Error stopping agent: {}", e);
    }

    println!("✅ WorkspaceDemoAgent stopped successfully!");
    Ok(())
}

impl WorkspaceDemoAgent {
    /// Start the agent and connect to the network
    async fn start(&mut self, network_host: &str, network_port: u16) -> Result<()> {
        println!("🚀 Starting WorkspaceDemoAgent...");
        println!("📡 Connecting to network at {}:{}", network_host, network_port);

        // Start the underlying agent
        self.base_agent.start(network_host, network_port).await?;

        println!("✅ WorkspaceDemoAgent started successfully!");
        Ok(())
    }

    /// Stop the agent
    async fn stop(&self) -> Result<()> {
        self.base_agent.stop().await
    }
}