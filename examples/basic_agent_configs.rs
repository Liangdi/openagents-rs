//! Basic Agent Configurations Example
//!
//! This example demonstrates how to create agents with different configurations
//! and behaviors using the Rust OpenAgents framework.

use openagents_rs::*;
use openagents_rs::models::{AgentConfig, LLMProviderType, ReactionDelay};
use openagents_rs::models::agent_config::{AgentTriggerConfigItem};
use openagents_rs::models::event::{Event, EventContext};
use openagents_rs::core::AgentNetwork;
use openagents_rs::models::transport::{AgentMetadata, TransportConfig, TransportType};
use tokio::time::{sleep, Duration};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("⚙️ Basic Agent Configurations Example");
    println!("=====================================");

    // Example 1: Manual configuration creation
    println!("\n📝 Example 1: Manual Configuration");

    let manual_config = AgentConfig::new(
        "You are a helpful assistant that responds briefly and concisely.".to_string(),
        "gpt-3.5-turbo".to_string(),
    )
        .with_provider(LLMProviderType::OpenAI)
        .with_max_iterations(5)
        .with_react_to_all_messages(false)
        .with_reaction_delay(ReactionDelay::Fixed(1.0))
        .with_triggers(vec![
            AgentTriggerConfigItem {
                event: "greeting".to_string(),
                instruction: Some("Respond with a friendly greeting.".to_string()),
            },
            AgentTriggerConfigItem {
                event: "question".to_string(),
                instruction: Some("Answer the question directly and concisely.".to_string()),
            },
        ]);

    println!("✅ Created manual configuration:");
    println!("  - Model: {}", manual_config.model_name);
    let provider = manual_config.provider.as_ref().cloned().unwrap_or_else(|| manual_config.determine_provider());
    println!("  - Provider: {:?}", provider);
    println!("  - Max iterations: {}", manual_config.max_iterations);
    println!("  - React to all: {}", manual_config.react_to_all_messages);
    println!("  - Triggers: {}", manual_config.triggers.len());

    // Example 2: Factory function patterns (manual implementation)
    println!("\n🏭 Example 2: Factory-like Patterns");

    let openai_config = AgentConfig::new(
        "You are an expert assistant that provides detailed, well-structured responses with examples when helpful.".to_string(),
        "gpt-4".to_string(),
    )
        .with_provider(LLMProviderType::OpenAI)
        .with_max_iterations(10)
        .with_react_to_all_messages(true);

    let claude_config = AgentConfig::new(
        "You are Claude, known for thoughtful responses and ethical considerations. Always be helpful, harmless, and honest.".to_string(),
        "claude-3-sonnet-20240229".to_string(),
    )
        .with_provider(LLMProviderType::Claude)
        .with_max_iterations(15)
        .with_react_to_all_messages(true);

    let gemini_config = AgentConfig::new(
        "You are Gemini, Google's AI model. Provide creative and innovative solutions to problems.".to_string(),
        "gemini-pro".to_string(),
    )
        .with_provider(LLMProviderType::Gemini)
        .with_max_iterations(12)
        .with_react_to_all_messages(true);

    println!("✅ Created configurations using factory functions:");
    println!("  - OpenAI: {}", openai_config.model_name);
    println!("  - Claude: {}", claude_config.model_name);
    println!("  - Gemini: {}", gemini_config.model_name);

    // Example 3: Advanced configuration with MCP servers and tools
    println!("\n🔧 Example 3: Advanced Configuration with MCP and Tools");

    let mut advanced_config = AgentConfig::new(
        "You are an advanced AI assistant with access to filesystem and web search tools. Use these tools when helpful to provide better answers.".to_string(),
        "gpt-4".to_string(),
    )
        .with_provider(LLMProviderType::OpenAI)
        .with_max_iterations(15)
        .with_react_to_all_messages(true);

    // Note: MCP servers and tools will be added when those modules are fully implemented
    // For now, we'll demonstrate the configuration structure
    println!("  - Note: MCP and tools configuration will be available in future versions");

    // Example of how tools would be structured:
    let example_tools = vec![
        ("calculator", "function", "Perform mathematical calculations"),
        ("weather", "api", "Get weather information"),
        ("filesystem", "tool", "File system operations"),
    ];

    println!("✅ Created advanced configuration:");
    println!("  - Example tools: {}", example_tools.len());
    for (tool_name, tool_type, description) in example_tools {
        println!("    - {}: {} ({})", tool_name, description, tool_type);
    }

    // Example 4: Configuration validation and provider detection
    println!("\n🔍 Example 4: Configuration Validation");

    let test_configs = vec![
        ("gpt-4-turbo", "gpt-4-turbo".to_string()),
        ("claude-3-opus", "claude-3-opus-20240229".to_string()),
        ("gemini-1.5-flash", "gemini-1.5-flash".to_string()),
        ("deepseek-coder", "deepseek-coder".to_string()),
    ];

    for (name, model_name) in test_configs.iter() {
        let config = AgentConfig::new(
            "Test configuration".to_string(),
            model_name.clone(),
        );

        let detected_provider = config.determine_provider();
        // Note: get_supported_models will be implemented when MODEL_CONFIGS are available
        println!("  - {}: {}", name, detected_provider);
        println!("    Model: {}", model_name);
        println!("    Supported models: TBD (provider-specific models will be available)");
    }

    // Example 5: Reaction delay configurations
    println!("\n⏱️ Example 5: Reaction Delay Configurations");

    let configs_with_delays = vec![
        ("instant", AgentConfig::new("Test".to_string(), "gpt-3.5-turbo".to_string())
            .with_reaction_delay(ReactionDelay::Fixed(0.0))),
        ("fixed_delay", AgentConfig::new("Test".to_string(), "gpt-3.5-turbo".to_string())
            .with_reaction_delay(ReactionDelay::Fixed(2.5))),
        ("random_delay", AgentConfig::new("Test".to_string(), "gpt-3.5-turbo".to_string())
            .with_reaction_delay(ReactionDelay::Random { min: 1.0, max: 3.0 })),
    ];

    for (name, config) in configs_with_delays.iter() {
        let delay = if let Some(reaction_delay) = &config.reaction_delay {
            reaction_delay.compute()
        } else {
            0.0
        };
        println!("  - {}: {:.2} seconds", name, delay);
    }

    // Example 6: Create agents with different configurations and test them
    println!("\n🤖 Example 6: Creating and Testing Agents");

    // Create network for testing
    let mut network_config = NetworkConfig::new("ConfigTestNetwork".to_string());
    network_config.add_transport(openagents_rs::models::TransportConfig {
        transport_type: openagents_rs::models::TransportType::Http,
        port: 8700,
        host: "localhost".to_string(),
        enabled: true,
        config: std::collections::HashMap::new(),
    });

    let network = AgentNetwork::create(network_config, None).await?;
    network.initialize().await?;

    // Test agents with different configurations
    let test_agents = vec![
        ("concise_bot", manual_config),
        ("detailed_bot", openai_config),
        ("ethical_bot", claude_config),
        ("creative_bot", gemini_config),
        ("advanced_bot", advanced_config),
    ];

    println!("\nRegistering test agents...");
    for (agent_id, config) in test_agents.iter() {
        let provider = config.provider.as_ref().cloned().unwrap_or_else(|| {
            // Default to OpenAI if no provider is set
            config.determine_provider()
        });

        let metadata = AgentMetadata::with_basic_info(
            Some(format!("{:?} Bot", provider)),
            Some("Test agent for configuration examples".to_string()),
            Some("test".to_string()),
        )
            .add_capability("text_generation".to_string())
            .add_capability("configuration_testing".to_string());

        let response = network.register_agent(
            agent_id.to_string(),
            openagents_rs::models::TransportType::Http,
            metadata,
            format!("cert_config_{}", agent_id),
            false,
        ).await;

        if response.success {
            println!("✅ Registered {}", agent_id);
        } else {
            println!("❌ Failed to register {}: {}", agent_id, response.message);
        }
    }

    // Test agent behaviors
    println!("\n🧪 Testing agent behaviors...");

    // Test greeting trigger
    let greeting_event = Event::new("greeting".to_string(), "user".to_string())
        .to("concise_bot".to_string())
        .add_payload("message".to_string(), serde_json::json!("Hello everyone!"));

    let greeting_response = network.process_external_event(greeting_event).await?;
    if greeting_response.success {
        println!("✅ Greeting test successful");
    }

    // Test question trigger
    let question_event = Event::new("question".to_string(), "user".to_string())
        .to("concise_bot".to_string())
        .add_payload("message".to_string(), serde_json::json!("What is 2 + 2?"));

    let question_response = network.process_external_event(question_event).await?;
    if question_response.success {
        println!("✅ Question test successful");
    }

    // Display final statistics
    println!("\n📊 Final Statistics:");
    let network_stats = network.get_network_stats().await?;
    println!("  - Network: {}", network_stats.network_name);
    println!("  - Registered Agents: {}", network_stats.agent_count);
    println!("  - Is Running: {}", network_stats.is_running);

    sleep(Duration::from_secs(1)).await;

    // Cleanup
    println!("\n🧹 Cleaning up...");
    network.shutdown().await?;

    println!("✅ Basic agent configurations example completed successfully!");
    println!("🎉 Demonstrated various agent configuration patterns!");

    Ok(())
}

// Helper trait for AgentConfig builder pattern
trait AgentConfigBuilder {
    fn with_provider(self, provider: LLMProviderType) -> Self;
    fn with_max_iterations(self, max_iterations: usize) -> Self;
    fn with_react_to_all_messages(self, react_to_all: bool) -> Self;
    fn with_reaction_delay(self, delay: ReactionDelay) -> Self;
    fn with_triggers(self, triggers: Vec<AgentTriggerConfigItem>) -> Self;
}

impl AgentConfigBuilder for AgentConfig {
    fn with_provider(mut self, provider: LLMProviderType) -> Self {
        self.provider = Some(provider);
        self
    }

    fn with_max_iterations(mut self, max_iterations: usize) -> Self {
        self.max_iterations = max_iterations;
        self
    }

    fn with_react_to_all_messages(mut self, react_to_all: bool) -> Self {
        self.react_to_all_messages = react_to_all;
        self
    }

    fn with_reaction_delay(mut self, delay: ReactionDelay) -> Self {
        self.reaction_delay = Some(delay);
        self
    }

    fn with_triggers(mut self, triggers: Vec<AgentTriggerConfigItem>) -> Self {
        self.triggers = triggers;
        self
    }
}