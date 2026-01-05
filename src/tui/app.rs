//! Application State
//!
//! Core application state and logic.
//!
//! This file should:
//! - Define View enum: Contacts, Chat, Settings, Help
//! - Define InputMode enum: Normal, Editing, Command
//! - Define App struct with running state, current view, input buffer, contacts, messages, etc.
//! - Handle keyboard input by routing to mode-specific handlers
//! - Handle Normal mode navigation (j/k, arrows, enter, q, tab)
//! - Handle Editing mode text input and message sending
//! - Handle Command mode for slash commands (/connect, /add, /verify)
//! - Process commands and execute corresponding actions
//! - Coordinate between UI events and network operations
