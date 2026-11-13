# Formal probe seed

`BehaviorWorldSeed.v` is a proposed Rocq/Coq standard-library seed for the paper's finite model. It contains an executable Boolean validator for enumerated call domains and code registrations, soundness lemmas for those checks, an atomic state transition for registration and world publication, and a theorem that publication preserves the identities recorded by frozen methods.

**Status: UNCHECKED.** The source has not been compiled, linted, or syntax-checked. Its proofs are not reported as machine checked. No package was installed and no generated output was produced.

The seed intentionally treats each integer call key as an opaque member of a finite static domain. It does not establish that a compiler's enumeration covers every value admitted by `Call(T,s,A,R)`. Its world route table already contains one resolved binding per exact call key. It therefore does not prove that this binding is the unique least admitting arm under Telos's route-subtyping relation. Those interfaces are the main proof obligations in P05 and P06.

The rank-based `nat` result order is only a total-chain toy for demonstrating result-bound checking. No theorem about a general nominal subtype relation or Telos result covariance follows from it. A production model should use a finite subtype graph and prove that its Boolean relation agrees with the semantic subtype judgment. Direct certificates compare binding, body, body digest, and optional inline-body digest. The finite core avoids any cryptographic assumption by representing digests as structural identifiers; an implementation correspondence must separately justify digest collision handling.


## Operational outline boundary

`MixedWorldMachineOutline.v` now distinguishes `ProgramStep` from `PublicationStep`. The combined `Step` relation is reserved for arbitrary interleavings used by preservation and mixed-world safety; the no-stuck target quantifies only over `ProgramStep`. This prevents a publication transition from serving as fake progress for a computation whose send cannot proceed.

This repair is **unchecked source only**. It does not establish preservation or progress, and the outline still has explicit parametric interfaces for key encoding, body checking, and code/world linkage that must be implemented or instantiated before an end-to-end theorem can be claimed.


## Finite dispatch semantic kernel

`FiniteDispatchCore.v` is the newly authored, still-unchecked semantic layer below the original seed. Unlike `BehaviorWorldSeed.v`, it does not take an opaque integer call-key table as the primary dispatch semantics. It introduces explicit finite type identities, a finite reflexive/transitive subtype closure, exact call tuples, route arms, componentwise admission/specificity, unique-least selection, route result monotonicity, exact call-domain generation from runtime subtypes, and finite route ambiguity checks.

The kernel deliberately permits a route-level `Miss`: world formation rejects ambiguity and malformed metadata, while an active `Call` obligation separately requires total coverage for its generated exact domain. This separation matches the paper's distinction between a coherent world and a caller-specific coverage contract.

No theorem in `FiniteDispatchCore.v` is reported as checked. The file contains only one small local soundness lemma plus explicit open obligations for subtype validity, exact domain generation, least-arm selection, world validity, call checking, and projection into the older resolved-row seed.
