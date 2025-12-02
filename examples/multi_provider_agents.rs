//! Multi-Provider Agents Example
//!
//! This example demonstrates how to work with agents from different LLM providers
//! (OpenAI, Claude, Gemini, etc.) and how they can collaborate together.

use openagents_rs::*;
use openagents_rs::models::{AgentConfig, LLMProviderType, AgentMetadata};
use openagents_rs::models::event::{Event, EventContext, EventVisibility};
use openagents_rs::core::AgentNetwork;
use openagents_rs::models::transport::{TransportConfig, TransportType};
use tokio::time::{sleep, Duration};
use std::collections::HashMap;

fn create_agent_configs() -> Vec<(String, AgentConfig)> {
    vec![
        // OpenAI GPT-4 Agent
        ("gpt4_assistant".to_string(), AgentConfig::new(
            "You are GPT-4, a highly capable AI assistant. You excel at reasoning, code generation, and detailed analysis. Be thorough and provide step-by-step explanations when helpful.".to_string(),
            "gpt-4".to_string(),
        )
            .with_provider(LLMProviderType::OpenAI)
            .with_max_iterations(15)
            .with_react_to_all_messages(true)
            .with_triggers(vec![
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "code_review".to_string(),
                    instruction: Some("Review the provided code and suggest improvements.".to_string()),
                },
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "analysis_request".to_string(),
                    instruction: Some("Provide detailed analysis of the given topic.".to_string()),
                },
            ])),

        // Claude Agent
        ("claude_assistant".to_string(), AgentConfig::new(
            "You are Claude, an AI assistant known for thoughtful and nuanced responses. You excel at creative writing, ethical reasoning, and considering multiple perspectives. Always be helpful, harmless, and honest.".to_string(),
            "claude-3-5-sonnet-20241022".to_string(),
        )
            .with_provider(LLMProviderType::Claude)
            .with_max_iterations(20)
            .with_react_to_all_messages(true)
            .with_triggers(vec![
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "creative_writing".to_string(),
                    instruction: Some("Create engaging and creative content.".to_string()),
                },
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "ethical_consideration".to_string(),
                    instruction: Some("Provide ethical analysis and considerations.".to_string()),
                },
            ])),

        // Gemini Agent
        ("gemini_assistant".to_string(), AgentConfig::new(
            "You are Gemini, Google's advanced AI model. You excel at multimodal understanding, creative problem-solving, and providing innovative solutions. Be creative and think outside the box.".to_string(),
            "gemini-1.5-pro".to_string(),
        )
            .with_provider(LLMProviderType::Gemini)
            .with_max_iterations(12)
            .with_react_to_all_messages(true)
            .with_triggers(vec![
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "brainstorming".to_string(),
                    instruction: Some("Generate creative ideas and innovative solutions.".to_string()),
                },
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "visual_analysis".to_string(),
                    instruction: Some("Analyze visual content and provide insights.".to_string()),
                },
            ])),

        // DeepSeek Agent
        ("deepseek_assistant".to_string(), AgentConfig::new(
            "You are DeepSeek, a powerful AI model specialized in technical tasks, mathematics, and scientific reasoning. Provide precise and accurate technical answers.".to_string(),
            "deepseek-chat".to_string(),
        )
            .with_provider(LLMProviderType::DeepSeek)
            .with_max_iterations(10)
            .with_react_to_all_messages(true)
            .with_triggers(vec![
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "math_problem".to_string(),
                    instruction: Some("Solve mathematical problems step by step.".to_string()),
                },
                crate::models::agent_config::AgentTriggerConfigItem {
                    event: "technical_question".to_string(),
                    instruction: Some("Provide detailed technical explanations.".to_string()),
                },
            ])),
    ]
}

fn add_trigger_methods(config: &mut AgentConfig, agent_name: &str) {
    // Add trigger methods that would normally be added via macros
    // These simulate the Python decorator pattern
    let triggers = vec![
        crate::models::agent_config::AgentTriggerConfigItem {
            event: format!("{}.message", agent_name),
            instruction: Some("Handle direct messages to this agent.".to_string()),
        },
    ];

    for trigger in triggers {
        config.triggers.push(trigger);
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🤖 Multi-Provider Agents Example");
    println!("==============================");

    // Create agent configurations for different providers
    let mut agent_configs = create_agent_configs();

    // Add trigger methods to each config
    for (agent_name, config) in agent_configs.iter_mut() {
        add_trigger_methods(config, agent_name);
    }

    println!("✅ Created configurations for {} agents from different providers", agent_configs.len());

    // Display provider information
    println!("\n🏢 Agent Providers:");
    for (agent_id, config) in agent_configs.iter() {
        let provider = config.provider.as_ref().cloned().unwrap_or_else(|| {
            config.determine_provider()
        });
        println!("  - {}: {} ({})", agent_id, config.model_name, provider);
    }

    // Create network configuration
    let mut network_config = NetworkConfig::new("MultiProviderNetwork".to_string());

    network_config.add_transport(openagents_rs::models::TransportConfig {
        transport_type: openagents_rs::models::TransportType::Http,
        port: 8700,
        host: "localhost".to_string(),
        enabled: true,
        config: HashMap::new(),
    });

    // Create and initialize network
    println!("\n🌐 Initializing multi-provider network...");
    let network = AgentNetwork::create(network_config, None).await?;
    network.initialize().await?;
    println!("✅ Multi-provider network initialized successfully!");

    // Register all agents
    println!("\n🤖 Registering multi-provider agents...");
    let mut registered_agents = Vec::new();

    for (agent_id, config) in agent_configs.iter() {
        let provider = config.provider.as_ref().cloned().unwrap_or_else(|| {
            config.determine_provider()
        });

        let metadata = AgentMetadata::with_basic_info(
            Some(format!("{:?} Agent", provider)),
            Some(format!("AI agent powered by {}", config.model_name)),
            Some("llm".to_string()),
        )
            .add_capability("text_generation".to_string())
            .add_capability("conversation".to_string())
            .add_capability(format!("{:?}", provider).to_lowercase())
            .with_group(format!("{:?}", provider).to_lowercase());

        let response = network.register_agent(
            agent_id.clone(),
            openagents_rs::models::TransportType::Http,
            metadata,
            format!("cert_multi_{}", agent_id),
            false,
        ).await;

        if response.success {
            registered_agents.push(agent_id.clone());
            println!("✅ Registered {} ({})", agent_id, config.model_name);
        } else {
            println!("❌ Failed to register {}: {}", agent_id, response.message);
        }
    }

    // Simulate collaborative task: Code review and analysis
    println!("\n💼 Collaborative Task: Code Review and Analysis");

    // Step 1: Submit code for review (triggers GPT-4)
    println!("\n📝 Step 1: Submitting code for review...");
    let code_review_event = Event::new("code_review".to_string(), "user".to_string())
        .to("gpt4_assistant".to_string())
        .add_payload("language".to_string(), serde_json::json!("rust"))
        .add_payload("code".to_string(), serde_json::json!(
            r#"fn calculate_fibonacci(n: u32) -> u64 {
    if n <= 1 { return n; }
    let mut a = 0;
    let mut b = 1;
    for _ in 2..=n {
        let temp = a + b;
        a = b;
        b = temp;
    }
    b
}"#));

    let review_response = network.process_external_event(code_review_event).await?;
    if review_response.success {
        println!("✅ Code submitted to GPT-4 for review");
    }

    sleep(Duration::from_millis(1000)).await;

    // Step 2: Request ethical considerations (triggers Claude)
    println!("\n🤔 Step 2: Requesting ethical analysis...");
    let ethical_event = Event::new("ethical_consideration".to_string(), "user".to_string())
        .to("claude_assistant".to_string())
        .add_payload("topic".to_string(), serde_json::json!("AI bias in code review automation"))
        .add_payload("context".to_string(), serde_json::json!("Automated code review tools may perpetuate existing biases"));

    let ethical_response = network.process_external_event(ethical_event).await?;
    if ethical_response.success {
        println!("✅ Ethical analysis requested from Claude");
    }

    sleep(Duration::from_millis(1000)).await;

    // Step 3: Brainstorm improvements (triggers Gemini)
    println!("\n💡 Step 3: Brainstorming improvements...");
    let brainstorm_event = Event::new("brainstorming".to_string(), "user".to_string())
        .to("gemini_assistant".to_string())
        .add_payload("topic".to_string(), serde_json::json!("Innovative code review features"))
        .add_payload("current_features".to_string(), serde_json::json!(["syntax checking", "bug detection", "performance analysis"]));

    let brainstorm_response = network.process_external_event(brainstorm_event).await?;
    if brainstorm_response.success {
        println!("✅ Brainstorming session initiated with Gemini");
    }

    sleep(Duration::from_millis(1000)).await;

    // Step 4: Technical analysis (triggers DeepSeek)
    println!("\n🔬 Step 4: Technical analysis...");
    let technical_event = Event::new("technical_question".to_string(), "user".to_string())
        .to("deepseek_assistant".to_string())
        .add_payload("question".to_string(), serde_json::json!("What is the time complexity of the Fibonacci algorithm?"))
        .add_payload("code".to_string(), serde_json::json!(
            r#"fn calculate_fibonacci(n: u32) -> u64 {
    if n <= 1 { return n; }
    let mut a = 0;
    let mut b = 1;
    for _ in 2..=n {
        let temp = a + b;
        a = b;
        b = temp;
    }
    b
}"#));

    let technical_response = network.process_external_event(technical_event).await?;
    if technical_response.success {
        println!("✅ Technical analysis requested from DeepSeek");
    }

    sleep(Duration::from_millis(1000)).await;

    // Step 5: Creative writing task (triggers Claude)
    println!("\n✍️ Step 5: Creative documentation...");
    let creative_event = Event::new("creative_writing".to_string(), "user".to_string())
        .to("claude_assistant".to_string())
        .add_payload("task".to_string(), serde_json::json!("Write engaging documentation for the Fibonacci function"))
        .add_payload("style".to_string(), serde_json::json!("Clear, educational, and engaging"));

    let creative_response = network.process_external_event(creative_event).await?;
    if creative_response.success {
        println!("✅ Documentation writing assigned to Claude");
    }

    sleep(Duration::from_millis(1000)).await;

    // Display collaboration results
    println!("\n📊 Collaboration Results:");
    println!("  - Code Review: GPT-4 (analytical and thorough)");
    println!("  - Ethical Analysis: Claude (thoughtful and nuanced)");
    println!("  - Innovation Ideas: Gemini (creative and forward-thinking)");
    println!("  - Technical Analysis: DeepSeek (precise and mathematical)");
    println!("  - Documentation: Claude (clear and educational)");

    // Show network statistics
    println!("\n🌐 Network Statistics:");
    let network_stats = network.get_network_stats().await?;
    println!("  - Network: {}", network_stats.network_name);
    println!("  - Active Agents: {}", network_stats.agent_count);
    println!("  - Agent Groups: {}", network_stats.groups.len());

    // Show agent capabilities by provider
    println!("\n🛠️ Agent Capabilities by Provider:");
    for agent_id in registered_agents.iter() {
        if let Some(agent) = network.get_agent(agent_id).await {
            let capabilities = agent.metadata.capabilities.join(", ");
            println!("  - {}: {}", agent.metadata.display_name.as_ref().unwrap_or(agent_id), capabilities);
        }
    }

    sleep(Duration::from_secs(2)).await;

    // Cleanup
    println!("\n🧹 Shutting down multi-provider network...");
    network.shutdown().await?;

    println!("✅ Multi-provider agent collaboration completed successfully!");
    println!("🎉 Demonstrated agent coordination across different LLM providers!");

    Ok(())
}

// Helper trait for AgentConfig builder pattern
trait AgentConfigBuilder {
    fn with_provider(self, provider: LLMProviderType) -> Self;
    fn with_max_iterations(self, max_iterations: usize) -> Self;
    fn with_react_to_all_messages(self, react_to_all: bool) -> Self;
    fn with_triggers(self, triggers: Vec<crate::models::agent_config::AgentTriggerConfigItem>) -> Self;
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

    fn with_triggers(mut self, triggers: Vec<crate::models::agent_config::AgentTriggerConfigItem>) -> Self {
        self.triggers = triggers;
        self
    }
}