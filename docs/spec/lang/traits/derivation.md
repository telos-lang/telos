# Derived conformance

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the supported compiler-derived `Eq`/`Hash` relationship
for data and identity-based classes. More ambitious recursive proof machinery is
tracked separately in [Migration status](migration-status.md).

## Data

A `data` declaration uses its logical components for structural equality.

When all component types provide the required equality/hash evidence and the
declaration does not replace the relevant operation incompatibly, the compiler
may derive the corresponding `Eq`/`Hash` conformance.

The accepted data model uses one shared internal structural-hash primitive; a
derived `Hash` surface is guarded by the applied type's component evidence.
The internal primitive is not itself an explicit user `Hash` witness.

**DERIVE-EQ.** Data equality conformance depends on component equality evidence.

**DERIVE-HASH.** Data hash conformance depends on complete component hash/key
evidence.

**DERIVE-NO-ORD.** Field/declaration order never silently derives `Ord`.

## Identity-bearing classes

A class whose effective equality is the root identity equality may use its
identity-hash mechanism as lawful `Eq`/`Hash` evidence. A class that replaces
equality must provide a compatible hash witness if it wants `Hash`
conformance.

There is no blanket `Hash` conformance on `Any`, `Value`, `Data`, or
`Object`; conformance is determined for the concrete applied type.

## Recursive derivation

The previously ratified proposal for coinductive SCC-based derivation of
recursive `data` is not promoted here because implementation closure has not
been verified. Its preserved design constraints are recorded in
[Migration status](migration-status.md).
