# ADR: Compiler-Owned Prelude Printing Intrinsics (`print`, `eprint`, `dbg`, `pprint`, `epprint`)

> **Future Location:** `docs/decisions/accepted/prelude-printing-intrinsics.md`
> **Status:** Accepted
> **Date:** 2026-12-22

## Context

Printing in Telos currently requires an explicit receiver send to a native class method (`System.print(...)`). This creates unnecessary boilerplate at every call site and routes one of the most frequent runtime operations through full global lookup (`GetGlobal System`), metaclass dispatch, and native frame setup.

## Decision

1. **Five prelude intrinsic families**: Promote `print`, `eprint`, `dbg`, `pprint`, and `epprint` into the global prelude via a new `PreludeFamilyMap` backed by `intrinsic fn` declarations in `packages/universe/src/io/console.telos`.
2. **Uniform frontend, specialized backend**: Keep parsing, lexical shadowing, selector resolution, and LSP tooling 100% uniform using `ModuleFunctionFamily` (which is closed per module, giving sealing for free). Lower direct calls to `Bytecode::InvokeIntrinsic` / `Bytecode::InvokeIntrinsicPack`, bypassing receiver lookup, method dispatch, and `CallFrame` allocation.
3. **First-class family values**: Lower `&print` (and cousins) via `MakeAssociatedFamily` with `ExecutableInvocationTarget::Intrinsic` so higher-order usage (`items.each(&print)`) works without synthetic wrapper closures.
4. **Auxiliary non-prelude functions**: Provide `format` and `pformat` in `universe.io` / `universe.text` rather than the global prelude, since upgraded string interpolation covers primary string construction.
5. **Full cleanup of `System.print` / `System.write`**: Temporarily mark `System.print` and `System.write` with `@deprecated` during migration, then remove them completely before plan completion.

## Consequences

- **Positive**: Zero-boilerplate ergonomic printing; zero receiver/frame/pack overhead on hot paths; natural lexical shadowing (`let print = ...` stays legal); reusable `InvokeIntrinsic` opcode infrastructure for future compiler intrinsics.
- **Negative**: Requires maintaining `PreludeFamilyMap` alongside `PreludeTypeMap` with snapshot consistency checks and canonical artifact serialization.
