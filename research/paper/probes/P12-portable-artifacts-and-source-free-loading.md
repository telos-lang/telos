# P12 — Portable certificates and source-free loading

**Status:** NOT RUN. Requires a completed artifact format carrying route and publication dependencies.

## Why this is a separate probe

An in-process map indexed by arena IDs can look correct while every serialized artifact silently drops its obligations. Separate compilation claims require certificates to survive process boundaries, relocation, deduplication, and version validation. The current `telos-core/src/artifact/project.rs` reading shows `send_site_contracts` ignored during projection; that is a prerequisite gap, not a test result.

## Procedure and fixtures

Compile module A and its old caller; serialize them; terminate that compiler process. In a fresh process, load only the artifact and canonical runtime dependencies, with source access deliberately unavailable through a temporary isolated fixture directory. Never rename or delete the user's source tree. Load a compatible specialization from independently compiled module B through the production linker. Exercise P08 and then the incompatible candidate.

Permute artifact load order and process-local type intern allocation order. Include same-spelled classes/selectors in distinct modules, owner-qualified generic binders, alpha-equivalent signatures, exact generic instantiations, code/body identity, native references, and conditional witness evidence. Inspect the canonical decoded payload before and after relocation; preserve semantic equality, not numeric identity of local indexes.

Malformed cases: missing required dependency section, unknown schema version, truncated records, duplicate identities, stale owner reference, cyclic/bad bounds, unsupported predicate, a route referencing a nonexistent body, forged digest, and excessive lengths. Every case must fail before code visibility or allocation exhaustion. Valid older schemas may migrate only through a documented sound transformation; defaulting absent evidence to `Any` is not one.

## Controls and independence

Compare source-loaded and source-free selection/certificate outcomes against the finite oracle for the same supported fragment. Deliberately strip the dependency section; the source-free test must catch it. Confirm that the loader does not silently reopen source or call the compiler. Instrument file access and compiler invocation counters in the isolated harness.

## Acceptance

PASS requires equivalent canonical obligations and target behavior, no source/compiler fallback, correct module identity, and previsibility rejection of malformed candidates. Save artifacts, schema versions, decoded records, relocation maps, file-access trace, loader diagnostics, and the fresh-process command line. A round trip that only compares bytes is insufficient when relocations legitimately change; a semantic test without source isolation is insufficient for source-free loading.

The artifact checker and its trust model are part of the result. This probe does not establish arbitrary compiler correctness or trust in native implementations; P11/P19 own those obligations.
