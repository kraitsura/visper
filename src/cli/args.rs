//! Command Line Arguments
//!
//! CLI structure using clap derive macros.
//!
//! This file should:
//! - Define Args struct with global options (--config, --verbose, --ephemeral)
//! - Define Command enum with subcommands: init, run, chat, contacts, config
//! - Support nested subcommands for contacts management (add, remove, list, verify)
//! - Provide parse_args() method for easy argument parsing
