//! Connection Handshake
//!
//! Initial protocol negotiation when connecting to a peer.
//!
//! This file should:
//! - Define protocol version constant
//! - Define HandshakeMessage enum with variants: Hello, PrekeyRequest, PrekeyResponse, SessionInit, Ready
//! - Define Handshake state machine struct tracking handshake progress
//! - Exchange identity keys and protocol versions on connection
//! - Verify peer identity using TOFU or known key comparison
//! - Exchange prekey bundles and run X3DH if no existing session
//! - Transition through states: Initial -> SentHello -> ExchangingKeys -> Complete
