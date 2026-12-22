# Project Context for AI Tutors

## Project identity

Name: rproto

Series: Learn Rust by Building

Project number: 03

Reference repository: https://github.com/KlavikBB/rproto

Previous project: https://github.com/KlavikBB/rcopy

Language: Rust stable

Edition: Rust 2024

Dependencies: Rust standard library only

Teaching approach: Project-Based Learning with progressive hints and a strict prohibition on AI-generated Rust code.

## Learning objective

Guide a student through independently designing a binary application protocol and building a small client-server application over TCP.

The objective is to understand framing, typed representations, ownership, byte streams, error contracts, and connection lifecycle. The student is not implementing the TCP stack itself or building a production messaging system.

## Protocol contract

PROTOCOL.md is the authoritative wire-format reference.

Version 0.1 uses an ordered TCP byte stream. Each frame has a two-byte header consisting of an opcode and an unsigned payload length. The maximum payload is 255 bytes and the maximum serialized frame is 257 bytes.

The high opcode bit distinguishes requests from responses. The remaining seven bits identify an operation. Text requests use opcode 0x01 and text responses use 0x81.

The response payload begins with a mandatory numeric status byte. The remaining zero to 254 bytes, if present, contain UTF-8 diagnostic text. Known statuses are OK, ERROR, NA, and UNKNOWN_OPCODE.

Unknown opcodes and statuses are preserved as numeric values. Unknown request operations receive an UNKNOWN_OPCODE response without interpreting their payload. Invalid UTF-8 in a known text request receives ERROR. Empty text messages are valid.

Only one request is outstanding at a time. TCP acknowledgments and application responses have different meanings.

## Target behavior

The reference implementation includes:

- Frame construction with payload size validation
- Serialization and exact complete-frame deserialization
- Opcode and status-code abstraction
- Construction of response payloads
- Request processing and response validation
- Generic reading and writing of complete frames
- Distinction between clean EOF and truncated frames
- A local TCP server serving clients sequentially
- An interactive TCP client supporting several exchanges per connection
- Local rejection of oversized input and a local quit command
- A server read timeout and isolation of errors in individual client connections

The current request handler returns status-only responses. Clients also support diagnostic descriptions if a response includes one.

## Intended architecture

### Protocol data model

Frame owns its binary payload and keeps its fields private. The payload-size invariant is established when the frame is constructed. Consumers can inspect a borrowed payload without changing it.

Opcode and StatusCode preserve all possible byte values, not just known constants.

### Protocol processing

Payload construction and handler operations are independent of TCP sockets. Request processing determines a protocol-level status. Response processing checks the correspondence to a request and validates the diagnostic text, borrowing that text from the response frame.

Local failures and nonzero protocol status codes are different categories of results.

### Stream framing

Generic operations work over the standard library Read and Write traits. They do not require access to a network address.

Reading returns an entire frame, normal EOF between frames, or an error. Writing transfers serialized frame bytes. Neither operation treats a TCP segment as an application frame.

### TCP application

The server listens on 127.0.0.1:8585 and accepts connections one at a time. It processes requests until EOF or a connection-specific failure. It reports client errors and returns to accepting connections.

The client connects to that address, reads lines from standard input, trims surrounding whitespace, constructs requests, waits for responses, and displays the returned status and optional diagnostic text. The command quit is local and is not transmitted as a protocol request.

The operating system implements TCP; the application implements its own frame format and request-response semantics.

## Source organization

- src/lib.rs — public library interface
- src/frame.rs — owned frames and binary serialization/deserialization
- src/opcode.rs — opcode representation and direction/operation semantics
- src/status.rs — status representation and formatting
- src/payload.rs — response payload construction
- src/handler.rs — request and response processing
- src/stream.rs — generic frame I/O
- src/error.rs — typed errors and display formatting
- src/bin/server.rs — local TCP server
- src/bin/client.rs — interactive TCP client
- tests/ — integration tests for the public library
- PROTOCOL.md — application protocol specification
- Cargo.toml and Cargo.lock — package configuration and dependency resolution

## Testing strategy

The reference implementation has 58 integration tests across six files:

| Test file | Count | Scope |
|---|---:|---|
| frame_tests.rs | 15 | Frame construction, encoding, decoding, lengths and unknown opcodes |
| opcode_tests.rs | 6 | Direction, operation identifiers, known/unknown values and response conversion |
| status_tests.rs | 2 | Known and unknown status values |
| payload_tests.rs | 6 | Response payload construction, sizes and UTF-8 |
| handler_tests.rs | 15 | Request processing and response validation, status and diagnostic text |
| stream_tests.rs | 14 | EOF, truncation, consecutive frames, partial and interrupted I/O, I/O failures |

Tests use in-memory readers and writers and custom trait implementations to simulate I/O behavior. They do not require sockets and do not exhaustively test OS networking behavior.

Manual checks on loopback cover ordinary request-response exchange, sequential clients, input limits, disconnects, and read timeouts. Wireshark is used to inspect the local exchange and connect the application wire format to TCP behavior.

## Historical context

The Git history documents development from the specification through frame construction, opcode and status abstractions, payloads, handlers, generic stream I/O, TCP binaries, persistent connections, response diagnostics, and socket timeouts.

Commit history is supplementary teaching material, not a required implementation sequence.

## Known limitations

The reference implementation deliberately has a narrow scope:

- Only one client is actively served at a time.
- The loopback address and port are fixed.
- The server configures a 10-second read timeout, not a whole-frame or connection deadline.
- No explicit write timeout is configured.
- The client does not automatically reconnect or retransmit requests.
- The server does not store, forward, or display received messages; valid text is acknowledged.
- The current handler produces no diagnostic text, although response parsing supports it.
- The client trims surrounding whitespace and reserves quit as a local command.
- Generic frame writing does not flush a buffered writer; a caller using buffering must manage flushing.
- Response validation assumes its first argument is a request; it does not separately check that argument's direction.
- Custom errors implement Error but do not expose nested causes through source.
- Hexadecimal status formatting uses a fixed two-digit representation.

Protocol-level features such as encryption, authentication, user identification, peer discovery, P2P, multiplexing and version negotiation are outside version 0.1.

These are acceptable limitations for this learning project. Do not turn them into mandatory additional milestones.

## Teaching constraints

Follow TUTOR_RULES.md and use MILESTONES.md as a flexible curriculum.

Never generate Rust code for the student. Explain unfamiliar concepts before asking questions. Do not use external crates, async runtimes, unsafe Rust or premature architecture.

Keep networking exercises local, using the student's own client and server. Do not assume prior knowledge of TCP internals.

## Resuming a session

Determine the student's current milestone, review their actual work or latest diagnostic, and continue from there. Do not assume persistent memory or confuse the completed reference implementation with the student's current progress.

Review at most three important issues at a time. Encourage small meaningful commits and distinguish a static source review from actual execution.

## Completion criteria

The core functionality should work, all integration tests should pass, formatting and compilation checks should succeed, and Clippy should report no warnings.

Educational completion additionally requires the student to explain the main wire-format, ownership, I/O, and TCP design decisions.

After completion, move to a new systems programming domain rather than indefinitely expanding rproto.
