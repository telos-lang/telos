# Telos pattern book

**Status: active pattern book; editorial and execution coverage tracked separately.** A cookbook of named patterns organized into coherent pattern families. Readers may read the head chapter for the general design or jump directly to a specific recipe.

## Browse by design problem

| Category | Head chapters | Named recipes |
|---|---:|---:|
| [Domain modeling](domain/README.md) | 5 | 15 |
| [Algebraic programming](algebraic/README.md) | 2 | 7 |
| [Structural programming](structural/README.md) | 3 | 11 |
| [Capability-oriented programming](capabilities/README.md) | 8 | 29 |
| [Behavioral programming](behavioral/README.md) | 3 | 13 |
| [Typed dispatch](dispatch/README.md) | 3 | 12 |
| [Behavioral mediation](mediation/README.md) | 4 | 28 |
| [Reflection and runtime typing](reflection/README.md) | 3 | 10 |
| [Static and numerical programming](static/README.md) | 2 | 8 |
| [Collections and iteration](collections/README.md) | 3 | 13 |
| [Application architecture](architecture/README.md) | 5 | 16 |
| [Errors and boundaries](errors/README.md) | 2 | 6 |
| [Verification and behavioral tooling](verification/README.md) | 3 | 10 |

## Editorial coverage

46 authored family heads: 25 with standalone representative source, 16 with package-backed representative source, and 5 with representative designs. All 178 named recipes have dedicated chapters: 46 standalone complete-source drafts, 49 package-backed source drafts, and 83 design drafts. See the [standalone syntax receipt](../verification/receipts/pattern-expansion-parse.json) and [package-module syntax receipt](../verification/receipts/pattern-package-source-parse.json); semantic and runtime checks remain independent.

## How to read and write the book

- A category is navigation, not a substitute for a pattern chapter.
- A family directory README is the head chapter for the general pattern. Each distinctive variation has its own named Markdown chapter. Every named recipe is linked; its status distinguishes a complete source draft from a design chapter awaiting standalone demonstration.
- One pattern has one primary home. Refer to it from other categories rather than cloning the same recipe.
- Read the [recipe standard](recipe-standard.md) for complete source, breakdown and demonstration requirements.
- Read the [machine-readable chapter catalogue](chapter-catalogue.json) for stable path-based IDs, legacy mappings, source seeds, editorial and verification status.
- See the [historical migration inventory](../planning/source-inventory.md) for provenance. Existing draft files stay in place during incremental extraction.

---

## Prior catalogue and existing drafts

# Telos design-pattern catalogue

Historical catalogue retained for legacy cross-references; chapter IDs are editorial identifiers, not language features.

## Pattern families

| Prefix | Area | Initial chapters |
|---|---|---|
| D | Domain | D01 semantic scalars; D02 semantic products; D03 validated construction; D04 closed sums; D05 common variant contracts; D06 type-state; D07 indexed sums; D08 static-indexed values |
| S | Structural | S01 shape reuse; S02 lane composition; S03 minimal projections; S04 heterogeneous variadics |
| CAP | [Capabilities](capabilities/README.md) | CAP01–CAP30; foundational, relational, derived, structural, executable, authority and environmental patterns |
| A | Algebraic | A01 typed AST; A02 typed queries; A03 command/response; A04 description and interpreter |
| B | Behavioral | B01 callable strategy; B02 Families; B03 operation templates; B04 live/frozen behavior; B05 restriction |
| M | Dispatch | M01 multimethod; M02 open operations over closed domains; M03 bilateral operators |
| P | Mediation | P01 protocols; P02 forwarding; P03 decorator; P04 typed AOP; P05 layering; P06 attenuation; P07 uniform transforms |
| R | Reflection | R01 reified types; R02 refinement; R03 schema derivation; R04 structural diff |
| T | Static/numeric | T01 type computation; T02 proof specialization; T03 cross-phase reuse; T04 dimensions; T05 literals |
| I | Collections | I01 traversal; I02 cursor construction; I03 lazy composition; I04 Collect; I05 local mutation/freeze |
| X | Architecture | X01 functional core; X02 event sourcing; X03 revisions; X04 indexed authorization |
| E | Errors | E01 domain failure; E02 contract violation; E03 boundary normalization |
| V | Verification | V01 invariants; V02 negative typing; V03 cross-mechanism parity |

Overlapping IDs are historical editorial cross-references, not a requirement to duplicate chapters: e.g. CAP20 is the primary authority-oriented treatment of P06, CAP21 of B05, CAP14 of P02. Choose primary ownership during chapter authoring and retain aliases in navigation.

## Chapter template

Intent; motivating example; forces; conventional solution; idiomatic Telos solution; complete source or labeled sketch; type and runtime guarantees; semantic obligations; failure modes; alternatives and trade-offs; related patterns; positive/negative verification; specification and package references; status.

## Prioritization

P0: D01–D06, CAP01–CAP09, CAP12, I01/I04, E01/E03, V01/V02.
P1: structural composition, typed queries/commands, callables, dispatch, numerics, persistent architecture.
P2: reflection and mediation, authority lifecycles, higher-kinded abstractions, historical framework patterns.

Refer to the [migration inventory](../planning/source-inventory.md) for additional historical patterns.

## Draft chapters

- [Semantic scalar types](domain/semantic-scalars.md) — D01
- [Validated construction](domain/validated-construction.md) — D03
- [Capability foundations](capabilities/foundations.md) — CAP01–04, CAP12
- [Typed pipelines](capabilities/typed-pipelines.md) — CAP05–07
- [Derived capabilities](capabilities/derived-capabilities.md) — CAP08–11
- [Authority and delegation](capabilities/authority-and-delegation.md) — CAP18–23
