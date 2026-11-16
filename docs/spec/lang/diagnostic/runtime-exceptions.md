# Runtime exception families

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: current named exception identities not otherwise owned by a
more specific diagnostic page.

The current class-rooted runtime includes:

- `MessageNotUnderstood` — terminal ordinary message-send failure;
- `CannotYieldAcrossNativeFrame` — invalid fiber yield across an unmanaged
  native boundary;
- `UseAfterCloseError` — use of a closed resource/stream handle;
- `UnwrapError` — failed Option/Result extraction in the current class model;
- `TimeoutError` — an asynchronous/runtime operation exceeded its allowed
  time;
- `ZipLengthMismatchError` — strict zip operands ended at unequal lengths.

These are current source identities and should not be silently renamed by
tooling to the future `FiberError`, `Timeout`, or `ZipLengthMismatch`
families until that migration lands.

The current source also exposes package/domain-specific errors (text, I/O,
numeric, concurrency, etc.) through their owning modules. This page does not
centralize those APIs merely because they are failures.
