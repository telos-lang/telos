# Native transport boundary

The application framework is intentionally independent of a real network implementation.

The future native path is:

```text
NativeServerDriver
    ↓ bind listener
accept fiber
    ↓
Connection
    ↓
RequestDecoder.feed(Bytes)
    ↓
Application.handle(Request)
    ↓
ResponseEncoder.encode(Response)
    ↓
stream write / shutdown
```

## Current fail-closed seams

- `NativeServerDriver.start` validates configuration, then returns
  `ServerStartError::TransportUnavailable`.
- `RequestDecoder.feed` returns `WireError::Unsupported`.
- `ResponseEncoder.encode` returns `WireError::Unsupported`.
- `Connection.run` returns an already-settled future containing `WireError::Unsupported`.

There is no fake successful listener, no ignored write, and no parser that assumes one TCP read is
one HTTP message.

## Required eventual decoder properties

`RequestDecoder` must be incremental because TCP read boundaries do not preserve HTTP message
boundaries. The real implementation must own at least:

```text
request line
HTTP/1.0 and HTTP/1.1 version parsing
header grammar and limits
Content-Length framing
chunked framing policy
partial reads
multiple requests per buffer
ambiguous framing rejection
request-size limits
EOF handling
```

## Required eventual encoder properties

`ResponseEncoder` will own status-line serialization, header validation, message framing,
Content-Length/chunked selection, connection policy, and protocol-specific body suppression.

## Connection ownership

`Connection` will own sequential HTTP/1.x request/response lifecycle, keep-alive policy, decoder and
encoder state, and explicit stream shutdown. It does not own routing policy.
