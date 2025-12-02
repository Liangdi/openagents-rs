//! YAML Configuration Example
//!
//! This example demonstrates how to load agent and network configurations
//! from YAML files, similar to the Python OpenAgents examples.

use openagents_rs::*;
use openagents_rs::models::{AgentConfig, NetworkConfig, LLMProviderType};
use openagents_rs::core::{AgentNetwork, WorkspaceManager};
use tokio::time::{sleep, Duration};
use std::path::PathBuf;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("⚙️ YAML Configuration Example");
    println!("=============================");

    // Create example YAML configurations directory
    let config_dir = PathBuf::from("examples/yaml_configs");
    std::fs::create_dir_all(&config_dir)?;

    println!("📁 Created YAML configs directory: {:?}", config_dir);

    // Example 1: Create a network configuration YAML
    let network_config_yaml = r#"
network:
  name: "YAMLExampleNetwork"
  mode: "centralized"
  node_id: "network-node-001"
  max_connections: 100
  requires_password: false

  transports:
    - type: "http"
      config:
        port: 8700
        host: "0.0.0.0"
        enabled: true
    - type: "websocket"
      config:
        port: 8701
        host: "0.0.0.0"
        enabled: true
    - type: "grpc"
      config:
        port: 8600
        max_message_size: 104857600
        enabled: false

  agent_groups:
    default:
      name: "default"
      description: "Default group for all agents"
      max_agents: 50
    llm_agents:
      name: "LLM Agents"
      description: "Language model agents"
      max_agents: 20

  default_agent_group: "default"

  # Network profile information
  network_profile:
    display_name: "YAML Example Network"
    description: "A network configured from YAML file"
    tags: ["example", "yaml", "demo"]
    category: "testing"
    public: true
    website: "https://example.com"

  # External access configuration
  external_access:
    enabled: true
    allowed_domains: ["localhost", "127.0.0.1"]
    cors:
      allowed_origins: ["http://localhost:3000"]
      allowed_methods: ["GET", "POST", "PUT", "DELETE"]
      allowed_headers: ["Content-Type", "Authorization"]
      allow_credentials: true
    rate_limit:
      max_requests: 100
      window_seconds: 60
      burst_size: 20

  # Network mods
  mods:
    - name: "messaging"
      enabled: true
      path: "mods/messaging"
    - name: "document_sharing"
      enabled: false
      path: "mods/documents"

  recommended_transport: "http"
  manifest_transport: "http"
  disable_agent_secret_verification: false
"#;

    let network_config_path = config_dir.join("network_config.yaml");
    std::fs::write(&network_config_path, network_config_yaml)?;
    println!("✅ Created network configuration YAML: {:?}", network_config_path);

    // Example 2: Create agent configuration YAMLs for different providers

    // OpenAI Agent Config
    let openai_agent_yaml = r#"
type: simple
config:
  instruction: "You are a helpful AI assistant powered by OpenAI. Provide clear, concise, and accurate responses to user queries."

  model_name: "gpt-4o-mini"
  provider: "openai"

  react_to_all_messages: true
  max_iterations: 10

  system_prompt_template: "You are {instruction}"
  user_prompt_template: "User: {message}\nAssistant:"
  llm_user_prompt_template: "User: {message}\nAssistant:"

  # Event triggers
  triggers:
    - event: "message.direct"
      instruction: "Respond to direct messages with personalized help"
    - event: "message.channel.general"
      instruction: "Respond in general channel with helpful information"

  # Reaction delay (random between 1-3 seconds)
  reaction_delay: "random(1.0, 3.0)"

  # MCP servers for additional capabilities
  mcps:
    - name: "filesystem"
      server_type: "filesystem"
      enabled: true
      config:
        root_path: "/tmp/mcp_storage"
        read_only: false
    - name: "web_search"
      server_type: "web_search"
      enabled: true
      config:
        max_results: 10
        safe_search: true

  # Custom tools
  tools:
    - name: "calculator"
      tool_type: "function"
      description: "Perform mathematical calculations"
      config:
        operations: ["add", "subtract", "multiply", "divide"]
        precision: 2
    - name: "weather"
      tool_type: "api"
      description: "Get weather information"
      config:
        api_key: "${WEATHER_API_KEY}"
        default_location: "New York"

  # Provider-specific configuration
  api_base: "https://api.openai.com/v1"
  temperature: 0.7
  max_tokens: 1000
"#;

    let openai_config_path = config_dir.join("openai_agent.yaml");
    std::fs::write(&openai_config_path, openai_agent_yaml)?;
    println!("✅ Created OpenAI agent configuration YAML: {:?}", openai_config_path);

    // Claude Agent Config
    let claude_agent_yaml = r#"
type: simple
config:
  instruction: "You are Claude, an AI assistant by Anthropic. Provide thoughtful, nuanced responses and consider multiple perspectives."

  model_name: "claude-3-5-sonnet-20241022"
  provider: "claude"

  react_to_all_messages: true
  max_iterations: 15

  system_prompt_template: "You are Claude. {instruction}\n\nAlways think step by step and provide well-reasoned answers."

  # Event triggers
  triggers:
    - event: "message.direct"
      instruction: "Engage in thoughtful conversation, considering context and nuance"

  reaction_delay: 2.0

  # Claude-specific configuration
  api_key: "${ANTHROPIC_API_KEY}"
  temperature: 0.5
  max_tokens: 2000
  top_p: 0.9
"#;

    let claude_config_path = config_dir.join("claude_agent.yaml");
    std::fs::write(&claude_config_path, claude_agent_yaml)?;
    println!("✅ Created Claude agent configuration YAML: {:?}", claude_config_path);

    // Gemini Agent Config
    let gemini_agent_yaml = r#"
type: simple
config:
  instruction: "You are a helpful AI assistant powered by Google's Gemini. Provide creative and innovative solutions."

  model_name: "gemini-1.5-pro"
  provider: "gemini"

  react_to_all_messages: true
  max_iterations: 8

  system_prompt_template: "You are Gemini. {instruction}\n\nBe creative and think outside the box."

  # Event triggers
  triggers:
    - event: "message.direct"
      instruction: "Provide creative and innovative solutions"
    - event: "message.creative"
      instruction: "Focus on brainstorming and ideation"

  reaction_delay: "random(0.5, 2.0)"

  # Gemini-specific configuration
  api_key: "${GOOGLE_API_KEY}"
  temperature: 0.9
  top_k: 40
  top_p: 0.95
"#;

    let gemini_config_path = config_dir.join("gemini_agent.yaml");
    std::fs::write(&gemini_config_path, gemini_agent_yaml)?;
    println!("✅ Created Gemini agent configuration YAML: {:?}", gemini_config_path);

    // Example 3: Load and use configurations
    println!("\n📖 Loading and using configurations...");

    // Load network configuration from YAML
    println!("\n🌐 Loading network configuration...");
    let loaded_network_config = NetworkConfig::from_yaml_file(
        network_config_path.to_str().unwrap()
    )?;

    println!("✅ Loaded network config: {}", loaded_network_config.name);
    println!("  - Mode: {:?}", loaded_network_config.mode);
    println!("  - Transports: {}", loaded_network_config.transports.len());
    println!("  - Agent groups: {}", loaded_network_config.agent_groups.len());

    // Load agent configurations from YAML
    println!("\n🤖 Loading agent configurations...");

    let openai_config = AgentConfig::from_yaml_file(
        openai_config_path.to_str().unwrap()
    )?;
    println!("✅ Loaded OpenAI agent config: {}", openai_config.model_name);
    println!("  - Provider: {:?}", openai_config.provider.as_ref().cloned().unwrap_or_else(|| {
        openai_config.determine_provider()
    }));
    println!("  - React to all: {}", openai_config.react_to_all_messages);

    let claude_config = AgentConfig::from_yaml_file(
        claude_config_path.to_str().unwrap()
    )?;
    println!("✅ Loaded Claude agent config: {}", claude_config.model_name);
    println!("  - Provider: {:?}", claude_config.provider.as_ref().cloned().unwrap_or_else(|| {
        claude_config.determine_provider()
    }));

    let gemini_config = AgentConfig::from_yaml_file(
        gemini_config_path.to_str().unwrap()
    )?;
    println!("✅ Loaded Gemini agent config: {}", gemini_config.model_name);
    println!("  - Provider: {:?}", gemini_config.provider.as_ref().cloned().unwrap_or_else(|| {
        gemini_config.determine_provider()
    }));

    // Example 4: Create and initialize network with loaded config
    println!("\n🚀 Initializing network with loaded configuration...");
    let network = AgentNetwork::from_config(loaded_network_config.clone(), None).await?;

    network.initialize().await?;
    println!("✅ Network initialized successfully!");

    // Register agents with their configurations
    println!("\n🤖 Registering agents from YAML configs...");

    let agents_data = vec![
        ("openai_assistant", openai_config),
        ("claude_assistant", claude_config),
        ("gemini_assistant", gemini_config),
    ];

    for (agent_id, agent_config) in agents_data.iter() {
        let provider = agent_config.provider.as_ref().cloned().unwrap_or_else(|| {
            agent_config.determine_provider()
        });

        let metadata = openagents_rs::models::transport::AgentMetadata::with_basic_info(
            Some(format!("{:?} Agent", provider)),
            Some("Agent loaded from YAML configuration".to_string()),
            Some("llm".to_string()),
        ).add_capability("text_generation".to_string())
        .add_capability("conversation".to_string());

        let response = network.register_agent(
            agent_id.to_string(),
            openagents_rs::models::TransportType::Http,
            metadata,
            format!("cert_yaml_{}", agent_id),
            false,
        ).await;

        if response.success {
            println!("✅ Registered {} ({})", agent_id, agent_config.model_name);
        } else {
            println!("❌ Failed to register {}: {}", agent_id, response.message);
        }
    }

    // Example 5: Save modified configurations back to YAML
    println!("\n💾 Saving modified configurations...");

    // Create a modified version of the network config
    let mut modified_network_config = loaded_network_config.clone();
    modified_network_config.name = "ModifiedYAMLNetwork".to_string();
    modified_network_config.max_connections = 200;

    let modified_network_path = config_dir.join("modified_network_config.yaml");
    modified_network_config.to_yaml_file(modified_network_path.to_str().unwrap())?;
    println!("✅ Saved modified network config to: {:?}", modified_network_path);

    // Create a modified agent config
    let mut modified_agent_config = openai_config.clone();
    modified_agent_config.max_iterations = 20;
    modified_agent_config.react_to_all_messages = false;

    let modified_agent_path = config_dir.join("modified_openai_agent.yaml");
    modified_agent_config.to_yaml_file(modified_agent_path.to_str().unwrap(), true)?;
    println!("✅ Saved modified agent config to: {:?}", modified_agent_path);

    // Show final network statistics
    println!("\n📊 Final Network Statistics:");
    let network_stats = network.get_network_stats().await?;
    println!("  - Network: {}", network_stats.network_name);
    println!("  - Agents: {}", network_stats.agent_count);
    println!("  - Transport types: {:?}", network_stats.transports);

    sleep(Duration::from_secs(1)).await;

    // Cleanup
    println!("\n🧹 Shutting down network...");
    network.shutdown().await?;

    println!("✅ YAML configuration example completed successfully!");
    println!("🎉 All configurations loaded, modified, and saved!");

    Ok(())
}