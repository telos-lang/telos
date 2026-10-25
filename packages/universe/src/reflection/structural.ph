//! Normative Product, Sum, and structural reflection declarations.
//!
//! Provides structural type reflection:
//! - [`Product`], [`OrderedProduct`], [`UnorderedProduct`] traits
//! - [`Sum`] trait for algebraic sum types
//! - [`OrderedShape`], [`UnorderedShape`] descriptors and shape views
//! - Field presence, field info, and lookup outcomes

from universe.collections.pack import PositionalPack, LabeledPack, CompletePack
from universe.collections.record import FieldKey
from universe.reflection.typing.kind import Type

/// Trait implemented by structural product types (tuples and records).
trait Product {
    /// Classification of this product as ordered or unordered.
    type Kind: ProductKind
    /// Structural shape descriptor for this product.
    type Shape: ProductShape
}

/// Product type with fixed positional and labeled ordering (e.g. tuples).
trait OrderedProduct {
    /// Ordered shape descriptor.
    type OrderedShape: OrderedShape
    /// All entries packed in declaration order.
    type Entries: CompletePack<Type>
    /// Positional entries.
    type PositionalEntries: PositionalPack<Type>
    /// Labeled entries.
    type LabeledEntries: LabeledPack<Type>
}

/// Product type with unordered named fields (e.g. records).
trait UnorderedProduct {
    /// Unordered shape descriptor.
    type UnorderedShape: UnorderedShape
}

/// Classification of product structure.
intrinsic data ProductKind {
    /// Ordered sequence of fields (tuples).
    Ordered
    /// Unordered set of named fields (records).
    Unordered
}

/// Structural representation of a product type shape.
intrinsic data ProductShape {
    /// Ordered product shape.
    Ordered(_ shape: OrderedShape)
    /// Unordered product shape.
    Unordered(_ shape: UnorderedShape)
}

/// Tail descriptor for ordered products with rest elements.
intrinsic data OrderedTail<Rest> {
    /// Fixed-length closed product without rest fields.
    Closed
    /// Uniformly typed rest elements of type `valueType`.
    Typed(_ valueType: Type)
    /// Unconstrained rest fields.
    Unconstrained
    /// Captured rest pack.
    Captured(_ rest: Rest)
}

/// Positional rest tail for ordered products.
type PositionalTail = OrderedTail<PositionalPack<Type>>

/// Labeled rest tail for ordered products.
type LabeledTail = OrderedTail<LabeledPack<Type>>

/// Structural shape of an ordered product (e.g. tuple).
intrinsic data OrderedShape(
    _ entries: CompletePack<Type>,
    _ positionalTail: PositionalTail,
    _ labeledTail: LabeledTail,
)

/// Presence specification for record fields.
intrinsic data Presence {
    /// The field is mandatory.
    Required
    /// The field is optional.
    Optional
}

/// Type and presence information for a field.
intrinsic data FieldInfo(
    _ valueType: Type,
    _ presence: Presence,
)

/// Named product field descriptor.
intrinsic data ProductField(
    _ key: FieldKey,
    _ valueType: Type,
    _ presence: Presence,
)

/// Map of fixed field keys to field information.
type FixedFields = { **[FieldKey]: FieldInfo }

/// Tail descriptor for unordered products with dynamic row extensions.
intrinsic data UnorderedTail {
    /// Closed record without additional fields.
    Closed
    /// Dynamic fields matching `keyType` and `valueType`.
    Typed(_ keyType: Type, _ valueType: Type)
    /// Dynamic fields with keys of `keyType` and unconstrained values.
    Unconstrained(_ keyType: Type)
    /// Tail extension captured as another unordered shape.
    Captured(_ rest: UnorderedShape)
}

/// Structural shape of an unordered record type.
intrinsic data UnorderedShape(
    _ fields: FixedFields,
    _ tail: UnorderedTail,
)

/// Outcome of a compile-time field lookup on an unordered shape.
intrinsic data FieldLookup {
    /// Field exists and is required.
    Required(_ valueType: Type)
    /// Field exists and is optional.
    Optional(_ valueType: Type)
    /// Field is known to be absent.
    Absent
    /// Field presence cannot be determined statically.
    Unknown
}

/// Decomposed view of an unordered shape.
intrinsic data UnorderedShapeView {
    /// Empty record shape with remaining tail.
    Empty(_ tail: UnorderedTail)
    /// Non-empty record shape with head field and remaining fields.
    Field(_ field: ProductField, _ rest: UnorderedShape)
}

impl UnorderedShape {
    /// Static type operation looking up field `K`.
    intrinsic type Lookup<K: FieldKey>: FieldLookup
    /// Static type operation producing an iterative view of this shape.
    intrinsic type View: UnorderedShapeView
    /// Static type operation extracting the tail of this shape.
    intrinsic type Tail: UnorderedTail
}

/// Trait implemented by algebraic sum types (enums and variants).
trait Sum {
    /// Pack of variant descriptors comprising this sum type.
    type Variants: Variants
}

/// Variant descriptor in an algebraic sum type.
intrinsic data Variant(
    _ name: Symbol,
    _ shape: ProductShape,
)

/// Pack of variant descriptors.
type Variants = PositionalPack<Variant>

/// Pack of variant symbol names.
type VariantNames = PositionalPack<Symbol>

export Product, OrderedProduct, UnorderedProduct, Sum
export ProductKind, ProductShape, OrderedTail, PositionalTail, LabeledTail, OrderedShape
export Presence, FieldInfo, ProductField, FixedFields, UnorderedTail, UnorderedShape, FieldLookup, UnorderedShapeView
export Variant, Variants, VariantNames
