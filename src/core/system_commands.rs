//! System commands for OpenAgents

use std::collections::HashMap;
use crate::models::{Event, EventResponse};

/// System command processor
pub struct SystemCommandProcessor {
    /// Command handlers
    handlers: HashMap<String, Box<dyn Fn(Event) -> std::pin::Pin<Box<dyn std::future::Future<Output = EventResponse> + Send>> + Send + Sync>>,
}

impl SystemCommandProcessor {
    /// Create a new system command processor
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }

    /// Register a command handler
    pub fn register_handler<F, Fut>(&mut self, command: String, handler: F)
    where
        F: Fn(Event) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = EventResponse> + Send + 'static,
    {
        self.handlers.insert(command, Box::new(move |event| {
            Box::pin(handler(event))
        }));
    }

    /// Process a system command
    pub async fn process_command(&self, event: Event) -> EventResponse {
        if let Some(handler) = self.handlers.get(&event.event_name) {
            handler(event).await
        } else {
            EventResponse::error(format!("Unknown command: {}", event.event_name))
        }
    }
}

impl Default for SystemCommandProcessor {
    fn default() -> Self {
        Self::new()
    }
}