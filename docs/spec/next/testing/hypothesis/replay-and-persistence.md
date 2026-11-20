# Replay tokens, strategy fingerprints, and persistence

Status: **candidate library/tooling integration specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Replay token envelope

A stable falsification produces a versioned token containing or referencing:

```text
tokenFormatVersion
engineVersion
rngVersion
TestId
strategyFingerprint
phase/provenance
exampleOrdinal
choiceTape
```

A root seed may also be retained for diagnostics.

## 2. Decision replay, not value serialization

Hypothesis persistence records generation decisions.

Generated values do not need to implement a universal serialization protocol.

## 3. Strategy fingerprint

A tape is meaningful only relative to the strategy plan that consumes it.

`StrategyFingerprint` includes semantically relevant generation structure such
as:

```text
strategy/combinator identities
primitive request topology
static bounds/configuration
derived product/sum layout
component strategy metadata
recursive strategy structure
```

Pure presentation changes do not need to affect it.

## 4. Replay compatibility

Replay performs:

```text
token version check
TestId check
strategy fingerprint check
choice kind/domain checks
full trace consumption
same failure verification
```

Incompatibility is explicit. The engine never silently turns an incompatible
token into a fresh random run.

## 5. Counterexample database

A persisted entry is keyed by:

```text
TestId
strategy fingerprint
failure fingerprint/origin
```

and stores at least:

```text
choice tape
format/engine versions
provenance
last observed failure origin
```

## 6. Persisted-first phase

Persisted examples run before fresh generation.

If an entry:

- still fails the same way: keep it and allow further shrinking;
- passes: retire it under policy;
- is incompatible: quarantine/migrate/reject explicitly.

## 7. Ownership

Hypothesis owns the semantic format and replay rules.

Archon owns:

```text
workspace/project storage location
cache lifecycle
CI persistence policy
user-facing replay routing
```

## 8. CLI

The canonical user operation is:

```sh
archon test --replay <token>
```

Archon resolves `TestId` and artifact/package context, then delegates choice
semantics to Hypothesis.
