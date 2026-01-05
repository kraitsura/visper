//! Event Handling
//!
//! Handle terminal and network events.
//!
//! This file should:
//! - Define AppEvent enum: Key, Resize, Tick, Network
//! - Define NetworkEvent enum for peer connects, disconnects, messages, receipts
//! - Define EventHandler struct managing event polling
//! - Set up crossterm event stream for terminal input
//! - Merge terminal events with network events using tokio::select
//! - Handle terminal resize events
//! - Generate periodic tick events for UI updates
//! - Debounce rapid key events if needed
