//! Chat Widget
//!
//! Displays message history.
//!
//! This file should:
//! - Define ChatWidget struct implementing ratatui Widget trait
//! - Accept messages slice and scroll offset as builder parameters
//! - Render messages with timestamps in appropriate format
//! - Differentiate sent vs received messages with alignment or color
//! - Handle scrolling through message history
//! - Show delivery and read receipt indicators
//! - Handle empty state with placeholder message
