//! Portable module, class, source-map, and bootstrap construction records.

use crate::executable::constant::StableClassRefV1;
use crate::executable::prototype::{PrototypeId, SourceMapId};
use crate::module_world::{Decode, SpanV1, Wire, record, tagged};
use crate::{ArtifactError, BinaryWriter, ValidationLimits};
use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef};

tagged!(PortableLinkedReadV1 {
    0 => Module { module: StableModuleRef },
    1 => Binding { module: StableModuleRef, name: String },
    2 => StaticConstant { module: StableModuleRef, name: String },
});

record!(PortableModuleV1 limit max_modules {
    identity: StableModuleRef,
    initializer: PrototypeId,
    linked_reads: Vec<PortableLinkedReadV1>,
    source: SourceMapId,
    eager: bool,
});

record!(PortableSourceMapV1 {
    logical_uri: String,
    module: StableModuleRef,
    line_starts: Vec<u64>,
    source_span: Option<SpanV1>,
});

tagged!(PortableClassAllocationV1 {
    0 => Primordial { role: String },
    1 => SourceDeclared,
});

record!(PortableFieldLayoutV1 { name: String, slot: u32 });

// Schema 1 class-recipe wire shape. Kept unchanged so executable schemas 1–4
// remain decodable after runtime class-policy metadata is added.
record!(PortableClassRecipeV1 {
    class: StableClassRefV1,
    allocation: PortableClassAllocationV1,
    superclass: Option<StableClassRefV1>,
    metaclass: Option<StableClassRefV1>,
    fields: Vec<PortableFieldLayoutV1>,
    field_count: u32,
    immutable_slots: Vec<u32>,
    native_repr: bool,
    sealed: bool,
    is_abstract: bool,
});

// Schema 5 class recipe with explicit runtime subclass eligibility.
record!(PortableClassRecipeV2 {
    class: StableClassRefV1,
    allocation: PortableClassAllocationV1,
    superclass: Option<StableClassRefV1>,
    metaclass: Option<StableClassRefV1>,
    fields: Vec<PortableFieldLayoutV1>,
    field_count: u32,
    immutable_slots: Vec<u32>,
    native_repr: bool,
    sealed: bool,
    is_abstract: bool,
    is_base: bool,
});

impl From<PortableClassRecipeV1> for PortableClassRecipeV2 {
    fn from(value: PortableClassRecipeV1) -> Self {
        Self {
            class: value.class,
            allocation: value.allocation,
            superclass: value.superclass,
            metaclass: value.metaclass,
            fields: value.fields,
            field_count: value.field_count,
            immutable_slots: value.immutable_slots,
            native_repr: value.native_repr,
            sealed: value.sealed,
            is_abstract: value.is_abstract,
            // Schemas 1–4 had no explicit class restriction, so preserve their
            // prior openness when those images are decoded for inspection.
            is_base: true,
        }
    }
}

impl From<&PortableClassRecipeV2> for PortableClassRecipeV1 {
    fn from(value: &PortableClassRecipeV2) -> Self {
        Self {
            class: value.class.clone(),
            allocation: value.allocation.clone(),
            superclass: value.superclass.clone(),
            metaclass: value.metaclass.clone(),
            fields: value.fields.clone(),
            field_count: value.field_count,
            immutable_slots: value.immutable_slots.clone(),
            native_repr: value.native_repr,
            sealed: value.sealed,
            is_abstract: value.is_abstract,
        }
    }
}

record!(PortableDetachedMethodV1 {
    callable: telos_type_meta::identity::StableCallableRef,
    method_constant: crate::executable::prototype::ConstantId,
});

record!(PortableBootstrapModuleV1 {
    module: StableModuleRef,
    initializer: PrototypeId,
});

record!(PortableBootstrapPlanV1 {
    native_runtime_roles: Vec<String>,
    eager_modules: Vec<PortableBootstrapModuleV1>,
    deferred_modules: Vec<StableModuleRef>,
    required_declarations: Vec<StableDeclarationRef>,
});
