//! Network Connectors Module
//!
//! This module provides connector implementations for different network protocols.
//! Connectors are client-side components that connect to remote networks.

pub mod network_connector;

#[cfg(feature = "http")]
pub mod http_connector;

#[cfg(feature = "websocket")]
pub mod websocket_connector;

#[cfg(feature = "grpc")]
pub mod grpc_connector;

// Re-export main types
pub use network_connector::{NetworkConnector, NetworkConnectorConfig, ConnectorStatus, ConnectorStats, BaseNetworkConnector};

#[cfg(feature = "http")]
pub use http_connector::HttpConnector;

#[cfg(feature = "websocket")]
pub use websocket_connector::WebSocketConnector;

#[cfg(feature = "grpc")]
pub use grpc_connector::GrpcConnector;