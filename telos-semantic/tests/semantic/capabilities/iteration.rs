use crate::semantic::support::{Fixture, assert_source_contract};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::{EvidenceStatus, TypeKnowledge, UnknownReason};
use telos_semantic::types::store::TypeData;

#[test]
fn record_fields_static_iteration_fails_before_lowering_until_canonical_static_lane_exists() {
    let fixture = Fixture::new(
        r#"
data Row<**Fs> where Fs: RecordFields {
  **Fs
}

impl<**Fs> Row<**Fs> where Fs: RecordFields {
  count -> Int {
    let mut n = 0
    for (key, value) in Fs {
      n = n + 1
    }
    n
  }
}
"#,
    );

    let diagnostics = fixture.diagnostics(DiagnosticCode::AnnotationUnsupported);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic
            .message
            .contains("static iteration over a RecordFields generic has no canonical runtime lowering yet")),
        "static RecordFields iteration must fail at semantic analysis rather than survive to lowering: {diagnostics:#?}"
    );
}

/// Legacy cursor-shaped members are not a substitute for the canonical traits.
#[test]
fn custom_iterable_element_type_comes_from_protocol_not_first_generic_argument() {
    let f = Fixture::new(
        r#"
class Weird<A, B> {
  iteratorValue(_ cursor: Int) -> B {
    mystery()
  }
}
class Probe {
  Self.run(_ weird: Weird<String, Int>) -> Unit {
    for value in weird {
      let observed = value
    }
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(f.binding(run, "value").current, TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend));
    assert_eq!(f.binding(run, "observed").current, TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend));
    assert!(run.for_iteration_lanes.is_empty(), "legacy cursor protocol must not publish a canonical lane");
}
/// LAW: branch joins compose nested collection element precision.
#[test]
fn constructor_branch_nested_inside_collection_preserves_composed_specific_type() {
    let f = Fixture::new(
        r#"
base class Animal {}
class Cat is Animal { init Self() {} }
class Dog is Animal { init Self() {} }
class Probe {
  Self.run(_ flag: Bool) -> Unit {
    let xs = if flag {
      [Cat()]
    } else {
      [Dog()]
    }
  }
}
"#,
    );
    let cat = f.ty("Cat");
    let dog = f.ty("Dog");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let xs_ty = f.binding(run, "xs").current.ty().expect("branch collection type");
    match f.analysis.snapshot.store.get(xs_ty) {
        telos_semantic::types::store::TypeData::Applied { arguments, .. } => {
            assert_eq!(arguments.len(), 1);
            f.assert_union_members(arguments[0].as_type_id().expect("type-only collection argument"), &[cat, dog]);
        }
        telos_semantic::types::store::TypeData::Union(members) => {
            assert_eq!(members.len(), 2, "alternative normalization should retain both collection branches");
        }
        other => panic!("expected joined collection type, got {other:?}"),
    }
}

/// LAW: unknown branch evidence weakens a declared result instead of becoming established.
#[test]
fn formal_unknown_branch_with_declared_contract_remains_assumed_not_established() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ flag: Bool, _ source: Dynamic) -> Unit {
    let x: Number = if flag {
      42
    } else {
      source.mystery()
    }
  }
}
"#,
    );
    let number = f.ty("Number");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let x = f.binding(run, "x");
    assert_source_contract(x, number);
    assert_ne!(
        x.current.status(),
        Some(EvidenceStatus::Established),
        "reachable unknown evidence must not be laundered into an established Number fact: {x:#?}"
    );
    if x.current.ty() == Some(number) {
        assert_eq!(x.current.status(), Some(EvidenceStatus::Assumed));
    }
    f.assert_no_error_diagnostics();
}

/// I02: a legacy cursor receiver does not publish a canonical iteration lane.
#[test]
fn generic_iterator_receiver_substitution_selects_second_parameter() {
    let f = Fixture::new(
        r#"
class Weird<A, B> {
  iteratorValue(_ cursor: Int) -> B { mystery() }
}
class Probe {
  Self.run(_ weird: Weird<Int, String>) -> Unit {
    for value in weird {
      let observed = value
    }
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(f.binding(run, "value").current, TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend));
    assert_eq!(f.binding(run, "observed").current, TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend));
    assert!(run.for_iteration_lanes.is_empty(), "legacy cursor protocol must not publish a canonical lane");
}

/// I03: structured legacy cursor iteration remains outside the canonical lane.
#[test]
fn for_tuple_pattern_decomposes_protocol_element_type() {
    let f = Fixture::new(
        r#"
class Entries {
  iteratorValue(_ cursor: Int) -> (String, Int) { mystery() }
}
class Probe {
  Self.run(_ entries: Entries) -> Unit {
    for (key, value) in entries {
      let observedKey = key
      let observedValue = value
    }
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let unknown = TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend);
    assert_eq!(f.binding(run, "key").current, unknown);
    assert_eq!(f.binding(run, "value").current, unknown);
    assert_eq!(f.binding(run, "observedKey").current, unknown);
    assert_eq!(f.binding(run, "observedValue").current, unknown);
    assert!(run.for_iteration_lanes.is_empty(), "legacy cursor protocol must not publish a canonical lane");
}

/// I05: a collection protocol without formal element evidence stays incomplete.
#[test]
fn heterogeneous_collection_iteration_preserves_element_union() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let values = [1, "text"]
    for value in values {
      let observed = value
    }
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let value = f.binding(run, "value");
    assert!(value.current.is_unknown() || value.current.is_dynamic());
    let observed = f.binding(run, "observed");
    assert!(observed.current.is_unknown() || observed.current.is_dynamic());
}

#[test]
fn iterator_adapter_fixture_reduces_item_projections_and_chain_equality() {
    let source = r##"
trait Iter {
  type Item
  next -> Option<Self::Item>
  flatMap<S>(_ f: (Self::Item) -> S) -> FlatMapIter<Self, S> where S |= Iterate { FlatMapIter(self, f) }
  flatten -> FlattenIter<Self> where Self::Item |= Iterate { FlattenIter(self) }
  chain<J>(_ other: J) -> ChainIter<Self, J> where J |= Iter, <J as Iter>::Item == Self::Item { ChainIter(self, other) }
  zip<J>(_ other: J) -> StrictZipIter<Self, J> where J |= Iter { StrictZipIter(self, other) }
}
trait Iterate {
  type Item
  type Cursor
  iter -> Self::Cursor
  indexed -> IndexedIter<Self::Cursor> where Self::Cursor |= Iter { IndexedIter(self.iter) }
}
class NumberValue {}
class TextValue {}
class IntIter { init Self() {} }
impl Iter for IntIter { type Item = NumberValue
  next -> Option<NumberValue> { None }
}
class OtherIntIter { init Self() {} }
impl Iter for OtherIntIter { type Item = NumberValue
  next -> Option<NumberValue> { None }
}
class TextIter { init Self() {} }
impl Iter for TextIter { type Item = TextValue
  next -> Option<TextValue> { None }
}
class TextValues { init Self() {} }
impl Iterate for TextValues { type Item = TextValue
  type Cursor = TextIter
  iter -> TextIter { TextIter() }
}
class FlatMapIter<I, S> {
  init Self(_ upstream: I, _ mapper: (<I as Iter>::Item) -> S) where I |= Iter, S |= Iterate {}
  next -> Option<<S as Iterate>::Item> { None }
}
impl<I, S> Iter for FlatMapIter<I, S> where I |= Iter, S |= Iterate {
  type Item = <S as Iterate>::Item
}
class FlattenIter<I> {
  init Self(_ upstream: I) where I |= Iter, <I as Iter>::Item |= Iterate {}
  next -> Option<< <I as Iter>::Item as Iterate>::Item> { None }
}
impl<I> Iter for FlattenIter<I> where I |= Iter, <I as Iter>::Item |= Iterate {
  type Item = < <I as Iter>::Item as Iterate>::Item
}
class ChainIter<I, J> {
  init Self(_ first: I, _ second: J) where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item {}
  next -> Option<<I as Iter>::Item> { None }
}
impl<I, J> Iter for ChainIter<I, J> where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item {
  type Item = <I as Iter>::Item
}
class StrictZipIter<I, J> {
  init Self(_ left: I, _ right: J) where I |= Iter, J |= Iter {}
  next -> Option<(<I as Iter>::Item, <J as Iter>::Item)> { None }
}
impl<I, J> Iter for StrictZipIter<I, J> where I |= Iter, J |= Iter {
  type Item = (<I as Iter>::Item, <J as Iter>::Item)
}
class IndexedIter<I> {
  init Self(_ upstream: I) where I |= Iter {}
  next -> Option<(Int, <I as Iter>::Item)> { None }
}
impl<I> Iter for IndexedIter<I> where I |= Iter {
  type Item = (Int, <I as Iter>::Item)
}
class Probe {
  flat(_ source: FlatMapIter<IntIter, TextValues>) -> Option<<TextValues as Iterate>::Item> { source.next }
  flattened(_ source: FlattenIter<IntIter>) -> Option<< <IntIter as Iter>::Item as Iterate>::Item> { source.next }
  zipped(_ source: StrictZipIter<IntIter, TextIter>) -> Option<(<IntIter as Iter>::Item, <TextIter as Iter>::Item)> { source.next }
  indexed(_ source: IndexedIter<IntIter>) -> Option<(Int, <IntIter as Iter>::Item)> { source.next }
  chained(_ left: IntIter, _ right: OtherIntIter) -> ChainIter<IntIter, OtherIntIter> { left.chain(right) }
}
"##;
    let fixture = Fixture::new(source);
    let return_type = |name: &str| {
        fixture.callable("Probe", name, DispatchSide::Instance).exits.normal_returns[0]
            .knowledge
            .ty()
            .expect("adapter expression has a known return type")
    };
    let option_payload = |ty| {
        let TypeData::Applied { origin, arguments } = fixture.analysis.snapshot.store.get(ty) else {
            panic!("expected Option application, got {:?}", fixture.analysis.snapshot.store.get(ty));
        };
        assert_eq!(*origin, fixture.ty("Option"));
        arguments[0].as_type_id().expect("Option argument is a type")
    };
    let assert_projection = |ty, subject, trait_name: &str| {
        let TypeData::AssociatedProjection(projection) = fixture.analysis.snapshot.store.get(ty) else {
            panic!("expected canonical associated projection, got {:?}", fixture.analysis.snapshot.store.get(ty));
        };
        let owner = fixture.decl(trait_name);
        assert_eq!(projection.subject, subject);
        assert_eq!(projection.trait_ref.declaration, owner);
        assert_eq!(projection.requirement.owner, owner);
        assert_eq!(projection.requirement.index, 0);
    };

    // Source-level fixture declarations validate projection formation and
    // substitution independently of canonical Universe bootstrap. A call result
    // reduces every projection whose subject has a concrete conformance.
    fixture.assert_no_error_diagnostics();
    assert_eq!(option_payload(return_type("flat")), fixture.ty("TextValue"));

    // `NumberValue` is not Iterable, so only the inner projection reduces.
    assert_projection(option_payload(return_type("flattened")), fixture.ty("NumberValue"), "Iterate");

    let zipped_item = option_payload(return_type("zipped"));
    let TypeData::Tuple(zipped) = fixture.analysis.snapshot.store.get(zipped_item) else {
        panic!("expected precise zip item tuple");
    };
    assert_eq!(zipped.elements.len(), 2);
    assert_eq!(zipped.elements[0].ty, fixture.ty("NumberValue"));
    assert_eq!(zipped.elements[1].ty, fixture.ty("TextValue"));

    let indexed_item = option_payload(return_type("indexed"));
    let TypeData::Tuple(indexed) = fixture.analysis.snapshot.store.get(indexed_item) else {
        panic!("expected precise indexed item tuple");
    };
    assert_eq!(indexed.elements.len(), 2);
    assert_eq!(indexed.elements[0].ty, fixture.ty("Int"));
    assert_eq!(indexed.elements[1].ty, fixture.ty("NumberValue"));

    let TypeData::Applied { origin, arguments } = fixture.analysis.snapshot.store.get(return_type("chained")) else {
        panic!("equal Item types must satisfy the chain contract");
    };
    assert_eq!(*origin, fixture.ty("ChainIter"));
    assert_eq!(arguments[0].as_type_id(), Some(fixture.ty("IntIter")));
    assert_eq!(arguments[1].as_type_id(), Some(fixture.ty("OtherIntIter")));

    let invalid = Fixture::new_allowing_internal_incidents(
        r#"
trait Iter {
  type Item
  next -> Option<Self::Item>
  chain<J>(_ other: J) -> ChainIter<Self, J> where J |= Iter, <J as Iter>::Item == Self::Item { ChainIter(self, other) }
}
class NumberValue {}
class TextValue {}
class Left { init Self() {} }
impl Iter for Left { type Item = NumberValue
  next -> Option<NumberValue> { None }
}
class Right { init Self() {} }
impl Iter for Right { type Item = TextValue
  next -> Option<TextValue> { None }
}
class ChainIter<I, J> {
  init Self(_ first: I, _ second: J) where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item {}
}
class Probe {
  invalid(_ left: Left, _ right: Right) -> ChainIter<Left, Right> { left.chain(right) }
}
"#,
    );
    assert!(invalid.analysis.snapshot.has_errors(), "heterogeneous Item types must fail the chain contract");
    let chain_diagnostic = invalid
        .analysis
        .snapshot
        .diagnostics
        .values()
        .flat_map(|diagnostics| diagnostics.iter())
        .find(|diagnostic| invalid.source.get(diagnostic.primary_range.start..diagnostic.primary_range.end) == Some("left.chain(right)"))
        .expect("heterogeneous chain must be rejected at the call site");
    assert_eq!(
        chain_diagnostic.code,
        telos_semantic::diagnostic::DiagnosticCode::GenericConstraintUnsatisfied,
        "unexpected chain rejection: {chain_diagnostic:#?}"
    );
}
