# Visper

This is my fully hand-coded practice repo for learning Rust. P2P Decentralized Encrypted Messaging CLI

## Project Structure

```
src/
├── main.rs           # Entry point
├── lib.rs            # Library exports
├── error.rs          # Error types
├── cli/              # Command-line interface
│   ├── mod.rs
│   └── args.rs       # Argument parsing (clap)
├── network/          # P2P networking (libp2p)
│   ├── mod.rs
│   ├── node.rs       # Swarm management
│   ├── behaviour.rs  # NetworkBehaviour
│   ├── discovery.rs  # Peer discovery
│   └── transport.rs  # Transport config
├── crypto/           # Cryptography
│   ├── mod.rs
│   ├── identity.rs   # Ed25519 identity
│   ├── x3dh.rs       # Key exchange
│   ├── ratchet.rs    # Double Ratchet
│   └── session.rs    # Session management
├── protocol/         # Wire protocol
│   ├── mod.rs
│   ├── messages.rs   # Message types
│   ├── handshake.rs  # Connection handshake
│   └── sync.rs       # Offline sync
├── storage/          # Persistence
│   ├── mod.rs
│   ├── keystore.rs   # Key storage
│   ├── messages.rs   # Message history
│   └── contacts.rs   # Contact list
└── tui/              # Terminal UI (ratatui)
    ├── mod.rs
    ├── app.rs        # App state
    ├── events.rs     # Event handling
    ├── ui.rs         # Rendering
    └── widgets/      # Custom widgets
        ├── mod.rs
        ├── chat.rs
        ├── contacts.rs
        └── input.rs
```

## Development Order

Suggested order for implementation:

### Phase 1: Foundations
1. `error.rs` - Define error types
2. `cli/args.rs` - Basic CLI parsing
3. `crypto/identity.rs` - Generate keypairs

### Phase 2: Networking
4. `network/transport.rs` - TCP + Noise
5. `network/behaviour.rs` - GossipSub + mDNS
6. `network/node.rs` - Swarm setup
7. `network/discovery.rs` - Peer finding

### Phase 3: Encryption
8. `crypto/x3dh.rs` - Key exchange
9. `crypto/ratchet.rs` - Double Ratchet
10. `crypto/session.rs` - Session state

### Phase 4: Protocol
11. `protocol/messages.rs` - Message types
12. `protocol/handshake.rs` - Connection setup
13. `protocol/sync.rs` - Offline messages

### Phase 5: Storage
14. `storage/keystore.rs` - Key persistence
15. `storage/contacts.rs` - Contact list
16. `storage/messages.rs` - Message history

### Phase 6: UI
17. `tui/app.rs` - App state
18. `tui/events.rs` - Event loop
19. `tui/ui.rs` - Layout
20. `tui/widgets/` - Components

## Running

```bash
# Build
cargo build

# Run (once implemented)
cargo run

# Run examples
cargo run --example basic_node
cargo run --example crypto_demo

# Run tests
cargo test
```

## Resources

- [libp2p Rust](https://github.com/libp2p/rust-libp2p)
- [Signal Protocol Specs](https://signal.org/docs/)
- [Ratatui](https://ratatui.rs/)
