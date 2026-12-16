# rproto — Protocol Specification

**Version:** 0.1

**Transport:** TCP

**Encoding:** UTF-8

**Architecture:** Client-server

## 1. Overview

rproto is a lightweight binary application-layer protocol designed as a learning exercise in Rust and systems programming.

The protocol uses a request-response communication model over TCP.

The initial version supports text message transmission, application-level acknowledgments, and basic error reporting.

## 2. Message format

Every message consists of a fixed-size header followed by a variable-size payload.

| Field | Offset | Size | Description |
|---|---:|---:|---|
| Opcode | 0 | 1 byte | Message type and operation identifier |
| Length | 1 | 1 byte | Payload length in bytes |
| Payload | 2 | 0–255 bytes | Operation-specific data |

- Header size: 2 bytes.
- Maximum payload size: 255 bytes.
- Maximum total message size: 257 bytes.
- Length specifies the payload size, excluding the header.
- All numeric fields are unsigned.
- Endianness is not applicable to the current single-byte fields.

## 3. Opcode format

The opcode is an 8-bit unsigned value.

```text
 Bit:   7   6   5   4   3   2   1   0
      +---+---+---+---+---+---+---+---+
      | R |       Operation ID      |
      +---+---+---+---+---+---+---+---+
```

The most significant bit (bit 7) specifies the message type:

- 0 — Request
- 1 — Response

The remaining seven bits specify the operation identifier.

Operation ID 0 is reserved.

| Opcode (BIN) | Opcode (HEX) | Name |
|---|---|---|
| 00000001 | 0x01 | MESSAGE_REQUEST |
| 10000001 | 0x81 | MESSAGE_RESPONSE |

Other operation identifiers are reserved for future extensions.

## 4. MESSAGE_REQUEST

**Opcode:** 0x01

The payload contains a UTF-8 encoded text message.

| Field | Size |
|---|---:|
| Text | 0–255 bytes |

Empty messages are valid and may be used as application-level liveness checks.

The server must validate the UTF-8 encoding before processing the message.

A successfully processed request must receive a response with status OK.

## 5. MESSAGE_RESPONSE

**Opcode:** 0x81

The response payload contains a mandatory status code followed by an optional UTF-8 description.

| Field | Offset within payload | Size |
|---|---:|---:|
| Status | 0 | 1 byte |
| Description | 1 | 0–254 bytes |

The minimum response payload length is 1 byte.

The maximum response payload length is 255 bytes.

A response with a zero-length payload is invalid.

The description is intended for human-readable diagnostic information. Clients must use the numeric status code for programmatic decisions.

## 6. Status codes

| Value (HEX) | Name | Description |
|---|---|---|
| 0x00 | OK | Operation completed successfully |
| 0x01 | ERROR | Operation could not be completed |
| 0x02 | NA | Known operation is unavailable |
| 0x03 | UNKNOWN_OPCODE | Operation identifier is not recognized |

All remaining status codes are reserved.

## 7. Request-response model

Every complete request must receive an application-level response, provided that the connection remains usable.

The response preserves the operation identifier of the corresponding request.

The client sends one request and waits for its response before sending another request.

Multiple outstanding requests are not supported in version 0.1.

TCP acknowledgments do not replace application-level responses.

A successful TCP acknowledgment does not guarantee that the receiving application has processed the message.

Automatic request retransmission at the application level is not supported.

## 8. Message framing

TCP provides an ordered byte stream rather than individual application messages.

A single protocol message may arrive across multiple read operations.

Multiple protocol messages may also arrive within a single read operation.

The implementation must not assume that TCP segment boundaries or individual read operations correspond to protocol message boundaries.

A message is complete only when its entire header and the declared number of payload bytes have been received.

## 9. Error handling

### Unknown operation

If the server receives an unknown request opcode, it must consume and discard the complete declared payload.

The server must return a response preserving the original operation identifier, with status UNKNOWN_OPCODE.

The connection may remain open.

### Invalid UTF-8

If a complete MESSAGE_REQUEST contains invalid UTF-8, the server must return MESSAGE_RESPONSE with status ERROR.

An optional diagnostic description may be included.

The connection may remain open.

### Incomplete message

If EOF occurs before the complete header or declared payload has been received, the message is considered truncated.

The server must report the error locally and terminate the connection.

An incomplete message must not be processed as a valid request.

### Read timeout

If a read timeout occurs while receiving an incomplete message, the server must report the error locally and terminate the connection.

The implementation must not interpret the remaining bytes of an incomplete message as a new message.

The timeout duration is implementation-defined.

### Normal connection termination

EOF between complete messages is considered normal connection termination.

## 10. Wire format examples

All byte sequences below are represented in hexadecimal.

### Example 1 — Text message

Client sends "Hello":

```text
01 05 48 65 6C 6C 6F
```

| Bytes | Meaning |
|---|---|
| 01 | MESSAGE_REQUEST |
| 05 | Payload length: 5 bytes |
| 48 65 6C 6C 6F | UTF-8 text: Hello |

Server responds successfully:

```text
81 01 00
```

### Example 2 — Empty message

Request:

```text
01 00
```

Response:

```text
81 01 00
```

### Example 3 — Unknown operation

Request:

```text
05 00
```

Response:

```text
85 01 03
```

| Bytes | Meaning |
|---|---|
| 85 | Response to operation 0x05 |
| 01 | Payload length: 1 byte |
| 03 | UNKNOWN_OPCODE |

### Example 4 — Invalid UTF-8

Request:

```text
01 01 FF
```

Response:

```text
81 01 01
```

The request contains an invalid UTF-8 byte. The server responds with status ERROR.

## 11. Current limitations

Version 0.1 does not support:

- Authentication
- Encryption
- User identification
- Peer discovery
- P2P communication
- Message fragmentation at the application level
- Multiple outstanding requests
- Request identifiers
- Protocol version negotiation
- Automatic request retransmission
- TLV payload structures

These features may be introduced in future versions.

## 12. Design principles

- Keep the binary format compact and unambiguous.
- Separate operation identifiers from operation results.
- Preserve message boundaries independently of TCP segmentation.
- Validate incoming data before processing.
- Maintain stream synchronization.
- Use numeric status codes for programmatic error handling.
- Use UTF-8 descriptions for human-readable diagnostics.
- Prefer correctness and simplicity over premature optimization.
