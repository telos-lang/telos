//! Compiler-issued attribute hook contexts and staged hook execution
//! (attributes spec: `developer-api.md` §4–§13, `verification.md` §17.1).
//!
//! A privileged hook (`deriveLayout`, `deriveImplementation`, `bind`,
//! `bindClass`, `register`) is one static application of the attribute
//! type's protocol witness, under its own fresh budget, with two
//! compiler-issued arguments: the attributed declaration's target handle and
//! the phase context. Both are zero-component `internal()` data values of
//! `universe.attribute`; source code cannot construct them.
//!
//! Context operations are *staged effects*, not `const native` calls. The
//! static evaluator recognizes their exact canonical callables
//! ([`context_operation`]) and hands them to the active
//! [`AttributeEffectHost`]; with no host (any ordinary static evaluation) the
//! call fails closed. Effects are never memoized: an evaluator with a host
//! disables its call memo, so a repeated helper call issues its effects again.
//!
//! The recorded [`StagedHookEffect`]s are a semantic product; compiler
//! elaboration replays them into its declaration transaction, which owns all
//! cross-application validation (conflicts, pending providers, layout keys).

use crate::attribute_staging::{PrivilegedProtocol, TargetView, TargetViewKind};
use crate::declarations::DeclarationTypeTable;
use crate::identity::{CallableId, DataConstructorId, DeclarationId, DispatchSide};
use crate::static_value::{StaticValueData, StaticValueRef, StaticValueStore};
use crate::types::id::{TypeId, TypeParameterId};
use crate::types::store::TypeStore;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use telos_common::range::SourceRange;
use telos_common::selector::Selector;

/// One compiler-issued context operation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeContextOperation {
    /// `*Context.reject(_)`.
    Reject,
    /// `LayoutContext.reserve<T>(_)`.
    Reserve,
    /// `LayoutContext.represent(_, using:)`.
    Represent,
    /// `ImplementationContext.layout<T>(_)`.
    ImplementationLayout,
    /// `DynamicContext.layout<T>(_)` / `DynamicClassContext.layout<T>(_)`.
    DynamicLayout,
    /// `ImplementationContext.transform(_, using:)`.
    Transform,
    /// `ImplementationContext.transformGetter(_, using:)`.
    TransformGetter,
    /// `ImplementationContext.transformSetter(_, using:)`.
    TransformSetter,
    /// `ImplementationContext.provide(_, using:)`.
    Provide,
    /// `ImplementationContext.provideGetter(_, using:)`.
    ProvideGetter,
    /// `DynamicContext.intercept(_)`.
    Intercept,
    /// `DynamicClassContext.interceptAll(_)`.
    InterceptAll,
    /// `RegistrationContext.publish(_, _, metadata:)`.
    Publish,
}

/// Context type of each privileged protocol phase.
pub const fn context_type_name(protocol: PrivilegedProtocol) -> &'static str {
    match protocol {
        PrivilegedProtocol::Layout => "LayoutContext",
        PrivilegedProtocol::Implementation => "ImplementationContext",
        PrivilegedProtocol::Dynamic => "DynamicContext",
        PrivilegedProtocol::DynamicClass => "DynamicClassContext",
        PrivilegedProtocol::Registration => "RegistrationContext",
    }
}

/// Encoded selector of each protocol's single hook requirement.
pub const fn hook_selector(protocol: PrivilegedProtocol) -> &'static str {
    match protocol {
        PrivilegedProtocol::Layout => "deriveLayout(_,_)",
        PrivilegedProtocol::Implementation => "deriveImplementation(_,_)",
        PrivilegedProtocol::Dynamic => "bind(_,_)",
        PrivilegedProtocol::DynamicClass => "bindClass(_,_)",
        PrivilegedProtocol::Registration => "register(_,_)",
    }
}

/// Canonical `universe.attribute` declaration named `name`.
pub fn attribute_declaration(name: &str) -> DeclarationId {
    DeclarationId::new(crate::core_surface::universe_module(&["attribute"]), name.into())
}

const ROWS: &[(&str, &str, AttributeContextOperation)] = {
    use AttributeContextOperation as Op;
    &[
        ("LayoutContext", "reserve(_)", Op::Reserve),
        ("LayoutContext", "represent(_,using)", Op::Represent),
        ("LayoutContext", "representComponent(_,using)", Op::Represent),
        ("LayoutContext", "reject(_)", Op::Reject),
        ("ImplementationContext", "layout(_)", Op::ImplementationLayout),
        ("ImplementationContext", "transform(_,using)", Op::Transform),
        ("ImplementationContext", "transformGetter(_,using)", Op::TransformGetter),
        ("ImplementationContext", "transformSetter(_,using)", Op::TransformSetter),
        ("ImplementationContext", "provide(_,using)", Op::Provide),
        ("ImplementationContext", "provideGetter(_,using)", Op::ProvideGetter),
        ("ImplementationContext", "reject(_)", Op::Reject),
        ("DynamicContext", "layout(_)", Op::DynamicLayout),
        ("DynamicContext", "intercept(_)", Op::Intercept),
        ("DynamicContext", "reject(_)", Op::Reject),
        ("DynamicClassContext", "layout(_)", Op::DynamicLayout),
        ("DynamicClassContext", "interceptAll(_)", Op::InterceptAll),
        ("DynamicClassContext", "reject(_)", Op::Reject),
        ("RegistrationContext", "publish(_,_,metadata)", Op::Publish),
        ("RegistrationContext", "reject(_)", Op::Reject),
    ]
};

fn registry() -> &'static BTreeMap<CallableId, (PrivilegedProtocol, AttributeContextOperation)> {
    static REGISTRY: OnceLock<BTreeMap<CallableId, (PrivilegedProtocol, AttributeContextOperation)>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut registry = BTreeMap::new();
        for (owner, selector, operation) in ROWS {
            let protocol = PrivilegedProtocol::ALL
                .into_iter()
                .find(|protocol| context_type_name(*protocol) == *owner)
                .expect("every context row names a phase context");
            let selector = Selector::try_decode_exact(selector).expect("canonical context selector");
            registry.insert(
                CallableId::new(attribute_declaration(owner), selector, DispatchSide::Instance),
                (protocol, *operation),
            );
        }
        registry
    })
}

/// The staged context operation of an exact canonical callable, with the
/// phase whose context declares it. Only the registered Universe callable
/// authorizes the effect.
pub fn context_operation(callable: &CallableId) -> Option<(PrivilegedProtocol, AttributeContextOperation)> {
    registry().get(callable).copied()
}

/// Wrapper frame shape of an implementation-tier effect.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum WrapperFrame {
    /// General callable frame (`ImplementationInvocation` / `DerivedInvocation`).
    Callable,
    /// Getter frame.
    Getter,
    /// Setter frame (transforms only).
    Setter,
}

/// Checked specialization authority of one compiler-issued context call.
///
/// The static evaluator closes the context operation over the hook's active
/// caller environment before the effect is recorded. Runtime lowering must
/// consume this evidence rather than re-solving the wrapper/provider protocol
/// from names or selectors.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StagedCallEvidence {
    /// Concrete callee generic bindings after caller substitution and
    /// normalization.
    pub type_bindings: Box<[(TypeParameterId, TypeId)]>,
    /// Canonical conformance obligations discharged at the call site, paired
    /// with the exact proof selected by semantic checking.
    pub conformances: Box<
        [(
            crate::generic_evidence::GenericConformanceKey,
            crate::generic_evidence::GenericConformanceEvidence,
        )],
    >,
}

/// One normalized context effect recorded by a hook. Every effect targets the
/// application's own declaration: a hook can obtain no other target handle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StagedHookEffect {
    /// `reserve<T>(key)`.
    Reserve {
        /// Application-local slot key.
        key: Box<str>,
        /// Logical slot type `T`.
        logical: TypeId,
    },
    /// `represent(storage, using:)`.
    Represent {
        /// Static representation value.
        representation: StaticValueRef,
        /// Checked StorageRepresentation call authority.
        evidence: StagedCallEvidence,
    },
    /// `layout<T>(key)` from the implementation or dynamic phase.
    LayoutLookup {
        /// Requested key.
        key: Box<str>,
        /// Requested logical type `T`.
        logical: TypeId,
    },
    /// `transform*`.
    Transform {
        /// Frame shape.
        frame: WrapperFrame,
        /// Static transformer value.
        transformer: StaticValueRef,
        /// Checked transform-protocol call authority.
        evidence: StagedCallEvidence,
    },
    /// `provide*`.
    Provide {
        /// Frame shape.
        frame: WrapperFrame,
        /// Static body value.
        body: StaticValueRef,
        /// Checked body-provider protocol call authority.
        evidence: StagedCallEvidence,
    },
    /// `intercept` / `interceptAll`.
    Intercept {
        /// Whether the interceptor is class-wide.
        class_wide: bool,
        /// Static interceptor value.
        interceptor: StaticValueRef,
        /// Checked declaration-interceptor call authority.
        evidence: StagedCallEvidence,
    },
    /// `publish(key, target, metadata:)`.
    Publish {
        /// Static registration key.
        key: StaticValueRef,
        /// Static registration metadata.
        metadata: StaticValueRef,
        /// Closed K/M type bindings of the typed publish operation.
        evidence: StagedCallEvidence,
    },
}

/// Terminal state of one hook execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HookOutcome {
    /// The hook returned; its effects in issue order.
    Completed(Box<[StagedHookEffect]>),
    /// The hook called `reject(message)`.
    Rejected(Box<str>),
    /// The hook could not be executed statically.
    Failed(Box<str>),
}

/// One executed hook of one application.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagedHook {
    /// The executed protocol phase.
    pub protocol: PrivilegedProtocol,
    /// Its outcome.
    pub outcome: HookOutcome,
}

/// One staged context call presented to the effect host.
#[derive(Clone, Copy, Debug)]
pub struct ContextCall<'c> {
    /// The exact context callable.
    pub callable: &'c CallableId,
    /// Phase whose context declares the operation.
    pub protocol: PrivilegedProtocol,
    /// The operation.
    pub operation: AttributeContextOperation,
    /// The context receiver.
    pub receiver: Option<StaticValueRef>,
    /// Evaluated arguments in parameter order.
    pub arguments: &'c [StaticValueRef],
    /// Checked call result type, closed over the caller environment.
    pub result_type: Option<TypeId>,
    /// Closed checked generic/conformance authority for this context call.
    pub evidence: &'c StagedCallEvidence,
    /// Call-site span.
    pub range: SourceRange,
}

/// Why the effect host refused a context call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContextCallFailure {
    /// `reject(message)`.
    Rejected(Box<str>),
    /// The call was not a valid effect of the running hook.
    Misuse(Box<str>),
}

/// Receives the staged context operations of one running hook.
pub trait AttributeEffectHost {
    /// Records `call` and returns the operation's static result value.
    fn apply(&mut self, call: ContextCall<'_>, values: &mut StaticValueStore, types: &TypeStore) -> Result<StaticValueRef, ContextCallFailure>;
}

/// Interns a zero-component handle value of the `universe.attribute` data
/// type whose applied type is `ty`.
pub fn intern_handle(values: &mut StaticValueStore, types: &TypeStore, ty: TypeId) -> Option<StaticValueRef> {
    let owner = types.nominal_origin_declaration(ty)?.clone();
    values
        .intern_data_reconstructed(owner.clone(), DataConstructorId::new(owner), ty, Vec::new())
        .ok()
}

/// Records the effects of one hook invocation.
#[derive(Debug)]
pub struct HookRecorder {
    application_id: crate::attribute_analysis::AttributeApplicationId,
    protocol: PrivilegedProtocol,
    context: StaticValueRef,
    target: StaticValueRef,
    target_kind: TargetViewKind,
    effects: Vec<StagedHookEffect>,
}

impl HookRecorder {
    /// A recorder for one `protocol` hook with the issued handles.
    pub fn new(
        application_id: crate::attribute_analysis::AttributeApplicationId,
        protocol: PrivilegedProtocol,
        context: StaticValueRef,
        target: StaticValueRef,
        target_kind: TargetViewKind,
    ) -> Self {
        Self {
            application_id,
            protocol,
            context,
            target,
            target_kind,
            effects: Vec::new(),
        }
    }

    /// The recorded effects in issue order.
    pub fn into_effects(self) -> Box<[StagedHookEffect]> {
        self.effects.into()
    }
}

fn symbol_text(values: &StaticValueStore, value: StaticValueRef) -> Option<Box<str>> {
    match values.get(value).ok()? {
        StaticValueData::Symbol(id) => values.get_symbol(*id).map(Into::into),
        _ => None,
    }
}

/// Second type argument of an applied slot type `LayoutSlot<R, T>`.
fn slot_logical(types: &TypeStore, ty: Option<TypeId>) -> Option<TypeId> {
    let (_, arguments) = types.applied_nominal_parts(ty?)?;
    arguments.get(1).copied()
}

impl AttributeEffectHost for HookRecorder {
    fn apply(&mut self, call: ContextCall<'_>, values: &mut StaticValueStore, types: &TypeStore) -> Result<StaticValueRef, ContextCallFailure> {
        use AttributeContextOperation as Op;
        let misuse = |reason: &str| ContextCallFailure::Misuse(reason.into());
        if call.protocol != self.protocol {
            return Err(misuse("context operation of another phase"));
        }
        if call.receiver != Some(self.context) {
            return Err(misuse("context is not the one issued to this hook"));
        }
        let argument = |index: usize| call.arguments.get(index).copied().ok_or_else(|| misuse("missing operand"));
        let target_is_issued = |value: StaticValueRef| {
            if value == self.target {
                Ok(())
            } else {
                Err(misuse("target is not this hook's declaration"))
            }
        };
        let effect = match call.operation {
            Op::Reject => {
                let message = argument(0)?;
                let text = match values.get(message) {
                    Ok(StaticValueData::String(id)) => values.get_string(*id).map(Into::into).unwrap_or_else(|| "rejected".into()),
                    _ => "rejected".into(),
                };
                return Err(ContextCallFailure::Rejected(text));
            }
            Op::Reserve | Op::ImplementationLayout | Op::DynamicLayout => {
                let key_value = argument(0)?;
                let key = symbol_text(values, key_value).ok_or_else(|| misuse("slot key is not a static Symbol"))?;
                let logical = slot_logical(types, call.result_type).ok_or_else(|| misuse("slot type is not closed"))?;
                let result_type = call.result_type.ok_or_else(|| misuse("slot type is not closed"))?;
                let class = if call.operation == Op::DynamicLayout {
                    "DynamicLayoutSlot"
                } else {
                    "LayoutSlot"
                };
                if types.nominal_origin_declaration(result_type) != Some(&attribute_declaration(class)) {
                    return Err(misuse("invalid layout slot result type"));
                }
                let slot = values.intern_layout_slot(self.application_id.clone(), &key, result_type);
                let effect = match call.operation {
                    Op::Reserve => StagedHookEffect::Reserve { key, logical },
                    _ => StagedHookEffect::LayoutLookup { key, logical },
                };
                self.effects.push(effect);
                return Ok(slot);
            }
            Op::Represent => {
                target_is_issued(argument(0)?)?;
                let result_type = call.result_type.ok_or_else(|| misuse("physical storage result type is not closed"))?;
                if types.nominal_origin_declaration(result_type) != Some(&attribute_declaration("PhysicalStorage")) {
                    return Err(misuse("invalid physical storage result type"));
                }
                let result = intern_handle(values, types, result_type).ok_or_else(|| misuse("physical storage handle could not be formed"))?;
                self.effects.push(StagedHookEffect::Represent {
                    representation: argument(1)?,
                    evidence: call.evidence.clone(),
                });
                return Ok(result);
            }
            Op::Transform | Op::TransformGetter | Op::TransformSetter => {
                target_is_issued(argument(0)?)?;
                let frame = match call.operation {
                    Op::Transform => WrapperFrame::Callable,
                    Op::TransformGetter => WrapperFrame::Getter,
                    _ => WrapperFrame::Setter,
                };
                StagedHookEffect::Transform {
                    frame,
                    transformer: argument(1)?,
                    evidence: call.evidence.clone(),
                }
            }
            Op::Provide | Op::ProvideGetter => {
                target_is_issued(argument(0)?)?;
                let frame = match (call.operation, self.target_kind) {
                    (Op::Provide, TargetViewKind::PendingCallable) => WrapperFrame::Callable,
                    (Op::ProvideGetter, TargetViewKind::PendingGetter) => WrapperFrame::Getter,
                    _ => return Err(misuse("provider operation requires the matching pending declaration target")),
                };
                StagedHookEffect::Provide {
                    frame,
                    body: argument(1)?,
                    evidence: call.evidence.clone(),
                }
            }
            Op::Intercept | Op::InterceptAll => StagedHookEffect::Intercept {
                class_wide: call.operation == Op::InterceptAll,
                interceptor: argument(0)?,
                evidence: call.evidence.clone(),
            },
            Op::Publish => {
                target_is_issued(argument(1)?)?;
                StagedHookEffect::Publish {
                    key: argument(0)?,
                    metadata: argument(2)?,
                    evidence: call.evidence.clone(),
                }
            }
        };
        self.effects.push(effect);
        Ok(values.intern_unit())
    }
}

/// The hook witness callable of `protocol` in one exact conformance proof.
pub fn hook_callable(protocol: PrivilegedProtocol, evidence: &crate::impls::ConformanceEvidence) -> Option<CallableId> {
    let requirement = crate::traits::TraitRequirementId {
        owner: protocol.declaration(),
        selector: Selector::try_decode_exact(hook_selector(protocol)).ok()?,
        side: DispatchSide::Instance,
    };
    match evidence.requirements.get(&requirement)? {
        crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
        | crate::impls::RequirementSelectionTemplate::TraitDefault { callable } => Some(callable.clone()),
        crate::impls::RequirementSelectionTemplate::InherentCallable {
            callable,
            conditional_impl: None,
            ..
        } => Some(callable.clone()),
        _ => None,
    }
}

/// Applied context type of `protocol` for host `R` and the selected view.
pub fn context_type(
    types: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    protocol: PrivilegedProtocol,
    host: TypeId,
    view: &TargetView,
) -> Option<TypeId> {
    let origin = declarations.form(&attribute_declaration(context_type_name(protocol)))?;
    let arguments: Vec<TypeId> = match protocol {
        PrivilegedProtocol::Layout | PrivilegedProtocol::Implementation | PrivilegedProtocol::Dynamic => vec![host, view.ty],
        PrivilegedProtocol::DynamicClass => vec![host],
        PrivilegedProtocol::Registration => vec![view.ty],
    };
    types.apply_type_form(origin, &arguments).ok()
}

#[cfg(test)]
mod tests {
    use crate::DataComponentId;
    use super::*;

    #[test]
    fn every_row_is_registered_once() {
        assert_eq!(registry().len(), ROWS.len());
    }

    #[test]
    fn context_operation_requires_the_exact_callable() {
        let (callable, expected) = registry().first_key_value().unwrap();
        assert_eq!(context_operation(callable), Some(*expected));
        assert_eq!(context_operation(&callable.with_local(crate::identity::CallableLocalId(1))), None);
    }

    #[test]
    fn user_declarations_are_not_contexts() {
        let user = DeclarationId::new(crate::core_surface::universe_module(&["other"]), "LayoutContext".into());
        let callable = CallableId::method(user, Selector::try_decode_exact("reserve(_)").unwrap(), DispatchSide::Instance);
        assert!(context_operation(&callable).is_none());
    }

    #[test]
    fn component_representation_rejects_a_different_target() {
        let owner = DeclarationId::new(crate::core_surface::universe_module(&["test"]), "Packet".into());
        let application = crate::attribute_analysis::AttributeApplicationId {
            owner: crate::attribute_analysis::AttributeOwnerId::DataComponent(DataComponentId::new(owner.clone(), 0)),
            declaration: owner,
            name: "Packed".into(),
            occurrence: 0,
        };
        let mut values = StaticValueStore::new();
        let context = values.intern_int(1);
        let issued = values.intern_int(2);
        let other = values.intern_int(3);
        let representation = values.intern_int(4);
        let mut recorder = HookRecorder::new(application, PrivilegedProtocol::Layout, context, issued, TargetViewKind::DataComponent);
        let callable = CallableId::method(
            attribute_declaration("LayoutContext"),
            Selector::try_decode_exact("representComponent(_,using)").unwrap(),
            DispatchSide::Instance,
        );
        let (protocol, operation) = context_operation(&callable).expect("component operation is registered");
        let evidence = StagedCallEvidence::default();
        let result = recorder.apply(
            ContextCall {
                callable: &callable,
                protocol,
                operation,
                receiver: Some(context),
                arguments: &[other, representation],
                result_type: None,
                evidence: &evidence,
                range: SourceRange::default(),
            },
            &mut values,
            &TypeStore::new(),
        );
        assert_eq!(result, Err(ContextCallFailure::Misuse("target is not this hook's declaration".into())));
        assert!(recorder.into_effects().is_empty());
    }
}
