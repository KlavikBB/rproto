[English](README.md) | [Русский](README.ru.md)

# rproto — Learn Rust by Building

**Project 03 — Binary Protocols and TCP Networking**

rproto is a small binary application-layer protocol and a TCP client-server application built as a Project-Based Learning (PBL) exercise.

The goal is to design a protocol, implement its wire format, and understand network I/O by building your own implementation with an AI tutor, rather than copying the reference code.

Previous project: [rcopy — Learn Rust by Building](https://github.com/KlavikBB/rcopy).

## What you will learn

- Binary protocol design, framing, and serialization
- Bit masks, opcodes, and status codes
- Type invariants, newtypes, and module boundaries
- Byte slices, UTF-8 validation, and byte lengths
- Ownership, borrowing, and lifetimes in protocol APIs
- Generic stream I/O, partial reads and writes, and EOF
- Structured error handling and error propagation
- TCP listeners, connections, and request-response communication
- Connection lifetime and read timeouts
- Integration testing and fault injection
- Basic TCP traffic analysis with Wireshark

## Features

- Two-byte frame header and payloads of up to 255 bytes
- Text requests and responses with a numeric status and optional UTF-8 diagnostic description
- Preservation of unknown opcodes and status codes
- Validation of incoming frames and response diagnostics
- Stream framing independent of individual read boundaries
- Interactive TCP client and a server handling clients sequentially
- Multiple request-response exchanges over one connection
- Server read timeout and isolation of client connection errors
- 58 integration tests
- Only the Rust standard library; no unsafe Rust

See [PROTOCOL.md](PROTOCOL.md) for the wire format, status codes, and protocol rules.

## Build and run

Requirements: Rust stable with Rust 2024 edition support and Cargo.

Build:

```bash
cargo build --release
```

Start the server in one terminal:

```bash
cargo run --bin server
```

Start the client in another terminal:

```bash
cargo run --bin client
```

Both programs use the loopback address `127.0.0.1:8585`.

Example client session:

```text
> Hello
response received
opcode: 0x81
status code: 0x00
> quit
```

The client trims input, accepts empty messages, rejects messages exceeding 255 UTF-8 bytes locally, and closes the connection on `quit` or standard-input EOF. The server currently returns an acknowledgment with no diagnostic text for valid messages. It configures a 10-second read timeout; this is not a deadline for the entire frame. After a connection ends, the server can accept another client.

## Testing

```bash
cargo test
```

Code quality checks:

```bash
cargo fmt --check
cargo check
cargo clippy --all-targets -- -D warnings
```

The integration tests exercise the protocol modules and generic stream operations without requiring a live TCP connection. Test the client-server application separately on loopback.

## Project structure

```text
rproto/
├── src/
│   ├── bin/
│   │   ├── client.rs
│   │   └── server.rs
│   ├── error.rs
│   ├── frame.rs
│   ├── handler.rs
│   ├── lib.rs
│   ├── opcode.rs
│   ├── payload.rs
│   ├── status.rs
│   └── stream.rs
├── tests/
│   ├── frame_tests.rs
│   ├── handler_tests.rs
│   ├── opcode_tests.rs
│   ├── payload_tests.rs
│   ├── status_tests.rs
│   └── stream_tests.rs
├── Cargo.toml
├── Cargo.lock
├── README.md
├── README.ru.md
├── PROTOCOL.md
├── TUTOR_RULES.md
├── MILESTONES.md
├── PROJECT_CONTEXT.md
└── LICENSE
```

## Getting started with Project-Based Learning

1. Install Rust stable and Cargo.
2. Create a new Project in ChatGPT or configure another AI tutor.
3. Copy [TUTOR_RULES.md](TUTOR_RULES.md) into your tutor's instructions.
4. Add [MILESTONES.md](MILESTONES.md), [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md), and [PROTOCOL.md](PROTOCOL.md) as reference material.
5. Create your own empty Cargo project.
6. Ask your AI tutor for the first milestone.

**Important:** Do not ask AI to write Rust code for you. The purpose is to develop independent problem-solving skills.

## How learning works

Your AI tutor introduces one milestone at a time. You implement it, investigate compiler errors, test your assumptions, and submit your work for review.

The tutor explains concepts and provides progressive hints without generating solutions. A milestone is complete when you understand why your implementation works, not merely when it compiles.

## Reference implementation

This repository contains the reference implementation and its Git history. Explore the history to see how the project evolved from a protocol specification to a TCP client and server. Avoid reading ahead if you want to solve the exercises independently.

## Limitations

rproto is an educational application protocol, not a production messaging system or a TCP implementation.

The server handles one active client at a time. There is no authentication, encryption, peer discovery, P2P communication, request pipelining, automatic reconnection, or application-level retransmission. The client and server use a fixed local address. TCP is provided by the operating system.

See [PROTOCOL.md](PROTOCOL.md) for protocol-level limitations and [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md) for implementation details.

## License

MIT — see [LICENSE](LICENSE).

## Philosophy

**Build first. Understand deeply. Use AI as a teacher, not a code generator.**
