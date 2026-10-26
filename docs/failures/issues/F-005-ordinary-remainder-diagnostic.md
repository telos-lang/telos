# F-005: ordinary `***:` misuse reports an internal failure, not a diagnostic

**Status:** resolved.
**Fix commit:** `e99a1d89c`.
**Index:** [README](../README.md).

## Symptom

A variadic `data` type used with the intrinsic-only remainder syntax:

```phalcom
data Pack2<***Es>(***Es)

type CompletePackProbe<T: Type> = Pack2<***: T>
```

The user-facing diagnostic was never shown. The run reported an internal failure:

```
semantic error ...
failed to publish canonical static program for ...: ... "unresolved type form expression"
```

On the Universe root the same chain appears (see F-001, stage 1).

## Cause

- `***:` is reserved for the intrinsic `Pack`. For `Pack2` the checker correctly raises `AnnotationUnsupported` (`phalcom-semantic/src/types/annotation.rs` around line 1628): "typed remainder syntax `*:` / `**:` / `***:` is only supported in structural Pack type annotations".
- That diagnostic is recorded with a cause. The static body still goes through canonical program lowering (`phalcom-semantic/src/session.rs`, the `canonical_program` block near line 8745). Lowering fails on the expression, and the failure was returned as `QueryOutcome::Failed`. The whole update was aborted, so the already-collected diagnostic was dropped.

## Fix

In `session.rs`, a lowering failure on a body that already has an error diagnostic now leaves that body with no canonical program (`None`). The diagnostic becomes the outcome. A lowering failure with no user-facing error still fails the update, as before.

## Regression test

`ordinary_variadic_data_rejects_remainder_syntax_with_user_diagnostic` in `phalcom-semantic/tests/semantic/foundations/pack_types.rs`. It analyzes the snippet on `ModuleId::universe_root()` and asserts `AnnotationUnsupported` is present, and that analysis returns `Ok`.

Result: passes (1 passed, 2.33 s).

## Repro (archon)

Package at scratchpad `repro/` (kept outside the repo): `Archon.toml` (`[package] name = "repro"`, `namespace = "repro"`, `version = "0.1.0"`, `[lib]`), `src/package.ph` (`expose .lib`), and `src/lib.ph` with the snippet above.

Run: `./target/debug/archon check --toolchain . --manifest-path <scratch>/repro/Archon.toml`

After the fix, the output is (log `repro_check2.log`):

```
archon: repro: portable executable validation error: semantic error:
proj#3630616716:lib: Error AnnotationUnsupported: typed remainder syntax `*:` / `**:` / `***:` is only supported in structural Pack type annotations at CopyRange { start: 66, end: 72 }
proj#3630616716:lib: Error AnnotationUnsupported: ... at CopyRange { start: 66, end: 72 }
proj#3630616716:lib: Error TypeMismatch: static definition body has kind a non-type value, expected Type at CopyRange { start: 60, end: 73 }
CHECK_EXIT=1
```

The user-facing diagnostic now shows. The duplicate and the cascade are tracked in F-006.

## Before the fix

The handoff reported the internal error for this snippet. It was not re-run before the fix once `package.ph` was added (the first repro attempt failed only on the missing descriptor). The Universe root showed the same internal error chain in `universe_check_before.log`.

## Evidence

- Commit `e99a1d89c`.
- `repro_check2.log` (scratchpad).
- The regression test run (`sem_remainder_test.log`, scratchpad).
