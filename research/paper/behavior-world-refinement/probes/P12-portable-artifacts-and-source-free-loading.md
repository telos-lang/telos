# P12 — Portable certificates and source-free loading

**Status:** NOT RUN. Production executable schema V7 now authors portable transport for `Chunk::send_site_contracts` (typed DNU `Message<A,R>` caller contracts), in addition to the bounded Python artifact verifier. Full publication-certificate transport and isolated source-free evidence remain incomplete.

## Why this is a separate probe

An in-process map indexed by arena IDs can look correct while every serialized artifact silently drops its obligations. Separate compilation claims require certificates to survive process boundaries, relocation, deduplication, and version validation.

The previously identified concrete drop of `Chunk::send_site_contracts` in
`telos-core/src/artifact/project.rs` is now addressed in source. Executable
schema V7 adds a sorted prototype-local table from instruction IP to a
`PortableSemanticPoolV1.data_constructions` index. Capture preloads each
`DataConstructionLoweringSpec` through the existing portable semantic
projection, and materialization reconstructs the runtime
`Chunk::send_site_contracts` table from the relocated construction recipe.
Schemas V1–V6 decode this table as empty; a nonempty table cannot be downgraded
below V7. Portable bytecode ABI remains V5 because no instruction changed.

This transport currently covers the typed caller contract used to reify
`Message<A,R>` at dNU/interception boundaries. It is **not** the complete
behavior-publication dependency product required by the paper's Call/Direct/
Inline/Absent/Final model.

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


## Production schema V7 source controls

Authored, unexecuted controls now cover the V7 prototype row codec, rejection
of send-site metadata under an older executable schema, rejection of a V7
prototype whose construction index is outside its semantic pool, rejection
when caller-contract metadata is relocated onto an instruction that cannot
consume it, and exact stable-identity checking of the referenced constructor.
The row validator accepts caller-contract relocations only on the runtime send
opcodes that read `send_site_contract_at`; an in-bounds but inert instruction
is therefore not a valid transport location. Full-image validation additionally
requires the construction to name the exact builtin
`universe.message::Message` declaration, including the canonical builtin
project version; a same-named declaration, wrong module, or wrong builtin
version cannot stand in for the caller contract. Because the authored Message
constructor has exactly three non-expanded components, V7 also requires the
portable construction to preserve the canonical `[0,1,2]` argument/component
mapping and dense logical layout. Slot representation remains specialization
dependent and is not frozen by this check. Independently of the Message-specific
rule, full-image structural validation now checks every portable Data
construction before materialization: layout logical indexes are dense and
canonical, argument mappings contain unique in-range physical components, and
fixed declaration-component mappings are unique and in range. The argument map
is deliberately **not** required to cover every materialized component, because
one declared expansion can unfold into multiple product slots while constructor
arity remains source-level. The Message-specific V7 rule remains stricter
because Message has no expansion. The validator uses one allocation-budgeted
scratch vector across the image rather than an attacker-sized unbudgeted set.
The source-free materializer resolves each
retained construction through the existing P7-backed portable type-recipe path;
it does not reopen source metadata.

No codec, compiler, loader, or runtime command was executed while authoring
this slice.
