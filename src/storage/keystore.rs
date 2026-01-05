//! Key Storage
//!
//! Secure storage for cryptographic keys.
//!
//! This file should:
//! - Define KeyStore struct managing encrypted key persistence
//! - Derive encryption key from password using Argon2
//! - Store and load identity keypair encrypted at rest
//! - Store and load signed prekey and one-time prekey pool
//! - Store and load session states per peer
//! - Consume (delete) one-time prekeys after use
//! - Support ephemeral mode with RAM-only storage
//! - Encrypt data with ChaCha20-Poly1305 using random nonces
