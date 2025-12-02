//! Utility functions for OpenAgents

use uuid::Uuid;

/// Generate a unique ID
pub fn generate_id() -> String {
    Uuid::new_v4().to_string()
}

/// Generate a unique ID with prefix
pub fn generate_id_with_prefix(prefix: &str) -> String {
    format!("{}_{}", prefix, Uuid::new_v4().to_string().chars().take(8).collect::<String>())
}