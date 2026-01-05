//! Message Storage
//!
//! Persistent storage for message history.
//!
//! This file should:
//! - Define StoredMessage struct with ID, sender, timestamp, content, and delivery status
//! - Define MessageStore struct managing per-conversation encrypted storage
//! - Store messages encrypted per-conversation in chunked files
//! - Retrieve messages with pagination (limit and before timestamp)
//! - Search messages across conversations with full-text search
//! - Mark messages as delivered or read
//! - Delete expired ephemeral messages on cleanup
//! - Support ephemeral mode with RAM-only storage
