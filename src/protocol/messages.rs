//! Message Types
//!
//! Defines all message types in the protocol.
//!
//! This file should:
//! - Define Message envelope struct with sender, recipient, timestamp, ID, and encrypted payload
//! - Define MessageType enum for inner message content (text, file, receipt, typing, key exchange)
//! - Define ReceiptStatus enum (Delivered, Read)
//! - Generate unique message IDs using random bytes or content hash
//! - Implement expiration checking for ephemeral messages
//! - Serialize/deserialize messages using bincode for wire transmission
