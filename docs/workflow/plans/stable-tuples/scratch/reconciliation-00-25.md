# Stable Tuples reconciliation 00–25

## Scope and outcome

All 26 specifications were read in numerical order and amended. This pass
reconciles the draft normative contracts, not the implementation or
language-wide ratification. The authority map in spec 00 assigns each
subject one owning document; downstream summaries consume those contracts.

## Review ledger

| Spec | Reconciliation |
| --- | --- |
| 00 | Authority map and identity/typing/precedence invariants |
| 01 | Canonical indexing order distinct from expression evaluation order |
| 02 | Required prefixes, computed label cardinality, canonical bottom tails and join policy |
| 03 | Symbolic concatenation versus conservative proper-type approximation |
| 04 | Unit, uninhabited types, safe and raising access distinctions |
| 05 | At delegation, Element on uninhabited subjects, Map remainder behavior |
| 06 | Fixed-coordinate admission, union evidence, view-relative reads |
| 07 | Behavioral-first fallback, exact Symbol and common-coordinate admission |
| 08 | Projection identity versus checked named-site dependencies |
| 09 | Callable specialization, effect/error preservation and checked slot lowering |
| 10 | Public API delegates static and runtime contracts to the owners |
| 11 | Source/native ABI authority including specialized Option recipes |
| 12 | Intrinsics preserve checked result and operation identity |
| 13 | Runtime integer, Symbol, and Range semantics independent of key staticness |
| 14 | Physical carriers, checked offsets, exact visible runtime type |
| 15 | Valid normalized bounds, O(1) view coordinate translation |
| 16 | Metadata carriers, realization, presence proofs versus optimizer budgets |
| 17 | Ordered admitted rest prefix, residual suffix and capture ownership |
| 18 | Builder publication compatibility, computed label evidence and effects |
| 19 | Canonical labels, physical keys versus semantic equality, visible coordinates |
| 20 | Checked source/static authority, error timing and budget accounting |
| 21 | Reflection of normalized tails, fixed bottom entries, descriptor vs value proof |
| 22 | Snapshot authority, empty Unit, reification and acquisition failure timing |
| 23 | Fusion requires checked consumer authority, preserves Option/raise/effects |
| 24 | Prefix membership, normalized recipes, compatibility ordering and reified results |
| 25 | Shared lookup/slice facts, ordered deterministic initial slice policy and oracle |

## Explicit draft decisions introduced or clarified in this pass

- Typed Never tails normalize to Closed before proper-type interning,
  runtime recipes, and reflection; a fixed Never component is uninhabited
  and is not erased. Typed(Any) and Unconstrained retain distinct
  declaration/descriptor states with equal membership bounds.
- Element on a provably uninhabited subject is Never. Lane projections
  transform type topology; they do not establish receiver inhabitance.
- Map is a structural type transformation, not a runtime pointwise map.
  It transforms unconstrained bounds via Any where the application is
  defined, retains symbolic dependence otherwise, and does not map a
  closed tail into an open tail. These Map rules are draft decisions
  requiring implementation-level qualification.
- The initial open-slice inference policy is deterministic: whole/empty,
  determinate fixed prefix/suffix, open-ended fixed-prefix removal, then
  lane envelope. More expressive per-lane partial results and finite
  union synthesis are separate future normative extensions.
- Metadata-backed laziness is legal only when acquisition authority,
  validation, ownership, and observable error timing can be preserved.
- Canonical callable specialization must preserve the actual reified
  Option result contract; no arbitrary TypeId relabeling.

## Source spot-checks

The actual RestLayout::accepts implementation in telos-core/src/method/mod.rs
uses exact labels for positional rest and starts_with for labeled/split/
complete rest. reshape_rest_method_arguments in telos-core/src/vm/dispatch.rs
captures residual suffixes. This validates the interval assumption for
current admitted invocations, not arbitrary future calling conventions.

The integral normalization and descending-empty behavior were checked
against packages/universe/src/collection/range.telos and
packages/universe/src/tuple.telos. Invalid ranges raise rather than
silently yielding Unit.

## Verification

The independent Python suite passed 4,184 top-level cases (91 explicit,
4,093 generated). All numbered documents, internal numbered references,
code fences, whitespace, and targeted cross-document authority assertions
passed. See verification-reconciliation-00-25.json for the exact SHA-256
manifest and machine-readable results. These checks are not a formal
proof that every natural-language assertion is correct.

## Outstanding qualification

The actual compiler source has not been comprehensively audited or changed
in this pass. In particular, canonical type normalization (including the
new bottom-tail and Map rules), Option ABI/reification, generic and union
projection integration, finite machine arity limits, native binding,
semantic-site dependency invalidation, portable proof schemas, reflection
error timing, and lowering/runtime/optimization parity still require
implementation-grounded qualification. The existing Python model checks
a restricted atom/label algebra, not the full Telos semantics; Map and
reflection identity are not verified by that suite.

The spec directory was already untracked; no staging, commits, pushes,
or production source/build modifications were performed.
