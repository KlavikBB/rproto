# rproto — Learning Milestones

## Project 03 — Binary Protocols and TCP Networking

This document describes a learning trajectory, not an implementation guide. The tutor should introduce one milestone at a time and adapt the sequence to the student's progress.

## Prerequisites

- Ownership, borrowing, slices, String, Vec, Option, and Result
- Structs, enums, traits, generics, and module visibility
- Basic testing and the Read and Write contracts
- Basic command-line interaction and Git

Completing [rkv](https://github.com/KlavikBB/rkv) and [rcopy](https://github.com/KlavikBB/rcopy) is recommended. Prior knowledge of TCP internals is not required.

Use Rust stable, Cargo, and the standard library only. Do not use unsafe Rust. Work with the student's own local client and server.

## Phase 1 — Protocol design and binary frames

### Milestone 1 — Protocol specification

Define a small binary request-response protocol for text messages. Specify the header, payload, length limits, operation identifiers, responses, and errors before implementing them.

Concepts: application-layer protocols, byte representation, framing, UTF-8, numeric fields, protocol invariants.

Completion criteria:

- The wire format is unambiguous and documented in PROTOCOL.md.
- The student can distinguish a complete frame from its payload.
- Request and response semantics are defined.
- The student can interpret a simple frame written in hexadecimal.

### Milestone 2 — Frame representation, serialization, and deserialization

Create a frame abstraction that can be converted to bytes and reconstructed from a complete byte sequence.

Concepts: encapsulation, newtypes, Vec, slices, ownership, length validation, Result, integration tests.

Completion criteria:

- Empty and maximum-size payloads are accepted.
- Oversized payloads are rejected.
- Serialized bytes match the specification.
- Incomplete headers, truncated payloads, and excess data are rejected by the complete-frame decoder.
- Unknown opcode bytes survive a round trip.
- Tests verify the frame invariant and wire format.

## Phase 2 — Protocol semantics

### Milestone 3 — Opcodes and status codes

Represent operation identifiers and response status values independently without discarding unknown numeric values.

Concepts: bitwise operations, newtype pattern, constants, private fields, conversion, equality.

Completion criteria:

- Request and response direction can be distinguished.
- A response preserves the request's operation identifier.
- Known and unknown values can be identified and converted without loss.
- Tests cover direction, mapping, and unknown values.

### Milestone 4 — Response payloads and request handling

Build response payloads and process incoming request frames according to the specification.

Concepts: UTF-8 validation, byte length versus character count, error types, Result, distinction between protocol status and local errors.

Completion criteria:

- Responses include a mandatory status byte and optional diagnostic text.
- The diagnostic text respects the 254-byte limit.
- Valid and empty text requests receive an OK status.
- Invalid UTF-8 receives ERROR, and unknown request operations receive UNKNOWN_OPCODE.
- A response passed to the request handler is rejected.
- Tests cover boundary conditions and error priority.

## Phase 3 — Stream I/O

### Milestone 5.1 — Reading frames from a byte stream

Read one complete frame from a generic reader, without assuming that each read corresponds to an application message.

Concepts: Read, read_exact, stream position, EOF, Interrupted, mutable borrowing, Result and Option.

Completion criteria:

- Clean EOF between frames is distinguished from unexpected EOF within a frame.
- Consecutive frames can be read independently.
- Partial reads and interrupted operations are handled.
- I/O errors are propagated.
- In-memory tests and test-specific readers verify the contract.

### Milestone 5.2 — Writing frames to a byte stream

Write the complete serialized frame to a generic writer.

Concepts: Write, write_all, borrowed byte slices, partial writes, interrupted operations.

Completion criteria:

- The writer receives the exact serialized bytes.
- Short writes and interrupted writes do not silently lose data.
- Real write failures are propagated.
- Tests exercise successful and failing writers without sockets.

## Phase 4 — TCP client and server

### Milestone 6 — Establish a connection and exchange frames

Create two executable binaries that communicate through a local TCP connection using the protocol library. Begin with a single request-response exchange.

Concepts: TcpListener, TcpStream, socket addresses, blocking I/O, resource ownership, Error trait, Display, dynamic error types.

Completion criteria:

- A server listens on a local address and accepts a client.
- The client sends a valid text request and receives the corresponding response.
- Existing frame and stream abstractions are reused.
- Network failures are not treated as normal successful responses.

### Milestone 7 — Validate incoming responses

Validate the response's direction, correspondence to the request, and payload structure. Expose status codes without treating every nonzero status as a malformed frame.

Concepts: protocol correlation, structured errors, UTF-8, borrowed strings and lifetimes.

Completion criteria:

- Wrong response opcodes and missing status bytes are rejected.
- Unknown and nonzero status codes can be returned to the caller.
- Invalid diagnostic UTF-8 is reported separately from other errors.
- Valid diagnostic text can be borrowed from its frame without an unnecessary string allocation.
- Tests cover successful and invalid response cases.

### Milestone 8.1 — Persistent connections and sequential clients

Support more than one exchange per connection and accept the next client after the current connection closes.

Concepts: nested loops, connection lifetime, EOF, Drop, error propagation boundaries, separation of responsibilities.

Completion criteria:

- The client reads messages interactively and waits for each response.
- Local quit and input EOF close the connection.
- Oversized input is rejected without terminating the client session.
- The server survives a client disconnect or client-specific error.
- Multiple clients can connect one after another; simultaneous service is not required.

### Milestone 8.2 — Read timeouts

Prevent an idle connection or a stalled read from blocking the sequential server indefinitely.

Concepts: blocking socket operations, read timeout, incomplete frames, connection termination.

Completion criteria:

- Normal exchanges still work.
- A client with a stalled read is disconnected after a timeout.
- The server can accept another client afterward.
- An incomplete frame is not processed or resumed as a new frame.
- The student understands that a per-read timeout is not a total frame deadline.

## Phase 5 — Final review and publication

### Milestone 9.1 — Observe local TCP communication

Use Wireshark on the local loopback interface to observe communication between the student's own client and server. Send a normal text request and close the connection.

Concepts: three-way handshake, TCP segments, relative sequence and acknowledgment numbers, application frame bytes, connection termination, operating system network stack.

Completion criteria:

- Identify the handshake, application request and response, and orderly connection termination when captured.
- Interpret the application bytes using PROTOCOL.md.
- Explain the distinction between a TCP acknowledgment and the application's response.
- Explain why TCP read boundaries do not define application frame boundaries.

### Milestone 9.2 — Documentation and final checks

Prepare the project for publication. Include bilingual README files, the protocol specification, tutor rules, milestones, context, and license.

Completion criteria:

- Documentation describes actual behavior, limitations, and testing.
- Formatting, compilation, Clippy, and test checks pass.
- The project can be built and run by another student.
- The student can explain the central design decisions.
- Changes are recorded in meaningful Git commits.

## Final mastery review

The student should be able to explain:

### Binary format and API

- Why the frame owns its payload and exposes a borrowed slice.
- Why the length byte counts bytes rather than characters.
- How direction and operation identifier share one opcode byte.
- Why a numeric status is distinct from a local parsing or I/O error.
- When a response's borrowed diagnostic string is valid.

### Stream and TCP behavior

- Why a short read is not necessarily EOF.
- Why EOF before a header is different from EOF in the middle of a frame.
- Why Read and Write enable tests without actual sockets.
- How a listener differs from an accepted TCP stream.
- Why the current server serves clients sequentially.
- What a socket timeout guarantees and what it does not.
- What the operating system does for TCP, and what the application must do for its own protocol.

### Testing and correctness

- What the test suite verifies and what requires a live connection.
- Why successful compilation is not sufficient.
- Why malformed or incomplete responses must not be interpreted as valid messages.
- Why a connection error should not necessarily terminate the server.

## Completion

The project is complete when its core behavior works, tests and quality checks pass, the documentation is accurate, and the student can explain the key decisions.

Do not turn this milestone into a production messaging project. Concurrency, async runtimes, encryption, additional transport protocols, and advanced architecture belong to separate learning projects.
