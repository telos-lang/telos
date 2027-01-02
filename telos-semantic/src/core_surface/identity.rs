use crate::identity::DeclarationId;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath};
use telos_native_meta::UniverseKey;

pub(crate) fn universe_module(components: &[&str]) -> ModuleId {
    let components = components
        .iter()
        .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
        .collect::<Vec<_>>();
    ModuleId::universe(ModulePath::from_components(components))
}

pub fn native_universe_module_id(path: &str) -> Result<telos_modules::ModuleId, String> {
    let components = path
        .split('.')
        .map(telos_modules::ModuleComponent::from_identifier)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("invalid native module path '{path}': {error}"))?;
    Ok(telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(components)))
}

/// Identity of a native default selected by a trait witness.
pub fn trait_default_callable(key: telos_native_meta::NativeTraitDefaultKey) -> Result<crate::identity::CallableId, String> {
    let owner = telos_modules::DeclarationId::new(native_universe_module_id(key.module_path)?, key.trait_name.into());
    let selector = telos_common::selector::Selector::try_decode_exact(key.selector)
        .map_err(|error| format!("invalid native trait selector '{}': {error:?}", key.selector))?;
    Ok(crate::identity::CallableId::new(owner, selector, crate::identity::DispatchSide::Instance))
}

/// The guest view of an occurrence. Handler binders do not depend on imports.
pub fn raised_declaration() -> DeclarationId {
    DeclarationId::new(universe_module(&["diagnostic", "error"]), "Raised".into())
}

/// The registered Error trait, which takes no type arguments.
pub fn registered_error_trait() -> crate::traits::TraitRef {
    let raise = trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT).expect("registered Error requirement must be canonical");
    crate::traits::TraitRef::new(raise.declaration_owner().clone(), [])
}

/// The implicit send has its own site, spanning the entire throw statement.
/// Both analysis and lowering use this shape to identify the ordinary send.
pub fn throw_expression(object: telos_ast::ast::Expr, range: telos_common::range::SourceRange) -> telos_ast::ast::Expr {
    telos_ast::ast::Expr::MethodCall(Box::new(telos_ast::ast::MethodCallExpr {
        object,
        method: "raise".to_string(),
        method_range: None,
        args: Vec::new(),
        type_arguments: None,
        invocation_authority: Default::default(),
        range,
    }))
}

/// Returns declaration identity owned by canonical Universe source module.
pub fn universe_declaration(key: UniverseKey) -> DeclarationId {
    DeclarationId::new(universe_module(key.source_path()), key.name().into())
}

/// Whether `callable` is a generated-proxy creation callable of Universe:
/// `Proxy(of:via:)`, `Proxy.transforming(of:via:)` or
/// `Capability.attenuate(_)`.
///
/// Identity is by Universe declaration, dispatch side and encoded selector,
/// never by name text. Each such callable takes its proxy target as its
/// first value parameter (PROXY-TARGET-NOT-DYNAMIC applies to it).
pub fn is_proxy_creation_callable(callable: &crate::identity::CallableId) -> bool {
    proxy_of_target_parameter(callable).is_some() || attenuation_surface_parameter(callable).is_some() || proxy_transforming_callable(callable)
}

/// Whether `callable` is the class-side member `selector` of the Universe
/// declaration `key`.
fn class_member_of(callable: &crate::identity::CallableId, key: UniverseKey, selector: &str) -> bool {
    let crate::identity::CallableOwnerId::Declaration(owner) = &callable.owner else {
        return false;
    };
    owner == &universe_declaration(key) && callable.side == crate::identity::DispatchSide::Class && callable.selector.encode() == selector
}

fn instance_member_of(callable: &crate::identity::CallableId, key: UniverseKey, selector: &str) -> bool {
    let crate::identity::CallableOwnerId::Declaration(owner) = &callable.owner else {
        return false;
    };
    owner == &universe_declaration(key) && callable.side == crate::identity::DispatchSide::Instance && callable.selector.encode() == selector
}

/// Index of Q in the canonical Family restriction member.
///
/// The result is static restriction evidence. A ground creating call projects
/// it to authenticated selector scope; forwarded generic calls require a
/// runtime restriction recipe and therefore do not use ground evidence.
pub fn family_restriction_protocol_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    instance_member_of(callable, UniverseKey::Family, "restrict()").then_some(0)
}

/// Compiler-owned runtime membership carrier operations declared in
/// `universe.type.type`.
///
/// Identity is established strictly by canonical `TypingBuiltins` owner
/// declaration, `DispatchSide::Instance`, and exact selector encoding.
/// Spelling equality alone never authorizes a carrier operation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeTestCarrierOperation {
    /// `SubtypeOf<B>.asTest -> Option<TestOf<B>>`.
    AsTest,
    /// `TestOf<B>.admits(_ value: Any) -> Bool`.
    Admits,
    /// `TestOf<B>.narrow(_ value: Any) -> Option<B>`.
    Narrow,
}

/// Classifies a canonical runtime membership carrier callable and returns its
/// declaring owner (`SubtypeOf` or `TestOf`), whose generic parameter `0` is
/// the checked upper bound `B`.
pub fn runtime_test_carrier_operation(callable: &crate::identity::CallableId) -> Option<(RuntimeTestCarrierOperation, DeclarationId)> {
    if callable.side != crate::identity::DispatchSide::Instance {
        return None;
    }
    let crate::identity::CallableOwnerId::Declaration(owner) = &callable.owner else {
        return None;
    };
    // Cheap negative filter before consulting the canonical builtins table.
    if !matches!(owner.name.as_ref(), "SubtypeOf" | "TestOf") {
        return None;
    }
    let builtins = crate::typing_builtins::TypingBuiltins::shared()?;
    match builtins.classify(owner)? {
        crate::typing_builtins::TypingBuiltin::SubtypeOf if callable.selector.encode() == "asTest" => {
            Some((RuntimeTestCarrierOperation::AsTest, owner.clone()))
        }
        crate::typing_builtins::TypingBuiltin::TestOf if callable.selector.encode() == "admits(_)" => {
            Some((RuntimeTestCarrierOperation::Admits, owner.clone()))
        }
        crate::typing_builtins::TypingBuiltin::TestOf if callable.selector.encode() == "narrow(_)" => {
            Some((RuntimeTestCarrierOperation::Narrow, owner.clone()))
        }
        _ => None,
    }
}

/// Index of the caller-selected source protocol `S` of
/// `Proxy<S, T, I>(of:via:)`, identified by Universe identity.
///
/// `S` is both the static authority boundary and runtime exposed-surface
/// evidence (PROXY-SHAPE-FROM-S). Target `T` and handler `I` validate this
/// already-selected protocol; neither is allowed to select it.
pub fn proxy_of_surface_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    class_member_of(callable, UniverseKey::Proxy, "call(of,via)").then_some(0)
}

/// Index of the target type parameter `T` of `Proxy<S, T, I>(of:via:)`,
/// identified by Universe identity. `T` proves target eligibility and remains
/// separate from the selected source protocol `S`.
pub fn proxy_of_target_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    class_member_of(callable, UniverseKey::Proxy, "call(of,via)").then_some(1)
}

/// Index of the result map `FR: Type -> Type` of
/// `Proxy.transforming<S, T, FA, FR, X>(of:via:)`, identified by Universe
/// identity.
///
/// `FR` maps every result of the exposed surface
/// `TransformedSurface<S, FA, FR>`. It is creation evidence: lowering exports
/// its closed runtime form on the creating send so the generated proxy can
/// ground `ExposedArm::Result = FR<ExposedArm::Source::Result>` for each
/// selected arm.
pub fn proxy_transform_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    proxy_transforming_callable(callable).then_some(3)
}

/// Index of the argument map `FA: Type -> Type` of
/// `Proxy.transforming<S, T, FA, FR, X>(of:via:)`, identified by Universe
/// identity. `FA` is static creation evidence only.
pub fn proxy_argument_map_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    proxy_transforming_callable(callable).then_some(2)
}

/// Index of the parameter that supplies the promised source surface of a
/// generated-proxy creation callable that wraps a target with a handler:
/// `S` of ordinary `Proxy<S, T, I>(of:via:)` or `S` of
/// `Proxy.transforming<S, T, FA, FR, X>(of:via:)` (PROXY-SHAPE-FROM-S).
pub fn proxy_handler_surface_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    proxy_of_surface_parameter(callable).or_else(|| proxy_transforming_callable(callable).then_some(0))
}

/// Whether `callable` is `Proxy.transforming<S, T, FA, FR, X>(of:via:)`.
pub fn proxy_transforming_callable(callable: &crate::identity::CallableId) -> bool {
    class_member_of(callable, UniverseKey::Proxy, "transforming(of,via)")
}

/// Index of the creation-evidence surface parameter `P` of
/// `Capability.attenuate<P, T>(_)`, identified by Universe identity.
///
/// `P` is static-only: lowering projects it to the proxy's selector set and it
/// never becomes a runtime generic argument.
pub fn attenuation_surface_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    class_member_of(callable, UniverseKey::Capability, "attenuate(_)").then_some(0)
}

/// The surface row of `surface` when an exact-selector creation-site
/// projection is available (CAP-CLOSED, PROXY-SHAPE-FROM-S).
///
/// The row must be structural with a tail that is neither a row parameter nor
/// a projection. Required rest entries deliberately return `None`: a rest
/// declaration is one symbolic selector domain, not an infinite exact-selector
/// set, so it must be retained as surface metadata and synthesized as a
/// symbolic rest stub rather than enumerated here. Entry signatures may still
/// mention method-local binders; they do not change exact-selector projection.
pub fn ground_attenuation_surface(store: &crate::types::store::TypeStore, surface: crate::types::id::TypeId) -> Option<crate::types::id::SurfaceRowId> {
    use crate::types::store::{SurfaceRowTail, TypeData};
    let (TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id)) = store.get(surface) else {
        return None;
    };
    let row = store.surface_row(*row_id);
    let open_tail = matches!(row.tail, SurfaceRowTail::Parameter(_) | SurfaceRowTail::Projection(_));
    (!open_tail && row.entries.iter().all(|entry| entry.optional || !entry.arms.is_empty()) && row.rest_entries.iter().all(|rest| rest.optional))
        .then_some(*row_id)
}

/// Ground exact attenuation surface whose generated required-only shape
/// does not accidentally expose an optional entry through a retained route.
/// Kept separate because capability confinement additionally proves that
/// omitted optional declarations cannot leak through retained route domains.
pub fn ground_capability_attenuation_surface(
    store: &crate::types::store::TypeStore,
    surface: crate::types::id::TypeId,
) -> Option<crate::types::id::SurfaceRowId> {
    use crate::types::store::TypeData;
    let TypeData::Surface(_) = store.get(surface) else { return None };
    let row = ground_attenuation_surface(store, surface)?;
    store.surface_row(row).confined_requirements()?;
    Some(row)
}

/// Canonical declaration IDs for core types and forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreDeclarationIds {
    pub any: DeclarationId,
    pub object: DeclarationId,
    pub value: DeclarationId,
    pub data: DeclarationId,
    pub sum_data: DeclarationId,
    pub bool_: DeclarationId,
    pub int: DeclarationId,
    pub float: DeclarationId,
    pub string: DeclarationId,
    pub char_: DeclarationId,
    pub symbol: DeclarationId,
    pub selector: DeclarationId,
    pub number: DeclarationId,
    pub list: DeclarationId,
    pub array: DeclarationId,
    pub vector: DeclarationId,
    pub slice: DeclarationId,
    pub buffer: DeclarationId,
    pub set: DeclarationId,
    pub mutable_bag: DeclarationId,
    pub indexed_dict: DeclarationId,
    pub ordered_set: DeclarationId,
    pub bag: DeclarationId,
    pub bijection: DeclarationId,
    pub map: DeclarationId,
    pub range: DeclarationId,
    pub bytes: DeclarationId,
    pub tuple: DeclarationId,
    pub pack: DeclarationId,
    pub function: DeclarationId,
    pub closure: DeclarationId,
    pub option: DeclarationId,
    pub result: DeclarationId,
    pub ordering: DeclarationId,
    pub unsupported: DeclarationId,
    /// Structured `Unimplemented` data error produced by the `unimplemented()` intrinsic.
    pub unimplemented: DeclarationId,
    /// Structured runtime type-check error and its site sum.
    pub type_error: DeclarationId,
    pub type_check_site: DeclarationId,
    pub utf8_error: DeclarationId,
    pub selector_syntax_error: DeclarationId,
    pub selector_formation_error: DeclarationId,
}

impl Default for CoreDeclarationIds {
    fn default() -> Self {
        Self {
            any: universe_declaration(UniverseKey::Any),
            object: universe_declaration(UniverseKey::Object),
            value: universe_declaration(UniverseKey::Value),
            data: universe_declaration(UniverseKey::Data),
            sum_data: universe_declaration(UniverseKey::SumData),
            bool_: universe_declaration(UniverseKey::Bool),
            int: universe_declaration(UniverseKey::Int),
            float: universe_declaration(UniverseKey::Float),
            string: universe_declaration(UniverseKey::String),
            char_: universe_declaration(UniverseKey::Char),
            symbol: universe_declaration(UniverseKey::Symbol),
            selector: universe_declaration(UniverseKey::Selector),
            number: universe_declaration(UniverseKey::Number),
            list: universe_declaration(UniverseKey::List),
            array: universe_declaration(UniverseKey::Array),
            vector: universe_declaration(UniverseKey::Vector),
            slice: universe_declaration(UniverseKey::Slice),
            buffer: universe_declaration(UniverseKey::Buffer),
            set: universe_declaration(UniverseKey::Set),
            mutable_bag: universe_declaration(UniverseKey::MutableBag),
            indexed_dict: universe_declaration(UniverseKey::IndexedDict),
            ordered_set: universe_declaration(UniverseKey::OrderedSet),
            bag: universe_declaration(UniverseKey::Bag),
            bijection: universe_declaration(UniverseKey::Bijection),
            map: universe_declaration(UniverseKey::Map),
            range: universe_declaration(UniverseKey::Range),
            bytes: universe_declaration(UniverseKey::Bytes),
            tuple: universe_declaration(UniverseKey::Tuple),
            pack: DeclarationId::new(universe_module(&["pack"]), "Pack".into()),
            function: universe_declaration(UniverseKey::Function),
            closure: universe_declaration(UniverseKey::Closure),
            option: universe_declaration(UniverseKey::Option),
            result: universe_declaration(UniverseKey::Result),
            ordering: universe_declaration(UniverseKey::Ordering),
            unsupported: DeclarationId::new(universe_module(&["feature", "unsupported"]), "Unsupported".into()),
            unimplemented: DeclarationId::new(universe_module(&["diagnostic", "unimplemented"]), "Unimplemented".into()),
            type_error: DeclarationId::new(universe_module(&["diagnostic", "type_error"]), "TypeError".into()),
            type_check_site: DeclarationId::new(universe_module(&["diagnostic", "type_error"]), "TypeCheckSite".into()),
            utf8_error: DeclarationId::new(universe_module(&["text", "errors"]), "Utf8Error".into()),
            selector_syntax_error: DeclarationId::new(universe_module(&["selector"]), "SelectorSyntaxError".into()),
            selector_formation_error: DeclarationId::new(universe_module(&["selector"]), "SelectorFormationError".into()),
        }
    }
}

impl CoreDeclarationIds {
    pub fn is_any(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.any
    }

    pub fn is_object(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.object
    }

    pub fn is_value(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.value
    }

    pub fn is_data(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.data
    }

    pub fn is_sum_data(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.sum_data
    }

    pub fn is_callable_supertype(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.function || declaration == &self.closure || declaration == &self.object
    }

    pub fn is_option(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.option
    }

    pub fn is_result(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.result
    }

    pub fn is_ordering(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.ordering
    }

    pub fn is_bool(&self, declaration: &DeclarationId) -> bool {
        declaration == &self.bool_
    }

    pub fn is_core_adt(&self, declaration: &DeclarationId) -> bool {
        self.is_option(declaration) || self.is_result(declaration) || self.is_ordering(declaration) || self.is_bool(declaration)
    }
}

/// Canonical declaration IDs for structural types and compiler-owned static-domain facades.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructuralDomainUniverseIds {
    pub tuple: DeclarationId,
    pub record: DeclarationId,
    pub pack: DeclarationId,
    pub type_pack: DeclarationId,
    pub labeled_type_pack: DeclarationId,
    pub complete_type_pack: DeclarationId,
    pub record_fields: DeclarationId,
    pub field_key: DeclarationId,
}

impl Default for StructuralDomainUniverseIds {
    fn default() -> Self {
        Self::new()
    }
}

impl StructuralDomainUniverseIds {
    pub fn new() -> Self {
        let tuple_module = universe_module(&["tuple"]);
        let record_module = universe_module(&["record"]);
        Self {
            tuple: universe_declaration(UniverseKey::Tuple),
            record: universe_declaration(UniverseKey::Record),
            pack: DeclarationId::new(universe_module(&["pack"]), "Pack".into()),
            type_pack: DeclarationId::new(tuple_module.clone(), "TypePack".into()),
            labeled_type_pack: DeclarationId::new(tuple_module.clone(), "LabeledTypePack".into()),
            complete_type_pack: DeclarationId::new(tuple_module, "CompleteTypePack".into()),
            record_fields: DeclarationId::new(record_module.clone(), "RecordFields".into()),
            field_key: DeclarationId::new(record_module, "FieldKey".into()),
        }
    }

    pub fn canonical() -> &'static Self {
        static IDS: std::sync::OnceLock<StructuralDomainUniverseIds> = std::sync::OnceLock::new();
        IDS.get_or_init(StructuralDomainUniverseIds::new)
    }
}

/// Canonical declaration IDs for normative structural capabilities and reflection forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructuralUniverseIds {
    pub product: DeclarationId,
    pub ordered_product: DeclarationId,
    pub unordered_product: DeclarationId,
    pub sum: DeclarationId,

    pub product_kind: DeclarationId,
    pub product_shape: DeclarationId,
    pub ordered_tail: DeclarationId,
    pub ordered_shape: DeclarationId,

    pub presence: DeclarationId,
    pub field_info: DeclarationId,
    pub product_field: DeclarationId,
    pub unordered_tail: DeclarationId,
    pub unordered_shape: DeclarationId,
    pub field_lookup: DeclarationId,
    pub unordered_shape_view: DeclarationId,

    pub variant: DeclarationId,
}

impl Default for StructuralUniverseIds {
    fn default() -> Self {
        Self::new()
    }
}

impl StructuralUniverseIds {
    pub fn new() -> Self {
        let structural = universe_module(&["reflect", "structural"]);
        Self {
            product: DeclarationId::new(structural.clone(), "Product".into()),
            ordered_product: DeclarationId::new(structural.clone(), "OrderedProduct".into()),
            unordered_product: DeclarationId::new(structural.clone(), "UnorderedProduct".into()),
            sum: DeclarationId::new(structural.clone(), "Sum".into()),

            product_kind: DeclarationId::new(structural.clone(), "ProductKind".into()),
            product_shape: DeclarationId::new(structural.clone(), "ProductShape".into()),
            ordered_tail: DeclarationId::new(structural.clone(), "OrderedTail".into()),
            ordered_shape: DeclarationId::new(structural.clone(), "OrderedShape".into()),

            presence: DeclarationId::new(structural.clone(), "Presence".into()),
            field_info: DeclarationId::new(structural.clone(), "FieldInfo".into()),
            product_field: DeclarationId::new(structural.clone(), "ProductField".into()),
            unordered_tail: DeclarationId::new(structural.clone(), "UnorderedTail".into()),
            unordered_shape: DeclarationId::new(structural.clone(), "UnorderedShape".into()),
            field_lookup: DeclarationId::new(structural.clone(), "FieldLookup".into()),
            unordered_shape_view: DeclarationId::new(structural.clone(), "UnorderedShapeView".into()),

            variant: DeclarationId::new(structural, "Variant".into()),
        }
    }

    pub fn is_structural_capability(&self, decl: &DeclarationId) -> bool {
        decl == &self.product || decl == &self.ordered_product || decl == &self.unordered_product || decl == &self.sum
    }

    pub fn is_canonical_structural_capability(decl: &DeclarationId) -> bool {
        static IDS: std::sync::OnceLock<StructuralUniverseIds> = std::sync::OnceLock::new();
        IDS.get_or_init(StructuralUniverseIds::new).is_structural_capability(decl)
    }
}

/// Canonical Universe declarations that own typed-dispatch evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchUniverseIds {
    pub behavioral: DeclarationId,
    pub protocol: DeclarationId,
    pub call_shape: DeclarationId,
    pub responds: DeclarationId,
    pub understands: DeclarationId,
    pub accepts: DeclarationId,
    pub applies: DeclarationId,
    pub call_key: DeclarationId,
    pub call_site: DeclarationId,
    pub call: DeclarationId,
    pub arm_of: DeclarationId,
    pub intercepted: DeclarationId,
    /// Compiler-derived mapping provenance of an exposed transformed arm
    /// (`MappedArmOf<S, FA, FR>`, XFORM-CORRESPONDENCE).
    pub mapped_arm_of: DeclarationId,
    /// VM-constructed transformation capability `Transformation`.
    pub transformation: DeclarationId,
    /// VM-constructed typed-interception capability `Invocation`.
    pub invocation: DeclarationId,
    /// Canonical ordinary typed-interception handler trait.
    ///
    /// This trait is user-implementable and therefore is not a sealed
    /// compiler-derived dispatch capability.
    pub interceptor: DeclarationId,
    /// Canonical result-transforming typed-interception handler trait.
    ///
    /// This trait is user-implementable and therefore is not a sealed
    /// compiler-derived dispatch capability.
    pub transformer: DeclarationId,
}

impl Default for DispatchUniverseIds {
    fn default() -> Self {
        Self::new()
    }
}

impl DispatchUniverseIds {
    pub fn new() -> Self {
        let module = universe_module(&["callable", "dispatch"]);
        Self {
            behavioral: DeclarationId::new(module.clone(), "Behavioral".into()),
            protocol: DeclarationId::new(module.clone(), "Protocol".into()),
            call_shape: DeclarationId::new(module.clone(), "CallShape".into()),
            responds: DeclarationId::new(module.clone(), "Responds".into()),
            understands: DeclarationId::new(module.clone(), "Understands".into()),
            accepts: DeclarationId::new(module.clone(), "Accepts".into()),
            applies: DeclarationId::new(module.clone(), "Applies".into()),
            call_key: DeclarationId::new(module.clone(), "CallKey".into()),
            call_site: DeclarationId::new(module.clone(), "CallSite".into()),
            call: DeclarationId::new(module.clone(), "Call".into()),
            arm_of: DeclarationId::new(module.clone(), "ArmOf".into()),
            intercepted: DeclarationId::new(module.clone(), "Intercepted".into()),
            mapped_arm_of: DeclarationId::new(module.clone(), "MappedArmOf".into()),
            transformation: DeclarationId::new(module.clone(), "Transformation".into()),
            invocation: DeclarationId::new(module.clone(), "Invocation".into()),
            interceptor: DeclarationId::new(module.clone(), "Intercept".into()),
            transformer: DeclarationId::new(module, "TransformSend".into()),
        }
    }

    pub fn is_dispatch_capability(&self, decl: &DeclarationId) -> bool {
        decl == &self.behavioral
            || decl == &self.protocol
            || decl == &self.call_shape
            || decl == &self.responds
            || decl == &self.understands
            || decl == &self.accepts
            || decl == &self.applies
            || decl == &self.call_site
            || decl == &self.call
            || decl == &self.arm_of
            || decl == &self.intercepted
            || decl == &self.mapped_arm_of
    }

    pub fn is_canonical_dispatch_capability(decl: &DeclarationId) -> bool {
        static IDS: std::sync::OnceLock<DispatchUniverseIds> = std::sync::OnceLock::new();
        IDS.get_or_init(DispatchUniverseIds::new).is_dispatch_capability(decl)
    }

    /// Returns true for the canonical user-implementable interception handler
    /// traits whose around requirement carries the Site/Arm generic roles.
    pub fn is_interception_handler_trait(&self, decl: &DeclarationId) -> bool {
        decl == &self.interceptor || decl == &self.transformer
    }

    pub fn is_canonical_interception_handler_trait(decl: &DeclarationId) -> bool {
        static IDS: std::sync::OnceLock<DispatchUniverseIds> = std::sync::OnceLock::new();
        IDS.get_or_init(DispatchUniverseIds::new).is_interception_handler_trait(decl)
    }
}

#[cfg(test)]
mod dispatch_identity_tests {
    use super::{DispatchUniverseIds, universe_module};
    use crate::identity::DeclarationId;
    use telos_modules::identity::{ModulePath, ResolvedProjectId};

    #[test]
    fn compiler_owned_dispatch_capabilities_use_full_universe_identity() {
        let ids = DispatchUniverseIds::new();
        for name in [
            "Behavioral",
            "Protocol",
            "CallShape",
            "Responds",
            "Understands",
            "Accepts",
            "Applies",
            "CallSite",
            "Call",
            "ArmOf",
            "Intercepted",
            "MappedArmOf",
        ] {
            let canonical = DeclarationId::new(universe_module(&["callable", "dispatch"]), name.into());
            assert!(ids.is_dispatch_capability(&canonical), "{name}");

            let same_project_other_module = DeclarationId::new(universe_module(&["type", "other_dispatch"]), name.into());
            assert!(!ids.is_dispatch_capability(&same_project_other_module), "{name} in another Universe module");

            let other_project = DeclarationId::new(
                telos_modules::identity::ModuleId::resolved(ResolvedProjectId::from_raw(9), ModulePath::root()),
                name.into(),
            );
            assert!(!ids.is_dispatch_capability(&other_project), "{name} in another project");
        }
        assert!(!ids.is_dispatch_capability(&ids.call_key));
        assert!(!ids.is_dispatch_capability(&ids.transformation));
        assert!(!ids.is_dispatch_capability(&ids.interceptor));
        assert!(!ids.is_dispatch_capability(&ids.transformer));
        assert!(ids.is_interception_handler_trait(&ids.interceptor));
        assert!(ids.is_interception_handler_trait(&ids.transformer));
        assert!(!ids.is_interception_handler_trait(&ids.call));
    }

    #[test]
    fn runtime_test_carrier_operation_requires_canonical_identity() {
        use super::{RuntimeTestCarrierOperation, runtime_test_carrier_operation};
        use crate::identity::{CallableId, DispatchSide};
        use telos_common::selector::{Selector, SelectorSlot};

        let builtins = crate::typing_builtins::TypingBuiltins::shared().expect("canonical typing builtins");
        let as_test = Selector::getter("asTest").unwrap();
        let admits = Selector::method("admits", [SelectorSlot::Positional]).unwrap();
        let narrow = Selector::method("narrow", [SelectorSlot::Positional]).unwrap();

        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(builtins.subtype_of.clone(), as_test.clone(), DispatchSide::Instance)),
            Some((RuntimeTestCarrierOperation::AsTest, builtins.subtype_of.clone()))
        );
        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(builtins.test_of.clone(), admits.clone(), DispatchSide::Instance)),
            Some((RuntimeTestCarrierOperation::Admits, builtins.test_of.clone()))
        );
        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(builtins.test_of.clone(), narrow.clone(), DispatchSide::Instance)),
            Some((RuntimeTestCarrierOperation::Narrow, builtins.test_of.clone()))
        );

        // Class-side, wrong owner, and forged user spellings must never authorize.
        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(builtins.subtype_of.clone(), as_test.clone(), DispatchSide::Class)),
            None
        );
        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(builtins.test_of.clone(), as_test.clone(), DispatchSide::Instance)),
            None
        );
        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(builtins.meta.clone(), admits.clone(), DispatchSide::Instance)),
            None
        );
        let forged_test_of = DeclarationId::new(
            telos_modules::identity::ModuleId::resolved(ResolvedProjectId::from_raw(7), ModulePath::root()),
            "TestOf".into(),
        );
        let forged_subtype_of = DeclarationId::new(universe_module(&["other"]), "SubtypeOf".into());
        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(forged_test_of, admits, DispatchSide::Instance)),
            None
        );
        assert_eq!(
            runtime_test_carrier_operation(&CallableId::method(forged_subtype_of, as_test, DispatchSide::Instance)),
            None
        );
    }
}
