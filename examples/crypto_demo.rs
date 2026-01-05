//! Cryptography Demo
//!
//! Demonstrates the cryptographic primitives.
//!
//! This file should:
//! - Generate two identities (Alice and Bob)
//! - Have Bob create and publish a prekey bundle
//! - Have Alice initiate X3DH with Bob's bundle to get shared secret
//! - Initialize Double Ratchet for both parties
//! - Exchange several encrypted messages back and forth
//! - Verify successful decryption on both sides
//! - Demonstrate forward secrecy by showing old keys cannot decrypt new messages
