# RIF-002 — Executable site, bytecode, and VM execution

Priority: **P0**  
State: **OPEN**  
Depends on: RIF-001.

## Objective

Execute a proven operation as one VM dispatch on the hit path.

## Deliverable A — executable site

In `telos-core/src/chunk.rs` add:

```text
ExecutableRuntimeIntrinsicSite
ExecutableSemanticPool.runtime_intrinsic_sites
add_runtime_intrinsic_site
runtime_intrinsic_site
```

First authority class: `ExactCallable`.

No world cache in first implementation.

## Deliverable B — bytecodes

In `telos-core/src/bytecode.rs` add:

```rust
TryRuntimeIntrinsic {
    site: u16,
    operands: u8,
    miss_offset: i32,
}

RuntimeIntrinsic {
    site: u16,
    operands: u8,
}
```

Update name/index/variant count exhaustively.

## Deliverable C — runtime helper

Add a focused helper module rather than a large inline VM match arm.

Recommended API:

```rust
fn try_execute_runtime_intrinsic(
    &mut self,
    site: &ExecutableRuntimeIntrinsicSite,
    receiver_index: usize,
    operands: usize,
) -> VmDriveResult<RuntimeIntrinsicOutcome>;
```

Outcome:

```text
Hit(Value)
Miss(RuntimeIntrinsicMissReason)
```

Miss reasons are observability only and must not alter semantics.

## Deliverable D — guard

For first Int shape:

```text
ImmediateIntImmediateInt
```

check both stack values via representation accessors.

Do not call `Value::class(vm)`.

For `ExactCallable`, no world-generation lookup is needed.

## Deliverable E — hit semantics

On hit:

- extract i64 operands;
- call shared canonical helper;
- truncate two stack operands;
- push result.

Kernel error propagates; do not fallback.

## Deliverable F — miss semantics

On miss:

- leave stack untouched;
- advance IP to relative miss target;
- increment miss counter if enabled.

No allocation, error construction, or method lookup on miss.

## Deliverable G — disassembly/counters

Disassembly includes operation/shape from site.

Counters:

```text
attempt
hit
miss_shape
miss_authority
execute
```

feature-gated consistently with RTO-001.

## Tests

- hit stack transition;
- miss stack preservation;
- overflow produces LargeInt and remains hit;
- helper error propagates;
- malformed site index fails internal invariant;
- no method frame pushed;
- disassembly text.

## Exit criteria

A hand-built/probed chunk executes one numeric intrinsic with zero selector/method dispatch and safely branches on representation miss.
