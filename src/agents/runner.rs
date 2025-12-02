//! Agent runner implementation for OpenAgents

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{RwLock, Mutex};
use anyhow::{Result, anyhow};
use tracing::{info, error, debug, warn};

use crate::models::{Event, EventResponse, EventThread};
use crate::models::event_context::EventContext;
use crate::models::agent_config::AgentConfig;
use crate::core::AgentClient;

/// Base agent runner with event processing capabilities
pub struct AgentRunner {
    /// Agent ID
    pub agent_id: String,

    /// Agent configuration
    pub agent_config: Option<AgentConfig>,

    /// Network client
    client: Arc<Mutex<Option<AgentClient>>>,

    /// Running state
    is_running: Arc<RwLock<bool>>,

    /// Event threads
    event_threads: Arc<RwLock<HashMap<String, EventThread>>>,

    /// Processed event IDs (to avoid duplicates)
    processed_event_ids: Arc<RwLock<std::collections::HashSet<String>>>,

    /// Event handlers by pattern
    event_handlers: Arc<RwLock<Vec<EventHandler>>>,

    /// Loop task handle
    loop_task: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,

    /// Polling interval in seconds
    poll_interval: u64,
}

/// Event handler for pattern-based event routing
#[derive(Clone)]
pub struct EventHandler {
    /// Pattern to match (supports wildcards)
    pub pattern: String,

    /// Handler function
    pub handler: Arc<dyn Fn(EventContext) -> Result<()> + Send + Sync>,
}

impl std::fmt::Debug for EventHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventHandler")
            .field("pattern", &self.pattern)
            .field("handler", &"<handler>")
            .finish()
    }
}

impl EventHandler {
    /// Create a new event handler
    pub fn new<F>(pattern: String, handler: F) -> Self
    where
        F: Fn(EventContext) -> Result<()> + Send + Sync + 'static,
    {
        Self {
            pattern,
            handler: Arc::new(handler),
        }
    }

    /// Check if this handler matches the given event name
    pub fn matches(&self, event_name: &str) -> bool {
        // Simple pattern matching - support * wildcard
        if self.pattern == "*" {
            return true;
        }

        if self.pattern.contains('*') {
            // Convert pattern to regex
            let regex_pattern = self.pattern.replace('*', ".*");
            if let Ok(re) = regex::Regex::new(&format!("^{}$", regex_pattern)) {
                return re.is_match(event_name);
            }
        }

        self.pattern == event_name
    }

    /// Execute the handler
    pub fn execute(&self, context: EventContext) -> Result<()> {
        (self.handler)(context)
    }
}

impl AgentRunner {
    /// Create a new agent runner
    pub fn new(agent_id: String, agent_config: Option<AgentConfig>) -> Self {
        Self {
            agent_id,
            agent_config,
            client: Arc::new(Mutex::new(None)),
            is_running: Arc::new(RwLock::new(false)),
            event_threads: Arc::new(RwLock::new(HashMap::new())),
            processed_event_ids: Arc::new(RwLock::new(std::collections::HashSet::new())),
            event_handlers: Arc::new(RwLock::new(Vec::new())),
            loop_task: Arc::new(Mutex::new(None)),
            poll_interval: 1,
        }
    }

    /// Set polling interval
    pub fn with_poll_interval(mut self, interval_seconds: u64) -> Self {
        self.poll_interval = interval_seconds;
        self
    }

    /// Register an event handler
    pub async fn register_event_handler<F>(&self, pattern: String, handler: F)
    where
        F: Fn(EventContext) -> Result<()> + Send + Sync + 'static,
    {
        let pattern_clone = pattern.clone();
        let event_handler = EventHandler::new(pattern, handler);
        let mut handlers = self.event_handlers.write().await;
        handlers.push(event_handler);
        info!("Registered event handler for pattern: {}", pattern_clone);
    }

    
    /// Start the agent runner
    pub async fn start(&mut self, host: &str, port: u16) -> Result<()> {
        info!("Starting AgentRunner {}", self.agent_id);

        // Create and configure client with network discovery
        let mut client = AgentClient::new(self.agent_id.clone());
        client.connect(host, port, None).await?; // Auto-discover transport

        // Register agent with server
        if let Err(e) = client.register_agent().await {
            warn!("Failed to register agent with server: {}", e);
        }

        // Subscribe to relevant events
        let event_patterns = vec![
            "thread.*".to_string(),
            "agent.message".to_string(),
            "channel.*".to_string(),
        ];
        if let Err(e) = client.subscribe_events(event_patterns).await {
            warn!("Failed to subscribe to events: {}", e);
        }

        // Start message polling
        if let Err(e) = client.start_message_polling().await {
            warn!("Failed to start message polling: {}", e);
        }

        // Store client
        {
            let mut client_guard = self.client.lock().await;
            *client_guard = Some(client);
        }

        // Set running state
        {
            let mut running = self.is_running.write().await;
            *running = true;
        }

        // Start the event processing loop
        self.start_event_loop().await?;

        // Setup agent
        self.setup().await?;

        info!("AgentRunner {} started successfully", self.agent_id);
        Ok(())
    }

    /// Wait for the agent to stop
    pub async fn wait_for_stop(&self) {
        while *self.is_running.read().await {
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    }

    /// Stop the agent runner
    pub async fn stop(&self) -> Result<()> {
        info!("Stopping AgentRunner {}", self.agent_id);

        // Set running state to false
        {
            let mut running = self.is_running.write().await;
            *running = false;
        }

        // Cancel the loop task
        {
            let mut task_guard = self.loop_task.lock().await;
            if let Some(task) = task_guard.take() {
                task.abort();
            }
        }

        // Disconnect client
        {
            let mut client_guard = self.client.lock().await;
            if let Some(mut client) = client_guard.take() {
                client.disconnect().await?;
            }
        }

        // Teardown
        self.teardown().await?;

        info!("AgentRunner {} stopped", self.agent_id);
        Ok(())
    }

    /// Send an event
    pub async fn send_event(&self, event: Event) -> Result<EventResponse> {
        if let Some(client) = self.client.lock().await.as_ref() {
            client.send_event(event).await
        } else {
            Err(anyhow!("Not connected to network"))
        }
    }

    /// Get event threads
    pub async fn get_event_threads(&self) -> HashMap<String, EventThread> {
        self.event_threads.read().await.clone()
    }

    /// Setup agent (override in subclasses)
    pub async fn setup(&self) -> Result<()> {
        info!("Setting up AgentRunner {}", self.agent_id);
        Ok(())
    }

    /// Teardown agent (override in subclasses)
    pub async fn teardown(&self) -> Result<()> {
        info!("Tearing down AgentRunner {}", self.agent_id);
        Ok(())
    }

    /// React to an event (override in subclasses)
    pub async fn react(&self, context: EventContext) -> Result<()> {
        debug!("AgentRunner {} reacting to event: {}",
               self.agent_id, context.event.event_name);

        // Execute matching event handlers
        let handlers = self.event_handlers.read().await;
        for handler in handlers.iter() {
            if handler.matches(&context.event.event_name) {
                debug!("Executing handler for pattern: {}", handler.pattern);
                if let Err(e) = handler.execute(context.clone()) {
                    error!("Error in event handler: {}", e);
                }
            }
        }

        Ok(())
    }

    /// Start the event processing loop
    async fn start_event_loop(&self) -> Result<()> {
        let is_running = self.is_running.clone();
        let event_threads = self.event_threads.clone();
        let processed_event_ids = self.processed_event_ids.clone();
        let client = self.client.clone();
        let agent_id = self.agent_id.clone();
        let poll_interval = self.poll_interval;

        let task = tokio::spawn(async move {
            info!("Event processing loop started for agent {}", agent_id);

            while *is_running.read().await {
                if let Err(e) = AgentRunner::process_events(&client, &event_threads, &processed_event_ids, &agent_id).await {
                    error!("Error processing events: {}", e);
                }

                tokio::time::sleep(tokio::time::Duration::from_secs(poll_interval)).await;
            }

            info!("Event processing loop stopped for agent {}", agent_id);
        });

        {
            let mut task_guard = self.loop_task.lock().await;
            *task_guard = Some(task);
        }

        Ok(())
    }

    /// Process incoming events
    async fn process_events(
        client: &Arc<Mutex<Option<AgentClient>>>,
        event_threads: &Arc<RwLock<HashMap<String, EventThread>>>,
        processed_event_ids: &Arc<RwLock<std::collections::HashSet<String>>>,
        agent_id: &str,
    ) -> Result<()> {
        // For now, we'll simulate event processing
        // In a real implementation, this would poll the network for new events

        // Check if we have a client
        let client_guard = client.lock().await;
        if client_guard.is_none() {
            return Ok(());
        }

        drop(client_guard);

        // Simulate checking for new events (this would be real network polling)
        debug!("Checking for new events for agent {}", agent_id);

        // TODO: Implement actual event polling from network
        // For now, we'll just return Ok
        Ok(())
    }
}

/// Default implementation for creating agents
pub fn create_agent_runner(agent_id: String, config: Option<AgentConfig>) -> AgentRunner {
    AgentRunner::new(agent_id, config)
}