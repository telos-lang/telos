//! Structural syntax hashing for reusable fingerprints.
//!
//! Node/variant tags and ordered fields describe parsed syntax, independent of
//! source positions and diagnostic rendering. Literal spelling retained by the
//! AST (for example integer digits/radix) remains significant; this is syntax
//! identity, not resolved semantic equivalence. The caller chooses the hasher.

use crate::ast::*;
use std::hash::Hasher;
use telos_common::selector::{Selector, SelectorBase, SelectorBasePattern, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot};

/// Hashes ordered syntax structure, excluding all source ranges.
///
/// Implementations enumerate every syntax field and use explicit variant tags.
/// This supplies an input encoding, not a fixed digest algorithm or artifact ABI.
/// Changes to meaningful syntax fields must be reflected here.
pub trait StructuralHash {
    /// Feeds this value's structural syntax into the caller's hasher.
    fn hash_structure(&self, state: &mut impl Hasher);
}

impl<T: StructuralHash + ?Sized> StructuralHash for &T {
    fn hash_structure(&self, state: &mut impl Hasher) {
        (**self).hash_structure(state);
    }
}
impl<T: StructuralHash + ?Sized> StructuralHash for Box<T> {
    fn hash_structure(&self, state: &mut impl Hasher) {
        (**self).hash_structure(state);
    }
}
impl<T: StructuralHash> StructuralHash for [T] {
    fn hash_structure(&self, state: &mut impl Hasher) {
        state.write(&(self.len() as u64).to_le_bytes());
        for item in self {
            item.hash_structure(state);
        }
    }
}
impl<T: StructuralHash, const N: usize> StructuralHash for [T; N] {
    fn hash_structure(&self, state: &mut impl Hasher) {
        self.as_slice().hash_structure(state);
    }
}
impl<T: StructuralHash> StructuralHash for Vec<T> {
    fn hash_structure(&self, state: &mut impl Hasher) {
        self.as_slice().hash_structure(state);
    }
}
impl<T: StructuralHash> StructuralHash for Option<T> {
    fn hash_structure(&self, state: &mut impl Hasher) {
        match self {
            None => state.write(&[0]),
            Some(value) => {
                state.write(&[1]);
                value.hash_structure(state);
            }
        }
    }
}
impl<A: StructuralHash, B: StructuralHash> StructuralHash for (A, B) {
    fn hash_structure(&self, state: &mut impl Hasher) {
        self.0.hash_structure(state);
        self.1.hash_structure(state);
    }
}
impl StructuralHash for str {
    fn hash_structure(&self, state: &mut impl Hasher) {
        state.write(&(self.len() as u64).to_le_bytes());
        state.write(self.as_bytes());
    }
}
impl StructuralHash for String {
    fn hash_structure(&self, state: &mut impl Hasher) {
        self.as_str().hash_structure(state);
    }
}
macro_rules! integer {
    ($($ty:ty),*) => {$(impl StructuralHash for $ty {
        fn hash_structure(&self, state: &mut impl Hasher) { state.write(&self.to_le_bytes()); }
    })*};
}
integer!(u8, u16, u32, u64, i64);
impl StructuralHash for bool {
    fn hash_structure(&self, state: &mut impl Hasher) {
        state.write(&[u8::from(*self)]);
    }
}
impl StructuralHash for char {
    fn hash_structure(&self, state: &mut impl Hasher) {
        (*self as u32).hash_structure(state);
    }
}
impl StructuralHash for f64 {
    fn hash_structure(&self, state: &mut impl Hasher) {
        self.to_bits().hash_structure(state);
    }
}
// Ranges inside tuple payloads (class invariants and range-only variants) carry
// no syntax identity, just like the explicitly ignored named range fields.
impl StructuralHash for SourceRange {
    fn hash_structure(&self, _state: &mut impl Hasher) {}
}

// Exhaustive destructuring intentionally makes newly added fields a compile
// error, so syntax growth cannot silently disappear from fingerprints.
macro_rules! structure {
    ($ty:ident { $($field:ident),* ; $($range:ident),* }) => {
        impl StructuralHash for $ty {
            fn hash_structure(&self, state: &mut impl Hasher) {
                let Self { $($field,)* $($range: _,)* } = self;
                stringify!($ty).hash_structure(state);
                $($field.hash_structure(state);)*
            }
        }
    };
}

structure!(Module { program ; range });
structure!(Program { preamble, statements ;  });
#[allow(deprecated)]
impl StructuralHash for Statement {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "Statement".hash_structure(state);
        match self {
            Self::Class(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Data(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Trait(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Impl(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::TypeDefinition(value0) => {
                4u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::TypeAlias(value0) => {
                5u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Let(value0) => {
                6u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Return(value0) => {
                7u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expr { expr, range: _ } => {
                8u16.hash_structure(state);
                expr.hash_structure(state);
            }
            Self::For(value0) => {
                9u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Break { range: _ } => {
                10u16.hash_structure(state);
            }
            Self::Continue { range: _ } => {
                11u16.hash_structure(state);
            }
            Self::Semicolon { range: _ } => {
                14u16.hash_structure(state);
            }
            Self::Throw { expr, range: _ } => {
                12u16.hash_structure(state);
                expr.hash_structure(state);
            }
            Self::Export(value0) => {
                13u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Function(value0) => {
                14u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Protocol(value0) => {
                15u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(ImportPath { root, segments ; range });
#[allow(deprecated)]
impl StructuralHash for ImportRoot {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ImportRoot".hash_structure(state);
        match self {
            Self::Absolute(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Relative { dots, range: _ } => {
                1u16.hash_structure(state);
                dots.hash_structure(state);
            }
        }
    }
}

structure!(PathSegment { name ; range });
structure!(ModulePreamble { metadata, dependencies ; range });
#[allow(deprecated)]
impl StructuralHash for DependencyDecl {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "DependencyDecl".hash_structure(state);
        match self {
            Self::Import(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::ReExport(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expose(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for ImportDecl {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ImportDecl".hash_structure(state);
        match self {
            Self::Module(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Selective(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(ModuleImportDecl { path, alias ; range });
structure!(SelectiveImportDecl { path, items ; range });
structure!(ImportAlias { name ; range });
structure!(ImportItem { name, selector, alias ; name_range, range });
structure!(ReExportDecl { path, items ; range });
structure!(ExportDecl { items ; range });
structure!(ExportAlias { name ; range });
structure!(ExportItem { local_or_remote_name, selector, alias ; name_range, range });
structure!(ExposeDecl { child ; range });
impl StructuralHash for ModuleMetadataAttribute {
    fn hash_structure(&self, state: &mut impl Hasher) {
        // Preserve the exact legacy hash stream for inert metadata.
        let Self {
            name,
            arguments,
            construction,
            range: _,
        } = self;
        "ModuleMetadataAttribute".hash_structure(state);
        name.hash_structure(state);
        arguments.hash_structure(state);
        if let Some(construction) = construction {
            "header-construction:v1".hash_structure(state);
            construction.hash_structure(state);
        }
    }
}
structure!(ModuleHeaderConstruction { root, members, arguments ; });
impl StructuralHash for ModuleHeaderArgument {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ModuleHeaderArgument".hash_structure(state);
        match self {
            Self::Literal { value, range: _ } => {
                0u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Integer { digits, radix, range: _ } => {
                3u16.hash_structure(state);
                digits.hash_structure(state);
                radix.hash_structure(state);
            }
            Self::NumericSuffix {
                coefficient,
                coefficient_range: _,
                suffix,
                range: _,
            } => {
                1u16.hash_structure(state);
                coefficient.hash_structure(state);
                suffix.hash_structure(state);
            }
            Self::Call { construction, range: _ } => {
                2u16.hash_structure(state);
                construction.hash_structure(state);
            }
        }
    }
}
#[allow(deprecated)]
impl StructuralHash for MetadataLiteral {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "MetadataLiteral".hash_structure(state);
        match self {
            Self::Unit => {
                0u16.hash_structure(state);
            }
            Self::Bool(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Int(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Float(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::String(value0) => {
                4u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Symbol(value0) => {
                5u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Tuple(value0) => {
                6u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Record(value0) => {
                7u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(ClassPrimaryHeaderSyntax { constructor_visibility, entries ; constructor_visibility_range, range });
#[allow(deprecated)]
impl StructuralHash for ClassHeaderEntrySyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ClassHeaderEntrySyntax".hash_structure(state);
        match self {
            Self::StoredProperty {
                visibility,
                is_mut,
                is_positional,
                name,
                via_backing,
                ty,
                default,
                attributes,
                ..
            } => {
                0u16.hash_structure(state);
                visibility.hash_structure(state);
                is_mut.hash_structure(state);
                is_positional.hash_structure(state);
                name.hash_structure(state);
                via_backing.as_ref().map(|(s, _)| s).hash_structure(state);
                ty.hash_structure(state);
                default.hash_structure(state);
                attributes.hash_structure(state);
            }
            Self::RawField {
                is_mut,
                is_positional,
                name,
                ty,
                default,
                attributes,
                ..
            } => {
                1u16.hash_structure(state);
                is_mut.hash_structure(state);
                is_positional.hash_structure(state);
                name.hash_structure(state);
                ty.hash_structure(state);
                default.hash_structure(state);
                attributes.hash_structure(state);
            }
            Self::LetParam {
                is_positional,
                name,
                ty,
                default,
                attributes,
                ..
            } => {
                2u16.hash_structure(state);
                is_positional.hash_structure(state);
                name.hash_structure(state);
                ty.hash_structure(state);
                default.hash_structure(state);
                attributes.hash_structure(state);
            }
            Self::ShapeExpansion { mode, source, .. } => {
                3u16.hash_structure(state);
                mode.hash_structure(state);
                source.hash_structure(state);
            }
            Self::SuperForward { mode, .. } => {
                4u16.hash_structure(state);
                mode.hash_structure(state);
            }
        }
    }
}
structure!(SuperclassDelegationSyntax { named_initializer, arguments ; range });
#[allow(deprecated)]
impl StructuralHash for SuperclassDelegationArg {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SuperclassDelegationArg".hash_structure(state);
        match self {
            Self::Argument(arg) => {
                0u16.hash_structure(state);
                arg.hash_structure(state);
            }
            Self::ExplicitDefault(_) => {
                1u16.hash_structure(state);
            }
            Self::SuperForward { mode, .. } => {
                2u16.hash_structure(state);
                mode.hash_structure(state);
            }
        }
    }
}
structure!(ClassDef { name, export_range, generic_parameters, superclass, primary_header, superclass_delegation, has_body, derivations, where_clause, associated_type_data, members, attributes, invariants, implementation, is_primitive, is_abstract, is_base, is_sealed ; deriving_range, implementation_range, abstract_range, base_range, sealed_range, range, name_range });
#[allow(deprecated)]
impl StructuralHash for AlgebraicShapeSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "AlgebraicShapeSyntax".hash_structure(state);
        match self {
            Self::Product(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Sum(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::IntrinsicFacade(_) => {
                2u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for DataProductContributionSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "DataProductContributionSyntax".hash_structure(state);
        match self {
            Self::Component(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expansion(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(DataProductExpansionSyntax { mode, operand ; range });
#[allow(deprecated)]
impl StructuralHash for ProductShapeSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ProductShapeSyntax".hash_structure(state);
        match self {
            Self::Tuple {
                constructor_visibility,
                constructor_visibility_range: _,
                contributions,
                range: _,
            } => {
                0u16.hash_structure(state);
                constructor_visibility.hash_structure(state);
                contributions.hash_structure(state);
            }
            Self::Record {
                constructor_visibility,
                constructor_visibility_range: _,
                contributions,
                range: _,
            } => {
                1u16.hash_structure(state);
                constructor_visibility.hash_structure(state);
                contributions.hash_structure(state);
            }
        }
    }
}

structure!(SumShapeSyntax { cases ; range });
#[allow(deprecated)]
impl StructuralHash for CasePayloadSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "CasePayloadSyntax".hash_structure(state);
        match self {
            Self::Singleton => {
                0u16.hash_structure(state);
            }
            Self::Tuple {
                parameters,
                explicit_empty,
                range: _,
            } => {
                1u16.hash_structure(state);
                parameters.hash_structure(state);
                explicit_empty.hash_structure(state);
            }
            Self::Record { components, range: _ } => {
                2u16.hash_structure(state);
                components.hash_structure(state);
            }
        }
    }
}

structure!(AlgebraicCaseSyntax { name, generic_parameters, where_clause, payload, result_annotation, attributes ; name_range, range });
structure!(AlgebraicDef { name, export_range, is_const, domain_facade, implementation, generic_parameters, derivations, where_clause, shape, attributes ; name_range, const_range, deriving_range, implementation_range, range });
#[allow(deprecated)]
impl StructuralHash for BehaviorMember {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "BehaviorMember".hash_structure(state);
        match self {
            Self::Method(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Getter(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Setter(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Index(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for TraitMember {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TraitMember".hash_structure(state);
        match self {
            Self::Behavior(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Property(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::AssociatedType(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(TraitPropertyRequirement { name, annotation, side, mutable, attributes ; name_range, range });
structure!(AssociatedTypeDeclaration { name, result_domain, attributes ; name_range, range });
structure!(AssociatedTypeBinding { name, value, attributes ; name_range, range });
#[allow(deprecated)]
impl StructuralHash for DelegatedAccessorKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "DelegatedAccessorKind".hash_structure(state);
        match self {
            Self::Getter => {
                0u16.hash_structure(state);
            }
            Self::Setter => {
                1u16.hash_structure(state);
            }
            Self::ReadWrite => {
                2u16.hash_structure(state);
            }
        }
    }
}

structure!(DelegatedAccessorDef { name, kind, target_field, attributes ; name_range, target_range, range });
#[allow(deprecated)]
impl StructuralHash for ImplMember {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ImplMember".hash_structure(state);
        match self {
            Self::Behavior(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Delegation(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::StoredProperty(value0) => {
                4u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::AssociatedTypeBinding(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::TypeMember(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for ImplKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ImplKind".hash_structure(state);
        match self {
            Self::Inherent => {
                0u16.hash_structure(state);
            }
            Self::Conformance { trait_refs, for_range: _ } => {
                1u16.hash_structure(state);
                trait_refs.hash_structure(state);
            }
        }
    }
}

structure!(ImplDef { generic_parameters, kind, target, where_clause, associated_type_data, members ; range, target_range });
structure!(TraitDef { name, export_range, generic_parameters, supertraits, where_clause, members, attributes ; name_range, range });
impl StructuralHash for ProtocolTail {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ProtocolTail".hash_structure(state);
        match self {
            Self::Closed => 0u8.hash_structure(state),
            Self::Open(_) => 1u8.hash_structure(state),
            Self::Variable { ty, range: _ } => {
                2u8.hash_structure(state);
                ty.hash_structure(state);
            }
        }
    }
}

structure!(ProtocolDef { name, export_range, generic_parameters, super_protocols, where_clause, members, tail, attributes ; name_range, range });
structure!(ProtocolMember { optional, is_final, kind ; optional_range, final_range, range });
#[allow(deprecated)]
impl StructuralHash for ProtocolMemberKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ProtocolMemberKind".hash_structure(state);
        match self {
            Self::Getter {
                name,
                name_range: _,
                return_annotation,
            } => {
                0u16.hash_structure(state);
                name.hash_structure(state);
                return_annotation.hash_structure(state);
            }
            Self::Setter {
                name,
                name_range: _,
                param,
                return_annotation,
            } => {
                1u16.hash_structure(state);
                name.hash_structure(state);
                param.hash_structure(state);
                return_annotation.hash_structure(state);
            }
            Self::Property {
                name,
                name_range: _,
                annotation,
                mutable,
            } => {
                2u16.hash_structure(state);
                name.hash_structure(state);
                annotation.hash_structure(state);
                mutable.hash_structure(state);
            }
            Self::Method {
                name,
                name_range: _,
                generic_parameters,
                params,
                return_annotation,
                where_clause,
            } => {
                3u16.hash_structure(state);
                name.hash_structure(state);
                generic_parameters.hash_structure(state);
                params.hash_structure(state);
                return_annotation.hash_structure(state);
                where_clause.hash_structure(state);
            }
            Self::IndexGet {
                name_range: _,
                generic_parameters,
                params,
                return_annotation,
                where_clause,
            } => {
                4u16.hash_structure(state);
                generic_parameters.hash_structure(state);
                params.hash_structure(state);
                return_annotation.hash_structure(state);
                where_clause.hash_structure(state);
            }
            Self::IndexSet {
                name_range: _,
                generic_parameters,
                params,
                value,
                return_annotation,
                where_clause,
            } => {
                5u16.hash_structure(state);
                generic_parameters.hash_structure(state);
                params.hash_structure(state);
                value.hash_structure(state);
                return_annotation.hash_structure(state);
                where_clause.hash_structure(state);
            }
        }
    }
}
structure!(DataComponentSyntax { local_name, external_label, annotation, attributes ; name_range, range });
#[allow(deprecated)]
impl StructuralHash for BuiltinAttr {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "BuiltinAttr".hash_structure(state);
        match self {
            Self::Get => {
                3u16.hash_structure(state);
            }
            Self::Set => {
                4u16.hash_structure(state);
            }
            Self::Data => {
                5u16.hash_structure(state);
            }
            Self::Invariant => {
                7u16.hash_structure(state);
            }
            Self::Requires => {
                8u16.hash_structure(state);
            }
            Self::Ensures => {
                9u16.hash_structure(state);
            }
            Self::On => {
                10u16.hash_structure(state);
            }
            Self::Ignore => {
                11u16.hash_structure(state);
            }
            Self::Total => {
                12u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for AttrKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "AttrKind".hash_structure(state);
        match self {
            Self::Builtin(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::User(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::UserMember { name, root, members, call } => {
                2u16.hash_structure(state);
                name.hash_structure(state);
                root.hash_structure(state);
                members.hash_structure(state);
                call.hash_structure(state);
            }
        }
    }
}

structure!(Attribute { kind, name, arguments, argument_list_range ; args, range });
structure!(StaticSymbolRef { root, members ; root_range, range });
structure!(TypeAnnotation { expr ; range });
#[allow(deprecated)]
impl StructuralHash for TypeAnnotationExpr {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TypeAnnotationExpr".hash_structure(state);
        match self {
            Self::Reference(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Application { origin, arguments, range: _ } => {
                1u16.hash_structure(state);
                origin.hash_structure(state);
                arguments.hash_structure(state);
            }
            Self::ExactEnumCase {
                enum_target,
                variant_name,
                variant_name_range: _,
                generic_arguments,
                payload_shape,
                range: _,
            } => {
                2u16.hash_structure(state);
                enum_target.hash_structure(state);
                variant_name.hash_structure(state);
                generic_arguments.hash_structure(state);
                payload_shape.hash_structure(state);
            }
            Self::Union { members, range: _ } => {
                3u16.hash_structure(state);
                members.hash_structure(state);
            }
            Self::Tuple { elements, range: _ } => {
                4u16.hash_structure(state);
                elements.hash_structure(state);
            }
            Self::Callable { parameters, result, range: _ } => {
                5u16.hash_structure(state);
                parameters.hash_structure(state);
                result.hash_structure(state);
            }
            Self::Unit { range: _ } => {
                6u16.hash_structure(state);
            }
            Self::Existential { trait_ref, range: _ } => {
                16u16.hash_structure(state);
                trait_ref.hash_structure(state);
            }
            Self::SelfType { range: _ } => {
                9u16.hash_structure(state);
            }
            Self::AssociatedTypeProjection {
                subject,
                name,
                name_range: _,
                range: _,
            } => {
                10u16.hash_structure(state);
                subject.hash_structure(state);
                name.hash_structure(state);
            }
            Self::QualifiedAssociatedTypeProjection {
                subject,
                trait_ref,
                name,
                name_range: _,
                range: _,
            } => {
                11u16.hash_structure(state);
                subject.hash_structure(state);
                trait_ref.hash_structure(state);
                name.hash_structure(state);
            }
            Self::Record { fields, tail, range: _ } => {
                12u16.hash_structure(state);
                fields.hash_structure(state);
                tail.hash_structure(state);
            }
            Self::Protocol {
                super_protocols,
                members,
                tail,
                range: _,
            } => {
                17u16.hash_structure(state);
                super_protocols.hash_structure(state);
                members.hash_structure(state);
                tail.hash_structure(state);
            }
            Self::TypeLambda { parameters, body, range: _ } => {
                13u16.hash_structure(state);
                parameters.hash_structure(state);
                body.hash_structure(state);
            }
            Self::TypeMemberProjection {
                subject,
                selector,
                arguments,
                range: _,
            } => {
                14u16.hash_structure(state);
                subject.hash_structure(state);
                selector.hash_structure(state);
                arguments.hash_structure(state);
            }
            Self::Invalid { message, range: _ } => {
                15u16.hash_structure(state);
                message.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for TypeMemberSelectorSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TypeMemberSelectorSyntax".hash_structure(state);
        match self {
            Self::Named { name, range: _ } => {
                0u16.hash_structure(state);
                name.hash_structure(state);
            }
            Self::Subscript { range: _ } => {
                1u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for TypeMemberArgumentSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TypeMemberArgumentSyntax".hash_structure(state);
        match self {
            Self::TypeForm(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::IntLiteral { value, range: _ } => {
                1u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Name { name, range: _ } => {
                2u16.hash_structure(state);
                name.hash_structure(state);
            }
            Self::Selector { selector, range: _ } => {
                3u16.hash_structure(state);
                selector.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for TypeMemberParameterDomainSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TypeMemberParameterDomainSyntax".hash_structure(state);
        match self {
            Self::Kind(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::ConstType(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(TypeMemberParameterSyntax { name, domain ; name_range, range });
#[allow(deprecated)]
impl StructuralHash for TypeMemberResultSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TypeMemberResultSyntax".hash_structure(state);
        match self {
            Self::Kind(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Type(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(TypeMemberDef { selector, parameters, result, where_clause, implementation, attributes ; implementation_range, range });
structure!(ExactCasePayloadSyntax { parameters ; range });
structure!(ExactCaseParameterSyntax { label ; label_range, range });
structure!(TypeTupleElement { label, ty ; range });
structure!(TypePackRemainderSyntax { mode, remainder ; range });
#[allow(deprecated)]
impl StructuralHash for GenericArgumentSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "GenericArgumentSyntax".hash_structure(state);
        match self {
            Self::Single(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expansion(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Remainder(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Value(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::InferenceHole { range: _ } => {
                4u16.hash_structure(state);
            }
            Self::Labeled { label, label_range: _, ty } => {
                5u16.hash_structure(state);
                label.hash_structure(state);
                ty.hash_structure(state);
            }
        }
    }
}

structure!(TypePackExpansionSyntax { mode, operand ; operator_range, range });
#[allow(deprecated)]
impl StructuralHash for TypeTupleItem {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TypeTupleItem".hash_structure(state);
        match self {
            Self::Element(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expansion(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Remainder(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(TypeCallableParameter { label, ty, optional, rest ; range });
#[allow(deprecated)]
impl StructuralHash for TypeCallableItem {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TypeCallableItem".hash_structure(state);
        match self {
            Self::Parameter(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expansion(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Remainder(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for VarianceSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "VarianceSyntax".hash_structure(state);
        match self {
            Self::Invariant => {
                0u16.hash_structure(state);
            }
            Self::Covariant => {
                1u16.hash_structure(state);
            }
            Self::Contravariant => {
                2u16.hash_structure(state);
            }
        }
    }
}

impl StructuralHash for ClassifierParameterSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ClassifierParameterSyntax".hash_structure(state);
        self.mode.hash_structure(state);
        self.classifier.hash_structure(state);
    }
}

impl StructuralHash for ClassifierSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ClassifierSyntax".hash_structure(state);
        match self {
            Self::Arrow { parameters, result, range: _ } => {
                0u16.hash_structure(state);
                parameters.hash_structure(state);
                result.hash_structure(state);
            }
            Self::Grouped { inner, range: _ } => {
                1u16.hash_structure(state);
                inner.hash_structure(state);
            }
            Self::Form(form) => {
                2u16.hash_structure(state);
                form.hash_structure(state);
            }
            Self::Invalid { message, range: _ } => {
                3u16.hash_structure(state);
                message.hash_structure(state);
            }
        }
    }
}

impl StructuralHash for GenericParameterSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        let Self {
            mode,
            mode_range: _,
            variance,
            name,
            name_range: _,
            kind,
            bounds,
            range: _,
        } = self;
        "GenericParameterSyntax".hash_structure(state);
        mode.hash_structure(state);
        variance.hash_structure(state);
        name.hash_structure(state);
        kind.hash_structure(state);
        // Preserve pre-shorthand fingerprints for the overwhelmingly common
        // unbounded binder while making inline bounds semantically visible.
        if !bounds.is_empty() {
            "inline-bounds".hash_structure(state);
            bounds.hash_structure(state);
        }
    }
}
#[allow(deprecated)]
impl StructuralHash for GenericParameterBoundSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "GenericParameterBoundSyntax".hash_structure(state);
        match self {
            Self::Subtype { upper, range: _ } => {
                0u16.hash_structure(state);
                upper.hash_structure(state);
            }
            Self::Conforms { bounds, range: _ } => {
                1u16.hash_structure(state);
                bounds.hash_structure(state);
            }
        }
    }
}
structure!(TraitRequirementSyntax { trait_type, associated_specializations ; range });
structure!(AssociatedSpecializationSyntax { name, value ; name_range, range });
#[allow(deprecated)]
impl StructuralHash for GenericConstraintSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "GenericConstraintSyntax".hash_structure(state);
        match self {
            Self::Subtype { lower, upper, range: _ } => {
                0u16.hash_structure(state);
                lower.hash_structure(state);
                upper.hash_structure(state);
            }
            Self::Equivalent { left, right, range: _ } => {
                1u16.hash_structure(state);
                left.hash_structure(state);
                right.hash_structure(state);
            }
            Self::Conforms { subject, bounds, range: _ } => {
                2u16.hash_structure(state);
                subject.hash_structure(state);
                bounds.hash_structure(state);
            }
            Self::KindFact {
                subject,
                subject_range: _,
                kind,
                range: _,
            } => {
                3u16.hash_structure(state);
                subject.hash_structure(state);
                kind.hash_structure(state);
            }
            Self::Invalid { message, range: _ } => {
                4u16.hash_structure(state);
                message.hash_structure(state);
            }
        }
    }
}

structure!(WhereClauseSyntax { constraints ; range });
#[allow(deprecated)]
impl StructuralHash for RecordKeySyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RecordKeySyntax".hash_structure(state);
        match self {
            Self::Symbol { name, range: _ } => {
                0u16.hash_structure(state);
                name.hash_structure(state);
            }
            Self::Computed { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

structure!(RecordTypeField { key, ty, optional ; range });
structure!(RecordRowTail { name ; range });
#[allow(deprecated)]
impl StructuralHash for AnonymousRemainderSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "AnonymousRemainderSyntax".hash_structure(state);
        match self {
            Self::Unconstrained(_) => {
                0u16.hash_structure(state);
            }
            Self::Typed { constraint, range: _ } => {
                1u16.hash_structure(state);
                constraint.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for AnonymousRecordRemainderSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "AnonymousRecordRemainderSyntax".hash_structure(state);
        match self {
            Self::Unconstrained(_) => {
                0u16.hash_structure(state);
            }
            Self::TypedValue { value_type, range: _ } => {
                1u16.hash_structure(state);
                value_type.hash_structure(state);
            }
            Self::TypedKey { key_type, range: _ } => {
                2u16.hash_structure(state);
                key_type.hash_structure(state);
            }
            Self::Typed {
                key_type,
                value_type,
                range: _,
            } => {
                3u16.hash_structure(state);
                key_type.hash_structure(state);
                value_type.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for RecordRowTailSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RecordRowTailSyntax".hash_structure(state);
        match self {
            Self::Captured(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Anonymous(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(TupleRemainderSyntax { mode, remainder ; range });
#[allow(deprecated)]
impl StructuralHash for RemainderLaneMode {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RemainderLaneMode".hash_structure(state);
        match self {
            Self::Positional => {
                0u16.hash_structure(state);
            }
            Self::Labeled => {
                1u16.hash_structure(state);
            }
            Self::Complete => {
                2u16.hash_structure(state);
            }
        }
    }
}

structure!(TypeLambdaParameter { name, kind ; name_range, range });
impl StructuralHash for StaticParameterSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        let Self {
            mode,
            mode_range: _,
            variance,
            name,
            name_range: _,
            domain,
            bounds,
            range: _,
        } = self;
        "StaticParameterSyntax".hash_structure(state);
        mode.hash_structure(state);
        variance.hash_structure(state);
        name.hash_structure(state);
        domain.hash_structure(state);
        if !bounds.is_empty() {
            "inline-bounds".hash_structure(state);
            bounds.hash_structure(state);
        }
    }
}
#[allow(deprecated)]
impl StructuralHash for StaticDefinitionBody {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "StaticDefinitionBody".hash_structure(state);
        match self {
            Self::Expression(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Block(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Intrinsic { .. } => {
                2u16.hash_structure(state);
            }
        }
    }
}

structure!(TypeDefinitionDef { name, export_range, parameters, result_domain, where_clause, body, implementation ; name_range, implementation_range, range });
#[allow(deprecated)]
impl StructuralHash for ClassMember {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ClassMember".hash_structure(state);
        match self {
            Self::Method(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Getter(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Setter(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Delegation(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Field(value0) => {
                4u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Index(value0) => {
                5u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::TypeMember(value0) => {
                6u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Initializer(value0) => {
                7u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::StoredProperty(value0) => {
                8u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for MemberSideSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "MemberSideSyntax".hash_structure(state);
        match self {
            Self::Instance => 0u16.hash_structure(state),
            Self::Class => 1u16.hash_structure(state),
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for IndexAccessor {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "IndexAccessor".hash_structure(state);
        match self {
            Self::Get => {
                0u16.hash_structure(state);
            }
            Self::Set { value } => {
                1u16.hash_structure(state);
                value.hash_structure(state);
            }
        }
    }
}

structure!(IndexMethodDef { params, generic_parameters, accessor, side, visibility, implementation, is_primitive, is_final, is_intrinsic, return_annotation, where_clause, body, is_const, attributes ; visibility_range, implementation_range, const_range, final_range, intrinsic_range, range, name_range });
structure!(FieldDef { name, mutable, side, visibility, implementation, annotation, default, attributes ; name_range, class_side_range, visibility_range, implementation_range, range });
structure!(InitializerDef { factory, generic_parameters, params, where_clause, visibility, implementation, body, attributes ; init_range, visibility_range, implementation_range, range });
structure!(StoredPropertyDef { side, name, writable, annotation, default, backing, visibility, implementation, attributes ; class_side_range, name_range, visibility_range, implementation_range, range });
structure!(DerivationSyntax { target ; range });

#[allow(deprecated)]
impl StructuralHash for InitializerFactorySyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "InitializerFactorySyntax".hash_structure(state);
        match self {
            Self::Primary { self_range: _ } => 0u16.hash_structure(state),
            Self::Named {
                name,
                name_range: _,
                self_range: _,
            } => {
                1u16.hash_structure(state);
                name.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for PropertyBackingSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "PropertyBackingSyntax".hash_structure(state);
        match self {
            Self::Implicit => 0u16.hash_structure(state),
            Self::Existing { field, require_mutable, .. } => {
                1u16.hash_structure(state);
                field.hash_structure(state);
                require_mutable.hash_structure(state);
            }
            Self::Fused { field, mutable, .. } => {
                2u16.hash_structure(state);
                field.hash_structure(state);
                mutable.hash_structure(state);
            }
        }
    }
}
#[allow(deprecated)]
impl StructuralHash for ParameterAnnotationSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ParameterAnnotationSyntax".hash_structure(state);
        match self {
            Self::Type(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::RestLane(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(ParameterDef { attributes, name, label, rest_mode, annotation ; name_range, label_range, range });
#[allow(deprecated)]
impl StructuralHash for ExpansionMode {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ExpansionMode".hash_structure(state);
        match self {
            Self::Positional => {
                0u16.hash_structure(state);
            }
            Self::Labeled => {
                1u16.hash_structure(state);
            }
            Self::Complete => {
                2u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for RestMode {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RestMode".hash_structure(state);
        match self {
            Self::None => {
                0u16.hash_structure(state);
            }
            Self::Positional => {
                1u16.hash_structure(state);
            }
            Self::Labeled => {
                2u16.hash_structure(state);
            }
            Self::Complete => {
                3u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for MemberBody {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "MemberBody".hash_structure(state);
        match self {
            Self::Declaration => {
                0u16.hash_structure(state);
            }
            Self::Block(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expression(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(MethodDef { name, generic_parameters, params, visibility, implementation, is_primitive, is_final, is_intrinsic, return_annotation, where_clause, body, side, is_const, attributes ; visibility_range, implementation_range, const_range, final_range, intrinsic_range, class_side_range, range, name_range });
structure!(FunctionDef { behavior, export_range ; fn_range });
structure!(GetterDef { name, generic_parameters, visibility, implementation, is_primitive, is_final, is_intrinsic, return_annotation, where_clause, body, side, is_const, attributes ; visibility_range, implementation_range, const_range, final_range, intrinsic_range, class_side_range, range, name_range });
structure!(SetterDef { name, generic_parameters, param, visibility, implementation, is_primitive, is_final, is_intrinsic, return_annotation, where_clause, body, side, is_const, attributes ; visibility_range, implementation_range, const_range, final_range, intrinsic_range, class_side_range, range, name_range });
#[allow(deprecated)]
impl StructuralHash for BindingPhase {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "BindingPhase".hash_structure(state);
        match self {
            Self::Runtime => {
                0u16.hash_structure(state);
            }
            Self::Static => {
                1u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for RuntimeMutability {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RuntimeMutability".hash_structure(state);
        match self {
            Self::Immutable => {
                0u16.hash_structure(state);
            }
            Self::Mutable => {
                1u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for BindingKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "BindingKind".hash_structure(state);
        match self {
            Self::Let => {
                0u16.hash_structure(state);
            }
            Self::LetMut => {
                1u16.hash_structure(state);
            }
            Self::Const => {
                2u16.hash_structure(state);
            }
        }
    }
}

structure!(LetBinding { kind, pattern, annotation, value, export_range ; range });
#[allow(deprecated)]
impl StructuralHash for Pattern {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "Pattern".hash_structure(state);
        match self {
            Self::Wildcard { range: _ } => {
                0u16.hash_structure(state);
            }
            Self::Char { value, range: _ } => {
                1u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Name { name, range: _ } => {
                2u16.hash_structure(state);
                name.hash_structure(state);
            }
            Self::TypeTest {
                inner,
                implicit_wildcard,
                target,
                ..
            } => {
                10u16.hash_structure(state);
                inner.hash_structure(state);
                implicit_wildcard.hash_structure(state);
                target.hash_structure(state);
            }
            Self::Tuple {
                positionals,
                positional_rest,
                labeled,
                labeled_rest,
                complete_rest,
                range: _,
            } => {
                3u16.hash_structure(state);
                positionals.hash_structure(state);
                positional_rest.hash_structure(state);
                labeled.hash_structure(state);
                labeled_rest.hash_structure(state);
                complete_rest.hash_structure(state);
            }
            Self::List { elements, rest, range: _ } => {
                4u16.hash_structure(state);
                elements.hash_structure(state);
                rest.hash_structure(state);
            }
            Self::Variant(value0) => {
                5u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::QualifiedProduct { target, shape, .. } => {
                9u16.hash_structure(state);
                target.hash_structure(state);
                shape.hash_structure(state);
            }
            Self::Or { alternatives, range: _ } => {
                6u16.hash_structure(state);
                alternatives.hash_structure(state);
            }
            Self::Record { entries, rest, range: _ } => {
                7u16.hash_structure(state);
                entries.hash_structure(state);
                rest.hash_structure(state);
            }
            Self::Map { entries, rest_range, range: _ } => {
                8u16.hash_structure(state);
                entries.hash_structure(state);
                rest_range.is_some().hash_structure(state);
            }
            Self::Bool { value, range: _ } => {
                11u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Int {
                digits,
                radix,
                negative,
                range: _,
            } => {
                12u16.hash_structure(state);
                digits.hash_structure(state);
                radix.hash_structure(state);
                negative.hash_structure(state);
            }
            Self::String { value, range: _ } => {
                13u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Symbol { value, range: _ } => {
                14u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Selector { spec, range: _ } => {
                15u16.hash_structure(state);
                spec.hash_structure(state);
            }
            Self::Range {
                lower,
                upper,
                inclusive,
                op_range: _,
                range: _,
            } => {
                16u16.hash_structure(state);
                lower.hash_structure(state);
                upper.hash_structure(state);
                inclusive.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for PatternRangeEndpoint {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "PatternRangeEndpoint".hash_structure(state);
        match self {
            Self::Int {
                digits,
                radix,
                negative,
                range: _,
            } => {
                0u16.hash_structure(state);
                digits.hash_structure(state);
                radix.hash_structure(state);
                negative.hash_structure(state);
            }
            Self::Char { value, range: _ } => {
                1u16.hash_structure(state);
                value.hash_structure(state);
            }
        }
    }
}

structure!(TupleLabeledPatternEntry { label, pattern, punned ; label_range, range });

#[allow(deprecated)]
impl StructuralHash for TuplePatternRest {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TuplePatternRest".hash_structure(state);
        match self {
            Self::Discard { range: _ } => {
                0u16.hash_structure(state);
            }
            Self::Capture {
                pattern,
                op_range: _,
                range: _,
            } => {
                1u16.hash_structure(state);
                pattern.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for SequencePatternRest {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SequencePatternRest".hash_structure(state);
        match self {
            Self::Discard { range: _ } => {
                0u16.hash_structure(state);
            }
            Self::Capture {
                pattern,
                op_range: _,
                range: _,
            } => {
                1u16.hash_structure(state);
                pattern.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for RecordPatternRest {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RecordPatternRest".hash_structure(state);
        match self {
            Self::Discard { range: _ } => {
                0u16.hash_structure(state);
            }
            Self::Capture {
                pattern,
                op_range: _,
                range: _,
            } => {
                1u16.hash_structure(state);
                pattern.hash_structure(state);
            }
        }
    }
}

structure!(VariantPattern { owner, base, mode ; base_range, range });
#[allow(deprecated)]
impl StructuralHash for VariantPatternMode {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "VariantPatternMode".hash_structure(state);
        match self {
            Self::Singleton => {
                0u16.hash_structure(state);
            }
            Self::ExactCall { arguments } => {
                1u16.hash_structure(state);
                arguments.hash_structure(state);
            }
            Self::CallablePattern { prefix, gap_range: _, suffix } => {
                2u16.hash_structure(state);
                prefix.hash_structure(state);
                suffix.hash_structure(state);
            }
            Self::WholeFamily { star_range: _ } => {
                3u16.hash_structure(state);
            }
        }
    }
}

structure!(VariantPatternArgument { label, pattern, punned ; label_range, range });
structure!(RecordPatternEntry { key, pattern, shorthand ; range });
structure!(MapPatternEntry { key, pattern ; range });
#[allow(deprecated)]
impl StructuralHash for MapPatternKey {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "MapPatternKey".hash_structure(state);
        match self {
            Self::Symbol(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::String(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Int { digits, radix, negative } => {
                2u16.hash_structure(state);
                digits.hash_structure(state);
                radix.hash_structure(state);
                negative.hash_structure(state);
            }
            Self::Bool(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(ReturnStatement { value ; range });
structure!(ForStatement { lanes, body ; range });
structure!(ForLane { pattern, index, iter ; range });
structure!(ForIndexBinding { name ; range });
#[allow(deprecated)]
impl StructuralHash for FieldKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "FieldKind".hash_structure(state);
        match self {
            Self::Source => {
                0u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for Expr {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "Expr".hash_structure(state);
        match self {
            Self::Char { value, range: _ } => {
                0u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Int { digits, radix, range: _ } => {
                1u16.hash_structure(state);
                digits.hash_structure(state);
                radix.hash_structure(state);
            }
            Self::Float { value, range: _ } => {
                2u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Imaginary { coefficient, axis, range: _ } => {
                3u16.hash_structure(state);
                coefficient.hash_structure(state);
                axis.hash_structure(state);
            }
            Self::String { value, range: _ } => {
                4u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Boolean { value, range: _ } => {
                5u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Var { value, range: _ } => {
                6u16.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Field { value, kind, range: _ } => {
                7u16.hash_structure(state);
                value.hash_structure(state);
                kind.hash_structure(state);
            }
            Self::SelfVar { range: _ } => {
                8u16.hash_structure(state);
            }
            Self::SelfClass { range: _ } => {
                43u16.hash_structure(state);
            }
            Self::SuperVar { range: _ } => {
                9u16.hash_structure(state);
            }
            Self::Assignment(value0) => {
                10u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Range(value0) => {
                11u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Unary(value0) => {
                12u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Binary(value0) => {
                13u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::ComparisonChain(value0) => {
                14u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::IfLet(value0) => {
                15u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::WhileLet(value0) => {
                16u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::If(value0) => {
                17u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::While(value0) => {
                18u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Ellipsis { range: _ } => {
                19u16.hash_structure(state);
            }
            Self::UnqualifiedCall(value0) => {
                20u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::MethodCall(value0) => {
                21u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::GetProperty(value0) => {
                22u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::SetProperty(value0) => {
                23u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Index(value0) => {
                24u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::SetIndex(value0) => {
                25u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Block(value0) => {
                26u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::AssociatedLookup(value0) => {
                27u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::AssociatedInvoke(value0) => {
                28u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::CallableReference(value0) => {
                29u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Symbol(value0) => {
                30u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::TupleLiteral(value0) => {
                31u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::RecordLiteral(value0) => {
                32u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::RecordConstruction(value0) => {
                33u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::MapLiteral(value0) => {
                34u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::SetLiteral(value0) => {
                35u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::BracketLiteral(value0) => {
                36u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Membership(value0) => {
                37u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::IsMembership(value0) => {
                38u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::TypeForm(value0) => {
                39u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Match(value0) => {
                40u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::TypeTest(value0) => {
                41u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::MatchTest(value0) => {
                45u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::CatchAllTarget { .. } => {
                53u16.hash_structure(state);
            }
            Self::CurrentModule { range: _ } => {
                42u16.hash_structure(state);
            }
            Self::LexicalBlock(value0) => {
                43u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Let(value0) => {
                44u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(LetExpr { pattern, annotation, initializer, body ; range });
structure!(MatchExpr { value, arms ; range });
structure!(MatchArm { pattern, guard, branch ; arrow_range, range });
structure!(MatchGuard { condition ; if_range, range });
structure!(MatchTestExpr { subject, negated, pattern ; op_range, range });
#[allow(deprecated)]
impl StructuralHash for MatchArmBody {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "MatchArmBody".hash_structure(state);
        match self {
            Self::Expression(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Block(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(LexicalBlock { body ; range });
structure!(IfExpr { condition, then_branch, else_branch ; range });
structure!(WhileExpr { condition, body ; range });

structure!(RangeExpr { lower, upper, upper_inclusive ; range });
structure!(BinaryExpr { op, left, right ; op_range, range });
structure!(ComparisonChainExpr { operands, operators ; range });
#[allow(deprecated)]
impl StructuralHash for RelationOp {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RelationOp".hash_structure(state);
        match self {
            Self::Binary(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Understands => {
                2u16.hash_structure(state);
            }
        }
    }
}

structure!(IfLetExpr { pattern, annotation, value, then_branch, else_branch ; range });
structure!(WhileLetExpr { pattern, annotation, value, body ; range });
structure!(SetPropertyExpr { object, property, value ; property_range, range });
structure!(IndexExpr { object, args ; selector_range, range });
structure!(SetIndexExpr { object, args, value ; selector_range, range });
structure!(AssignmentExpr { name, value ; range });
structure!(CallExpr { callee, args ; range });
structure!(UnqualifiedCallExpr { name, args, type_arguments ; name_range, range });
#[allow(deprecated)]
impl StructuralHash for PackItem {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "PackItem".hash_structure(state);
        match self {
            Self::Positional { expr, range: _ } => {
                0u16.hash_structure(state);
                expr.hash_structure(state);
            }
            Self::Labeled { label, value, range: _ } => {
                1u16.hash_structure(state);
                label.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Expand { mode, expr, range: _ } => {
                2u16.hash_structure(state);
                mode.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for PackLabel {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "PackLabel".hash_structure(state);
        match self {
            Self::Static { text, range: _ } => {
                0u16.hash_structure(state);
                text.hash_structure(state);
            }
            Self::Computed { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for InvocationAuthority {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "InvocationAuthority".hash_structure(state);
        match self {
            Self::Ordinary => {
                0u16.hash_structure(state);
            }
            Self::CompilerInternal => {
                1u16.hash_structure(state);
            }
        }
    }
}

structure!(MethodCallExpr { object, method, args, type_arguments, invocation_authority ; method_range, range });
impl StructuralHash for PropertyKey {
    fn hash_structure(&self, state: &mut impl Hasher) {
        match self {
            Self::Named(name) => name.hash_structure(state),
            Self::Ordinal(digits) => {
                "TupleOrdinal".hash_structure(state);
                digits.hash_structure(state);
            }
        }
    }
}

structure!(GetPropertyExpr { object, property, interpolation_site, format_spec ; property_range, range });
impl StructuralHash for InterpolationSiteId {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "InterpolationSiteId".hash_structure(state);
        self.get().hash_structure(state);
    }
}
structure!(AssociatedLookupExpr { receiver, member ; first_separator_range, range });
#[allow(deprecated)]
impl StructuralHash for AssociatedMemberSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "AssociatedMemberSyntax".hash_structure(state);
        match self {
            Self::Named(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Operator(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Subscript(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(AssociatedNamedMemberSyntax { base, mode ; base_range, range });
#[allow(deprecated)]
impl StructuralHash for AssociatedNamedMode {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "AssociatedNamedMode".hash_structure(state);
        match self {
            Self::Getter => {
                0u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for CallableReferenceTarget {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "CallableReferenceTarget".hash_structure(state);
        match self {
            Self::Bound {
                receiver,
                member,
                separator_range: _,
            } => {
                0u16.hash_structure(state);
                receiver.hash_structure(state);
                member.hash_structure(state);
            }
            Self::Unbound {
                receiver,
                member,
                separator_range: _,
            } => {
                3u16.hash_structure(state);
                receiver.hash_structure(state);
                member.hash_structure(state);
            }
            Self::Associated {
                receiver,
                separator_range: _,
                member,
            } => {
                1u16.hash_structure(state);
                receiver.hash_structure(state);
                member.hash_structure(state);
            }
            Self::PrimaryDataConstructor {
                receiver,
                slots,
                selector_range: _,
            } => {
                2u16.hash_structure(state);
                receiver.hash_structure(state);
                slots.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for CallableReferenceMemberSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "CallableReferenceMemberSyntax".hash_structure(state);
        match self {
            Self::Named { name, name_range: _, selector } => {
                0u16.hash_structure(state);
                name.hash_structure(state);
                selector.hash_structure(state);
            }
            Self::Operator(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Subscript(value0) => {
                2u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(CallableReferenceExpr { target ; ampersand_range, range });
structure!(AssociatedInvokeExpr { receiver, base, args ; first_separator_range, base_range, range });
#[allow(deprecated)]
impl StructuralHash for SelectorSpecSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorSpecSyntax".hash_structure(state);
        match self {
            Self::Exact(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Pattern(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(ExactSelectorSyntax { base, kind, slots, is_subscript ; base_range, range });
#[allow(deprecated)]
impl StructuralHash for SelectorPatternBaseSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorPatternBaseSyntax".hash_structure(state);
        match self {
            Self::Named(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Subscript => {
                1u16.hash_structure(state);
            }
            Self::Wildcard => {
                2u16.hash_structure(state);
            }
        }
    }
}
#[allow(deprecated)]
impl StructuralHash for SelectorPatternSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorPatternSyntax".hash_structure(state);
        self.base.hash_structure(state);
        self.kind.hash_structure(state);
        self.prefix.hash_structure(state);
        self.suffix.hash_structure(state);
        self.gap_range.is_some().hash_structure(state);
    }
}
structure!(SelectorSlotSyntax { slot ; range });
#[allow(deprecated)]
impl StructuralHash for NormalizedSelectorSpec {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "NormalizedSelectorSpec".hash_structure(state);
        match self {
            Self::Exact(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Pattern(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(SymbolExpr { kind ; range });
#[allow(deprecated)]
impl StructuralHash for SymbolLiteralKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SymbolLiteralKind".hash_structure(state);
        match self {
            Self::Name(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Selector { name, labels } => {
                1u16.hash_structure(state);
                name.hash_structure(state);
                labels.hash_structure(state);
            }
            Self::Subscript { labels, setter } => {
                2u16.hash_structure(state);
                labels.hash_structure(state);
                setter.hash_structure(state);
            }
            Self::Pattern(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for ProductLabel {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ProductLabel".hash_structure(state);
        match self {
            Self::Static { symbol, syntax, range: _ } => {
                0u16.hash_structure(state);
                symbol.hash_structure(state);
                syntax.hash_structure(state);
            }
            Self::Computed { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for ProductLabelSyntax {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ProductLabelSyntax".hash_structure(state);
        match self {
            Self::Bare => {
                0u16.hash_structure(state);
            }
            Self::ExplicitSymbol => {
                1u16.hash_structure(state);
            }
            Self::Inferred => {
                2u16.hash_structure(state);
            }
        }
    }
}

structure!(TupleLiteralExpr { entries ; range });
#[allow(deprecated)]
impl StructuralHash for TupleLiteralEntry {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "TupleLiteralEntry".hash_structure(state);
        match self {
            Self::Positional { expr, range: _ } => {
                0u16.hash_structure(state);
                expr.hash_structure(state);
            }
            Self::Labeled { label, value, range: _ } => {
                1u16.hash_structure(state);
                label.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Expand { mode, expr, range: _ } => {
                2u16.hash_structure(state);
                mode.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

structure!(RecordLiteralExpr { entries ; range });
#[allow(deprecated)]
impl StructuralHash for RecordLiteralEntry {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "RecordLiteralEntry".hash_structure(state);
        match self {
            Self::Field(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Expansion { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

structure!(RecordLiteralField { label, value ; range });
structure!(RecordConstructionExpr { target, generic_arguments, entries ; range });
structure!(RecordConstructionEntry { label, value ; label_range, range });
structure!(MapLiteralExpr { head, type_arguments, entries ; range });
#[allow(deprecated)]
impl StructuralHash for MapLiteralEntry {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "MapLiteralEntry".hash_structure(state);
        match self {
            Self::Association { key, value, range: _ } => {
                0u16.hash_structure(state);
                key.hash_structure(state);
                value.hash_structure(state);
            }
            Self::Expansion { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for MapLiteralKey {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "MapLiteralKey".hash_structure(state);
        match self {
            Self::BareSymbol { name, range: _ } => {
                0u16.hash_structure(state);
                name.hash_structure(state);
            }
            Self::Computed { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

structure!(SetLiteralExpr { entries ; range });
#[allow(deprecated)]
impl StructuralHash for SetLiteralEntry {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SetLiteralEntry".hash_structure(state);
        match self {
            Self::Element { expr, range: _ } => {
                0u16.hash_structure(state);
                expr.hash_structure(state);
            }
            Self::Expansion { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

structure!(BracketLiteralHeadSyntax { arguments ; range });
structure!(BracketLiteralExpr { head, elements ; range });
#[allow(deprecated)]
impl StructuralHash for BracketLiteralElement {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "BracketLiteralElement".hash_structure(state);
        match self {
            Self::Element { expr, range: _ } => {
                0u16.hash_structure(state);
                expr.hash_structure(state);
            }
            Self::Expansion { expr, range: _ } => {
                1u16.hash_structure(state);
                expr.hash_structure(state);
            }
        }
    }
}

structure!(UnaryExpr { op, expr ; op_range, range });
#[allow(deprecated)]
impl StructuralHash for BinaryOp {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "BinaryOp".hash_structure(state);
        match self {
            Self::Add => {
                0u16.hash_structure(state);
            }
            Self::Subtract => {
                1u16.hash_structure(state);
            }
            Self::Multiply => {
                2u16.hash_structure(state);
            }
            Self::Divide => {
                3u16.hash_structure(state);
            }
            Self::IntegerDivide => {
                4u16.hash_structure(state);
            }
            Self::Power => {
                5u16.hash_structure(state);
            }
            Self::Modulo => {
                6u16.hash_structure(state);
            }
            Self::ShiftLeft => {
                7u16.hash_structure(state);
            }
            Self::ShiftRight => {
                8u16.hash_structure(state);
            }
            Self::BitAnd => {
                9u16.hash_structure(state);
            }
            Self::BitXor => {
                10u16.hash_structure(state);
            }
            Self::BitOr => {
                11u16.hash_structure(state);
            }
            Self::Equal => {
                12u16.hash_structure(state);
            }
            Self::Same => {
                13u16.hash_structure(state);
            }
            Self::NotEqual => {
                14u16.hash_structure(state);
            }
            Self::LessThan => {
                15u16.hash_structure(state);
            }
            Self::LessThanOrEqual => {
                16u16.hash_structure(state);
            }
            Self::GreaterThan => {
                17u16.hash_structure(state);
            }
            Self::GreaterThanOrEqual => {
                18u16.hash_structure(state);
            }
            Self::Compare => {
                19u16.hash_structure(state);
            }
            Self::And => {
                20u16.hash_structure(state);
            }
            Self::Or => {
                21u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for UnaryOp {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "UnaryOp".hash_structure(state);
        match self {
            Self::Plus => {
                0u16.hash_structure(state);
            }
            Self::Minus => {
                1u16.hash_structure(state);
            }
            Self::Not => {
                2u16.hash_structure(state);
            }
            Self::BitNot => {
                3u16.hash_structure(state);
            }
        }
    }
}

structure!(ClosureParameter { name, annotation ; range });
structure!(ClosureParameters { fixed, positional_rest ;  });
structure!(BlockExpr { params, body, expr_body, is_try_clause ; range });
structure!(MembershipExpr { left, right, negated ; op_range, range });
structure!(IsMembershipExpr { left, candidates, strict, negated ; op_range, range });
structure!(TypeTestExpr { subject, target, negated ; op_range, range });
#[allow(deprecated)]
impl StructuralHash for ImaginaryAxis {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ImaginaryAxis".hash_structure(state);
        match self {
            Self::I => {
                0u16.hash_structure(state);
            }
            Self::J => {
                1u16.hash_structure(state);
            }
            Self::K => {
                2u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for ImaginaryCoefficient {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ImaginaryCoefficient".hash_structure(state);
        match self {
            Self::Int { digits, radix } => {
                0u16.hash_structure(state);
                digits.hash_structure(state);
                radix.hash_structure(state);
            }
            Self::Float(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for Visibility {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "Visibility".hash_structure(state);
        match self {
            Self::Public => {
                0u16.hash_structure(state);
            }
            Self::Private => {
                1u16.hash_structure(state);
            }
            Self::Protected => {
                2u16.hash_structure(state);
            }
            Self::Module => {
                3u16.hash_structure(state);
            }
            Self::Package => {
                4u16.hash_structure(state);
            }
            Self::Internal => {
                5u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for ImplementationKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "ImplementationKind".hash_structure(state);
        match self {
            Self::Telos => {
                0u16.hash_structure(state);
            }
            Self::Native => {
                1u16.hash_structure(state);
            }
            Self::Foreign => {
                2u16.hash_structure(state);
            }
            Self::Intrinsic => {
                3u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for SelectorKind {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorKind".hash_structure(state);
        match self {
            Self::Getter => {
                0u16.hash_structure(state);
            }
            Self::Setter => {
                1u16.hash_structure(state);
            }
            Self::Method => {
                2u16.hash_structure(state);
            }
            Self::SubscriptGet => {
                3u16.hash_structure(state);
            }
            Self::SubscriptSet => {
                4u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for SelectorBase {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorBase".hash_structure(state);
        match self {
            Self::Named(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Subscript => {
                1u16.hash_structure(state);
            }
        }
    }
}

#[allow(deprecated)]
impl StructuralHash for SelectorSlot {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorSlot".hash_structure(state);
        match self {
            Self::Positional => {
                0u16.hash_structure(state);
            }
            Self::Label(value0) => {
                1u16.hash_structure(state);
                value0.hash_structure(state);
            }
        }
    }
}

structure!(Selector { base, kind, slots ;  });
#[allow(deprecated)]
impl StructuralHash for SelectorBasePattern {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorBasePattern".hash_structure(state);
        match self {
            Self::Named(value0) => {
                0u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Subscript => {
                1u16.hash_structure(state);
            }
            Self::Any => {
                2u16.hash_structure(state);
            }
        }
    }
}
#[allow(deprecated)]
impl StructuralHash for SelectorKindPattern {
    fn hash_structure(&self, state: &mut impl Hasher) {
        "SelectorKindPattern".hash_structure(state);
        match self {
            Self::AnyNamed => {
                0u16.hash_structure(state);
            }
            Self::NamedAccessors => {
                1u16.hash_structure(state);
            }
            Self::AnySubscript => {
                2u16.hash_structure(state);
            }
            Self::Exact(value0) => {
                3u16.hash_structure(state);
                value0.hash_structure(state);
            }
            Self::Any => {
                4u16.hash_structure(state);
            }
        }
    }
}

structure!(SelectorPattern { base, kind, prefix, suffix, has_gap ;  });
/// Hashes the declaration-level syntax of a member, excluding its body.
///
/// Callable members contribute every field except the body statements; only
/// whether a body is present (`MemberBody` variant) is hashed, because a
/// declaration-only member and a defined member publish different
/// signatures. Fields and other bodiless members hash their full structure.
/// Editing a method body therefore leaves this hash unchanged.
/// Hashes the signature structure of a behavior member (method, getter, setter, index).
///
/// Hashing ignores body statements and includes only whether a body is present.
pub fn hash_behavior_signature_structure(behavior: &BehaviorMember, state: &mut impl Hasher) {
    fn body_presence(body: &MemberBody, state: &mut impl Hasher) {
        match body {
            MemberBody::Declaration => 0u16.hash_structure(state),
            MemberBody::Block(_) | MemberBody::Expression(_) => 1u16.hash_structure(state),
        }
    }
    "BehaviorSignature".hash_structure(state);
    match behavior {
        BehaviorMember::Method(MethodDef {
            name,
            generic_parameters,
            params,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            side,
            class_side_range: _,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            range: _,
            name_range: _,
        }) => {
            0u16.hash_structure(state);
            name.hash_structure(state);
            generic_parameters.hash_structure(state);
            params.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            side.hash_structure(state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
        BehaviorMember::Getter(GetterDef {
            name,
            generic_parameters,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            side,
            class_side_range: _,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            range: _,
            name_range: _,
        }) => {
            1u16.hash_structure(state);
            name.hash_structure(state);
            generic_parameters.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            side.hash_structure(state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
        BehaviorMember::Setter(SetterDef {
            name,
            generic_parameters,
            param,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            side,
            class_side_range: _,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            range: _,
            name_range: _,
        }) => {
            2u16.hash_structure(state);
            name.hash_structure(state);
            generic_parameters.hash_structure(state);
            param.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            side.hash_structure(state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
        BehaviorMember::Index(IndexMethodDef {
            params,
            generic_parameters,
            accessor,
            side,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            name_range: _,
            range: _,
        }) => {
            3u16.hash_structure(state);
            params.hash_structure(state);
            generic_parameters.hash_structure(state);
            accessor.hash_structure(state);
            side.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
    }
}

pub fn hash_member_signature_structure(member: &ClassMember, state: &mut impl Hasher) {
    fn body_presence(body: &MemberBody, state: &mut impl Hasher) {
        match body {
            MemberBody::Declaration => 0u16.hash_structure(state),
            MemberBody::Block(_) | MemberBody::Expression(_) => 1u16.hash_structure(state),
        }
    }
    "MemberSignature".hash_structure(state);
    match member {
        ClassMember::Method(MethodDef {
            name,
            generic_parameters,
            params,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            side,
            class_side_range: _,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            range: _,
            name_range: _,
        }) => {
            0u16.hash_structure(state);
            name.hash_structure(state);
            generic_parameters.hash_structure(state);
            params.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            side.hash_structure(state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
        ClassMember::Getter(GetterDef {
            name,
            generic_parameters,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            side,
            class_side_range: _,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            range: _,
            name_range: _,
        }) => {
            1u16.hash_structure(state);
            name.hash_structure(state);
            generic_parameters.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            side.hash_structure(state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
        ClassMember::Setter(SetterDef {
            name,
            generic_parameters,
            param,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            side,
            class_side_range: _,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            range: _,
            name_range: _,
        }) => {
            2u16.hash_structure(state);
            name.hash_structure(state);
            generic_parameters.hash_structure(state);
            param.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            side.hash_structure(state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
        ClassMember::Index(IndexMethodDef {
            params,
            generic_parameters,
            accessor,
            side,
            visibility,
            implementation,
            is_primitive,
            is_final,
            is_intrinsic,
            return_annotation,
            where_clause,
            body,
            is_const,
            attributes,
            visibility_range: _,
            implementation_range: _,
            const_range: _,
            final_range: _,
            intrinsic_range: _,
            range: _,
            name_range: _,
        }) => {
            3u16.hash_structure(state);
            params.hash_structure(state);
            generic_parameters.hash_structure(state);
            accessor.hash_structure(state);
            visibility.hash_structure(state);
            implementation.hash_structure(state);
            is_primitive.hash_structure(state);
            is_final.hash_structure(state);
            is_intrinsic.hash_structure(state);
            return_annotation.hash_structure(state);
            where_clause.hash_structure(state);
            body_presence(body, state);
            side.hash_structure(state);
            is_const.hash_structure(state);
            attributes.hash_structure(state);
        }
        ClassMember::Initializer(initializer) => {
            5u16.hash_structure(state);
            initializer.factory.hash_structure(state);
            initializer.generic_parameters.hash_structure(state);
            initializer.params.hash_structure(state);
            initializer.where_clause.hash_structure(state);
            initializer.visibility.hash_structure(state);
            initializer.implementation.hash_structure(state);
            body_presence(&initializer.body, state);
            initializer.attributes.hash_structure(state);
        }
        ClassMember::StoredProperty(_) => {
            6u16.hash_structure(state);
            member.hash_structure(state);
        }
        ClassMember::Delegation(_) | ClassMember::Field(_) | ClassMember::TypeMember(_) => {
            4u16.hash_structure(state);
            member.hash_structure(state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hasher;
    use telos_type_meta::stable_hash::StableHasher;

    fn fingerprint(value: &(impl StructuralHash + ?Sized)) -> u64 {
        let mut state = StableHasher::new();
        value.hash_structure(&mut state);
        state.finish()
    }

    fn program(source: &str, offset: usize) -> Program {
        crate::parse_source(source, offset).expect("valid structural hash fixture")
    }

    fn reference(name: &str, range: SourceRange) -> TypeAnnotation {
        TypeAnnotation {
            expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
                root: name.into(),
                root_range: range,
                members: Vec::new(),
                range,
            }),
            range,
        }
    }

    #[test]
    fn structural_hash_ignores_trivia_and_registration_offsets() {
        let original = program("let item = 42; item.transform(7)", 0);
        let shifted = program("\n  let item = 42;\n\n item.transform(7)  ", 500);
        assert_eq!(fingerprint(&original), fingerprint(&shifted));
        assert_eq!(fingerprint(original.statements.as_slice()), fingerprint(shifted.statements.as_slice()));
        let left = LexicalBlock {
            body: original.statements,
            range: SourceRange::default(),
        };
        let right = LexicalBlock {
            body: shifted.statements,
            range: SourceRange::new(100, 200),
        };
        assert_eq!(fingerprint(&left), fingerprint(&right));
    }

    #[test]
    fn structural_hash_distinguishes_literals_selectors_and_binders() {
        let baseline = fingerprint(&program("let item = 42; item.transform(7)", 0));
        for source in [
            "let item = 43; item.transform(7)",
            "let item = 42; item.other(7)",
            "let other = 42; item.transform(7)",
            "let item = 42; item.transform(8)",
        ] {
            assert_ne!(baseline, fingerprint(&program(source, 0)), "{source}");
        }
    }

    #[test]
    fn structural_hash_type_and_where_structure_excludes_ranges() {
        let left = reference("T", SourceRange::default());
        let right = reference("T", SourceRange::new(100, 200));
        assert_eq!(fingerprint(&left), fingerprint(&right));
        assert_ne!(fingerprint(&left), fingerprint(&reference("U", SourceRange::default())));
        let clause = |subject, range| WhereClauseSyntax {
            constraints: vec![GenericConstraintSyntax::Equivalent {
                left: reference(subject, range),
                right: reference("Int", range),
                range,
            }],
            range,
        };
        assert_eq!(
            fingerprint(&clause("T", SourceRange::default())),
            fingerprint(&clause("T", SourceRange::new(100, 200)))
        );
        assert_ne!(
            fingerprint(&clause("T", SourceRange::default())),
            fingerprint(&clause("U", SourceRange::default()))
        );
        assert_ne!(fingerprint(&None::<WhereClauseSyntax>), fingerprint(&Some(clause("T", SourceRange::default()))));
    }

    #[test]
    fn structural_hash_frames_options_sequences_and_variants() {
        assert_ne!(
            fingerprint(&vec!["ab".to_string(), "c".to_string()]),
            fingerprint(&vec!["a".to_string(), "bc".to_string()])
        );
        assert_ne!(fingerprint(&None::<String>), fingerprint(&Some(String::new())));
        let range = SourceRange::default();
        assert_ne!(
            fingerprint(&Expr::Var { value: "x".into(), range }),
            fingerprint(&Expr::String { value: "x".into(), range })
        );
    }
}
