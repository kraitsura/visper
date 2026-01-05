//! Cryptographic Identity
//!
//! Manages the user's long-term identity keypair.
//!
//! This file should:
//! - Define Identity struct holding Ed25519 signing keypair
//! - Define PublicIdentity struct for sharing with others
//! - Implement keypair generation using ed25519-dalek
//! - Convert Ed25519 keys to X25519 for Diffie-Hellman key exchange
//! - Compute human-readable fingerprints (grouped hex) for verification
//! - Serialize/deserialize identity for persistent storage
//! - Sign and verify messages using Ed25519 signatures
