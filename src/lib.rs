//! OpenAgents - AI Agent Networks for Open Collaboration
//!
//! A flexible framework for building multi-agent systems with customizable protocols.
//! This is the Rust implementation of the OpenAgents framework.

pub mod agents;
pub mod config;
pub mod core;
pub mod launchers;
pub mod lms;
pub mod models;
pub mod mods;
pub mod utils;

pub use crate::core::network::AgentNetwork;
pub use crate::models::agent_config::AgentConfig;
pub use crate::models::network_config::NetworkConfig;

/// OpenAgents version
pub const VERSION: &str = "0.7.1";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert_eq!(VERSION, "0.7.1");
    }
}