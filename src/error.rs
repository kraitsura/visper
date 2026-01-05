//! Error Types
//!
//! Custom error types for the Visper application.
//!
//! This file should:
//! - Define a unified Error enum using thiserror
//! - Include variants for: Crypto, Network, Storage, Protocol, IO errors
//! - Implement From conversions for underlying library errors (libp2p, ed25519, etc.)
//! - Export a Result type alias for convenience
