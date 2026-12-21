# CLI application platform — implementer handoff

## Current implementation target

Start with **C0 only** unless the live branch already contains a completed, tested C0. Re-read the branch before editing because unrelated planning work is landing concurrently.

## First-session procedure

1. Record live HEAD and inspect the exact blobs for `packages/cli/Archon.toml`, root `.telos`, `decoder.telos`, `builder.telos`, `decoder_test.telos`, and `scanner.telos`.
2. Remove the stale tests-path override; do not relocate the tests tree.
3. Normalize builder/tests/docs to overloaded `decode(...)` because the root package already exports that family.
4. Run `archon check` before touching scanner structure.
5. Split scanner only if the normal semantic budget still fails and preserve the failing trace as evidence.
6. Run the real runtime test target.
7. Update `packages/cli/docs/status.md` and this plan's STATUS with exact commands/results.

## After C0

C1 is the shared runtime foundation. Once it lands, C2, C3, and C4 can be assigned in parallel to independent agents because they share only `ProgramLaunchContext`.

C5 is the integration join. Do not start C6 implementation until the process decision has been clarified for embedding-safe exit and `ensure` semantics.

## Non-negotiable architecture

- no CLI syntax in Rust/VM;
- no argv serialized into host variables;
- no lossy String conversion before exact guest projection;
- no `std::process::exit` inside VM runtime;
- no passive attribute gaining nominal-conformance authority;
- no invocation capability added to `RegistrationTargetIdentity`;
- no static tooling that executes arbitrary `Self.cli`.

## Evidence standard

A checkpoint is complete only with executed evidence. Source reasoning may identify the patch, but it never substitutes for the focused compiler/runtime gates listed in the patch document and verification matrix.
