//! Canonical semantic diagnostics shared between compiler and LSP.

use telos_common::range::SourceRange;
use telos_modules::identity::ModuleId;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LintCode {
    /// Use of a declaration, callable, variant, or field marked `@deprecated`.
    Deprecated,
    /// `dbg(...)` call retained in `CompileMode::Release` or `CompileMode::Unchecked`.
    DbgInRelease,
}

impl LintCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Deprecated => "lint.deprecated",
            Self::DbgInRelease => "lint.dbg_in_release",
        }
    }

    pub fn from_stable_code(code: &str) -> Option<Self> {
        match code {
            "lint.deprecated" => Some(Self::Deprecated),
            "lint.dbg_in_release" => Some(Self::DbgInRelease),
            _ => None,
        }
    }
}

impl std::fmt::Display for LintCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DiagnosticCode {
    BindingInitializerMismatch,
    BindingRedeclared,
    ConstWithoutInitializer,
    UninitializedBindingRead,
    AssignmentToImmutable,
    StaticObjectMutation,
    AssignmentMismatch,
    ReturnMismatch,
    ExistentialEscape,
    ArgumentMismatch,
    GenericInferenceConflict,
    GenericInferenceUnderconstrained,
    GenericInferenceAmbiguous,
    GenericConstraintUnsatisfied,
    /// A generated-proxy creation call whose target is statically `Dynamic`
    /// (PROXY-TARGET-NOT-DYNAMIC).
    ProxyTargetDynamic,
    /// A `Capability.attenuate` call whose surface `P` has no fixed selector
    /// set at the call site, such as a type parameter of a generic wrapper
    /// (CAP-CLOSED).
    ProxyAttenuationSurfaceNotGround,
    CallShapeMismatch,
    NotCallable,
    /// A `for` source whose static type has no canonical `Iterate`
    /// conformance, so no iteration lane can be lowered.
    NotIterable,
    MemberInaccessible,
    NativeSignatureMismatch,
    IncompatibleOverride,
    FieldMismatch,
    FieldNotDeclared,
    ImmutableFieldWriteOutsideConstruction,
    ImmutableFieldAlreadyInitialized,
    ImmutableFieldNotInitialized,
    ImmutableClassFieldRequiresInitializer,
    ConstructorSuperRequired,
    ConstructorSuperInvalid,
    TypeMismatch,
    AnnotationUnresolved,
    /// A required value-level lexical name remained unresolved at finalization.
    NameUnresolved,
    DomainInvalidClassifier,
    DomainRefinedCarrierBinder,
    DomainNoStaticInhabitants,
    DomainNonFirstOrderClassifier,
    DomainRetiredPackKind,
    DomainRetiredRowKind,
    AnnotationUnsupported,
    AnnotationUnsaturatedConstructor,
    KindExpectedType,
    /// A statement or cleanup callback loses a returned Result.
    DiscardedResult,
    /// The right operand of `is` does not denote a proper `Type`. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestInvalidTargetKind,
    /// The tested expression has no completed static typing judgment. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestUnresolvedSubjectType,
    /// Membership is undecided statically and no sound runtime test exists. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestRuntimeTestUnavailable,
    /// Runtime membership against a type parameter has no transported witness. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestMissingTypeWitness,
    /// Runtime membership would need an erased generic specialization. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestErasedSpecialization,
    /// Structural or callable membership cannot be validated from runtime evidence. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestStructuralTestUnavailable,
    /// The type test is statically always true. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestAlwaysTrue,
    /// The type test is statically always false. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestAlwaysFalse,
    /// `Dynamic` is not a membership target. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestDynamicTarget,
    /// A required membership proof was blocked, cancelled, or exceeded its budget. (`docs/spec/lang/typing/type-tests.md` §35)
    TypeTestProofBlocked,
    ApplicationNotConstructor,
    ApplicationTooManyArguments,
    ApplicationArgumentKindMismatch,
    ProjectLoadFailed,
    ModuleInterfaceFailed,
    ModuleImportUnresolved,
    ModuleExposureRejected,
    ModuleExportMissing,
    ModuleRelativeInvalidRoot,
    ModuleLinkFailed,
    ModuleRuntimeCycle,
    AnalysisBlocked,
    AnalysisBudgetExceeded,
    AnalysisInternalFailure,
    TypeRelationCycle,
    SupertraitCycle,
    TypeAliasCycle,
    TypeSignatureCycle,
    StaticConstantCycle,
    TypeDynamicBoundary,
    TypeOnlyRuntimeValue,
    EnumVariantDuplicate,
    EnumVariantResultWrongOwner,
    EnumVariantResultUnsaturated,
    EnumVariantResultInvalid,
    EnumVariantGadtCyclicEquality,
    EnumVariantVisibilityInvalid,
    EnumCaseStaticBehaviorUnsupported,
    EnumCaseDeclarationOnlyBehavior,
    EnumFamilyCategoryConflict,
    EnumFamilyInheritedBehaviorConflict,
    EnumRequirementIncomplete,
    EnumRequirementMissing,
    EnumRequirementIncompatible,
    AssociatedOwnerUnresolved,
    AssociatedOwnerNotTypeForm,
    AssociatedOwnerNotDeclarationBacked,
    AssociatedFamilyMissing,
    AssociatedFamilyInaccessible,
    AssociatedMemberMissing,
    AssociatedMemberInaccessible,
    AssociatedMemberNotConstructible,
    AssociatedCallShapeMissing,
    AssociatedCallAmbiguous,
    AssociatedCallDynamicShape,
    AssociatedGenericUnderconstrained,
    AssociatedGenericOwnerConflict,
    AssociatedGadtOwnerConflict,
    AssociatedFamilyTypeInvalid,
    TupleInvalidLabel,
    TupleDuplicateLabel,
    TupleInvalidProjection,
    /// A statically known raising Tuple Int/Symbol lookup cannot succeed.
    TupleImpossibleLookup,
    TupleInvalidConstruction,
    RecordKeyNotStatic,
    RecordInvalidFieldKey,
    RecordDuplicateField,
    RecordSpreadSourceUnsupported,
    RecordSpreadNonSymbolCallKey,
    RecordRowTailUnresolved,
    RecordRowTailKindMismatch,
    RecordRowLacksViolation,
    RecordRowOccursCheck,
    RecordRowInferenceUnderconstrained,
    RecordRowInferenceConflict,
    RecordRowLacksUnproven,
    MatchNonExhaustive,
    /// An arm, OR alternative, or pattern is unreachable or outside the scrutinee domain (Warning).
    MatchUnreachableArm,
    MatchPatternUnresolved,
    MatchPatternArityMismatch,
    MatchPatternFieldMismatch,
    MatchPatternContradictory,
    /// A single pattern alternative binds the same source name more than once.
    MatchPatternDuplicateBinding,
    /// Or-pattern alternatives do not establish one common binding-name set.
    MatchPatternOrBindingMismatch,
    /// Match totality or reachability could not be proved because formal analysis was blocked.
    MatchAnalysisBlocked,
    PatternFloatLiteralUnsupported,
    PatternInterpolatedString,
    PatternRangeDomainMismatch,
    PatternEmptyRange,
    PatternSingletonRange,
    PatternNominalBindingRest,
    PatternChainedTypeTest,
    PatternNegatedTypeTest,
    PatternTypeUnionParens,
    PatternDuplicateKey,
    PatternAmbiguousVariant,
    PatternAmbiguousSymbolOrSelector,
    PatternTypeTestAlwaysTrue,
    PatternIrrefutableIfLet,
    MatchGuardNonBool,
    MatchGuardAlwaysFalse,
    MatchGuardAlwaysTrue,
    MatchesBindingNotAllowed,
    MatchesChained,
    MatchesNegationOrder,
    MatchesAlwaysTrue,
    MatchesAlwaysFalse,
    /// A refutable pattern was used in a declaration binding (let/var).
    DeclarationPatternRefutable,
    /// Two module functions declare the same exact selector.
    DeclarationDuplicateSelector,
    /// Two typed route arms have the same canonical parameter domain.
    RouteDuplicateArm,
    /// A typed route set violates a formation law (kind, binder, rest, finality, result).
    RouteMalformed,
    /// Two typed route arms overlap without order and without an explicit meet arm.
    RouteIncoherent,
    /// A more specific typed route arm does not return a subtype of a less specific arm.
    RouteNonMonotoneResult,
    /// A discriminating typed route slot has no sound runtime test.
    RouteUntestable,
    /// No typed route arm admits the call's argument types.
    RouteNoApplicableArm,
    /// Some static argument state is not covered by any typed route arm.
    RouteUncovered,
    /// A module function family conflicts with another binding in its module.
    DeclarationDuplicateName,
    DataDuplicateComponent,
    DataProjectionOrder,
    DataComponentImmutable,
    DataUsedAsSuperclass,
    AttributeConformanceRequired,
    /// A privileged attribute application does not reduce to a closed static value.
    AttributeNonStaticConfiguration,
    /// A privileged protocol has no applicable target view on the declaration.
    AttributeIllegalTarget,
    /// Several incomparable target views are applicable in one privileged phase.
    AttributeTargetAmbiguous,
    /// A privileged hook rejected its declaration through `reject`.
    AttributeHookRejected,
    /// A privileged hook could not be executed by the static evaluator.
    AttributeHookNonStatic,
    /// `@test` was written on something other than a nullary method returning `Unit`.
    TestingIllegalTestTarget,
    TestingIllegalPropertyTarget,
    /// A declaration carries more than one primary testing registration.
    TestingRegistrationKeyConflict,
    /// A testing policy contribution has no primary test registration.
    TestingOrphanPolicy,
    /// A singleton testing policy is contributed more than once.
    TestingDuplicatePolicy,
    /// A testing policy value cannot be represented by the runtime policy model.
    TestingInvalidPolicy,
    /// A class is not explicitly eligible to be used as a superclass.
    ClassNotBase,
    /// A sealed base class is subclassed from a different module.
    SealedSuperclassOutsideModule,
    ImplForeignTarget,
    ImplTargetNotNominal,
    ImplTargetTypeAlias,
    ImplSpecializedTargetUnsupported,
    ImplWhereClauseUnsupported,
    ImplMemberConflict,
    DelegationFieldNotFound,
    DelegationFieldTypeRequired,
    DelegationSetterRequiresMutableField,
    DelegationInConformanceUnsupported,
    AssociatedTypeDuplicate,
    AssociatedTypeUnknown,
    AssociatedTypeMissing,
    AssociatedTypeBindingInvalid,
    AssociatedTypeInherentUnsupported,
    ImplConstructorUnsupported,
    ImplBodylessMemberUnsupported,
    ImplUnusedTypeParameter,
    ImplEnumCaseTargetUnsupported,
    ImplConformanceOverlap,
    ImplConformanceIncomplete,
    TraitMemberConflict,
    TraitDispatchAmbiguous,
    /// `any Tr` names a trait with a requirement an existential cannot dispatch.
    ExistentialNotDispatchable,
    DerivedConformanceUnguarded,
    DerivedConformanceUnauthorized,
    DerivedConformanceOverlap,
    ConformanceCompilerDerivedTrait,
    StaticIterationNotStructural,
    StaticIterationOpenTailNotFinite,
    ConstNoStaticReceiver,
    ConstOverrideNotConst,
    ConstBodyNotStatic,
    StaticCalleeNotConst,
    StaticRaise,
    /// A branch-local proof would escape its valid region.
    ProofRefinementEscape,
    /// An open proof condition is not supported in a runtime body.
    ProofRefinementOpenRuntimeCondition,
    /// A proof predicate hidden behind an alias cannot refine its use site.
    ProofRefinementNonRefiningAlias,
    /// A proof condition makes a branch unreachable.
    ProofConditionUnreachableBranch,
    /// A member marked `final` cannot be overridden or redefined.
    FinalMemberOverridden,
    /// Direct instantiation of an `abstract base` class is forbidden.
    AbstractClassInstantiation,
    /// A concrete class or `object` leaves own or inherited abstract requirements unresolved.
    AbstractMembersUnresolved,
    /// An `abstract base` subclass re-abstracts an inherited concrete member.
    CannotReabstractConcreteMember,
    /// An `abstract base` constructor requires explicit restricted visibility (`protected`, `module`, `package`, or `internal`).
    AbstractConstructorVisibility,
    /// `protected` is only permitted on members or constructors of a `base` class.
    ProtectedRequiresBase,
    /// Concrete `Telos` class declares instance fields with zero constructors.
    StatefulClassWithoutConstructor,
    /// Stateful `base` or `abstract base` class has no subclass-accessible constructor.
    BaseClassUnsubclassableConstructors,
    /// Parity or lane violation between child `*super`/`**super`/`***super` and parent `is Super(...)`.
    SuperForwardMismatch,
    /// `*super`/`**super`/`***super` requires a direct parent with a unique primary constructor.
    SuperForwardRequiresPrimary,
    /// Primary-header subclass omits `(...)` on `is Parent` when parent has an initialization lifecycle.
    HeaderSuperRequired,
    /// Reference to `self` or body field inside header defaults or `is Parent(...)` arguments.
    HeaderSelfBeforeSuper,
    /// `self` is not available in this context (e.g. inside a module function).
    SelfOutsideMethod,
    /// `Self` is not available in this context (e.g. inside a module function).
    SelfTypeOutsideClass,
    /// `super` is not available in this context (e.g. inside a module function).
    SuperOutsideMethod,
    /// Invalid arguments passed to an attribute such as `@deprecated`.
    AttributeInvalidArgs,
    /// Duplicate attribute application where only one is permitted (e.g. `@deprecated`).
    AttributeDuplicate,
    /// `intrinsic fn` declared outside a canonical Universe module.
    IntrinsicOutsideUniverse,
    /// Invalid compile-time literal value passed to a printing intrinsic option.
    InvalidIntrinsicOptionValue,
    /// A `deriving` target does not resolve to a compiler-authorized derivation trait.
    AttrDerivingUnknown,
    /// A `deriving` target cannot be derived for this declaration kind.
    AttrDerivingInapplicable,
    /// Duplicate `CliArguments` derivation on the same declaration.
    CliDeriveDuplicateDerivation,
    /// `@flag` applied to a non-`Bool` field.
    CliDeriveFlagNonBool,
    /// `@countFlag` applied to a non-`Int` field.
    CliDeriveCountFlagNonInt,
    /// `@rest` applied to a non-`List<T>` field.
    CliDeriveRestNonList,
    /// `@required` applied outside a repeated option (`List<T>`) field.
    CliDeriveRequiredNonList,
    /// Field scalar type does not conform to `cli.value::CliValue`.
    CliDeriveUnsupportedValueType,
    /// Multiple mutually exclusive CLI field role attributes on one field.
    CliDeriveConflictingRoles,
    /// Duplicate long option spelling in one CLI command.
    CliDeriveDuplicateLong,
    /// Duplicate short option spelling in one CLI command.
    CliDeriveDuplicateShort,
    /// Duplicate subcommand spelling in one CLI command group.
    CliDeriveDuplicateCommand,
    /// Duplicate or colliding alias in one CLI command or group.
    CliDeriveDuplicateAlias,
    /// Reserved CLI option spelling (`--help`, `-h`, or `--version` on versioned command).
    CliDeriveReservedSpelling,
    /// Invalid CLI spelling (empty, leading `-`, `=`, whitespace, or invalid `@short` byte).
    CliDeriveInvalidSpelling,
    /// More than one `@rest` positional in a single command.
    CliDeriveMultipleRest,
    /// Invalid positional ordering (required after optional, or positional after `@rest`).
    CliDerivePositionalOrder,
    /// `@defaultValue(...)` does not match the field's declared type.
    CliDeriveDefaultTypeMismatch,
    /// `@flatten` target type does not conform to `cli.arguments::CliArguments`.
    CliDeriveFlattenMissingEvidence,
    /// `@flatten` merges colliding option, alias, key, or positional definitions.
    CliDeriveFlattenCollision,
    /// Recursive `@flatten` cycle detected.
    CliDeriveFlattenCycle,
    /// Unsupported `data` shape for `deriving CliArguments` (generic, pack, GADT, facade, empty sum).
    CliDeriveUnsupportedShape,
    /// Lint warning emitted through the canonical diagnostic pipeline.
    Lint(LintCode),
}

impl DiagnosticCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BindingInitializerMismatch => "type.binding.initializer_mismatch",
            Self::BindingRedeclared => "binding.redeclared",
            Self::ConstWithoutInitializer => "binding.const_requires_initializer",
            Self::UninitializedBindingRead => "binding.uninitialized_read",
            Self::AssignmentToImmutable => "binding.assign_to_immutable",
            Self::StaticObjectMutation => "binding.static_object_mutation",
            Self::AssignmentMismatch => "type.assignment.mismatch",
            Self::ReturnMismatch => "type.return.mismatch",
            Self::ExistentialEscape => "type.existential.escape",
            Self::ArgumentMismatch => "type.call.argument_mismatch",
            Self::GenericInferenceConflict => "type.generic.inference_conflict",
            Self::GenericInferenceUnderconstrained => "type.generic.underconstrained",
            Self::GenericInferenceAmbiguous => "type.generic.inference_ambiguous",
            Self::GenericConstraintUnsatisfied => "type.generic.constraint_unsatisfied",
            Self::ProxyTargetDynamic => "type.proxy.target_dynamic",
            Self::ProxyAttenuationSurfaceNotGround => "type.proxy.attenuation_surface_not_ground",
            Self::CallShapeMismatch => "type.call.shape_mismatch",
            Self::NotCallable => "type.call.not_callable",
            Self::NotIterable => "type.iteration.not_iterable",
            Self::MemberInaccessible => "member.inaccessible",
            Self::NativeSignatureMismatch => "native.signature_mismatch",
            Self::IncompatibleOverride => "type.override.incompatible",
            Self::FieldMismatch => "type.field.mismatch",
            Self::FieldNotDeclared => "field.not_declared",
            Self::ImmutableFieldWriteOutsideConstruction => "field.immutable_write_outside_construction",
            Self::ImmutableFieldAlreadyInitialized => "field.immutable_already_initialized",
            Self::ImmutableFieldNotInitialized => "field.immutable_not_initialized",
            Self::ImmutableClassFieldRequiresInitializer => "field.immutable_class_requires_initializer",
            Self::ConstructorSuperRequired => "constructor.super_required",
            Self::ConstructorSuperInvalid => "constructor.super_invalid",
            Self::TypeMismatch => "type.mismatch",
            Self::AnnotationUnresolved => "type.annotation.unresolved",
            Self::NameUnresolved => "name.unresolved",
            Self::DomainInvalidClassifier => "domain.invalid-classifier",
            Self::DomainRefinedCarrierBinder => "domain.refined-carrier-binder",
            Self::DomainNoStaticInhabitants => "domain.no-static-inhabitants",
            Self::DomainNonFirstOrderClassifier => "domain.non-first-order-classifier",
            Self::DomainRetiredPackKind => "domain.retired-pack-kind",
            Self::DomainRetiredRowKind => "domain.retired-row-kind",
            Self::AnnotationUnsupported => "type.annotation.unsupported",
            Self::AnnotationUnsaturatedConstructor => "type.annotation.unsaturated_constructor",
            Self::TypeTestInvalidTargetKind => "type-test.invalid-target-kind",
            Self::TypeTestUnresolvedSubjectType => "type-test.unresolved-subject-type",
            Self::TypeTestRuntimeTestUnavailable => "type-test.runtime-test-unavailable",
            Self::TypeTestMissingTypeWitness => "type-test.missing-type-witness",
            Self::TypeTestErasedSpecialization => "type-test.erased-specialization",
            Self::TypeTestStructuralTestUnavailable => "type-test.structural-test-unavailable",
            Self::TypeTestAlwaysTrue => "type-test.always-true",
            Self::DiscardedResult => "result.discarded",
            Self::TypeTestAlwaysFalse => "type-test.always-false",
            Self::TypeTestDynamicTarget => "type-test.dynamic-target",
            Self::TypeTestProofBlocked => "type-test.proof-blocked",
            Self::KindExpectedType => "type.kind.expected_type",
            Self::ApplicationNotConstructor => "type.application.not_constructor",
            Self::ApplicationTooManyArguments => "type.application.too_many_arguments",
            Self::ApplicationArgumentKindMismatch => "type.application.argument_kind_mismatch",
            Self::ProjectLoadFailed => "project.load.failed",
            Self::ModuleInterfaceFailed => "module.interface.failed",
            Self::ModuleImportUnresolved => "module.import.unresolved",
            Self::ModuleExposureRejected => "module.exposure.rejected",
            Self::ModuleExportMissing => "module.export.missing",
            Self::ModuleRelativeInvalidRoot => "module.relative.invalid_root",
            Self::ModuleLinkFailed => "module.link.failed",
            Self::ModuleRuntimeCycle => "module.runtime_cycle",
            Self::AnalysisBlocked => "analysis.blocked",
            Self::AnalysisBudgetExceeded => "analysis.budget_exceeded",
            Self::AnalysisInternalFailure => "analysis.internal_failure",
            Self::TypeRelationCycle => "type.relation.cycle",
            Self::SupertraitCycle => "supertrait.cycle",
            Self::TypeAliasCycle => "type.alias.cycle",
            Self::TypeSignatureCycle => "type.signature.cycle",
            Self::StaticConstantCycle => "static.constant.cycle",
            Self::TypeDynamicBoundary => "type.dynamic_boundary",
            Self::TypeOnlyRuntimeValue => "type.type_only_runtime_value",
            Self::DeclarationDuplicateSelector => "declaration.duplicate-selector",
            Self::RouteDuplicateArm => "route.duplicate-arm",
            Self::RouteMalformed => "route.malformed",
            Self::RouteIncoherent => "route.incoherent",
            Self::RouteNonMonotoneResult => "route.non-monotone-result",
            Self::RouteUntestable => "route.untestable",
            Self::RouteNoApplicableArm => "route.no-applicable-arm",
            Self::RouteUncovered => "route.uncovered",
            Self::DeclarationDuplicateName => "declaration.duplicate-name",
            Self::EnumVariantDuplicate => "enum.variant.duplicate",
            Self::EnumVariantResultWrongOwner => "enum.variant.result_wrong_owner",
            Self::EnumVariantResultUnsaturated => "enum.variant.result_unsaturated",
            Self::EnumVariantResultInvalid => "enum.variant.result_invalid",
            Self::EnumVariantGadtCyclicEquality => "enum.variant.gadt_cyclic_equality",
            Self::EnumVariantVisibilityInvalid => "enum.variant.visibility_invalid",
            Self::EnumCaseStaticBehaviorUnsupported => "enum.case.static_behavior_unsupported",
            Self::EnumCaseDeclarationOnlyBehavior => "enum.case.declaration_only_behavior",
            Self::EnumFamilyCategoryConflict => "enum.family.category_conflict",
            Self::EnumFamilyInheritedBehaviorConflict => "enum.family.inherited_behavior_conflict",
            Self::EnumRequirementIncomplete => "enum.requirement.incomplete",
            Self::EnumRequirementMissing => "enum.requirement.missing",
            Self::EnumRequirementIncompatible => "enum.requirement.incompatible",
            Self::AssociatedOwnerUnresolved => "associated.owner.unresolved",
            Self::AssociatedOwnerNotTypeForm => "associated.owner.not_type_form",
            Self::AssociatedOwnerNotDeclarationBacked => "associated.owner.not_declaration_backed",
            Self::AssociatedFamilyMissing => "associated.family.missing",
            Self::AssociatedFamilyInaccessible => "associated.family.inaccessible",
            Self::AssociatedMemberMissing => "associated.member.missing",
            Self::AssociatedMemberInaccessible => "associated.member.inaccessible",
            Self::AssociatedMemberNotConstructible => "associated.member.not_constructible",
            Self::AssociatedCallShapeMissing => "associated.call.shape_missing",
            Self::AssociatedCallAmbiguous => "associated.call.ambiguous",
            Self::AssociatedCallDynamicShape => "associated.call.dynamic_shape",
            Self::AssociatedGenericUnderconstrained => "associated.generic.underconstrained",
            Self::AssociatedGenericOwnerConflict => "associated.generic.owner_conflict",
            Self::AssociatedGadtOwnerConflict => "associated.gadt.owner_conflict",
            Self::AssociatedFamilyTypeInvalid => "associated.family.type_invalid",
            Self::TupleInvalidLabel => "type.tuple.invalid_label",
            Self::TupleDuplicateLabel => "type.tuple.duplicate_label",
            Self::TupleInvalidProjection => "type.tuple.invalid_projection",
            Self::TupleImpossibleLookup => "type.tuple.impossible_lookup",
            Self::TupleInvalidConstruction => "type.tuple.invalid_construction",
            Self::RecordKeyNotStatic => "type.record.key_not_static",
            Self::RecordInvalidFieldKey => "type.record.invalid_field_key",
            Self::RecordDuplicateField => "type.record.duplicate_field",
            Self::RecordSpreadSourceUnsupported => "type.record.spread_source_unsupported",
            Self::RecordSpreadNonSymbolCallKey => "record.spread_non_symbol_call_key",
            Self::RecordRowTailUnresolved => "type.record.row_tail_unresolved",
            Self::RecordRowTailKindMismatch => "type.record.row_tail_kind_mismatch",
            Self::RecordRowLacksViolation => "type.record.row_lacks_violation",
            Self::RecordRowOccursCheck => "type.record.row_occurs_check",
            Self::RecordRowInferenceUnderconstrained => "type.record.row_inference_underconstrained",
            Self::RecordRowInferenceConflict => "type.record.row_inference_conflict",
            Self::RecordRowLacksUnproven => "type.record.row_lacks_unproven",
            Self::MatchNonExhaustive => "match.non-exhaustive",
            Self::MatchUnreachableArm => "match.unreachable-arm",
            Self::MatchPatternUnresolved => "match.pattern_unresolved",
            Self::MatchPatternArityMismatch => "match.pattern_arity_mismatch",
            Self::MatchPatternFieldMismatch => "match.pattern_field_mismatch",
            Self::MatchPatternContradictory => "match.pattern_contradictory",
            Self::MatchPatternDuplicateBinding => "pattern.duplicate-binding",
            Self::MatchPatternOrBindingMismatch => "pattern.or-binding-mismatch",
            Self::MatchAnalysisBlocked => "match.coverage-blocked",
            Self::PatternFloatLiteralUnsupported => "pattern.float-literal-unsupported",
            Self::PatternInterpolatedString => "pattern.interpolated-string",
            Self::PatternRangeDomainMismatch => "pattern.range-domain-mismatch",
            Self::PatternEmptyRange => "pattern.empty-range",
            Self::PatternSingletonRange => "pattern.singleton-range",
            Self::PatternNominalBindingRest => "pattern.nominal-binding-rest",
            Self::PatternChainedTypeTest => "pattern.chained-type-test",
            Self::PatternNegatedTypeTest => "pattern.negated-type-test",
            Self::PatternTypeUnionParens => "pattern.type-union-parens",
            Self::PatternDuplicateKey => "pattern.duplicate-key",
            Self::PatternAmbiguousVariant => "pattern.ambiguous-variant",
            Self::PatternAmbiguousSymbolOrSelector => "pattern.ambiguous-symbol-or-selector",
            Self::PatternTypeTestAlwaysTrue => "pattern.type-test-always-true",
            Self::PatternIrrefutableIfLet => "pattern.irrefutable-if-let",
            Self::MatchGuardNonBool => "match.guard-non-bool",
            Self::MatchGuardAlwaysFalse => "match.guard-always-false",
            Self::MatchGuardAlwaysTrue => "match.guard-always-true",
            Self::MatchesBindingNotAllowed => "matches.binding-not-allowed",
            Self::MatchesChained => "matches.chained",
            Self::MatchesNegationOrder => "matches.negation-order",
            Self::MatchesAlwaysTrue => "matches.always-true",
            Self::MatchesAlwaysFalse => "matches.always-false",
            Self::DeclarationPatternRefutable => "declaration.pattern_refutable",
            Self::DataDuplicateComponent => "data.duplicate_component",
            Self::DataProjectionOrder => "data.projection_order",
            Self::DataComponentImmutable => "data.component_immutable",
            Self::DataUsedAsSuperclass => "data.used_as_superclass",
            Self::AttributeConformanceRequired => "attr.conformance_required",
            Self::AttributeNonStaticConfiguration => "attribute.non-static-configuration",
            Self::AttributeIllegalTarget => "attribute.illegal-target",
            Self::AttributeTargetAmbiguous => "attribute.target-ambiguous",
            Self::AttributeHookRejected => "attribute.hook-rejected",
            Self::AttributeHookNonStatic => "attribute.hook-non-static",
            Self::TestingIllegalTestTarget => "testing.illegal_test_target",
            Self::TestingIllegalPropertyTarget => "testing.illegal_property_target",
            Self::TestingRegistrationKeyConflict => "testing.registration_key_conflict",
            Self::TestingOrphanPolicy => "testing.orphan_policy",
            Self::TestingDuplicatePolicy => "testing.duplicate_policy",
            Self::TestingInvalidPolicy => "testing.invalid_policy",
            Self::ClassNotBase => "class.not_base",
            Self::SealedSuperclassOutsideModule => "class.sealed_superclass_outside_module",
            Self::ImplForeignTarget => "impl.target.foreign",
            Self::ImplTargetNotNominal => "impl.target.not_nominal",
            Self::ImplTargetTypeAlias => "impl.target.type_alias",
            Self::ImplSpecializedTargetUnsupported => "impl.target.specialized_unsupported",
            Self::ImplWhereClauseUnsupported => "impl.where_clause_unsupported",
            Self::ImplMemberConflict => "impl.member.conflict",
            Self::DelegationFieldNotFound => "delegation.field_not_found",
            Self::DelegationFieldTypeRequired => "delegation.field_type_required",
            Self::DelegationSetterRequiresMutableField => "delegation.setter_requires_mutable_field",
            Self::DelegationInConformanceUnsupported => "delegation.conformance_unsupported",
            Self::AssociatedTypeDuplicate => "associated_type.duplicate",
            Self::AssociatedTypeUnknown => "associated_type.unknown",
            Self::AssociatedTypeMissing => "associated_type.missing",
            Self::AssociatedTypeBindingInvalid => "associated_type.binding_invalid",
            Self::AssociatedTypeInherentUnsupported => "associated_type.inherent_unsupported",
            Self::ImplConstructorUnsupported => "impl.member.constructor_unsupported",
            Self::ImplBodylessMemberUnsupported => "impl.member.bodyless_unsupported",
            Self::ImplUnusedTypeParameter => "impl.type_parameter.unused",
            Self::ImplEnumCaseTargetUnsupported => "impl.target.enum_case_unsupported",
            Self::ImplConformanceOverlap => "impl.conformance.overlap",
            Self::ImplConformanceIncomplete => "impl.conformance.incomplete",
            Self::TraitMemberConflict => "trait.member.conflict",
            Self::TraitDispatchAmbiguous => "trait.dispatch.ambiguous",
            Self::ExistentialNotDispatchable => "trait.existential.not_dispatchable",
            Self::DerivedConformanceUnguarded => "impl.derived_conformance.unguarded",
            Self::DerivedConformanceUnauthorized => "impl.derived_conformance.unauthorized",
            Self::DerivedConformanceOverlap => "impl.derived_conformance.overlap",
            Self::ConformanceCompilerDerivedTrait => "impl.conformance.compiler_derived",
            Self::StaticIterationNotStructural => "static.iteration_not_structural",
            Self::StaticIterationOpenTailNotFinite => "static.iteration_open_tail_not_finite",
            Self::ConstNoStaticReceiver => "const.no-static-receiver",
            Self::ConstOverrideNotConst => "const.override-not-const",
            Self::ConstBodyNotStatic => "const.body-not-static",
            Self::StaticCalleeNotConst => "static.callee-not-const",
            Self::StaticRaise => "static.raise",
            Self::ProofRefinementEscape => "proof.refinement.escape",
            Self::ProofRefinementOpenRuntimeCondition => "proof.refinement.open_runtime_condition",
            Self::ProofRefinementNonRefiningAlias => "proof.refinement.non_refining_alias",
            Self::ProofConditionUnreachableBranch => "proof.condition.unreachable_branch",
            Self::FinalMemberOverridden => "final.overridden",
            Self::AbstractClassInstantiation => "class.abstract_instantiation",
            Self::AbstractMembersUnresolved => "class.abstract_members_unresolved",
            Self::CannotReabstractConcreteMember => "class.cannot_reabstract_concrete_member",
            Self::AbstractConstructorVisibility => "class.abstract_constructor_visibility",
            Self::ProtectedRequiresBase => "visibility.protected_requires_base",
            Self::StatefulClassWithoutConstructor => "class.stateful_without_constructor",
            Self::BaseClassUnsubclassableConstructors => "class.base_unsubclassable_constructors",
            Self::SuperForwardMismatch => "class.super_forward_mismatch",
            Self::SuperForwardRequiresPrimary => "class.super_forward_requires_primary",
            Self::HeaderSuperRequired => "class.header_super_required",
            Self::HeaderSelfBeforeSuper => "class.header_self_before_super",
            Self::SelfOutsideMethod => "context.self_outside_method",
            Self::SelfTypeOutsideClass => "context.self_type_outside_class",
            Self::SuperOutsideMethod => "context.super_outside_method",
            Self::AttributeInvalidArgs => "attr.invalid_args",
            Self::AttributeDuplicate => "attr.duplicate",
            Self::IntrinsicOutsideUniverse => "intrinsic.outside_universe",
            Self::InvalidIntrinsicOptionValue => "intrinsic.invalid_option_value",
            Self::AttrDerivingUnknown => "attr.deriving.unknown",
            Self::AttrDerivingInapplicable => "attr.deriving.inapplicable",
            Self::CliDeriveDuplicateDerivation => "cli.derive.duplicate_derivation",
            Self::CliDeriveFlagNonBool => "cli.derive.flag_non_bool",
            Self::CliDeriveCountFlagNonInt => "cli.derive.count_flag_non_int",
            Self::CliDeriveRestNonList => "cli.derive.rest_non_list",
            Self::CliDeriveRequiredNonList => "cli.derive.required_non_list",
            Self::CliDeriveUnsupportedValueType => "cli.derive.unsupported_value_type",
            Self::CliDeriveConflictingRoles => "cli.derive.conflicting_roles",
            Self::CliDeriveDuplicateLong => "cli.derive.duplicate_long",
            Self::CliDeriveDuplicateShort => "cli.derive.duplicate_short",
            Self::CliDeriveDuplicateCommand => "cli.derive.duplicate_command",
            Self::CliDeriveDuplicateAlias => "cli.derive.duplicate_alias",
            Self::CliDeriveReservedSpelling => "cli.derive.reserved_spelling",
            Self::CliDeriveInvalidSpelling => "cli.derive.invalid_spelling",
            Self::CliDeriveMultipleRest => "cli.derive.multiple_rest",
            Self::CliDerivePositionalOrder => "cli.derive.positional_order",
            Self::CliDeriveDefaultTypeMismatch => "cli.derive.default_type_mismatch",
            Self::CliDeriveFlattenMissingEvidence => "cli.derive.flatten_missing_evidence",
            Self::CliDeriveFlattenCollision => "cli.derive.flatten_collision",
            Self::CliDeriveFlattenCycle => "cli.derive.flatten_cycle",
            Self::CliDeriveUnsupportedShape => "cli.derive.unsupported_shape",
            Self::Lint(lint) => lint.as_str(),
        }
    }

    /// Resolves the durable diagnostic code carried by compiler artifacts.
    ///
    /// This is the inverse of `as_str`; keeping both directions on the
    /// canonical enum prevents artifact import from maintaining a second,
    /// drifting diagnostic-code registry.
    pub fn from_stable_code(code: &str) -> Option<Self> {
        Some(match code {
            "type.binding.initializer_mismatch" => Self::BindingInitializerMismatch,
            "binding.redeclared" => Self::BindingRedeclared,
            "binding.const_requires_initializer" => Self::ConstWithoutInitializer,
            "binding.uninitialized_read" => Self::UninitializedBindingRead,
            "binding.assign_to_immutable" => Self::AssignmentToImmutable,
            "binding.static_object_mutation" => Self::StaticObjectMutation,
            "type.assignment.mismatch" => Self::AssignmentMismatch,
            "type.return.mismatch" => Self::ReturnMismatch,
            "type.existential.escape" => Self::ExistentialEscape,
            "type.call.argument_mismatch" => Self::ArgumentMismatch,
            "type.generic.inference_conflict" => Self::GenericInferenceConflict,
            "type.generic.underconstrained" => Self::GenericInferenceUnderconstrained,
            "type.generic.inference_ambiguous" => Self::GenericInferenceAmbiguous,
            "type.generic.constraint_unsatisfied" => Self::GenericConstraintUnsatisfied,
            "type.proxy.target_dynamic" => Self::ProxyTargetDynamic,
            "type.proxy.attenuation_surface_not_ground" => Self::ProxyAttenuationSurfaceNotGround,
            "type.call.shape_mismatch" => Self::CallShapeMismatch,
            "type.call.not_callable" => Self::NotCallable,
            "type.iteration.not_iterable" => Self::NotIterable,
            "member.inaccessible" => Self::MemberInaccessible,
            "native.signature_mismatch" => Self::NativeSignatureMismatch,
            "type.override.incompatible" => Self::IncompatibleOverride,
            "type.field.mismatch" => Self::FieldMismatch,
            "field.not_declared" => Self::FieldNotDeclared,
            "field.immutable_write_outside_construction" => Self::ImmutableFieldWriteOutsideConstruction,
            "field.immutable_already_initialized" => Self::ImmutableFieldAlreadyInitialized,
            "field.immutable_not_initialized" => Self::ImmutableFieldNotInitialized,
            "field.immutable_class_requires_initializer" => Self::ImmutableClassFieldRequiresInitializer,
            "constructor.super_required" => Self::ConstructorSuperRequired,
            "constructor.super_invalid" => Self::ConstructorSuperInvalid,
            "type.mismatch" => Self::TypeMismatch,
            "type.annotation.unresolved" => Self::AnnotationUnresolved,
            "name.unresolved" => Self::NameUnresolved,
            "domain.invalid-classifier" => Self::DomainInvalidClassifier,
            "domain.refined-carrier-binder" => Self::DomainRefinedCarrierBinder,
            "domain.no-static-inhabitants" => Self::DomainNoStaticInhabitants,
            "domain.non-first-order-classifier" => Self::DomainNonFirstOrderClassifier,
            "domain.retired-pack-kind" => Self::DomainRetiredPackKind,
            "domain.retired-row-kind" => Self::DomainRetiredRowKind,
            "type.annotation.unsupported" => Self::AnnotationUnsupported,
            "type.annotation.unsaturated_constructor" => Self::AnnotationUnsaturatedConstructor,
            "type-test.invalid-target-kind" => Self::TypeTestInvalidTargetKind,
            "type-test.unresolved-subject-type" => Self::TypeTestUnresolvedSubjectType,
            "type-test.runtime-test-unavailable" => Self::TypeTestRuntimeTestUnavailable,
            "type-test.missing-type-witness" => Self::TypeTestMissingTypeWitness,
            "type-test.erased-specialization" => Self::TypeTestErasedSpecialization,
            "type-test.structural-test-unavailable" => Self::TypeTestStructuralTestUnavailable,
            "type-test.always-true" => Self::TypeTestAlwaysTrue,
            "result.discarded" => Self::DiscardedResult,
            "type-test.always-false" => Self::TypeTestAlwaysFalse,
            "type-test.dynamic-target" => Self::TypeTestDynamicTarget,
            "type-test.proof-blocked" => Self::TypeTestProofBlocked,
            "type.kind.expected_type" => Self::KindExpectedType,
            "type.application.not_constructor" => Self::ApplicationNotConstructor,
            "type.application.too_many_arguments" => Self::ApplicationTooManyArguments,
            "type.application.argument_kind_mismatch" => Self::ApplicationArgumentKindMismatch,
            "project.load.failed" => Self::ProjectLoadFailed,
            "module.interface.failed" => Self::ModuleInterfaceFailed,
            "module.import.unresolved" => Self::ModuleImportUnresolved,
            "module.exposure.rejected" => Self::ModuleExposureRejected,
            "module.export.missing" => Self::ModuleExportMissing,
            "module.relative.invalid_root" => Self::ModuleRelativeInvalidRoot,
            "module.link.failed" => Self::ModuleLinkFailed,
            "module.runtime_cycle" => Self::ModuleRuntimeCycle,
            "analysis.blocked" => Self::AnalysisBlocked,
            "analysis.budget_exceeded" => Self::AnalysisBudgetExceeded,
            "analysis.internal_failure" => Self::AnalysisInternalFailure,
            "type.relation.cycle" => Self::TypeRelationCycle,
            "supertrait.cycle" => Self::SupertraitCycle,
            "type.alias.cycle" => Self::TypeAliasCycle,
            "type.signature.cycle" => Self::TypeSignatureCycle,
            "static.constant.cycle" => Self::StaticConstantCycle,
            "type.dynamic_boundary" => Self::TypeDynamicBoundary,
            "type.type_only_runtime_value" => Self::TypeOnlyRuntimeValue,
            "declaration.duplicate-selector" => Self::DeclarationDuplicateSelector,
            "route.duplicate-arm" => Self::RouteDuplicateArm,
            "route.malformed" => Self::RouteMalformed,
            "route.incoherent" => Self::RouteIncoherent,
            "route.non-monotone-result" => Self::RouteNonMonotoneResult,
            "route.untestable" => Self::RouteUntestable,
            "route.no-applicable-arm" => Self::RouteNoApplicableArm,
            "route.uncovered" => Self::RouteUncovered,
            "declaration.duplicate-name" => Self::DeclarationDuplicateName,
            "enum.variant.duplicate" => Self::EnumVariantDuplicate,
            "enum.variant.result_wrong_owner" => Self::EnumVariantResultWrongOwner,
            "enum.variant.result_unsaturated" => Self::EnumVariantResultUnsaturated,
            "enum.variant.result_invalid" => Self::EnumVariantResultInvalid,
            "enum.variant.gadt_cyclic_equality" => Self::EnumVariantGadtCyclicEquality,
            "enum.variant.visibility_invalid" => Self::EnumVariantVisibilityInvalid,
            "enum.case.static_behavior_unsupported" => Self::EnumCaseStaticBehaviorUnsupported,
            "enum.case.declaration_only_behavior" => Self::EnumCaseDeclarationOnlyBehavior,
            "enum.family.category_conflict" => Self::EnumFamilyCategoryConflict,
            "enum.family.inherited_behavior_conflict" => Self::EnumFamilyInheritedBehaviorConflict,
            "enum.requirement.incomplete" => Self::EnumRequirementIncomplete,
            "enum.requirement.missing" => Self::EnumRequirementMissing,
            "enum.requirement.incompatible" => Self::EnumRequirementIncompatible,
            "associated.owner.unresolved" => Self::AssociatedOwnerUnresolved,
            "associated.owner.not_type_form" => Self::AssociatedOwnerNotTypeForm,
            "associated.owner.not_declaration_backed" => Self::AssociatedOwnerNotDeclarationBacked,
            "associated.family.missing" => Self::AssociatedFamilyMissing,
            "associated.family.inaccessible" => Self::AssociatedFamilyInaccessible,
            "associated.member.missing" => Self::AssociatedMemberMissing,
            "associated.member.inaccessible" => Self::AssociatedMemberInaccessible,
            "associated.member.not_constructible" => Self::AssociatedMemberNotConstructible,
            "associated.call.shape_missing" => Self::AssociatedCallShapeMissing,
            "associated.call.ambiguous" => Self::AssociatedCallAmbiguous,
            "associated.call.dynamic_shape" => Self::AssociatedCallDynamicShape,
            "associated.generic.underconstrained" => Self::AssociatedGenericUnderconstrained,
            "associated.generic.owner_conflict" => Self::AssociatedGenericOwnerConflict,
            "associated.gadt.owner_conflict" => Self::AssociatedGadtOwnerConflict,
            "associated.family.type_invalid" => Self::AssociatedFamilyTypeInvalid,
            "type.tuple.invalid_label" => Self::TupleInvalidLabel,
            "type.tuple.duplicate_label" => Self::TupleDuplicateLabel,
            "type.tuple.invalid_projection" => Self::TupleInvalidProjection,
            "type.tuple.invalid_construction" => Self::TupleInvalidConstruction,
            "type.record.key_not_static" => Self::RecordKeyNotStatic,
            "type.record.invalid_field_key" => Self::RecordInvalidFieldKey,
            "type.record.duplicate_field" => Self::RecordDuplicateField,
            "type.record.spread_source_unsupported" => Self::RecordSpreadSourceUnsupported,
            "record.spread_non_symbol_call_key" => Self::RecordSpreadNonSymbolCallKey,
            "type.record.row_tail_unresolved" => Self::RecordRowTailUnresolved,
            "type.record.row_tail_kind_mismatch" => Self::RecordRowTailKindMismatch,
            "type.record.row_lacks_violation" => Self::RecordRowLacksViolation,
            "type.record.row_occurs_check" => Self::RecordRowOccursCheck,
            "type.record.row_inference_underconstrained" => Self::RecordRowInferenceUnderconstrained,
            "type.record.row_inference_conflict" => Self::RecordRowInferenceConflict,
            "type.record.row_lacks_unproven" => Self::RecordRowLacksUnproven,
            "match.non-exhaustive" | "match.non_exhaustive" => Self::MatchNonExhaustive,
            "match.unreachable-arm" | "match.arm_redundant" | "match.pattern.or_redundant" | "match.pattern.impossible" => Self::MatchUnreachableArm,
            "match.pattern_unresolved" => Self::MatchPatternUnresolved,
            "match.pattern_arity_mismatch" => Self::MatchPatternArityMismatch,
            "match.pattern_field_mismatch" => Self::MatchPatternFieldMismatch,
            "match.pattern_contradictory" => Self::MatchPatternContradictory,
            "pattern.duplicate-binding" | "match.pattern.duplicate_binding" => Self::MatchPatternDuplicateBinding,
            "pattern.or-binding-mismatch" | "match.pattern.or_binding_mismatch" => Self::MatchPatternOrBindingMismatch,
            "match.coverage-blocked" | "match.analysis.blocked" => Self::MatchAnalysisBlocked,
            "pattern.float-literal-unsupported" => Self::PatternFloatLiteralUnsupported,
            "pattern.interpolated-string" => Self::PatternInterpolatedString,
            "pattern.range-domain-mismatch" => Self::PatternRangeDomainMismatch,
            "pattern.empty-range" => Self::PatternEmptyRange,
            "pattern.singleton-range" => Self::PatternSingletonRange,
            "pattern.nominal-binding-rest" => Self::PatternNominalBindingRest,
            "pattern.chained-type-test" => Self::PatternChainedTypeTest,
            "pattern.negated-type-test" => Self::PatternNegatedTypeTest,
            "pattern.type-union-parens" => Self::PatternTypeUnionParens,
            "pattern.duplicate-key" => Self::PatternDuplicateKey,
            "pattern.ambiguous-variant" => Self::PatternAmbiguousVariant,
            "pattern.ambiguous-symbol-or-selector" => Self::PatternAmbiguousSymbolOrSelector,
            "pattern.type-test-always-true" => Self::PatternTypeTestAlwaysTrue,
            "pattern.irrefutable-if-let" => Self::PatternIrrefutableIfLet,
            "match.guard-non-bool" => Self::MatchGuardNonBool,
            "match.guard-always-false" => Self::MatchGuardAlwaysFalse,
            "match.guard-always-true" => Self::MatchGuardAlwaysTrue,
            "matches.binding-not-allowed" => Self::MatchesBindingNotAllowed,
            "matches.chained" => Self::MatchesChained,
            "matches.negation-order" => Self::MatchesNegationOrder,
            "matches.always-true" => Self::MatchesAlwaysTrue,
            "matches.always-false" => Self::MatchesAlwaysFalse,
            "declaration.pattern_refutable" => Self::DeclarationPatternRefutable,
            "data.duplicate_component" => Self::DataDuplicateComponent,
            "data.projection_order" => Self::DataProjectionOrder,
            "data.component_immutable" => Self::DataComponentImmutable,
            "data.used_as_superclass" => Self::DataUsedAsSuperclass,
            "attr.conformance_required" => Self::AttributeConformanceRequired,
            "attribute.non-static-configuration" => Self::AttributeNonStaticConfiguration,
            "attribute.illegal-target" => Self::AttributeIllegalTarget,
            "attribute.target-ambiguous" => Self::AttributeTargetAmbiguous,
            "attribute.hook-rejected" => Self::AttributeHookRejected,
            "attribute.hook-non-static" => Self::AttributeHookNonStatic,
            "testing.illegal_test_target" => Self::TestingIllegalTestTarget,
            "testing.illegal_property_target" => Self::TestingIllegalPropertyTarget,
            "testing.registration_key_conflict" => Self::TestingRegistrationKeyConflict,
            "class.not_base" => Self::ClassNotBase,
            "class.sealed_superclass_outside_module" => Self::SealedSuperclassOutsideModule,
            "impl.target.foreign" => Self::ImplForeignTarget,
            "impl.target.not_nominal" => Self::ImplTargetNotNominal,
            "impl.target.type_alias" => Self::ImplTargetTypeAlias,
            "impl.target.specialized_unsupported" => Self::ImplSpecializedTargetUnsupported,
            "impl.where_clause_unsupported" => Self::ImplWhereClauseUnsupported,
            "impl.member.conflict" => Self::ImplMemberConflict,
            "delegation.field_not_found" => Self::DelegationFieldNotFound,
            "delegation.field_type_required" => Self::DelegationFieldTypeRequired,
            "delegation.setter_requires_mutable_field" => Self::DelegationSetterRequiresMutableField,
            "delegation.conformance_unsupported" => Self::DelegationInConformanceUnsupported,
            "associated_type.duplicate" => Self::AssociatedTypeDuplicate,
            "associated_type.unknown" => Self::AssociatedTypeUnknown,
            "associated_type.missing" => Self::AssociatedTypeMissing,
            "associated_type.binding_invalid" => Self::AssociatedTypeBindingInvalid,
            "associated_type.inherent_unsupported" => Self::AssociatedTypeInherentUnsupported,
            "impl.member.constructor_unsupported" => Self::ImplConstructorUnsupported,
            "impl.member.bodyless_unsupported" => Self::ImplBodylessMemberUnsupported,
            "impl.type_parameter.unused" => Self::ImplUnusedTypeParameter,
            "impl.target.enum_case_unsupported" => Self::ImplEnumCaseTargetUnsupported,
            "impl.conformance.overlap" => Self::ImplConformanceOverlap,
            "impl.conformance.incomplete" => Self::ImplConformanceIncomplete,
            "trait.member.conflict" => Self::TraitMemberConflict,
            "trait.dispatch.ambiguous" => Self::TraitDispatchAmbiguous,
            "trait.existential.not_dispatchable" => Self::ExistentialNotDispatchable,
            "impl.derived_conformance.unguarded" => Self::DerivedConformanceUnguarded,
            "impl.derived_conformance.unauthorized" => Self::DerivedConformanceUnauthorized,
            "impl.derived_conformance.overlap" => Self::DerivedConformanceOverlap,
            "impl.conformance.compiler_derived" => Self::ConformanceCompilerDerivedTrait,
            "static.iteration_not_structural" => Self::StaticIterationNotStructural,
            "static.iteration_open_tail_not_finite" => Self::StaticIterationOpenTailNotFinite,
            "const.no-static-receiver" => Self::ConstNoStaticReceiver,
            "const.override-not-const" => Self::ConstOverrideNotConst,
            "const.body-not-static" => Self::ConstBodyNotStatic,
            "static.callee-not-const" => Self::StaticCalleeNotConst,
            "static.raise" => Self::StaticRaise,
            "proof.refinement.escape" => Self::ProofRefinementEscape,
            "proof.refinement.open_runtime_condition" => Self::ProofRefinementOpenRuntimeCondition,
            "proof.refinement.non_refining_alias" => Self::ProofRefinementNonRefiningAlias,
            "proof.condition.unreachable_branch" => Self::ProofConditionUnreachableBranch,
            "final.overridden" => Self::FinalMemberOverridden,
            "class.abstract_instantiation" => Self::AbstractClassInstantiation,
            "class.abstract_members_unresolved" => Self::AbstractMembersUnresolved,
            "class.cannot_reabstract_concrete_member" => Self::CannotReabstractConcreteMember,
            "class.abstract_constructor_visibility" => Self::AbstractConstructorVisibility,
            "visibility.protected_requires_base" => Self::ProtectedRequiresBase,
            "class.stateful_without_constructor" => Self::StatefulClassWithoutConstructor,
            "class.base_unsubclassable_constructors" => Self::BaseClassUnsubclassableConstructors,
            "class.super_forward_mismatch" => Self::SuperForwardMismatch,
            "class.super_forward_requires_primary" => Self::SuperForwardRequiresPrimary,
            "class.header_super_required" => Self::HeaderSuperRequired,
            "class.header_self_before_super" => Self::HeaderSelfBeforeSuper,
            "context.self_outside_method" => Self::SelfOutsideMethod,
            "context.self_type_outside_class" => Self::SelfTypeOutsideClass,
            "context.super_outside_method" => Self::SuperOutsideMethod,
            "attr.invalid_args" => Self::AttributeInvalidArgs,
            "attr.duplicate" => Self::AttributeDuplicate,
            "intrinsic.outside_universe" => Self::IntrinsicOutsideUniverse,
            "intrinsic.invalid_option_value" => Self::InvalidIntrinsicOptionValue,
            "attr.deriving.unknown" => Self::AttrDerivingUnknown,
            "attr.deriving.inapplicable" => Self::AttrDerivingInapplicable,
            "cli.derive.duplicate_derivation" => Self::CliDeriveDuplicateDerivation,
            "cli.derive.flag_non_bool" => Self::CliDeriveFlagNonBool,
            "cli.derive.count_flag_non_int" => Self::CliDeriveCountFlagNonInt,
            "cli.derive.rest_non_list" => Self::CliDeriveRestNonList,
            "cli.derive.required_non_list" => Self::CliDeriveRequiredNonList,
            "cli.derive.unsupported_value_type" => Self::CliDeriveUnsupportedValueType,
            "cli.derive.conflicting_roles" => Self::CliDeriveConflictingRoles,
            "cli.derive.duplicate_long" => Self::CliDeriveDuplicateLong,
            "cli.derive.duplicate_short" => Self::CliDeriveDuplicateShort,
            "cli.derive.duplicate_command" => Self::CliDeriveDuplicateCommand,
            "cli.derive.duplicate_alias" => Self::CliDeriveDuplicateAlias,
            "cli.derive.reserved_spelling" => Self::CliDeriveReservedSpelling,
            "cli.derive.invalid_spelling" => Self::CliDeriveInvalidSpelling,
            "cli.derive.multiple_rest" => Self::CliDeriveMultipleRest,
            "cli.derive.positional_order" => Self::CliDerivePositionalOrder,
            "cli.derive.default_type_mismatch" => Self::CliDeriveDefaultTypeMismatch,
            "cli.derive.flatten_missing_evidence" => Self::CliDeriveFlattenMissingEvidence,
            "cli.derive.flatten_collision" => Self::CliDeriveFlattenCollision,
            "cli.derive.flatten_cycle" => Self::CliDeriveFlattenCycle,
            "cli.derive.unsupported_shape" => Self::CliDeriveUnsupportedShape,
            "lint.deprecated" => Self::Lint(LintCode::Deprecated),
            "lint.dbg_in_release" => Self::Lint(LintCode::DbgInRelease),
            _ => return None,
        })
    }
}

impl std::fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Source-owned location spanning a specific module and byte range.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SemanticSourceSpan {
    pub module: ModuleId,
    pub range: SourceRange,
}

impl SemanticSourceSpan {
    pub fn new(module: ModuleId, range: SourceRange) -> Self {
        Self { module, range }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticLabel {
    pub span: SemanticSourceSpan,
    pub range: SourceRange,
    pub message: String,
}

impl DiagnosticLabel {
    pub fn new(span: SemanticSourceSpan, message: impl Into<String>) -> Self {
        let range = span.range;
        Self {
            span,
            range,
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticFix {
    pub message: String,
    pub replacement: Option<(SourceRange, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DiagnosticGuidance {
    ChangeAnnotation {
        range: SourceRange,
        ty: crate::types::TypeId,
    },
    SupplyAssignableValue {
        expected: crate::types::TypeId,
    },
    UseCallableShape {
        callable: crate::identity::CallableId,
    },
    EstablishTypeEvidence {
        range: SourceRange,
        expected: Option<crate::types::TypeId>,
    },
    ResolveGenericParameter {
        parameter: crate::types::TypeParameterId,
    },
}

impl DiagnosticFix {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            replacement: None,
        }
    }

    pub fn replacement(message: impl Into<String>, range: SourceRange, text: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            replacement: Some((range, text.into())),
        }
    }
}

/// A diagnostic-owned reference into one callable-local explanation arena.
///
/// Explanation IDs are intentionally only meaningful within the callable that
/// allocated them. Qualifying the local ID prevents an aggregated snapshot
/// from accidentally resolving an explanation against the wrong arena.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExplanationRef {
    pub callable: crate::identity::CallableId,
    pub explanation: crate::identity::ExplanationId,
}

impl ExplanationRef {
    pub fn new(callable: crate::identity::CallableId, explanation: crate::identity::ExplanationId) -> Self {
        Self { callable, explanation }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticDiagnostic {
    pub code: DiagnosticCode,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub primary: SemanticSourceSpan,
    pub primary_range: SourceRange,
    pub labels: Vec<DiagnosticLabel>,
    pub notes: Vec<String>,
    pub helps: Vec<String>,
    pub guidance: Vec<DiagnosticGuidance>,
    pub explanations: Vec<ExplanationRef>,
    pub fixes: Vec<DiagnosticFix>,
    pub root_cause: Option<crate::identity::DiagnosticCauseId>,
}

impl SemanticDiagnostic {
    /// Creates an error diagnostic owned by `module`.
    pub fn error_in(module: ModuleId, code: DiagnosticCode, message: impl Into<String>, primary_range: SourceRange) -> Self {
        Self {
            code,
            severity: DiagnosticSeverity::Error,
            message: message.into(),
            primary: SemanticSourceSpan { module, range: primary_range },
            primary_range,
            labels: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
            guidance: Vec::new(),
            explanations: Vec::new(),
            fixes: Vec::new(),
            root_cause: None,
        }
    }

    /// Creates a warning diagnostic owned by `module`.
    pub fn warning_in(module: ModuleId, code: DiagnosticCode, message: impl Into<String>, primary_range: SourceRange) -> Self {
        Self {
            code,
            severity: DiagnosticSeverity::Warning,
            message: message.into(),
            primary: SemanticSourceSpan { module, range: primary_range },
            primary_range,
            labels: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
            guidance: Vec::new(),
            explanations: Vec::new(),
            fixes: Vec::new(),
            root_cause: None,
        }
    }

    pub fn data_used_as_superclass(data_decl: crate::identity::DeclarationId, range: SourceRange) -> Self {
        Self::error_in(
            data_decl.module.clone(),
            DiagnosticCode::DataUsedAsSuperclass,
            format!("data declaration `{}` cannot be used as a superclass", data_decl.name),
            range,
        )
    }

    pub fn superclass_not_base(subclass: crate::identity::DeclarationId, superclass: crate::identity::DeclarationId, range: SourceRange) -> Self {
        Self::error_in(
            subclass.module,
            DiagnosticCode::ClassNotBase,
            format!("class `{}` is not declared as a base class", superclass.name),
            range,
        )
    }

    /// A source class names `SumData`, which only data sum roots may extend.
    pub fn sum_data_superclass(subclass: crate::identity::DeclarationId, range: SourceRange) -> Self {
        Self::error_in(
            subclass.module.clone(),
            DiagnosticCode::ClassNotBase,
            format!("class `{}` cannot extend `SumData`; only data sum declarations may", subclass.name),
            range,
        )
    }

    pub fn sealed_superclass_outside_module(subclass: crate::identity::DeclarationId, superclass: crate::identity::DeclarationId, range: SourceRange) -> Self {
        Self::error_in(
            subclass.module,
            DiagnosticCode::SealedSuperclassOutsideModule,
            format!("sealed base class `{}` can only be subclassed in its declaring module", superclass.name),
            range,
        )
    }

    pub fn info_in(module: ModuleId, code: DiagnosticCode, message: impl Into<String>, primary_range: SourceRange) -> Self {
        Self {
            code,
            severity: DiagnosticSeverity::Information,
            message: message.into(),
            primary: SemanticSourceSpan { module, range: primary_range },
            primary_range,
            labels: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
            guidance: Vec::new(),
            explanations: Vec::new(),
            fixes: Vec::new(),
            root_cause: None,
        }
    }

    pub fn with_label(mut self, range: SourceRange, message: impl Into<String>) -> Self {
        let module = self.primary.module.clone();
        self.labels.push(DiagnosticLabel {
            span: SemanticSourceSpan { module, range },
            range,
            message: message.into(),
        });
        self
    }

    pub fn with_label_in(mut self, module: ModuleId, range: SourceRange, message: impl Into<String>) -> Self {
        self.labels.push(DiagnosticLabel {
            span: SemanticSourceSpan { module, range },
            range,
            message: message.into(),
        });
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.helps.push(help.into());
        self
    }

    pub fn with_guidance(mut self, guidance: DiagnosticGuidance) -> Self {
        self.guidance.push(guidance);
        self
    }

    pub fn with_explanation(mut self, explanation: ExplanationRef) -> Self {
        self.explanations.push(explanation);
        self
    }

    pub fn with_fix(mut self, fix: DiagnosticFix) -> Self {
        self.fixes.push(fix);
        self
    }

    pub fn with_root_cause(mut self, cause: crate::identity::DiagnosticCauseId) -> Self {
        self.root_cause = Some(cause);
        self
    }

    /// Renders this diagnostic to a formatted ANSI snippet if source text is available.
    pub fn render(&self, source_text: Option<&str>, path: Option<&str>) -> String {
        use telos_diagnostics::snippet::{Label, LabelKind, LabelRole, Snippet};
        use telos_diagnostics::style::RenderConfig;

        if let Some(src) = source_text {
            let snippet = if let Some(p) = path { Snippet::with_file(p) } else { Snippet::new() };

            let mut labels = vec![Label {
                span: self.primary_range,
                text: &self.message,
                kind: LabelKind::Primary,
            }];

            for label in self.labels.iter().filter(|label| label.span.module == self.primary.module) {
                labels.push(Label {
                    span: label.range,
                    text: &label.message,
                    kind: LabelKind::Secondary(LabelRole::Supporting),
                });
            }

            let config = RenderConfig::default();
            snippet.render(src, &labels, &config)
        } else {
            format!("[{}]: {}", self.code.as_str(), self.message)
        }
    }
}

impl crate::snapshot::SemanticSnapshot {
    /// Resolves a callable-qualified explanation reference within this exact
    /// immutable snapshot.
    pub fn explanation_node(&self, reference: &ExplanationRef) -> Option<&crate::explain::ExplanationNode> {
        self.callable_analyses.get(&reference.callable)?.explanations.get(reference.explanation)
    }

    /// Returns the callable-local explanation arena owned by this snapshot.
    pub fn explanation_arena(&self, callable: &crate::identity::CallableId) -> Option<&crate::explain::ExplanationArena> {
        Some(self.callable_analyses.get(callable)?.explanations.as_ref())
    }
}
