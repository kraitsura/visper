//! Double Ratchet Algorithm
//!
//! Provides forward secrecy and post-compromise security.
//!
//! This file should:
//! - Define DoubleRatchet struct with root key, chain keys, DH keypairs, and counters
//! - Define RatchetMessage struct for encrypted message transport
//! - Initialize ratchet as Alice (initiator) or Bob (responder) from X3DH shared secret
//! - Implement symmetric ratchet: derive message keys from chain keys using HMAC
//! - Implement DH ratchet: generate new keypairs on message exchange direction change
//! - Encrypt messages with ChaCha20-Poly1305 using derived message keys
//! - Handle out-of-order messages by storing skipped message keys
//! - Decrypt messages, performing DH ratchet step when peer's public key changes
