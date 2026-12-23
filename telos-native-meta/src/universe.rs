//! Universe key definitions and binding catalog.

/// Schema version of the generated native surface manifest.
pub const NATIVE_SURFACE_SCHEMA_VERSION: u32 = 2;

/// One VM-free bootstrap class relation owned by the native universe.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct UniverseClassRelationSpec {
    pub class: UniverseKey,
    pub superclass: Option<UniverseKey>,
}

/// Stable VM-free enumeration of every canonical built-in class.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum UniverseKey {
    Any,
    Object,
    Value,
    Data,
    SumData,
    Behavior,
    Class,
    Metaclass,

    Number,
    Int,
    Float,
    String,
    Char,
    Nil,
    Bool,
    True,
    False,
    Symbol,
    /// Source-owned exact selector data.
    Selector,
    SelectorPattern,
    /// Source-owned selector base sum data.
    SelectorBase,
    /// Source-owned selector kind sum data.
    SelectorKind,
    /// Source-owned selector slot sum data.
    SelectorSlot,

    Function,
    Closure,
    BoundMethod,
    Method,
    MethodFamily,
    BoundMethodFamily,
    Family,
    UnboundFamily,
    AssociatedFamily,

    Option,
    Result,
    Ordering,
    Some,
    None,
    EmptyRecord,

    List,
    Array,
    Vector,
    Slice,
    Buffer,
    Map,
    Set,
    MutMap,
    MutSet,
    MapIter,
    SetIter,
    MutableBag,
    IndexedDict,
    OrderedSet,
    Bag,
    Bijection,
    Tuple,
    Record,
    Range,
    Bytes,

    Module,
    Package,
    Project,
    System,
    /// A canonical source-owned class whose native members are attached after
    /// its Universe source declaration is materialized.
    SystemClock,
    /// A canonical source-owned class whose native members are attached after
    /// its Universe source declaration is materialized.
    SystemWallClock,
    /// Source-owned timezone value whose rule queries use the VM adapter.
    TimeZone,
    /// Source-owned OS secure random-byte capability.
    SecureRandom,

    Error,
    MessageNotUnderstood,
    CannotYieldAcrossNativeFrame,
    UseAfterCloseError,

    Fiber,
    Resource,

    ProjectManifest,
    PackageInfo,
    PackageAuthor,
    PackageRequirement,
    ResolvedProjectDependency,
    ModuleDependency,
    ExportTable,
    Export,
    ExportKind,
    Message,
    PackageOrigin,
    DependencyPhase,
    DependencyReason,
    ProjectDependencyDeclaration,
    ChildModuleTable,
    ModuleIdentity,
    PackageIdentity,
    ProjectIdentity,
    Uri,
    /// Native route-reflection class `DynamicMethodView`.
    DynamicMethodView,
    /// Native route-reflection class `TypeArgumentView`.
    TypeArgumentView,
    /// Native route-reflection class `TypeDescriptorView`.
    TypeDescriptorView,
    /// Native route-reflection class `DynamicMethod`.
    DynamicMethod,
    /// Native route-reflection class `DynamicRoute`.
    DynamicRoute,
    DebugFormatter,
    DebugStruct,
    DebugTuple,
    DebugList,
    DebugMap,
    DebugSet,
    /// Source-owned reflection data `MethodTable` carrying native members.
    MethodTable,
    /// Source-owned reflection data `DispatchRoute` used by route metadata.
    DispatchRoute,
    /// Source-owned reflection data `ImplementationKind` used by route metadata.
    ImplementationKind,
    /// Source-owned reflection data `RouteSetDescriptor` carrying native members.
    RouteSetDescriptor,
    /// Source-owned reflection data `SurfaceDescriptor` carrying native members.
    SurfaceDescriptor,
    /// Source-owned reflection data `MethodDescriptor` carrying native members.
    MethodDescriptor,
    /// Source-owned reflection data `TypeConstructor` carrying native members.
    TypeConstructor,
    /// Source-owned reflection data `TypeDescriptor` carrying native members.
    TypeDescriptor,
    /// Native typed interception context `Invocation`.
    Invocation,
    /// Native typed interception continuation capability `Proceed`.
    Proceed,
    /// Source-owned proxy synthesizer `Proxy` carrying native members.
    Proxy,
    /// Source-owned capability attenuator `Capability` carrying native members.
    Capability,
    ImplementationInvocation,
    GetterImplementationInvocation,
    SetterImplementationInvocation,
    DerivedInvocation,
    DerivedGetterInvocation,
    DeclarationInvocation,
    LayoutSlot,
    DynamicLayoutSlot,
    StorageCell,
    BoundedStorage,
    FrozenStorage,
}

/// Canonical relations for classes whose existence is owned by the runtime.
/// Source-only helper classes are intentionally absent.
pub const UNIVERSE_CLASS_RELATIONS: &[UniverseClassRelationSpec] = &[
    UniverseClassRelationSpec {
        class: UniverseKey::Any,
        superclass: None,
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Object,
        superclass: Some(UniverseKey::Any),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Value,
        superclass: Some(UniverseKey::Any),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Data,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::SumData,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Behavior,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Class,
        superclass: Some(UniverseKey::Behavior),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Metaclass,
        superclass: Some(UniverseKey::Behavior),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Number,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Int,
        superclass: Some(UniverseKey::Number),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Float,
        superclass: Some(UniverseKey::Number),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::String,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Char,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Nil,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Bool,
        superclass: Some(UniverseKey::SumData),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::True,
        superclass: Some(UniverseKey::Bool),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::False,
        superclass: Some(UniverseKey::Bool),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Symbol,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::SelectorPattern,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Option,
        superclass: Some(UniverseKey::SumData),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Result,
        superclass: Some(UniverseKey::SumData),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Ordering,
        superclass: Some(UniverseKey::SumData),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Some,
        superclass: Some(UniverseKey::Option),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::None,
        superclass: Some(UniverseKey::Option),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Function,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Closure,
        superclass: Some(UniverseKey::Function),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::BoundMethod,
        superclass: Some(UniverseKey::Function),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Method,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::MethodFamily,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::BoundMethodFamily,
        superclass: Some(UniverseKey::Function),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Family,
        superclass: Some(UniverseKey::Function),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::UnboundFamily,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::AssociatedFamily,
        superclass: Some(UniverseKey::Function),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::List,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Array,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Vector,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Slice,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Buffer,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::BoundedStorage,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::FrozenStorage,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Map,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Set,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::MapIter,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::SetIter,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::MutMap,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::MutSet,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::MutableBag,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::IndexedDict,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::OrderedSet,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Bag,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Bijection,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Tuple,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Record,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Range,
        superclass: Some(UniverseKey::Value),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Bytes,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Module,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Package,
        superclass: Some(UniverseKey::Module),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Project,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::System,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Error,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::MessageNotUnderstood,
        superclass: Some(UniverseKey::Error),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::CannotYieldAcrossNativeFrame,
        superclass: Some(UniverseKey::Error),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::UseAfterCloseError,
        superclass: Some(UniverseKey::Error),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Fiber,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Resource,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ProjectManifest,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::PackageInfo,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::PackageAuthor,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::PackageRequirement,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ResolvedProjectDependency,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ModuleDependency,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ExportTable,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DebugFormatter,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DebugStruct,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DebugTuple,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DebugList,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DebugMap,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DebugSet,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::Export,
        superclass: Some(UniverseKey::Data),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ExportKind,
        superclass: Some(UniverseKey::SumData),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ChildModuleTable,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ModuleIdentity,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::PackageIdentity,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::ProjectIdentity,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DynamicMethodView,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::TypeArgumentView,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::TypeDescriptorView,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DynamicMethod,
        superclass: Some(UniverseKey::Object),
    },
    UniverseClassRelationSpec {
        class: UniverseKey::DynamicRoute,
        superclass: Some(UniverseKey::Object),
    },
];

impl UniverseKey {
    /// Canonical source module path that owns this declaration or runtime
    /// support class. The path is semantic identity, not a leaf-name lookup.
    pub const fn source_path(&self) -> &'static [&'static str] {
        match self {
            Self::Any => &["any"],
            Self::Object => &["object"],
            Self::Value => &["value"],
            Self::Data => &["data"],
            Self::SumData => &["data"],
            Self::Behavior => &["behavior"],
            Self::Class => &["class"],
            Self::Metaclass => &["metaclass"],
            Self::Number => &["number"],
            Self::Int => &["int"],
            Self::Float => &["float"],
            Self::String => &["string"],
            Self::Char => &["char"],
            Self::Nil => &["nil"],
            Self::Bool | Self::True | Self::False => &["bool"],
            Self::Symbol => &["symbol"],
            Self::Selector | Self::SelectorPattern | Self::SelectorBase | Self::SelectorKind | Self::SelectorSlot => &["selector"],
            Self::Function => &["callable", "function"],
            Self::Closure => &["callable", "closure"],
            Self::BoundMethod | Self::Method => &["callable", "method"],
            Self::Family => &["callable", "family"],
            Self::UnboundFamily => &["callable", "unbound_family"],
            Self::AssociatedFamily => &["callable", "associated_family"],
            Self::MethodFamily | Self::BoundMethodFamily => &["callable", "legacy_family"],
            Self::Option | Self::Some | Self::None => &["option"],
            Self::Result => &["result"],
            Self::Ordering => &["ordering"],
            Self::List => &["collection", "list"],
            Self::Array => &["collection", "array"],
            Self::Vector => &["collection", "vector"],
            Self::Slice => &["collection", "slice"],
            Self::Buffer => &["collection", "buffer"],
            Self::BoundedStorage | Self::FrozenStorage => &["collection", "dense_storage"],
            Self::Map => &["collection", "map"],
            Self::Set => &["collection", "set"],
            Self::MutMap => &["collection", "mutable_map"],
            Self::MutSet => &["collection", "mutable_set"],
            Self::MapIter => &["collection", "map"],
            Self::SetIter => &["collection", "set"],
            Self::MutableBag => &["collection", "mutable_bag"],
            Self::IndexedDict => &["collection", "indexed_dict"],
            Self::OrderedSet => &["collection", "ordered_set"],
            Self::Bag => &["collection", "bag"],
            Self::Bijection => &["collection", "bijection"],
            Self::Tuple => &["tuple"],
            Self::Record | Self::EmptyRecord => &["record"],
            Self::Range => &["collection", "range"],
            Self::Bytes | Self::Resource => &["collection", "bytes"],
            Self::Module => &["module"],
            Self::Package => &["package"],
            Self::Project => &["project"],
            Self::System => &["system"],
            Self::Fiber => &["concurrency", "fiber"],
            Self::SystemClock => &["time", "clock"],
            Self::SystemWallClock => &["time", "timestamp"],
            Self::TimeZone => &["time", "timezone"],
            Self::SecureRandom => &["random", "secure"],
            Self::Error | Self::MessageNotUnderstood | Self::CannotYieldAcrossNativeFrame | Self::UseAfterCloseError => &["diagnostic", "error"],
            Self::ProjectManifest => &["reflect", "project_manifest"],
            Self::PackageInfo => &["reflect", "package_info"],
            Self::PackageAuthor => &["reflect", "package_author"],
            Self::PackageRequirement => &["reflect", "package_requirement"],
            Self::ResolvedProjectDependency => &["reflect", "resolved_project_dependency"],
            Self::ModuleDependency => &["reflect", "module_dependency"],
            Self::ExportTable => &["reflect", "export_table"],
            Self::Export => &["reflect", "export"],
            Self::ExportKind => &["reflect", "export_kind"],
            Self::Message => &["message"],
            Self::PackageOrigin => &["reflect", "package_origin"],
            Self::DependencyPhase => &["reflect", "dependency_phase"],
            Self::DependencyReason => &["reflect", "dependency_reason"],
            Self::ProjectDependencyDeclaration => &["reflect", "project_dependency_declaration"],
            Self::ChildModuleTable => &["reflect", "child_module_table"],
            Self::ModuleIdentity => &["reflect", "module_identity"],
            Self::PackageIdentity => &["reflect", "package_identity"],
            Self::ProjectIdentity => &["reflect", "project_identity"],
            Self::Uri => &["reflect", "uri"],
            Self::DynamicMethodView => &["reflect", "routes"],
            Self::TypeArgumentView => &["reflect", "routes"],
            Self::TypeDescriptorView => &["reflect", "routes"],
            Self::DynamicMethod => &["reflect", "routes"],
            Self::DynamicRoute => &["reflect", "dynamic_route"],
            Self::DebugFormatter | Self::DebugStruct | Self::DebugTuple | Self::DebugList | Self::DebugMap | Self::DebugSet => &["text", "format"],
            Self::MethodTable => &["reflect", "dynamic_route"],
            Self::DispatchRoute => &["reflect", "routes"],
            Self::ImplementationKind => &["reflect", "routes"],
            Self::RouteSetDescriptor => &["reflect", "routes"],
            Self::SurfaceDescriptor => &["reflect", "routes"],
            Self::MethodDescriptor => &["reflect", "routes"],
            Self::TypeConstructor => &["reflect", "type_descriptor"],
            Self::TypeDescriptor => &["reflect", "type_descriptor"],
            Self::Invocation => &["callable", "dispatch"],
            Self::Proceed => &["callable", "function"],
            Self::Proxy => &["proxy"],
            Self::Capability => &["proxy"],
            Self::ImplementationInvocation
            | Self::GetterImplementationInvocation
            | Self::SetterImplementationInvocation
            | Self::DerivedInvocation
            | Self::DerivedGetterInvocation
            | Self::DeclarationInvocation
            | Self::LayoutSlot
            | Self::DynamicLayoutSlot
            | Self::StorageCell => &["attribute"],
        }
    }

    pub const fn name(&self) -> &'static str {
        match self {
            Self::Any => "Any",
            Self::Object => "Object",
            Self::Value => "Value",
            Self::Data => "Data",
            Self::SumData => "SumData",
            Self::Behavior => "Behavior",
            Self::Class => "Class",
            Self::Metaclass => "Metaclass",
            Self::Number => "Number",
            Self::Int => "Int",
            Self::Float => "Float",
            Self::String => "String",
            Self::Char => "Char",
            Self::Nil => "Nil",
            Self::Bool => "Bool",
            Self::True => "True",
            Self::False => "False",
            Self::Symbol => "Symbol",
            Self::Selector => "Selector",
            Self::SelectorPattern => "SelectorPattern",
            Self::SelectorBase => "SelectorBase",
            Self::SelectorKind => "SelectorKind",
            Self::SelectorSlot => "SelectorSlot",
            Self::Function => "Function",
            Self::Closure => "Closure",
            Self::BoundMethod => "BoundMethod",
            Self::Method => "Method",
            Self::MethodFamily => "MethodFamily",
            Self::BoundMethodFamily => "BoundMethodFamily",
            Self::Family => "Family",
            Self::UnboundFamily => "UnboundFamily",
            Self::AssociatedFamily => "AssociatedFamily",
            Self::Option => "Option",
            Self::Result => "Result",
            Self::Ordering => "Ordering",
            Self::Some => "Some",
            Self::None => "None",
            Self::List => "List",
            Self::Array => "Array",
            Self::Vector => "Vector",
            Self::Slice => "Slice",
            Self::Buffer => "Buffer",
            Self::BoundedStorage => "BoundedStorage",
            Self::FrozenStorage => "FrozenStorage",
            Self::Map => "Map",
            Self::Set => "Set",
            Self::MutMap => "MutMap",
            Self::MutSet => "MutSet",
            Self::MapIter => "MapIter",
            Self::SetIter => "SetIter",
            Self::MutableBag => "MutableBag",
            Self::IndexedDict => "IndexedDict",
            Self::OrderedSet => "OrderedSet",
            Self::Bag => "Bag",
            Self::Bijection => "Bijection",
            Self::Tuple => "Tuple",
            Self::Record => "Record",
            Self::EmptyRecord => "EmptyRecord",
            Self::Range => "Range",
            Self::Bytes => "Bytes",
            Self::Module => "Module",
            Self::Package => "Package",
            Self::Project => "Project",
            Self::System => "System",
            Self::SystemClock => "SystemClock",
            Self::SystemWallClock => "SystemWallClock",
            Self::TimeZone => "TimeZone",
            Self::SecureRandom => "SecureRandom",
            Self::Error => "Error",
            Self::MessageNotUnderstood => "MessageNotUnderstood",
            Self::CannotYieldAcrossNativeFrame => "CannotYieldAcrossNativeFrame",
            Self::UseAfterCloseError => "UseAfterCloseError",
            Self::Fiber => "Fiber",
            Self::Resource => "Resource",
            Self::ProjectManifest => "ProjectManifest",
            Self::PackageInfo => "PackageInfo",
            Self::PackageAuthor => "PackageAuthor",
            Self::PackageRequirement => "PackageRequirement",
            Self::ResolvedProjectDependency => "ResolvedProjectDependency",
            Self::ModuleDependency => "ModuleDependency",
            Self::ExportTable => "ExportTable",
            Self::Export => "Export",
            Self::ExportKind => "ExportKind",
            Self::Message => "Message",
            Self::PackageOrigin => "PackageOrigin",
            Self::DependencyPhase => "DependencyPhase",
            Self::DependencyReason => "DependencyReason",
            Self::ProjectDependencyDeclaration => "ProjectDependencyDeclaration",
            Self::ChildModuleTable => "ChildModuleTable",
            Self::ModuleIdentity => "ModuleIdentity",
            Self::PackageIdentity => "PackageIdentity",
            Self::ProjectIdentity => "ProjectIdentity",
            Self::Uri => "Uri",
            Self::DynamicMethodView => "DynamicMethodView",
            Self::TypeArgumentView => "TypeArgumentView",
            Self::TypeDescriptorView => "TypeDescriptorView",
            Self::DynamicMethod => "DynamicMethod",
            Self::DynamicRoute => "DynamicRoute",
            Self::DebugFormatter => "DebugFormatter",
            Self::DebugStruct => "DebugStruct",
            Self::DebugTuple => "DebugTuple",
            Self::DebugList => "DebugList",
            Self::DebugMap => "DebugMap",
            Self::DebugSet => "DebugSet",
            Self::MethodTable => "MethodTable",
            Self::DispatchRoute => "DispatchRoute",
            Self::ImplementationKind => "ImplementationKind",
            Self::RouteSetDescriptor => "RouteSetDescriptor",
            Self::SurfaceDescriptor => "SurfaceDescriptor",
            Self::MethodDescriptor => "MethodDescriptor",
            Self::TypeConstructor => "TypeConstructor",
            Self::TypeDescriptor => "TypeDescriptor",
            Self::Invocation => "Invocation",
            Self::Proceed => "Proceed",
            Self::Proxy => "Proxy",
            Self::Capability => "Capability",
            Self::ImplementationInvocation => "ImplementationInvocation",
            Self::GetterImplementationInvocation => "GetterImplementationInvocation",
            Self::SetterImplementationInvocation => "SetterImplementationInvocation",
            Self::DerivedInvocation => "DerivedInvocation",
            Self::DerivedGetterInvocation => "DerivedGetterInvocation",
            Self::DeclarationInvocation => "DeclarationInvocation",
            Self::LayoutSlot => "LayoutSlot",
            Self::DynamicLayoutSlot => "DynamicLayoutSlot",
            Self::StorageCell => "StorageCell",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Any" => Some(Self::Any),
            "Object" => Some(Self::Object),
            "Value" => Some(Self::Value),
            "Data" => Some(Self::Data),
            "SumData" => Some(Self::SumData),
            "Behavior" => Some(Self::Behavior),
            "Class" => Some(Self::Class),
            "Metaclass" => Some(Self::Metaclass),
            "Number" => Some(Self::Number),
            "Int" => Some(Self::Int),
            "Float" => Some(Self::Float),
            "String" => Some(Self::String),
            "Char" => Some(Self::Char),
            "Nil" => Some(Self::Nil),
            "Bool" => Some(Self::Bool),
            "True" => Some(Self::True),
            "False" => Some(Self::False),
            "Symbol" => Some(Self::Symbol),
            "Selector" => Some(Self::Selector),
            "SelectorPattern" => Some(Self::SelectorPattern),
            "SelectorBase" => Some(Self::SelectorBase),
            "SelectorKind" => Some(Self::SelectorKind),
            "SelectorSlot" => Some(Self::SelectorSlot),
            "Function" => Some(Self::Function),
            "Closure" => Some(Self::Closure),
            "BoundMethod" => Some(Self::BoundMethod),
            "Method" => Some(Self::Method),
            "MethodFamily" => Some(Self::MethodFamily),
            "BoundMethodFamily" => Some(Self::BoundMethodFamily),
            "Family" => Some(Self::Family),
            "UnboundFamily" => Some(Self::UnboundFamily),
            "AssociatedFamily" => Some(Self::AssociatedFamily),
            "Option" => Some(Self::Option),
            "Result" => Some(Self::Result),
            "Ordering" => Some(Self::Ordering),
            "Some" => Some(Self::Some),
            "None" => Some(Self::None),
            "List" => Some(Self::List),
            "Array" => Some(Self::Array),
            "Vector" => Some(Self::Vector),
            "Slice" => Some(Self::Slice),
            "Buffer" => Some(Self::Buffer),
            "BoundedStorage" => Some(Self::BoundedStorage),
            "FrozenStorage" => Some(Self::FrozenStorage),
            "Map" => Some(Self::Map),
            "Set" => Some(Self::Set),
            "MutMap" => Some(Self::MutMap),
            "MutSet" => Some(Self::MutSet),
            "MapIter" => Some(Self::MapIter),
            "SetIter" => Some(Self::SetIter),
            "MutableBag" => Some(Self::MutableBag),
            "IndexedDict" => Some(Self::IndexedDict),
            "OrderedSet" => Some(Self::OrderedSet),
            "Bag" => Some(Self::Bag),
            "Bijection" => Some(Self::Bijection),
            "Tuple" => Some(Self::Tuple),
            "Record" => Some(Self::Record),
            "EmptyRecord" => Some(Self::EmptyRecord),
            "Range" => Some(Self::Range),
            "Bytes" => Some(Self::Bytes),
            "Module" => Some(Self::Module),
            "Package" => Some(Self::Package),
            "Project" => Some(Self::Project),
            "System" => Some(Self::System),
            "SystemClock" => Some(Self::SystemClock),
            "SystemWallClock" => Some(Self::SystemWallClock),
            "TimeZone" => Some(Self::TimeZone),
            "SecureRandom" => Some(Self::SecureRandom),
            "Error" => Some(Self::Error),
            "MessageNotUnderstood" => Some(Self::MessageNotUnderstood),
            "CannotYieldAcrossNativeFrame" => Some(Self::CannotYieldAcrossNativeFrame),
            "UseAfterCloseError" => Some(Self::UseAfterCloseError),
            "Fiber" => Some(Self::Fiber),
            "Resource" => Some(Self::Resource),
            "ProjectManifest" => Some(Self::ProjectManifest),
            "PackageInfo" => Some(Self::PackageInfo),
            "PackageAuthor" => Some(Self::PackageAuthor),
            "PackageRequirement" => Some(Self::PackageRequirement),
            "ResolvedProjectDependency" => Some(Self::ResolvedProjectDependency),
            "ModuleDependency" => Some(Self::ModuleDependency),
            "ExportTable" => Some(Self::ExportTable),
            "Export" => Some(Self::Export),
            "ExportKind" => Some(Self::ExportKind),
            "Message" => Some(Self::Message),
            "PackageOrigin" => Some(Self::PackageOrigin),
            "DependencyPhase" => Some(Self::DependencyPhase),
            "DependencyReason" => Some(Self::DependencyReason),
            "ProjectDependencyDeclaration" => Some(Self::ProjectDependencyDeclaration),
            "ChildModuleTable" => Some(Self::ChildModuleTable),
            "ModuleIdentity" => Some(Self::ModuleIdentity),
            "PackageIdentity" => Some(Self::PackageIdentity),
            "ProjectIdentity" => Some(Self::ProjectIdentity),
            "Uri" => Some(Self::Uri),
            "DynamicMethodView" => Some(Self::DynamicMethodView),
            "TypeArgumentView" => Some(Self::TypeArgumentView),
            "TypeDescriptorView" => Some(Self::TypeDescriptorView),
            "DynamicMethod" => Some(Self::DynamicMethod),
            "DynamicRoute" => Some(Self::DynamicRoute),
            "DebugFormatter" => Some(Self::DebugFormatter),
            "DebugStruct" => Some(Self::DebugStruct),
            "DebugTuple" => Some(Self::DebugTuple),
            "DebugList" => Some(Self::DebugList),
            "DebugMap" => Some(Self::DebugMap),
            "DebugSet" => Some(Self::DebugSet),
            "MethodTable" => Some(Self::MethodTable),
            "DispatchRoute" => Some(Self::DispatchRoute),
            "ImplementationKind" => Some(Self::ImplementationKind),
            "RouteSetDescriptor" => Some(Self::RouteSetDescriptor),
            "SurfaceDescriptor" => Some(Self::SurfaceDescriptor),
            "MethodDescriptor" => Some(Self::MethodDescriptor),
            "TypeConstructor" => Some(Self::TypeConstructor),
            "TypeDescriptor" => Some(Self::TypeDescriptor),
            "Invocation" => Some(Self::Invocation),
            "Proceed" => Some(Self::Proceed),
            "Proxy" => Some(Self::Proxy),
            "Capability" => Some(Self::Capability),
            "ImplementationInvocation" => Some(Self::ImplementationInvocation),
            "GetterImplementationInvocation" => Some(Self::GetterImplementationInvocation),
            "SetterImplementationInvocation" => Some(Self::SetterImplementationInvocation),
            "DerivedInvocation" => Some(Self::DerivedInvocation),
            "DerivedGetterInvocation" => Some(Self::DerivedGetterInvocation),
            "DeclarationInvocation" => Some(Self::DeclarationInvocation),
            "LayoutSlot" => Some(Self::LayoutSlot),
            "DynamicLayoutSlot" => Some(Self::DynamicLayoutSlot),
            "StorageCell" => Some(Self::StorageCell),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum UniverseBindingKind {
    /// A runtime class that is also a canonical language declaration.
    Class,

    /// A runtime class required by the VM/object model but which must not
    /// create an independent source-semantic declaration.
    RuntimeSupportClass,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct UniverseBindingSpec {
    pub key: UniverseKey,
    pub name: &'static str,
    pub kind: UniverseBindingKind,
    pub exported: bool,
    pub prelude: bool,
}

/// Canonical catalog of built-in universe bindings.
pub const UNIVERSE_BINDINGS: &[UniverseBindingSpec] = &[
    UniverseBindingSpec {
        key: UniverseKey::Any,
        name: "Any",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Object,
        name: "Object",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Value,
        name: "Value",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Data,
        name: "Data",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::SumData,
        name: "SumData",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Behavior,
        name: "Behavior",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Class,
        name: "Class",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Metaclass,
        name: "Metaclass",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Number,
        name: "Number",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Int,
        name: "Int",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Float,
        name: "Float",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::String,
        name: "String",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Char,
        name: "Char",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Nil,
        name: "Nil",
        kind: UniverseBindingKind::Class,
        exported: false,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Bool,
        name: "Bool",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::True,
        name: "True",
        kind: UniverseBindingKind::RuntimeSupportClass,
        exported: false,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::False,
        name: "False",
        kind: UniverseBindingKind::RuntimeSupportClass,
        exported: false,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Symbol,
        name: "Symbol",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::SelectorPattern,
        name: "SelectorPattern",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Function,
        name: "Function",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Closure,
        name: "Closure",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::BoundMethod,
        name: "BoundMethod",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Method,
        name: "Method",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::MethodFamily,
        name: "MethodFamily",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::BoundMethodFamily,
        name: "BoundMethodFamily",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Family,
        name: "Family",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::UnboundFamily,
        name: "UnboundFamily",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::AssociatedFamily,
        name: "AssociatedFamily",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Option,
        name: "Option",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Result,
        name: "Result",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Ordering,
        name: "Ordering",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Some,
        name: "Some",
        kind: UniverseBindingKind::RuntimeSupportClass,
        exported: false,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::None,
        name: "None",
        kind: UniverseBindingKind::RuntimeSupportClass,
        exported: false,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::List,
        name: "List",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Array,
        name: "Array",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Vector,
        name: "Vector",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Slice,
        name: "Slice",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Buffer,
        name: "Buffer",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::BoundedStorage,
        name: "BoundedStorage",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::FrozenStorage,
        name: "FrozenStorage",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Map,
        name: "Map",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Set,
        name: "Set",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::MutMap,
        name: "MutMap",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::MutSet,
        name: "MutSet",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::MapIter,
        name: "MapIter",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::SetIter,
        name: "SetIter",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::MutableBag,
        name: "MutableBag",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::IndexedDict,
        name: "IndexedDict",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::OrderedSet,
        name: "OrderedSet",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Bag,
        name: "Bag",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Bijection,
        name: "Bijection",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Tuple,
        name: "Tuple",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Record,
        name: "Record",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Range,
        name: "Range",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Bytes,
        name: "Bytes",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Module,
        name: "Module",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Package,
        name: "Package",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Project,
        name: "Project",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::System,
        name: "System",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Error,
        name: "Error",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::MessageNotUnderstood,
        name: "MessageNotUnderstood",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::CannotYieldAcrossNativeFrame,
        name: "CannotYieldAcrossNativeFrame",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::UseAfterCloseError,
        name: "UseAfterCloseError",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Fiber,
        name: "Fiber",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: true,
    },
    UniverseBindingSpec {
        key: UniverseKey::Resource,
        name: "Resource",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ProjectManifest,
        name: "ProjectManifest",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::PackageInfo,
        name: "PackageInfo",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::PackageAuthor,
        name: "PackageAuthor",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::PackageRequirement,
        name: "PackageRequirement",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ResolvedProjectDependency,
        name: "ResolvedProjectDependency",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ModuleDependency,
        name: "ModuleDependency",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ExportTable,
        name: "ExportTable",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DebugFormatter,
        name: "DebugFormatter",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DebugStruct,
        name: "DebugStruct",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DebugTuple,
        name: "DebugTuple",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DebugList,
        name: "DebugList",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DebugMap,
        name: "DebugMap",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DebugSet,
        name: "DebugSet",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::Export,
        name: "Export",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ExportKind,
        name: "ExportKind",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ChildModuleTable,
        name: "ChildModuleTable",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ModuleIdentity,
        name: "ModuleIdentity",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::PackageIdentity,
        name: "PackageIdentity",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::ProjectIdentity,
        name: "ProjectIdentity",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DynamicMethodView,
        name: "DynamicMethodView",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::TypeArgumentView,
        name: "TypeArgumentView",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::TypeDescriptorView,
        name: "TypeDescriptorView",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DynamicMethod,
        name: "DynamicMethod",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
    UniverseBindingSpec {
        key: UniverseKey::DynamicRoute,
        name: "DynamicRoute",
        kind: UniverseBindingKind::Class,
        exported: true,
        prelude: false,
    },
];

use crate::types::{KindSpec, TypeExprSpec, TypeParameterDeclSpec, UniverseTypeFormSpec};

pub const UNIVERSE_TYPE_FORMS: &[UniverseTypeFormSpec] = &[
    UniverseTypeFormSpec {
        owner: UniverseKey::List,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Array,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Vector,
        parameters: &[
            TypeParameterDeclSpec {
                name: "T",
                kind: KindSpec::Type,
            },
            TypeParameterDeclSpec {
                name: "N",
                kind: KindSpec::StaticDomain {
                    form: &TypeExprSpec::Universe(UniverseKey::Int),
                },
            },
        ],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Slice,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Buffer,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::BoundedStorage,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::FrozenStorage,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Set,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::MutSet,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::MutableBag,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::IndexedDict,
        parameters: &[
            TypeParameterDeclSpec {
                name: "K",
                kind: KindSpec::Type,
            },
            TypeParameterDeclSpec {
                name: "V",
                kind: KindSpec::Type,
            },
        ],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::OrderedSet,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Bag,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Bijection,
        parameters: &[
            TypeParameterDeclSpec {
                name: "K",
                kind: KindSpec::Type,
            },
            TypeParameterDeclSpec {
                name: "V",
                kind: KindSpec::Type,
            },
        ],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Map,
        parameters: &[
            TypeParameterDeclSpec {
                name: "K",
                kind: KindSpec::Type,
            },
            TypeParameterDeclSpec {
                name: "V",
                kind: KindSpec::Type,
            },
        ],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::MutMap,
        parameters: &[
            TypeParameterDeclSpec {
                name: "K",
                kind: KindSpec::Type,
            },
            TypeParameterDeclSpec {
                name: "V",
                kind: KindSpec::Type,
            },
        ],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Option,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Result,
        parameters: &[
            TypeParameterDeclSpec {
                name: "T",
                kind: KindSpec::Type,
            },
            TypeParameterDeclSpec {
                name: "E",
                kind: KindSpec::Type,
            },
        ],
    },
    UniverseTypeFormSpec {
        owner: UniverseKey::Some,
        parameters: &[TypeParameterDeclSpec {
            name: "T",
            kind: KindSpec::Type,
        }],
    },
];

#[cfg(test)]
mod collection_tests {
    use super::{UNIVERSE_BINDINGS, UNIVERSE_CLASS_RELATIONS, UNIVERSE_TYPE_FORMS, UniverseBindingKind, UniverseKey};
    use crate::types::KindSpec;

    #[test]
    fn slice_and_buffer_have_canonical_collection_catalog_entries() {
        for (key, name, path) in [
            (UniverseKey::Slice, "Slice", &["collection", "slice"][..]),
            (UniverseKey::Buffer, "Buffer", &["collection", "buffer"][..]),
        ] {
            assert_eq!(key.name(), name);
            assert_eq!(UniverseKey::from_name(name), Some(key));
            assert_eq!(key.source_path(), path);

            let binding = UNIVERSE_BINDINGS.iter().find(|binding| binding.key == key).expect("canonical binding");
            assert_eq!(binding.name, name);
            assert_eq!(binding.kind, UniverseBindingKind::Class);
            assert!(binding.exported);
            assert!(binding.prelude);

            let relation = UNIVERSE_CLASS_RELATIONS
                .iter()
                .find(|relation| relation.class == key)
                .expect("canonical class relation");
            assert_eq!(relation.superclass, Some(UniverseKey::Object));

            let form = UNIVERSE_TYPE_FORMS.iter().find(|form| form.owner == key).expect("canonical generic type form");
            assert_eq!(form.parameters.len(), 1);
            assert_eq!(form.parameters[0].name, "T");
            assert_eq!(form.parameters[0].kind, KindSpec::Type);
        }
    }

    #[test]
    fn proceed_key_uses_the_canonical_function_source_owner() {
        assert_eq!(UniverseKey::Proceed.name(), "Proceed");
        assert_eq!(UniverseKey::from_name("Proceed"), Some(UniverseKey::Proceed));
        assert_eq!(UniverseKey::Proceed.source_path(), &["callable", "function"][..]);
        assert!(!UNIVERSE_BINDINGS.iter().any(|binding| binding.key == UniverseKey::Proceed));
        assert!(!UNIVERSE_CLASS_RELATIONS.iter().any(|relation| relation.class == UniverseKey::Proceed));
    }

    #[test]
    fn b2_product_sum_placement_and_collection_elimination() {
        assert_eq!(UniverseKey::from_name("Collection"), None);
        assert!(!UNIVERSE_BINDINGS.iter().any(|b| b.name == "Collection"));
        assert!(!UNIVERSE_CLASS_RELATIONS.iter().any(|r| r.class.name() == "Collection"));

        for (key, name, expected_super) in [
            (UniverseKey::Tuple, "Tuple", Some(UniverseKey::Data)),
            (UniverseKey::Record, "Record", Some(UniverseKey::Data)),
            (UniverseKey::Option, "Option", Some(UniverseKey::SumData)),
            (UniverseKey::Result, "Result", Some(UniverseKey::SumData)),
            (UniverseKey::Ordering, "Ordering", Some(UniverseKey::SumData)),
            (UniverseKey::Bool, "Bool", Some(UniverseKey::SumData)),
            (UniverseKey::Range, "Range", Some(UniverseKey::Value)),
            (UniverseKey::Vector, "Vector", Some(UniverseKey::Value)),
            (UniverseKey::Bag, "Bag", Some(UniverseKey::Value)),
            (UniverseKey::Bijection, "Bijection", Some(UniverseKey::Value)),
            (UniverseKey::List, "List", Some(UniverseKey::Object)),
            (UniverseKey::Array, "Array", Some(UniverseKey::Object)),
            (UniverseKey::Slice, "Slice", Some(UniverseKey::Object)),
            (UniverseKey::Buffer, "Buffer", Some(UniverseKey::Object)),
            (UniverseKey::Map, "Map", Some(UniverseKey::Value)),
            (UniverseKey::Set, "Set", Some(UniverseKey::Value)),
            (UniverseKey::MapIter, "MapIter", Some(UniverseKey::Object)),
            (UniverseKey::SetIter, "SetIter", Some(UniverseKey::Object)),
            (UniverseKey::MutMap, "MutMap", Some(UniverseKey::Object)),
            (UniverseKey::MutSet, "MutSet", Some(UniverseKey::Object)),
            (UniverseKey::MutableBag, "MutableBag", Some(UniverseKey::Object)),
            (UniverseKey::IndexedDict, "IndexedDict", Some(UniverseKey::Object)),
            (UniverseKey::OrderedSet, "OrderedSet", Some(UniverseKey::Object)),
            (UniverseKey::Bytes, "Bytes", Some(UniverseKey::Object)),
        ] {
            assert_eq!(key.name(), name);
            assert_eq!(UniverseKey::from_name(name), Some(key));
            let relation = UNIVERSE_CLASS_RELATIONS
                .iter()
                .find(|relation| relation.class == key)
                .unwrap_or_else(|| panic!("canonical class relation for {name}"));
            assert_eq!(relation.superclass, expected_super, "superclass for {name}");
        }
    }

    #[test]
    fn b2_root_topology_and_nil_privacy() {
        for (key, name, expected_super) in [
            (UniverseKey::Any, "Any", None),
            (UniverseKey::Object, "Object", Some(UniverseKey::Any)),
            (UniverseKey::Value, "Value", Some(UniverseKey::Any)),
            (UniverseKey::Data, "Data", Some(UniverseKey::Value)),
            (UniverseKey::SumData, "SumData", Some(UniverseKey::Data)),
            (UniverseKey::Behavior, "Behavior", Some(UniverseKey::Object)),
            (UniverseKey::Number, "Number", Some(UniverseKey::Value)),
            (UniverseKey::Int, "Int", Some(UniverseKey::Number)),
            (UniverseKey::Float, "Float", Some(UniverseKey::Number)),
            (UniverseKey::String, "String", Some(UniverseKey::Value)),
            (UniverseKey::Char, "Char", Some(UniverseKey::Value)),
            (UniverseKey::Nil, "Nil", Some(UniverseKey::Value)),
            (UniverseKey::Symbol, "Symbol", Some(UniverseKey::Value)),
        ] {
            assert_eq!(key.name(), name);
            assert_eq!(UniverseKey::from_name(name), Some(key));
            let relation = UNIVERSE_CLASS_RELATIONS
                .iter()
                .find(|relation| relation.class == key)
                .unwrap_or_else(|| panic!("canonical class relation for {name}"));
            assert_eq!(relation.superclass, expected_super, "superclass for {name}");
        }

        let nil_binding = UNIVERSE_BINDINGS.iter().find(|b| b.key == UniverseKey::Nil).expect("canonical Nil binding");
        assert_eq!(nil_binding.name, "Nil");
        assert!(!nil_binding.exported, "Nil must not be exported");
        assert!(!nil_binding.prelude, "Nil must not be in the prelude");
    }
}
