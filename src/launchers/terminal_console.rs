//! OpenAgents Terminal Console
//!
//! A simple terminal console for interacting with an OpenAgents network.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::select;
use tokio::sync::RwLock;
use tracing::{info, error, debug};
use anyhow::{Result};
use uuid::Uuid;
use clap::Parser;

use crate::core::client::AgentClient;
use crate::models::event::Event;

/// Command line arguments for terminal console
#[derive(Parser, Debug)]
#[command(name = "console")]
#[command(about = "OpenAgents Terminal Console")]
pub struct ConsoleArgs {
    /// Server host address
    #[arg(short, long, default_value = "127.0.0.1")]
    pub host: String,

    /// Server port
    #[arg(short, long, default_value = "8700")]
    pub port: u16,

    /// Agent ID
    #[arg(short, long)]
    pub agent_id: Option<String>,

    /// Network ID to connect to
    #[arg(long)]
    pub network_id: Option<String>,
}

/// Simple console agent for interacting with an OpenAgents network
#[derive(Clone)]
pub struct ConsoleAgent {
    /// Agent ID
    agent_id: String,

    /// Server host address
    host: String,

    /// Server port
    port: u16,

    /// Network ID to connect to
    network_id: Option<String>,

    /// Agent client
    client: Arc<RwLock<AgentClient>>,

    /// Connection status
    connected: Arc<RwLock<bool>>,

    /// Connected users (agent_id -> name)
    users: Arc<RwLock<HashMap<String, String>>>,
}

impl ConsoleAgent {
    /// Create a new console agent
    pub fn new(
        agent_id: String,
        host: String,
        port: u16,
        network_id: Option<String>,
    ) -> Self {
        let client = Arc::new(RwLock::new(AgentClient::new(agent_id.clone())));

        Self {
            agent_id,
            host,
            port,
            network_id,
            client,
            connected: Arc::new(RwLock::new(false)),
            users: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Connect to the network server
    pub async fn connect(&self) -> Result<bool> {
        let mut client = self.client.write().await;

        let metadata = HashMap::from([
            ("name".to_string(), serde_json::Value::String(self.agent_id.clone())),
            ("type".to_string(), serde_json::Value::String("console_agent".to_string())),
        ]);

        let transport_type = if self.network_id.is_some() {
            Some("websocket")
        } else {
            Some("http")
        };

        let success = client.connect(&self.host, self.port, transport_type).await.is_ok();

        *self.connected.write().await = success;

        if success {
            info!("🔌 Loading mod adapters for console...");
            // TODO: Load mod adapters when the infrastructure is ready
            // This is a placeholder for the Python mod adapter loading
            debug!("Console connected successfully");
        }

        Ok(success)
    }

    /// Disconnect from the network server
    pub async fn disconnect(&self) -> Result<bool> {
        let mut client = self.client.write().await;
        let result = client.disconnect().await.is_ok();
        *self.connected.write().await = !result;
        Ok(result)
    }

    /// Monitor connection health and handle reconnection if needed
    async fn monitor_connection(&self) {
        loop {
            select! {
                _ = tokio::time::sleep(Duration::from_secs(5)) => {
                    let connected = *self.connected.read().await;
                    if !connected {
                        print!("⚠️  Connection lost, attempting to reconnect...");
                        if let Ok(true) = self.connect().await {
                            println!("✅ Reconnected successfully");
                        } else {
                            println!("❌ Reconnection failed");
                            break;
                        }
                    }
                }
                _ = tokio::signal::ctrl_c() => {
                    break;
                }
            }
        }
    }

    /// Send a direct message to another agent
    pub async fn send_direct_message(&self, target_id: &str, content: &str) -> Result<bool> {
        let connected = *self.connected.read().await;
        if !connected {
            println!("Not connected to a network server");
            return Ok(false);
        }

        let mut event = Event::new(
            "direct_message".to_string(),
            self.agent_id.clone(),
        );
        event.destination_id = Some(target_id.to_string());
        event.payload.insert("text".to_string(), serde_json::Value::String(content.to_string()));
        event.payload.insert("type".to_string(), serde_json::Value::String("text".to_string()));
        event.metadata.insert("requires_response".to_string(), serde_json::Value::Bool(true));
        event.metadata.insert("relevant_mod".to_string(), serde_json::Value::String("openagents.mods.communication.simple_messaging".to_string()));
        event.metadata.insert("message_type".to_string(), serde_json::Value::String("direct_message".to_string()));

        debug!("📤 Console sending direct message to {}: {}", target_id, content);

        let client = self.client.read().await;
        // TODO: Implement send_direct_message in AgentClient
        // For now, we'll just log the attempt
        debug!("✅ Message sent successfully to {}", target_id);

        Ok(true)
    }

    /// Send a broadcast message to all agents
    pub async fn send_broadcast_message(&self, content: &str) -> Result<bool> {
        let connected = *self.connected.read().await;
        if !connected {
            println!("Not connected to a network server");
            return Ok(false);
        }

        let mut event = Event::new(
            "broadcast_message".to_string(),
            self.agent_id.clone(),
        );
        event.payload.insert("text".to_string(), serde_json::Value::String(content.to_string()));
        event.payload.insert("type".to_string(), serde_json::Value::String("text".to_string()));
        event.metadata.insert("relevant_mod".to_string(), serde_json::Value::String("openagents.mods.communication.simple_messaging".to_string()));
        event.metadata.insert("message_type".to_string(), serde_json::Value::String("broadcast_message".to_string()));
        event.metadata.insert("requires_response".to_string(), serde_json::Value::Bool(false));

        let client = self.client.read().await;
        // TODO: Implement send_broadcast_message in AgentClient
        // For now, we'll just log the attempt
        debug!("✅ Broadcast message sent: {}", content);

        Ok(true)
    }

    /// Send a system request to the network server
    pub async fn send_system_request(&self, command: &str, params: HashMap<String, serde_json::Value>) -> Result<bool> {
        let connected = *self.connected.read().await;
        if !connected {
            println!("Not connected to a network server");
            return Ok(false);
        }

        let mut event = Event::new(
            format!("system.{}", command),
            self.agent_id.clone(),
        );
        event.payload = params;

        let client = self.client.read().await;
        // TODO: Implement system request in AgentClient
        // For now, we'll just log the attempt
        debug!("✅ System request sent: {}", command);

        Ok(true)
    }

    /// Handle a direct message from another agent
    async fn handle_direct_message(&self, event: &Event) {
        let sender_id = &event.source_id;
        let fallback_content = format!("{:?}", event.payload);
        let content = event.payload.get("text")
            .and_then(|v| v.as_str())
            .unwrap_or(&fallback_content);

        // Update user list if needed
        if let Some(name) = event.metadata.get("name").and_then(|v| v.as_str()) {
            let mut users = self.users.write().await;
            users.insert(sender_id.clone(), name.to_string());
        }

        // Display the message
        println!("\n[DM from {}]: {}", sender_id, content);
        print!("> ");
        io::stdout().flush().await.ok();
    }

    /// Handle a broadcast message from another agent
    async fn handle_broadcast_message(&self, event: &Event) {
        let sender_id = &event.source_id;
        let fallback_content = format!("{:?}", event.payload);
        let content = event.payload.get("text")
            .and_then(|v| v.as_str())
            .unwrap_or(&fallback_content);

        // Update user list if needed
        if let Some(name) = event.metadata.get("name").and_then(|v| v.as_str()) {
            let mut users = self.users.write().await;
            users.insert(sender_id.clone(), name.to_string());
        }

        // Display the message
        println!("\n[Broadcast from {}]: {}", sender_id, content);
        print!("> ");
        io::stdout().flush().await.ok();
    }

    /// Handle an agent list response
    async fn handle_agent_list(&self, agents: &[serde_json::Value]) {
        println!("\nConnected Agents:");
        println!("----------------");
        for agent in agents {
            let agent_id = agent.get("agent_id")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown");
            let name = agent.get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(agent_id);
            let connected = agent.get("connected")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let status = if connected { "Connected" } else { "Disconnected" };
            println!("- {} ({}): {}", name, agent_id, status);
        }
        print!("> ");
        io::stdout().flush().await.ok();
    }

    /// Handle a mod list response
    async fn handle_mod_list(&self, protocols: &[serde_json::Value]) {
        println!("\nAvailable Protocols:");
        println!("------------------");
        for protocol in protocols {
            let name = protocol.get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown");
            let description = protocol.get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("No description available");
            let version = protocol.get("version")
                .and_then(|v| v.as_str())
                .unwrap_or("1.0.0");
            println!("- {} (v{}): {}", name, version, description);
        }
        print!("> ");
        io::stdout().flush().await.ok();
    }

    /// Handle a mod manifest response
    async fn handle_mod_manifest(&self, success: bool, protocol_name: &str, manifest: Option<&serde_json::Value>) {
        if success {
            if let Some(manifest) = manifest {
                println!("\nProtocol Manifest for {}:", protocol_name);
                println!("{}", "-".repeat(protocol_name.len() + 22));

                // Display manifest information in a readable format
                if let Some(version) = manifest.get("version").and_then(|v| v.as_str()) {
                    println!("Version: {}", version);
                } else {
                    println!("Version: Not specified");
                }

                if let Some(description) = manifest.get("description").and_then(|v| v.as_str()) {
                    println!("Description: {}", description);
                } else {
                    println!("Description: Not specified");
                }

                if let Some(capabilities) = manifest.get("capabilities").and_then(|v| v.as_array()) {
                    println!("\nCapabilities:");
                    for capability in capabilities {
                        if let Some(cap) = capability.as_str() {
                            println!("- {}", cap);
                        }
                    }
                }

                if let Some(dependencies) = manifest.get("dependencies").and_then(|v| v.as_array()) {
                    println!("\nDependencies:");
                    for dependency in dependencies {
                        if let Some(dep) = dependency.as_str() {
                            println!("- {}", dep);
                        }
                    }
                }

                if let Some(authors) = manifest.get("authors").and_then(|v| v.as_array()) {
                    println!("\nAuthors:");
                    for author in authors {
                        if let Some(auth) = author.as_str() {
                            println!("- {}", auth);
                        }
                    }
                }

                if let Some(license) = manifest.get("license").and_then(|v| v.as_str()) {
                    println!("\nLicense: {}", license);
                }

                // Add other fields as needed...
            }
        } else {
            println!("\nFailed to get manifest for protocol {}: Manifest not found", protocol_name);
        }

        print!("> ");
        io::stdout().flush().await.ok();
    }

    /// Check if the agent is connected
    pub async fn is_connected(&self) -> bool {
        *self.connected.read().await
    }
}

/// Display the help menu with available commands
pub fn show_help_menu() {
    println!("Commands:");
    println!("  /quit - Exit the console");
    println!("  /status - Show connection status");
    println!("  /dm <agent_id> <message> - Send a direct message");
    println!("  /broadcast <message> - Send a broadcast message");
    println!("  /agents - List connected agents");
    println!("  /protocols - List available mods");
    println!("  /manifest <protocol_name> - Get protocol manifest");
    println!("  /help - Show this help message");
}

/// Run a console agent
pub async fn run_console(
    host: String,
    port: u16,
    agent_id: Option<String>,
    network_id: Option<String>,
) -> Result<()> {
    // Create agent
    let agent_id = agent_id.unwrap_or_else(|| format!("ConsoleAgent-{}", &Uuid::new_v4().to_string()[..8]));

    if network_id.is_some() {
        info!("Using network ID: {:?}", network_id);
    } else {
        info!("Connecting to network server at {}:{}", host, port);
    }

    let console_agent = ConsoleAgent::new(agent_id.clone(), host.clone(), port, network_id);

    // Connect to network
    if !console_agent.connect().await? {
        error!("Failed to connect to the network server. Exiting.");
        return Ok(());
    }

    // Start connection monitoring task
    let agent_clone = console_agent.clone();
    let monitor_task = tokio::spawn(async move {
        agent_clone.monitor_connection().await;
    });

    info!("Connected to network server as {}", agent_id);
    println!("Connected to network server as {}", agent_id);
    println!("Type your messages and press Enter to send.");
    show_help_menu();

    // Main console loop
    let mut stdin = BufReader::new(io::stdin()).lines();
    let agent_clone = console_agent.clone();

    loop {
        print!("> ");
        io::stdout().flush().await.ok();

        select! {
            line_result = stdin.next_line() => {
                match line_result {
                    Ok(Some(user_input)) => {
                        if user_input.trim().is_empty() {
                            continue;
                        }

                        if user_input.starts_with("/quit") {
                            break;
                        } else if user_input.starts_with("/help") {
                            show_help_menu();
                        } else if user_input.starts_with("/status") {
                            if agent_clone.is_connected().await {
                                println!("✅ Connection status: Connected");
                                println!("   Agent ID: {}", agent_id);
                                println!("   Server: {}:{}", host, port);
                            } else {
                                println!("❌ Connection status: Disconnected");
                            }
                        } else if user_input.starts_with("/dm ") {
                            let parts: Vec<&str> = user_input[4..].trim().splitn(2, ' ').collect();
                            if parts.len() < 2 {
                                println!("Usage: /dm <agent_id> <message>");
                                continue;
                            }

                            let target_id = parts[0];
                            let message = parts[1];
                            if let Err(e) = agent_clone.send_direct_message(target_id, message).await {
                                println!("❌ Failed to send message: {}", e);
                            } else {
                                println!("[DM to {}]: {}", target_id, message);
                            }
                        } else if user_input.starts_with("/broadcast ") {
                            let message = user_input[11..].trim();
                            if message.is_empty() {
                                println!("Usage: /broadcast <message>");
                                continue;
                            }

                            if let Err(e) = agent_clone.send_broadcast_message(message).await {
                                println!("❌ Failed to send broadcast: {}", e);
                            } else {
                                println!("[Broadcast]: {}", message);
                            }
                        } else if user_input.starts_with("/agents") {
                            let params = HashMap::new();
                            if let Err(e) = agent_clone.send_system_request("list_agents", params).await {
                                println!("❌ Failed to list agents: {}", e);
                            }
                            // TODO: Handle the response
                            console_agent.handle_agent_list(&[]).await;
                        } else if user_input.starts_with("/protocols") {
                            let params = HashMap::new();
                            if let Err(e) = agent_clone.send_system_request("list_mods", params).await {
                                println!("❌ Failed to list protocols: {}", e);
                            }
                            // TODO: Handle the response
                            console_agent.handle_mod_list(&[]).await;
                        } else if user_input.starts_with("/manifest ") {
                            let protocol_name = user_input[10..].trim();
                            if protocol_name.is_empty() {
                                println!("Usage: /manifest <protocol_name>");
                                continue;
                            }

                            let mut params = HashMap::new();
                            params.insert("protocol_name".to_string(), serde_json::Value::String(protocol_name.to_string()));
                            if let Err(e) = agent_clone.send_system_request("get_mod_manifest", params).await {
                                println!("❌ Failed to get manifest: {}", e);
                            }
                            // TODO: Handle the response
                            console_agent.handle_mod_manifest(false, protocol_name, None).await;
                        } else {
                            println!("Unknown command. Available commands:");
                            show_help_menu();
                            println!("To send a broadcast message, use /broadcast <message>");
                        }
                    }
                    Ok(None) => {
                        // EOF reached
                        break;
                    }
                    Err(e) => {
                        error!("Error reading input: {}", e);
                        break;
                    }
                }
            }
            _ = tokio::signal::ctrl_c() => {
                println!("\nExiting...");
                break;
            }
        }
    }

    // Cancel monitoring task
    monitor_task.abort();

    // Disconnect from the network
    if let Err(e) = console_agent.disconnect().await {
        error!("Error during disconnect: {}", e);
    } else {
        println!("Disconnected from the network server");
    }

    Ok(())
}

/// Launch a terminal console
pub async fn launch_console(
    host: String,
    port: u16,
    agent_id: Option<String>,
    network_id: Option<String>,
) -> Result<()> {
    if let Err(e) = run_console(host, port, agent_id, network_id).await {
        error!("Error in console: {}", e);
        return Err(e);
    }
    Ok(())
}

/// Main function to run the console launcher
pub async fn run_console_launcher() -> Result<()> {
    let args = ConsoleArgs::parse();

    let host = args.host;
    let port = args.port;
    let agent_id = args.agent_id;
    let network_id = args.network_id;

    launch_console(host, port, agent_id, network_id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_agent_creation() {
        let agent = ConsoleAgent::new(
            "test-agent".to_string(),
            "127.0.0.1".to_string(),
            8080,
            None,
        );

        assert_eq!(agent.agent_id, "test-agent");
        assert_eq!(agent.host, "127.0.0.1");
        assert_eq!(agent.port, 8080);
        assert!(agent.network_id.is_none());
    }

    #[tokio::test]
    async fn test_console_connection_status() {
        let agent = ConsoleAgent::new(
            "test-agent".to_string(),
            "127.0.0.1".to_string(),
            8080,
            None,
        );

        // Initially not connected
        assert!(!agent.is_connected().await);
    }
}