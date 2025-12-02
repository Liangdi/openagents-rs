//! gRPC Agent Demo Example
//!
//! This example demonstrates connecting to an OpenAgents network using gRPC protocol.
//! It shows how the Rust agent can automatically select gRPC transport when recommended.

use openagents_rs::agents::worker_agent::WorkerAgent;
use openagents_rs::models::agent_config::AgentConfig;
use openagents_rs::models::{Event, EventResponse};

/// A simple gRPC-enabled agent
struct GrpcAgent {
    /// The underlying worker agent implementation
    agent: WorkerAgent,
    /// Agent ID
    agent_id: String,
}

impl GrpcAgent {
    /// Create a new GrpcAgent with default configuration
    fn new() -> Self {
        let mut agent_config = AgentConfig::new(
            "You are a gRPC-enabled Agent. You communicate efficiently using gRPC protocol.".to_string(),
            "gpt-4o-mini".to_string(),
        );
        agent_config.provider = Some(openagents_rs::models::LLMProviderType::OpenAI);
        agent_config.max_iterations = 5;
        agent_config.react_to_all_messages = true;

        let agent = WorkerAgent::new("grpc-agent".to_string(), agent_config);

        Self {
            agent,
            agent_id: "rust-grpc-agent".to_string(),
        }
    }

    /// Start the agent and connect to the network
    async fn start(&mut self, network_host: &str, network_port: u16) -> anyhow::Result<()> {
        println!("🚀 Starting GrpcAgent...");
        println!("📡 Connecting to network at {}:{}", network_host, network_port);

        // Start the underlying agent (it will auto-detect and use gRPC if recommended)
        self.agent.start(network_host, network_port).await?;

        println!("✅ GrpcAgent started successfully!");
        Ok(())
    }

    /// Wait for the agent to stop
    async fn wait_for_stop(&self) {
        println!("⏳ GrpcAgent is running... Press Ctrl+C to stop");
        self.agent.wait_for_stop().await;
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🤖 gRPC Agent Demo Example");
    println!("========================");

    // Create the GrpcAgent
    let mut grpc_agent = GrpcAgent::new();

    // Network connection parameters
    let network_host = "127.0.0.1";
    let network_port = 8700;

    println!("\n📡 Network Configuration:");
    println!("  Host: {}", network_host);
    println!("  Port: {}", network_port);
    println!("  Agent ID: grpc-agent");
    println!("  Protocol: Auto-detect (gRPC preferred)");

    // Start the agent
    match grpc_agent.start(network_host, network_port).await {
        Ok(_) => {
            println!("\n🎉 GrpcAgent started successfully!");
            println!("💡 The agent will automatically use gRPC if the server recommends it");
            println!("   Otherwise, it will fall back to HTTP protocol");
            println!("\n⏹️  Press Ctrl+C to stop the agent");

            // Wait for the agent to stop (or Ctrl+C)
            grpc_agent.wait_for_stop().await;
        }
        Err(e) => {
            eprintln!("❌ Failed to start GrpcAgent: {}", e);
            eprintln!("\n💡 Make sure an OpenAgents network is running:");
            eprintln!("   openagents network start --port {} --protocol grpc", network_port);
            eprintln!("   or with HTTP fallback:");
            eprintln!("   openagents network start --port {}", network_port);
            return Err(e);
        }
    }

    println!("\n👋 GrpcAgent stopped. Goodbye!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grpc_agent_creation() {
        let agent = GrpcAgent::new();
        assert_eq!(agent.agent_id, "rust-grpc-agent");
    }

    #[tokio::test]
    async fn test_agent_configuration() {
        let agent = GrpcAgent::new();
        // Test that agent can be configured
        assert!(agent.agent.agent_id().is_some());
    }
}