//! Transport Configuration
//!
//! Configure the network transport stack.
//!
//! This file should:
//! - Build TCP transport with Noise protocol encryption
//! - Configure Yamux for stream multiplexing over single connections
//! - Optionally add QUIC transport for better NAT traversal
//! - Configure connection timeouts and limits
//! - Support relay client for NAT hole punching fallback
//! - Return boxed transport for use in Swarm builder
