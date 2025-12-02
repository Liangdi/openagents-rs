//! MCP (Model Context Protocol) Transport Implementation
//!
//! Provides MCP server functionality for connecting with LLM providers and tools.

use async_trait::async_trait;
use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use serde_json::{json, Value};

use super::{Transport, TransportConfig, TransportStatus, TransportStats, BaseTransport};
use crate::models::{Event, EventResponse};

/// MCP transport implementation
pub struct McpTransport {
    /// Base transport functionality
    base: BaseTransport,
    /// Server handle
    server_handle: Option<tokio::task::JoinHandle<()>>,
    /// Event handler for processing incoming events
    event_handler: Option<Arc<dyn Fn(Event) -> Result<EventResponse> + Send + Sync>>,
    /// Connected MCP clients/servers
    clients: Arc<RwLock<HashMap<String, McpClient>>>,
    /// Available tools and resources
    tools: Arc<RwLock<HashMap<String, McpTool>>>,
    /// Available resources
    resources: Arc<RwLock<HashMap<String, McpResource>>>,
}

/// MCP client connection information
#[derive(Debug, Clone)]
struct McpClient {
    client_id: String,
    name: String,
    version: String,
    capabilities: Vec<String>,
    connected_at: u64,
    last_activity: u64,
    events_sent: u64,
    events_received: u64,
}

/// MCP tool definition
#[derive(Clone)]
struct McpTool {
    name: String,
    description: String,
    schema: Value,
    handler: Arc<dyn Fn(Value) -> Result<Value> + Send + Sync>,
}

impl std::fmt::Debug for McpTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("McpTool")
            .field("name", &self.name)
            .field("description", &self.description)
            .field("schema", &self.schema)
            .finish()
    }
}

/// MCP resource definition
#[derive(Debug, Clone)]
struct McpResource {
    uri: String,
    name: String,
    description: String,
    mime_type: String,
    data: Option<Vec<u8>>,
}

impl McpTransport {
    /// Create a new MCP transport
    pub fn new(config: TransportConfig) -> Self {
        Self {
            base: BaseTransport::new("mcp".to_string(), config),
            server_handle: None,
            event_handler: None,
            clients: Arc::new(RwLock::new(HashMap::new())),
            tools: Arc::new(RwLock::new(HashMap::new())),
            resources: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Set the event handler
    pub fn set_event_handler<F>(mut self, handler: F) -> Self
    where
        F: Fn(Event) -> Result<EventResponse> + Send + Sync + 'static,
    {
        self.event_handler = Some(Arc::new(handler));
        self
    }

    /// Register a new tool
    pub async fn register_tool<F>(&self, name: String, description: String, schema: Value, handler: F)
    where
        F: Fn(Value) -> Result<Value> + Send + Sync + 'static,
    {
        let tool = McpTool {
            name: name.clone(),
            description,
            schema,
            handler: Arc::new(handler),
        };

        let mut tools = self.tools.write().await;
        tools.insert(name, tool);
        println!("🔧 Registered MCP tool");
    }

    /// Register a new resource
    pub async fn register_resource(&self, uri: String, name: String, description: String, mime_type: String, data: Option<Vec<u8>>) {
        let resource = McpResource {
            uri: uri.clone(),
            name,
            description,
            mime_type,
            data,
        };

        let mut resources = self.resources.write().await;
        resources.insert(uri, resource);
        println!("📄 Registered MCP resource");
    }

    /// Handle MCP initialize request
    async fn handle_initialize(&self, client_id: String, params: Value) -> Result<Value> {
        let client_name = params.get("clientInfo")
            .and_then(|info| info.get("name"))
            .and_then(|name| name.as_str())
            .unwrap_or("unknown")
            .to_string();

        let client_version = params.get("clientInfo")
            .and_then(|info| info.get("version"))
            .and_then(|version| version.as_str())
            .unwrap_or("1.0.0")
            .to_string();

        let capabilities: Vec<String> = params.get("capabilities")
            .and_then(|caps| caps.as_array())
            .map(|arr| arr.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.to_string())
                .collect())
            .unwrap_or_default();

        // Register client
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let client = McpClient {
            client_id: client_id.clone(),
            name: client_name.clone(),
            version: client_version.clone(),
            capabilities: capabilities.clone(),
            connected_at: now,
            last_activity: now,
            events_sent: 0,
            events_received: 0,
        };

        let mut clients = self.clients.write().await;
        clients.insert(client_id.clone(), client);

        println!("🔗 MCP client connected: {} v{}", client_name, client_version);

        // Return server capabilities
        Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {},
                "resources": {}
            },
            "serverInfo": {
                "name": "OpenAgents-RS",
                "version": "0.7.1"
            }
        }))
    }

    /// Handle tools/list request
    async fn handle_tools_list(&self) -> Result<Value> {
        let tools = self.tools.read().await;
        let tools_list: Vec<Value> = tools.values().map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": tool.schema
            })
        }).collect();

        Ok(json!({ "tools": tools_list }))
    }

    /// Handle tools/call request
    async fn handle_tools_call(&self, params: Value) -> Result<Value> {
        let tool_name = params.get("name")
            .and_then(|name| name.as_str())
            .ok_or_else(|| anyhow!("Tool name not specified"))?;

        let arguments = params.get("arguments")
            .unwrap_or(&json!({}))
            .clone();

        let tools = self.tools.read().await;
        if let Some(tool) = tools.get(tool_name) {
            match (tool.handler)(arguments) {
                Ok(result) => Ok(json!({
                    "content": [{
                        "type": "text",
                        "text": serde_json::to_string(&result).unwrap_or_default()
                    }]
                })),
                Err(e) => Ok(json!({
                    "content": [{
                        "type": "text",
                        "text": format!("Error: {}", e)
                    }],
                    "isError": true
                }))
            }
        } else {
            Err(anyhow!("Tool '{}' not found", tool_name))
        }
    }

    /// Handle resources/list request
    async fn handle_resources_list(&self) -> Result<Value> {
        let resources = self.resources.read().await;
        let resources_list: Vec<Value> = resources.values().map(|resource| {
            json!({
                "uri": resource.uri,
                "name": resource.name,
                "description": resource.description,
                "mimeType": resource.mime_type
            })
        }).collect();

        Ok(json!({ "resources": resources_list }))
    }

    /// Handle resources/read request
    async fn handle_resources_read(&self, params: Value) -> Result<Value> {
        let uri = params.get("uri")
            .and_then(|uri| uri.as_str())
            .ok_or_else(|| anyhow!("Resource URI not specified"))?;

        let resources = self.resources.read().await;
        if let Some(resource) = resources.get(uri) {
            match &resource.data {
                Some(data) => {
                    let data_str = String::from_utf8_lossy(data);
                    Ok(json!({
                        "contents": [{
                            "uri": resource.uri,
                            "mimeType": resource.mime_type,
                            "text": data_str
                        }]
                    }))
                }
                None => Err(anyhow!("Resource data not available")),
            }
        } else {
            Err(anyhow!("Resource '{}' not found", uri))
        }
    }
}

#[async_trait]
impl Transport for McpTransport {
    fn transport_type(&self) -> &'static str {
        "mcp"
    }

    fn status(&self) -> TransportStatus {
        self.base.status()
    }

    async fn start(&mut self) -> Result<()> {
        self.base.set_status(TransportStatus::Starting);

        let config = self.base.config().clone();
        let addr = format!("{}:{}", config.host, config.port);

        // This is a simplified implementation
        // In a real implementation, we would implement the full MCP protocol
        // with stdio transport or WebSocket transport

        println!("🚀 MCP transport started on {}", addr);

        let event_handler = self.event_handler.clone();
        let clients = self.clients.clone();
        let tools = self.tools.clone();
        let resources = self.resources.clone();

        let server_handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));

            loop {
                interval.tick().await;

                // Simulate MCP server activity
                let clients_guard = clients.read().await;
                let tools_guard = tools.read().await;
                let resources_guard = resources.read().await;

                println!("📊 MCP transport: {} clients, {} tools, {} resources",
                        clients_guard.len(), tools_guard.len(), resources_guard.len());
            }
        });

        self.server_handle = Some(server_handle);
        self.base.set_status(TransportStatus::Running);

        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        self.base.set_status(TransportStatus::Stopping);

        if let Some(handle) = self.server_handle.take() {
            handle.abort();
        }

        // Clear clients
        self.clients.write().await.clear();

        self.base.set_status(TransportStatus::Stopped);
        self.server_handle = None;

        println!("🛑 MCP transport stopped");

        Ok(())
    }

    async fn process_event(&self, event: Event) -> Result<EventResponse> {
        if let Some(handler) = &self.event_handler {
            handler(event)
        } else {
            Err(anyhow!("Event handler not set"))
        }
    }

    async fn send_to_client(&self, client_id: &str, event: Event) -> Result<()> {
        // In a real implementation, we would send via MCP protocol
        println!("📤 Sending event to MCP client: {}", client_id);
        Ok(())
    }

    async fn broadcast(&self, event: Event) -> Result<()> {
        let clients = self.clients.read().await;
        for client_id in clients.keys() {
            println!("📡 Broadcasting event to MCP client: {}", client_id);
        }
        println!("📡 Broadcasted MCP event: {:?}", event.event_name);
        Ok(())
    }

    fn client_count(&self) -> usize {
        self.clients.blocking_read().len()
    }

    fn connected_clients(&self) -> Vec<String> {
        self.clients.blocking_read().keys().cloned().collect()
    }

    async fn disconnect_client(&self, client_id: &str) -> Result<()> {
        let mut clients = self.clients.write().await;
        clients.remove(client_id);
        println!("🔌 Disconnected MCP client: {}", client_id);
        Ok(())
    }

    fn config(&self) -> &TransportConfig {
        self.base.config()
    }

    fn update_config(&mut self, config: TransportConfig) {
        self.base.update_config(config);
    }

    fn stats(&self) -> TransportStats {
        self.base.stats()
    }

    fn reset_stats(&mut self) {
        self.base.reset_stats();
    }

    async fn health_check(&self) -> Result<bool> {
        Ok(matches!(self.status(), TransportStatus::Running))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_transport_creation() {
        let config = TransportConfig::new("mcp".to_string(), "localhost".to_string(), 3000);
        let transport = McpTransport::new(config);
        assert_eq!(transport.transport_type(), "mcp");
        assert_eq!(transport.status(), TransportStatus::Stopped);
    }

    #[tokio::test]
    async fn test_mcp_tool_registration() {
        let config = TransportConfig::new("mcp".to_string(), "localhost".to_string(), 3000);
        let transport = McpTransport::new(config);

        let schema = json!({
            "type": "object",
            "properties": {
                "message": {"type": "string"}
            },
            "required": ["message"]
        });

        transport.register_tool(
            "echo".to_string(),
            "Echoes back the input message".to_string(),
            schema,
            |args: Value| -> Result<Value> {
                let message = args.get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("no message");
                Ok(json!({"echoed": message}))
            }
        ).await;

        let tools = transport.tools.read().await;
        assert_eq!(tools.len(), 1);
        assert!(tools.contains_key("echo"));
    }
}