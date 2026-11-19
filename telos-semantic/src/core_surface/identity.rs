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

/// Returns declaration identity owned by canonical Universe source module.
pub fn universe_declaration(key: UniverseKey) -> DeclarationId {
    DeclarationId::new(universe_module(key.source_path()), key.name().into())
}

/// Whether `callable` is a generated-proxy creation callable of Universe:
/// `Proxy(of:via:)`, `Proxy.transforming(target:via:)` or
/// `Capability.attenuate(_)`.
///
/// Identity is by Universe declaration, dispatch side and encoded selector,
/// never by name text. Each such callable takes its proxy target as its
/// first value parameter (PROXY-TARGET-NOT-DYNAMIC applies to it).
pub fn is_proxy_creation_callable(callable: &crate::identity::CallableId) -> bool {
    proxy_of_target_parameter(callable).is_some()
        || attenuation_surface_parameter(callable).is_some()
        || proxy_transforming_callable(callable)
}

/// Whether `callable` is the class-side member `selector` of the Universe
/// declaration `key`.
fn class_member_of(callable: &crate::identity::CallableId, key: UniverseKey, selector: &str) -> bool {
    let crate::identity::CallableOwnerId::Declaration(owner) = &callable.owner else {
        return false;
    };
    owner == &universe_declaration(key) && callable.side == crate::identity::DispatchSide::Class && callable.selector.encode() == selector
}

/// Index of the target type parameter `T` of `Proxy<T, I>(of:via:)`,
/// identified by Universe identity.
///
/// The promised surface of the generated proxy is `T::Surface` at the
/// creating call (PROXY-SHAPE-FROM-S). Unlike attenuation's `P`, `T` stays a
/// runtime generic argument.
pub fn proxy_of_target_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    class_member_of(callable, UniverseKey::Proxy, "call(of,via)").then_some(0)
}

/// Index of the transform parameter `F: Type -> Type` of
/// `Proxy.transforming<T, F, X>(target:via:)`, identified by Universe identity.
///
/// `F` is the result map of the generated surface `T::Surface::MapResults<F>`.
/// It is creation evidence: lowering exports its closed runtime form on the
/// creating send so the generated proxy can ground the canonical result-only
/// `Rekey` law against each selected source arm.
pub fn proxy_transform_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    proxy_transforming_callable(callable).then_some(1)
}

/// Index of the target parameter `T` of a generated-proxy creation callable
/// that wraps a target with a handler: `Proxy(of:via:)` or
/// `Proxy.transforming(target:via:)`. The promised source surface is
/// `T::Surface` (PROXY-SHAPE-FROM-S).
pub fn proxy_handler_target_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    proxy_of_target_parameter(callable).or_else(|| proxy_transforming_callable(callable).then_some(0))
}

fn proxy_transforming_callable(callable: &crate::identity::CallableId) -> bool {
    class_member_of(callable, UniverseKey::Proxy, "transforming(target,via)")
}

/// Index of the creation-evidence surface parameter `P` of
/// `Capability.attenuate<P, T>(_)`, identified by Universe identity.
///
/// `P` is static-only: lowering projects it to the proxy's selector set and it
/// never becomes a runtime generic argument.
pub fn attenuation_surface_parameter(callable: &crate::identity::CallableId) -> Option<u32> {
    class_member_of(callable, UniverseKey::Capability, "attenuate(_)").then_some(0)
}

/// The surface row of `surface` when its required selector set is fixed at
/// the creating call site, as generated-proxy shape needs (CAP-CLOSED,
/// PROXY-SHAPE-FROM-S).
///
/// The row must be a structural surface whose tail is neither a row parameter
/// nor a projection and which has no required rest entry: those leave the
/// selector set open, so no finite stub set exists. Entry signatures may
/// still mention method-local binders; they do not change the selector set.
/// Checker and lowering share this predicate, so every call the checker
/// accepts is one lowering can project.
pub fn ground_attenuation_surface(store: &crate::types::store::TypeStore, surface: crate::types::id::TypeId) -> Option<crate::types::id::SurfaceRowId> {
    use crate::types::store::{SurfaceRowTail, TypeData};
    let (TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id)) = store.get(surface) else {
        return None;
    };
    let row = store.surface_row(*row_id);
    let open_tail = matches!(row.tail, SurfaceRowTail::Parameter(_) | SurfaceRowTail::Projection(_));
    (!open_tail && row.rest_entries.iter().all(|rest| rest.optional)).then_some(*row_id)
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
            pack: universe_declaration(UniverseKey::Pack),
            function: universe_declaration(UniverseKey::Function),
            closure: universe_declaration(UniverseKey::Closure),
            option: universe_declaration(UniverseKey::Option),
            result: universe_declaration(UniverseKey::Result),
            ordering: universe_declaration(UniverseKey::Ordering),
            unsupported: DeclarationId::new(universe_module(&["feature", "unsupported"]), "Unsupported".into()),
            unimplemented: DeclarationId::new(universe_module(&["diagnostic", "unimplemented"]), "Unimplemented".into()),
            type_error: DeclarationId::new(universe_module(&["diagnostic", "type_error"]), "TypeError".into()),
            type_check_site: DeclarationId::new(universe_module(&["diagnostic", "type_error"]), "TypeCheckSite".into()),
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
    /// Intrinsic arm-correspondence type constructor used by typed interception.
    ///
    /// This is an intrinsic type identity, not a trait capability and therefore
    /// is intentionally excluded from is_dispatch_capability.
    pub rekey: DeclarationId,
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
            rekey: DeclarationId::new(module.clone(), "Rekey".into()),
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
    }

    pub fn is_canonical_dispatch_capability(decl: &DeclarationId) -> bool {
        static IDS: std::sync::OnceLock<DispatchUniverseIds> = std::sync::OnceLock::new();
        IDS.get_or_init(DispatchUniverseIds::new).is_dispatch_capability(decl)
    }

    /// Returns true only for the canonical Universe Rekey intrinsic type.
    ///
    /// Rekey is compiler-owned dispatch identity but is not a trait, so it must
    /// not participate in the explicit-impl sealing predicate above.
    pub fn is_rekey(&self, decl: &DeclarationId) -> bool {
        decl == &self.rekey
    }

    pub fn is_canonical_rekey(decl: &DeclarationId) -> bool {
        static IDS: std::sync::OnceLock<DispatchUniverseIds> = std::sync::OnceLock::new();
        IDS.get_or_init(DispatchUniverseIds::new).is_rekey(decl)
    }

    /// Returns true for the canonical user-implementable interception handler
    /// traits whose around requirement carries the Site/Arm generic roles.
    pub fn is_interception_handler_trait(&self, decl: &DeclarationId) -> bool {
        decl == &self.interceptor || decl == &self.transformer
    }

    pub fn is_canonical_interception_handler_trait(decl: &DeclarationId) -> bool {
        static IDS: std::sync::OnceLock<DispatchUniverseIds> = std::sync::OnceLock::new();
        IDS.get_or_init(DispatchUniverseIds::new)
            .is_interception_handler_trait(decl)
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
        assert!(!ids.is_dispatch_capability(&ids.rekey));
        assert!(!ids.is_dispatch_capability(&ids.interceptor));
        assert!(!ids.is_dispatch_capability(&ids.transformer));
        assert!(ids.is_rekey(&ids.rekey));
        assert!(!ids.is_rekey(&ids.call_key));
        assert!(ids.is_interception_handler_trait(&ids.interceptor));
        assert!(ids.is_interception_handler_trait(&ids.transformer));
        assert!(!ids.is_interception_handler_trait(&ids.call));

        let rekey_other_module =
            DeclarationId::new(universe_module(&["type", "other_dispatch"]), "Rekey".into());
        assert!(!ids.is_rekey(&rekey_other_module));
    }
}
