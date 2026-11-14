# P12 — Portable certificates and source-free loading

**Status:** NOT RUN. A bounded source-free Python research-artifact codec/verifier is authored; the production `.telosc` dependency transport, relocation, and isolated loader remain incomplete.

## Why this is a separate probe

An in-process map indexed by arena IDs can look correct while every serialized artifact silently drops its obligations. Separate compilation claims require certificates to survive process boundaries, relocation, deduplication, and version validation. The current `telos-core/src/artifact/project.rs` reading shows `send_site_contracts` ignored during projection; that is a prerequisite gap, not a test result.

## Current bounded-model artifact

`model/artifact.py` defines a versioned research artifact carrying the finite
semantic world, binding metadata, checked machine bodies, code registrations,
and Call/Direct/Inline/Absent/Final dependencies. The loader accepts only the
artifact payload plus explicit resource limits: it has no source path and no
compiler callback. On successful load it reconstructs the checked root only
after body/dependency completeness, all-body typing, semantic candidate
validation, projection, and body linkage succeed.

The authored controls cover a semantic round trip, unknown schema version,
missing required sections, duplicate body identity, per-body payload tampering,
explicit byte/body limits, stripping a live Send certificate, stripping its
owning registration dependency, and a registered but currently unselected body
whose declared result is corrupted. The stripping controls recompute all
research SHA fields before loading, so rejection depends on semantic
verification rather than checksum mismatch. Successful model loads record zero
source fallback and zero compiler invocation by construction.

The SHA-256 fields are integrity checks, not artifact authentication. The model
also has no process-local arena-ID relocation because its semantic identities
are already canonical strings. Therefore these controls do **not** discharge
the production requirements for `.telosc` relocation, owner-qualified type
identity, isolated fresh-process loading, file-access instrumentation, or
cryptographic/provenance policy. None was executed in this continuation.

## Procedure and fixtures

Compile module A and its old caller; serialize them; terminate that compiler process. In a fresh process, load only the artifact and canonical runtime dependencies, with source access deliberately unavailable through a temporary isolated fixture directory. Never rename or delete the user's source tree. Load a compatible specialization from independently compiled module B through the production linker. Exercise P08 and then the incompatible candidate.

Permute artifact load order and process-local type intern allocation order. Include same-spelled classes/selectors in distinct modules, owner-qualified generic binders, alpha-equivalent signatures, exact generic instantiations, code/body identity, native references, and conditional witness evidence. Inspect the canonical decoded payload before and after relocation; preserve semantic equality, not numeric identity of local indexes.

Malformed cases: missing required dependency section, unknown schema version, truncated records, duplicate identities, stale owner reference, cyclic/bad bounds, unsupported predicate, a route referencing a nonexistent body, forged digest, and excessive lengths. Every case must fail before code visibility or allocation exhaustion. Valid older schemas may migrate only through a documented sound transformation; defaulting absent evidence to `Any` is not one.

## Controls and independence

Compare source-loaded and source-free selection/certificate outcomes against the finite oracle for the same supported fragment. Deliberately strip the dependency section; the source-free test must catch it. Confirm that the loader does not silently reopen source or call the compiler. Instrument file access and compiler invocation counters in the isolated harness.

## Acceptance

PASS requires equivalent canonical obligations and target behavior, no source/compiler fallback, correct module identity, and previsibility rejection of malformed candidates. Save artifacts, schema versions, decoded records, relocation maps, file-access trace, loader diagnostics, and the fresh-process command line. A round trip that only compares bytes is insufficient when relocations legitimately change; a semantic test without source isolation is insufficient for source-free loading.

The artifact checker and its trust model are part of the result. This probe does not establish arbitrary compiler correctness or trust in native implementations; P11/P19 own those obligations.
