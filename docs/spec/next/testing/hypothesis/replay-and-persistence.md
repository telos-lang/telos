# Replay tokens, strategy fingerprints, and persistence

Status: **candidate library/tooling integration specification for packages/hypothesis**, revised 2026-11-21.

## 1. Replay token envelope

A stable falsification produces a versioned token containing or referencing:

~~~text
tokenFormatVersion
engineVersion
rngVersion
stable TestId
strategyFingerprint
phase/provenance
exampleOrdinal
choiceTape
~~~

ArtifactIdentity and TestEntryId are not persistent replay identity. They may be
recorded as diagnostics for the run that produced the token.

A root seed may also be retained for diagnostics.

## 2. Decision replay, not value serialization

Hypothesis persistence records generation decisions. Generated values do not
need to implement a universal serialization protocol.

## 3. Strategy fingerprint

A tape is meaningful only relative to the strategy plan that consumes it.

StrategyFingerprint includes semantically relevant generation structure such as
strategy/combinator identities, primitive request topology, static
bounds/configuration, derived product/sum layout, component metadata, and
recursive structure. Pure presentation changes do not need to affect it.

## 4. Replay compatibility

Replay performs:

~~~text
token version check
stable TestId resolution in current WorkspaceTestCatalog
test-kind/engine compatibility
strategy fingerprint check
choice kind/domain checks
full trace consumption
same failure verification
~~~

A rebuilt artifact may have a different TestEntryId while the replay remains
valid because the logical TestId still resolves.

Incompatibility is explicit. The engine never silently turns an incompatible
token into a fresh random run.

## 5. Counterexample database

A persisted entry is keyed by:

~~~text
stable TestId
strategy fingerprint
failure fingerprint/origin
~~~

and stores at least choice tape, format/engine versions, provenance, and last
observed failure origin.

## 6. Persisted-first phase

Persisted examples run before fresh generation.

If an entry still fails the same way, retain it and allow further shrinking. If
it passes, retire it under policy. If incompatible, quarantine, migrate, or
reject explicitly.

## 7. Ownership

Hypothesis owns the semantic replay format and choice semantics.

Archon owns workspace/project storage location, cache lifecycle, CI persistence
policy, current TestId-to-artifact resolution, and user-facing replay routing.

## 8. CLI

The canonical operation is:

~~~sh
archon test --replay <token>
~~~

Archon resolves the stable TestId in the current catalog, obtains the current
artifact/TestEntryId, then delegates choice semantics to Hypothesis.
