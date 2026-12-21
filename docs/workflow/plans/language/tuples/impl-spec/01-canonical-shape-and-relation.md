# Canonical shape, relations and runtime membership

**Implements:** specs 01, 02, 04, 24, 26, 29; supplies 05/25.
**Gate:** G1 / ST-01.
**Existing anchors:** telos-semantic/src/types/{store,relation,environment,projection}.rs;
checker/context.rs; telos-core/src/typing/{membership,relation,overlay,environment}.rs;
telos-type-meta/src/validate.rs; semantic artifact type import/export.

## Canonical shape interface

Retain current compact TupleType { elements, positional_remainder,
labeled_remainder } until measured reason to change layout. Elements are
a single fixed positional prefix followed by a fixed labeled prefix.
No repeated segment values are stored in fixed entries. Introduce a
borrowed normalized shape view (including Unit as empty closed); expose
lane lengths, exact label identities, independent tail states, checked
coordinate access. Partition boundary may be computed once per normalized
shape/query or cached if justified. For O(1) closed ordinal use direct
elements indexing; avoid constructing two Vecs on every lookup/relation.
Do not enlarge every type node with a speculative hash map.

    enum Remainder { Closed, Unconstrained, Typed(TypeId) }
    struct TupleShapeRef<'a> {
        positional_fixed: &'a [TupleTypeElement],
        labeled_fixed: &'a [TupleTypeElement],
        positional_tail: Remainder,
        labeled_tail: Remainder,
    }

Use canonical Symbol identity (02 implementation doc). The current Box<str>
label field can hold an authenticated canonical encoding; changing all
metadata to a new SymbolId is not necessary unless encoding authority
cannot be maintained. Never compare a selector base alone.

## Publication and normalization

Fallible checked entry point accepts source/import errors and returns
canonical proper type. Separate checked external validation from trusted
internal fast constructor. Validate element kinds, label order and
uniqueness, remainder kinds and coordinate limits before intern. Typed
Never tail becomes Closed; closed empty becomes Unit. A fixed Never remains
in the shape. Typed Any and Unconstrained retain separate identity but share
relation bound Any. Normalize after substitution/projection/import, not
only on direct source formation. Use store's existing canonical union and
ordinary normalization; no nominal subtype minimizer in the store.

Audit direct TypeData::Tuple interning paths, especially
checker/context.rs deep static type application: presently normalizes
fixed entries only and bypasses open_tuple. Reconstruct via normalized
constructor and normalize both tail payloads. Importers must not reach
assert-based constructors with untrusted metadata. Track proper kind
failures and cancellation; never replace error with Dynamic.

Keep abstract semantic arity and physical capacity separate per D1.
Physical counts/offset sums use checked conversions; define shared
maximum supported encoded coordinate for artifact/VM. Resource-limited
formation must not be mistaken for semantic absence.

## Relation implementation

Reuse OrderedProduct/OrderedLane in types/relation.rs. View Unit as
empty product; use the same relation and budget/cancellation reducer.
For each lane independently:
1. Required source prefix length must cover target prefix; labels match
   at same coordinate, never search by name.
2. Compare required payloads covariantly.
3. Source surplus fixed entries must be admitted by target tail.
4. Source tail bound must subtype target tail bound if open; a closed
   source needs no tail proof. Unconstrained denotes Any.
5. For proven uninhabited source domain, relation must establish ordinary
   bottom behavior per specs 02/25. Inhabited source cannot satisfy proven
   uninhabited target. Unknown is not false or bottom. Reuse existing
   proof outcomes and memo; do not silently promote incomplete proof.

Prior source checks: ordered_lane_shape_compatible rejects
Unconstrained->Typed(_) including Any; Unit/Unit case doesn't directly
relate Unit to open Tuple. Add tests before changes.
Proven bottom reasoning must be well-founded: start literal normalized
Never required children; recurse through already qualified proof system
only, charge budget/cancel. Keep shape reflection identity intact.

## Runtime ordered membership

Current check_structural_product searches names anywhere and filters the
tail by excluding matched labels. Replace for Tuple (and compatible
legacy ordered domain if applicable):
- Acquire visible counts and shape through carrier-neutral observation.
- Reject if actual prefix too short or closed lane counts differ.
- Compare actual label at i against expected label at i. No name lookup.
- Test payload at that visible lane coordinate; then test contiguous
  suffix against remainder bounds.
- Preserve Member/NotMember/Unavailable reduction; definite shape
  mismatch can refute before payload work. Never make Unavailable a proof.
- Reentrant membership must keep values/source rooted and avoid borrowed
  VM storage across mutable VM calls. Initial dense snapshot acceptable;
  optimize copies separately after correctness.
- Record membership is unchanged and remains keyed/unordered.

Counterexample: (ready: Bool, name: String) must not satisfy
(name: String, **: Bool). Without this fix Labeled(0) would read Bool
under String authority. Test closed reorder independently, and perform
a narrowing-then-projection test once G5 exists.

## Runtime and artifact type topology

Reuse RuntimeOverlayTypeNode::{Tuple,OpenTuple}; closed empty Unit.
Open reverse conversion in typing/relation.rs currently refuses open
Tuple. Implement both directions, instantiated tail recipes, kind
checks, canonical label order and Unit identity. Validate base/scoped
metadata TypeNode and ScopedTypeNode branches uniformly:
- node/element/tail proper kind; topological references; required only;
- all positional before labeled; exact canonical labels unique;
- canonical closed empty and bottom-tail rules;
- counts and coordinate sums in supported representation.
For old artifact input either authorized canonicalization (before
fingerprint and publication) or reject version. No sorting of labels.
New canonical artifacts never encode empty Tuple separately from Unit.
Check runtime metadata/overlay/semantic equality, hashing, generic
inference and membership against the same topology. Do not infer
carrier storage layout from a runtime type handle.

## Tests and exit gate

- Rust type-store: Unit/open subtype, closed vs open shape, fixed
  bottom vs tail bottom, same bound different reflected tail state,
  substitution, canonical interning, nested/union cases.
- Membership parity: source fixture tuple-subtyping.telos; negative
  reordered-label-subtyping.telos; base and overlay type tests, both
  ordered label counterexamples and Record regressions.
- Metadata malformed duplicate/order/kind/optional/count tests (four
  closed/open/base/scoped forms), old-order compatibility negative.
- Rust adapter consumes scripts/cases/subtyping/cases.json; independent
  witnesses compare admission. Need exact BigInt JSON parsing for later
  adapter domains; no floating point JSON bridge.
- Unit/typed tail/fixed bottom reflect tests after descriptor G6.
- No production fixed-slot projection authority until G1 passes.

## Source-level implementation detail

### Checked constructor and trusted constructor

Current store.rs:2472 returns TypeId and asserts; adjacent open_pack
returns Result<_, PackFormationError>. Do not force every existing
trusted compiler caller to manufacture a diagnostic immediately.
Add the fallible boundary, migrate source/import consumers, then narrow
the old assert wrapper to already-validated internal producers.

Proposed Rust, adapted to the existing TypeStore and element definitions
(error type and canonical-label validation adapter are new):

~~~rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleFormationError {
    InvalidElementKind { index: usize, ty: TypeId, kind: KindId },
    PositionalAfterLabel { index: usize },
    DuplicateLabel(Box<str>),
    InvalidTailKind { lane: TupleLane, ty: TypeId, kind: KindId },
    EncodedArityOverflow,
}

impl TypeStore {
    pub fn try_open_tuple(
        &mut self,
        elements: Box<[TupleTypeElement]>,
        positional_remainder: AnonymousTupleRemainder,
        labeled_remainder: AnonymousTupleRemainder,
    ) -> Result<TypeId, TupleFormationError> {
        use AnonymousTupleRemainder as R;
        use TupleFormationError as E;
        u32::try_from(elements.len()).map_err(|_| E::EncodedArityOverflow)?;
        let mut seen = std::collections::HashSet::<&str>::new();
        let mut labeled = false;
        for (index, el) in elements.iter().enumerate() {
            if !self.is_proper_type(el.ty) {
                return Err(E::InvalidElementKind {
                    index, ty: el.ty, kind: self.kind_of(el.ty),
                });
            }
            match el.label.as_deref() {
                Some(key) => {
                    labeled = true;
                    if !seen.insert(key) {
                        return Err(E::DuplicateLabel(key.into()));
                    }
                }
                None if labeled => return Err(E::PositionalAfterLabel { index }),
                None => {}
            }
        }
        // External Symbol encoding was authenticated at label formation.
        let normalize = |lane, r| match r {
            R::Typed(ty) if !self.is_proper_type(ty) =>
                Err(E::InvalidTailKind { lane, ty, kind: self.kind_of(ty) }),
            R::Typed(ty) if ty == self.never() => Ok(R::None),
            r => Ok(r),
        };
        let p = normalize(TupleLane::Positional, positional_remainder)?;
        let l = normalize(TupleLane::Labeled, labeled_remainder)?;
        if elements.is_empty() && p == R::None && l == R::None {
            return Ok(self.unit());
        }
        Ok(self.intern_with_kind(TypeData::Tuple(TupleType {
            elements, positional_remainder: p, labeled_remainder: l,
        }), KindId::TYPE))
    }
}
~~~

The above only closes a canonical literal Never. Normalize associated
projections/substitutions before the call; do not use a subtype query
inside intern_with_kind, which risks recursive interning/relation cycles.
A valid symbolic tail remains a proper symbolic TypeId. If a future
proof establishes another type has empty domain, apply only the ratified
normalization rules, not accidental equality with Never. Portable encoded
arity limit is not the mathematical tail bound. If the store uses
stronger resource limits they must be diagnosed separately.

The ShapeRef view can derive its split without allocation:
~~~rust
let split = tuple.elements.partition_point(|e| e.label.is_none());
let (positionals, labeled) = tuple.elements.split_at(split);
~~~
This is valid only after ordered invariant validation. Closed total
integer access uses elements[j] directly; classify lane separately
using a stored or binary searched split. If strict O(1) closed fixed-slot
coordinate extraction is required, cache split in interned shape metadata
(not per value) or add a single u32 field with measured footprint.
Do not describe binary-search split computation as O(1).

### Relation patch seam

In relation.rs:785 OrderedLane currently allocates Vec<&TupleTypeElement>.
Keep the existing reducer and recursive relation calls. Initial safety
patch can leave allocation intact, replace only shape admission and tail
bound handling; borrow contiguous slices in a separately measured step.
For the shared legacy Pack kernel, preserve old Pack-specific policy
until migration if it differs from target. No global accidental change.

~~~rust
fn effective_bound(store: &TypeStore, r: AnonymousTupleRemainder)
    -> Option<TypeId>
{
    use AnonymousTupleRemainder as R;
    match r {
        R::None => None,
        R::Unconstrained => Some(store.any()),
        R::Typed(ty) if ty == store.never() => None,
        R::Typed(ty) => Some(ty),
    }
}
~~~

Shape compatibility checks prefix length and ordered labels first, then
uses effective bounds: closed target requires no surplus and closed
source. Existing reducer compares fixed/fixed, surplus/target bound, and
source bound/target bound. No special rejection for Unconstrained->Typed;
use recursive Any <: target relation. If target bound is Any ordinary
relation short circuits. For Unit/Tuple and Tuple/Unit introduce explicit
match arms delegating the same kernel with an empty closed OrderedProduct.
Unit never requires a source fixed component. Reuse one helper for the
ordinary Tuple/Tuple case and these cases. Proven uninhabited required
children must be checked before prefix shape refutation and before a
bottom-target refutation, but after proper-kind checks. Start with direct
canonical Never evidence; recursive inhabitance proof must charge the
same budget and avoid coinductive vacuity on recursive shapes. Unknown
inhabitance cannot establish subtype or executable slot; sound shape
refutations may be conservative where inhabitance is unknown.

### Minimal runtime membership patch candidate

The current actual_lab vector holds (Box<str>, Value) and expected_lab
holds (&str, &T). Replace the existing name search and closed set test
in check_structural_product (membership.rs:542–648) with:

~~~rust
if actual_lab.len() < expected_lab.len()
    || (matches!(lab_remainder, ProductRemainder::None)
        && actual_lab.len() != expected_lab.len())
    || actual_lab.iter().zip(expected_lab.iter())
        .any(|((actual_name, _), (required_name, _))|
            actual_name.as_ref() != *required_name)
{
    return ReflectedMembership::NotMember;
}
let fixed_lab_check = all_membership(
    expected_lab.iter().enumerate(),
    |(index, (_, expected_ty))|
        check_elem(vm, actual_lab[index].1, expected_ty),
);
if fixed_lab_check == ReflectedMembership::NotMember {
    return ReflectedMembership::NotMember;
}
let tail_lab_check = match &lab_remainder {
    ProductRemainder::None | ProductRemainder::Unconstrained =>
        ReflectedMembership::Member,
    ProductRemainder::Typed(rem_ty) => all_membership(
        actual_lab.iter().skip(expected_lab.len()),
        |(_, val)| check_elem(vm, *val, rem_ty),
    ),
};
~~~

Keep the existing final all_membership reducer and positional handling.
This is a near-source replacement candidate, not compiled against
the production crate. Verify how legacy ProductKind::Pack should be
gated and that actual value snapshots remain rooted across reentrant
checks. Do not replace check_structural_record with this logic.
Before future carrier publication, replace filter_map-based read
snapshots that can silently drop invalid physical loads with checked
exact-length acquisition (06). Unavailable read is not membership.

### Metadata validation

Current validate.rs has separate TypeNode/ScopedTypeNode closed/open
branches. Factor a common topology validator parameterized by child
lookup adapter: test node kind, topological index, child proper kind,
required presence, positional-before-labeled, unique canonical label,
checked encoded count. Then validate the two remainder references.
Do not dereference any child index until the enclosing registry's
index and kind checks pass. For canonical new format, reject closed
empty Tuple and OpenTuple with both tails closed or a direct typed
Never tail; for explicit old-version conversion normalize before
intern and recompute canonical identity. Scoped template whose tail
is a parameter may resolve to Never later; do not reject valid
symbolic template before substitution.

### Regression placement

Existing semantic tests/foundations/type_members.rs includes
open_tuple_lane_projections_preserve_remainders_symbolically, which
must be revised once G3 changes public result kinds. Existing
advanced/structural_presence.rs and integration/metadata.rs
(schema_v10_exports_open_tuple_and_anonymous_record_with_presence_and_remainders)
are useful regression anchors. Do not update historical expected
behavior prematurely: add G1 tests separately and change old tests
only at the corresponding semantic migration gate.

Proposed direct test names:
- ordered_tuple_membership_rejects_reordered_open_prefix
- closed_tuple_membership_rejects_reordered_same_labels
- unit_is_empty_ordered_tuple_for_subtype_and_membership
- tuple_bottom_remainder_canonicalizes_on_substitution_and_import
- open_tuple_any_tail_relation_is_symmetric_for_unconstrained
- tuple_required_never_is_uninhabited_but_shape_is_retained
- base_and_scoped_tuple_validation_reject_duplicate_and_wrong_kind
- record_membership_remains_unordered

Use existing hierarchy/test helpers rather than mock subtype rules.
Include shape with wrong prefix payload but equal label; include
NotMember domination over Unavailable in all_membership; use actual
RuntimeTypeRef and VM with real Values, not strings only.

### Reconciled proof distinctions

Preserve Unconstrained and Typed(Any) as distinct canonical/reflected nodes with mutually admissible bounds. Never deduplicate by relation equivalence in the type interner or descriptor reconstruction. Inhabitance of required payloads and openness of tails require authoritative evidence as in spec 02; unknown, blocked, or exhausted proof outcomes must remain distinguishable from bottom and positive inhabitance. Do not publish executable fixed-slot evidence for an empty domain.
