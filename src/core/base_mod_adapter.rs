//! Base mod adapter for OpenAgents

/// Base mod adapter for handling mod events
pub struct BaseModAdapter {
    /// Adapter name
    name: String,
}

impl BaseModAdapter {
    /// Create a new base mod adapter
    pub fn new(name: String) -> Self {
        Self { name }
    }

    /// Get adapter name
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Default for BaseModAdapter {
    fn default() -> Self {
        Self::new("default".to_string())
    }
}