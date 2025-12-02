//! Network Transports Module
//!
//! This module provides transport implementations for different network protocols.
//! Transports are server-side components that accept connections from remote connectors.

pub mod transport;

#[cfg(feature = "http")]
pub mod http_transport;

#[cfg(feature = "websocket")]
pub mod websocket_transport;

#[cfg(feature = "grpc")]
pub mod grpc_transport;

pub mod mcp_transport;

// Re-export main types
pub use transport::{Transport, TransportConfig, TransportStats, TransportStatus, BaseTransport, ClientInfo};

#[cfg(feature = "http")]
pub use http_transport::HttpTransport;

#[cfg(feature = "websocket")]
pub use websocket_transport::WebSocketTransport;

#[cfg(feature = "grpc")]
pub use grpc_transport::GrpcTransport;

pub use mcp_transport::McpTransport;