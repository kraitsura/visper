//! Basic Node Example
//!
//! A minimal example showing how to start a P2P node.
//!
//! This file should:
//! - Initialize tracing for logging
//! - Generate or load a cryptographic identity
//! - Build TCP + Noise transport
//! - Create VisperBehaviour with GossipSub and mDNS
//! - Build and start the libp2p Swarm
//! - Listen on a random port
//! - Subscribe to a GossipSub topic
//! - Run event loop printing discovered peers and received messages
//! - Read stdin and broadcast messages to the network
