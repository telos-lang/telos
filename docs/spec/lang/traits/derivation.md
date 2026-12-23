# Derived conformance

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the supported compiler-derived `Eq`/`Hash` relationship
for data and identity-based classes, requested explicitly with a trailing
`deriving` clause. More ambitious recursive proof machinery is
tracked separately in [Migration status](migration-status.md).

## Explicit opt-in

Derived `Eq`/`Hash` conformance exists only when the declaration requests it:

```telos
data point(x: Int, y: Int) deriving (Eq, Hash)
class session { ... } deriving Eq
```

Declaration shape alone never implies `Eq` or `Hash`. `deriving Hash` never
requests `Eq` (HASH-NO-EQ-SUPER); `deriving (Eq, Hash)` and
`deriving (Hash, Eq)` are the same unordered request set. There is no
per-component customization (`@ignoreEq`, `@hashByIdentity`, ...); a type
that needs a different relation writes its conformance explicitly.

**DERIVE-EXPLICIT.** The compiler derives `Eq`/`Hash` only for an explicit
`deriving` request, and attributes never originate either conformance.

## Data

A `data` declaration uses its logical components for structural equality.

A request elaborates to one conformance of the declaration, conditional on
every logical component type (in every case, for a sum) providing the
requested evidence for the exact applied type. A generic declaration
therefore conforms only at applications whose components conform
(`box<Int>`, not `box<Float>`); a closed component without evidence leaves the
requested conformance unsatisfied. Components contributed by expansion and
generic packs are not derivation inputs and reject the request.

Derived `Eq` reuses the structural data `==` route (EQ-LAW). Derived `Hash`
supplies a `hash` witness folding the component hashes in structural coordinate
order (ordinal for ordered products, deterministic canonical `FieldKey` order
for unordered products), so it reads exactly the components structural `==`
compares (HASH-AGREE). See [product complete-state operations](../product/decomposition-and-reflection.md). Derived `Hash`
is currently provided for product data; sum declarations write `Hash`
explicitly.

The accepted data model uses one shared internal structural-hash primitive; a
derived `Hash` surface is guarded by the applied type's component evidence.
The internal primitive is not itself an explicit user `Hash` witness.

**DERIVE-EQ.** Data equality conformance depends on component equality evidence.

**DERIVE-HASH.** Data hash conformance depends on complete component hash/key
evidence.

**DERIVE-NO-ORD.** Field/declaration order never silently derives `Ord`.

## Identity-bearing classes

A class that requests `deriving Eq` or `deriving Hash` and whose effective
equality is the root identity equality conforms through the root identity
`==` and identity-hash witnesses. A class that declares its own `==` (or, for
`Hash`, its own `hash`) cannot request the derivation: identity evidence does
not apply to it. A class that replaces
equality must provide a compatible hash witness if it wants `Hash`
conformance.

There is no blanket `Hash` conformance on `Any`, `Value`, `Data`, or
`Object`; conformance is determined for the concrete applied type.

## Recursive derivation

The previously ratified proposal for coinductive SCC-based derivation of
recursive `data` is not promoted here because implementation closure has not
been verified. Its preserved design constraints are recorded in
[Migration status](migration-status.md).

## CLI argument conformance

A trailing `deriving CliArguments` on a non-generic product or closed sum
requests an ordinary class-side `Self.cli -> Cli<Self>` witness. The name
must resolve to the trait exported by the CLI package's arguments module.
Import aliases and re-exports preserve its identity. A local trait with the
same spelling cannot authorize derivation. Classes are ineligible.

A product describes one command. Its components supply the constructor
bindings. A sum describes a command group with one command per case.
A singleton consumes no arguments. A single unlabeled parameter such as
`Serve(_ args: ServeArgs)` delegates to the parameter type's parser when
it conforms and no explicit inline role applies. A record field uses its
external constructor label, falling back to the local name.

A flattened product shares the enclosing binding and option namespace.
Cycles and collisions are errors regardless of field order. Explicit help
takes precedence over the adjacent documentation comment. Passive CLI
attributes describe the parser only. They cannot establish conformance.
