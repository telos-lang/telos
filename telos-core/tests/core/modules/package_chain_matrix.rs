//! F04-R semantic-authority matrix across package boundaries.
//!
//! Each row builds a small synthetic package topology, removes provider source,
//! loads the consumer from artifacts, and asserts stable semantic identity before
//! it looks at runtime output. Output is supplementary (F04-D). Rows are named
//! by their F04 matrix ID so the evidence ledger can map them one to one.

use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::LoadedUniverseArtifact;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::{LoadedPackageArtifact, build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::{BufferedOutput, VM};
use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableImplRef, StableModuleRef};

use super::modules_package_chain_support::{
    ArtifactAuthority, CallEnvironmentObservation, ImportObservation, ImportTarget, ParameterObservation, ParameterOwner, RequirementObservation,
    SelectionObservation, authority_of, full_universe, module_named, package, remove_package_source, rewrite_conformance_witnesses, with_edited_executable,
};
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::module_world::BindingSemanticsV1;
use telos_compiler_artifact::module_world_v5::ModuleRefV1;
use telos_compiler_artifact::module_world_v7::BindingAccessV1;
use telos_compiler_artifact::module_world_v8::{LinkedRouteTargetV1, ModuleWorldV8};
use telos_compiler_artifact::section::SectionKind;
use telos_core::heap::Object;
use telos_core::value::Value;

/// Provider `aliasorigin` owns `original`; bridge `aliasbridge` re-exports it as `forwarded`.
const ORIGIN_VALUES: &str = "const original = 17\nexport original\n";

/// Provider `evidenceprov`: a trait with an associated output and one impl, plus a
/// class-side generic whose bounded call is resolved through a conformance slot.
const EVIDENCE_MEASURE: &str = "trait Measurable {\n  type Output\n  scaled(_ factor: Int) -> Self::Output\n}\n\
data Length(_ value: Int)\ndata Area(_ value: Int)\n\
impl Measurable for Length {\n  type Output = Area\n  scaled(_ factor: Int) -> Area { Area(self.value * factor) }\n}\n\
class Scaler {\n  \n  Self.twice<M>(_ value: M, _ factor: Int) -> Area\n    where M |= Measurable, <M as Measurable>::Output == Area\n  { value.scaled(factor) }\n}\n\
export Measurable\nexport Length\nexport Area\nexport Scaler\n";

/// Consumer with one concrete trait call and one bounded generic call, both
/// discharged by the provider's impl.
const EVIDENCE_CALLER: &str = "from evidenceprov.measure import Measurable, Length, Area\n\
class Caller {\n  \n  init Self() { self }\n  scale<M>(_ value: M, _ factor: Int) -> Area\n    where M |= Measurable, <M as Measurable>::Output == Area\n  { value.scaled(factor) }\n}\n\
System.print(Length(3).scaled(4).value)\n\
System.print(Caller().scale(Length(3), 4).value)\n";

/// First-hop re-export of the provider's evidence surface, for depth-3 forwarding.
const EVIDENCE_RELAY: &str = "export Measurable from evidenceprov.measure\nexport Length from evidenceprov.measure\nexport Area from evidenceprov.measure\n";

/// Depth-3 consumer: reaches the provider's trait and impl only through the relay.
const DEPTH_CALLER: &str = "from evidencerelay.surface import Measurable, Length, Area\n\
class Caller {\n  \n  init Self() { self }\n  scale<M>(_ value: M, _ factor: Int) -> Area\n    where M |= Measurable, <M as Measurable>::Output == Area\n  { value.scaled(factor) }\n}\n\
System.print(Length(3).scaled(4).value)\n\
System.print(Caller().scale(Length(3), 4).value)\n";

/// Canonical declaration `path` inside `module`.
fn declaration(module: &StableModuleRef, path: &[&str]) -> StableDeclarationRef {
    StableDeclarationRef {
        module: module.clone(),
        path: path.iter().map(|segment| (*segment).into()).collect(),
    }
}

/// The exact `Scaler.twice` callable: a class-side generic declared by the provider.
fn twice_callable(measure: &StableModuleRef) -> StableCallableRef {
    StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(declaration(measure, &["Scaler"])),
        side: StableDispatchSide::Class,
        selector: "twice(_,_)".into(),
    }
}

/// The provider impl's `scaled` witness callable, owned by that impl.
fn witness_callable(implementation: &StableImplRef) -> StableCallableRef {
    StableCallableRef {
        owner: StableCallableOwnerRef::Conformance(implementation.clone()),
        side: StableDispatchSide::Instance,
        selector: "scaled(_)".into(),
    }
}

/// The single specialization of the consumer callable selected by `selector`.
fn specialization<'a>(authority: &'a ArtifactAuthority, selector: &str) -> &'a CallEnvironmentObservation {
    let mut matches = authority
        .environments
        .iter()
        .filter(|environment| environment.callable.selector.as_ref() == selector);
    let found = matches
        .next()
        .unwrap_or_else(|| panic!("no specialization of `{selector}`: {:?}", authority.environments));
    assert!(matches.next().is_none(), "exactly one specialization of `{selector}`");
    found
}

/// Runs a source-free loaded package and returns its captured output bytes.
fn run_loaded(loaded: &LoadedPackageArtifact, universe: &LoadedUniverseArtifact) -> Vec<u8> {
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package chain without source");
    captured.bytes()
}

/// Verifies a package's V8 linked route names the expected external stable target.
fn assert_external_linked_binding_route(
    bytes: &[u8],
    limits: &ValidationLimits,
    owner_module: &str,
    public_name: &str,
    target_module: &StableModuleRef,
    target_name: &str,
) {
    let container = TeloscContainerView::parse(bytes, limits).expect("parse route-owning package artifact");
    let payload = container.require_section(SectionKind::ModuleWorld).expect("module-world section");
    let world = ModuleWorldV8::decode(payload, limits).expect("decode schema-8 module world");
    let base = &world.module_world.module_world;
    let owner_index = base
        .modules
        .iter()
        .position(|module| module.identity.path.last().is_some_and(|part| part.as_ref() == owner_module))
        .unwrap_or_else(|| panic!("artifact has no route-owning module `{owner_module}`"));
    let selector = telos_common::selector::Selector::getter(public_name)
        .expect("valid getter name")
        .encode();
    let route = world
        .linked_routes
        .iter()
        .find(|route| route.module.0 as usize == owner_index && route.public_selector == selector)
        .unwrap_or_else(|| panic!("artifact has no linked Getter route `{owner_module}.{public_name}`"));
    let LinkedRouteTargetV1::Binding {
        module: ModuleRefV1::External { module },
        name,
        semantics: BindingSemanticsV1::StaticConstant,
        access: BindingAccessV1::Get,
    } = &route.target
    else {
        panic!("route `{owner_module}.{public_name}` is not bound to an external module: {:?}", route.target);
    };
    assert_eq!(
        base.external_modules.get(module.0 as usize),
        Some(target_module),
        "linked target preserves the provider's stable module identity"
    );
    assert_eq!(name.as_str(), target_name, "linked target preserves the provider binding name");
}

/// Verifies one V8 route is an exact function route to the expected stable
/// module-function owner and selector. Works for both local provider routes and
/// re-exported/external targets; the wire's module reference is resolved back
/// to stable artifact identity before comparison.
fn assert_linked_function_route(
    bytes: &[u8],
    limits: &ValidationLimits,
    owner_module: &str,
    public_selector: telos_common::selector::Selector,
    target_module: &StableModuleRef,
    target_selector: telos_common::selector::Selector,
) {
    let container = TeloscContainerView::parse(bytes, limits).expect("parse function-route package artifact");
    let payload = container.require_section(SectionKind::ModuleWorld).expect("module-world section");
    let world = ModuleWorldV8::decode(payload, limits).expect("decode schema-8 module world");
    let base = &world.module_world.module_world;
    let owner_index = base
        .modules
        .iter()
        .position(|module| module.identity.path.last().is_some_and(|part| part.as_ref() == owner_module))
        .unwrap_or_else(|| panic!("artifact has no route-owning module `{owner_module}`"));
    let encoded_public = public_selector.encode();
    let route = world
        .linked_routes
        .iter()
        .find(|route| route.module.0 as usize == owner_index && route.public_selector == encoded_public)
        .unwrap_or_else(|| panic!("artifact has no linked function route `{owner_module}.{encoded_public}`"));
    let LinkedRouteTargetV1::Function { module, selector } = &route.target else {
        panic!("route `{owner_module}.{encoded_public}` is not a function target: {:?}", route.target);
    };
    let resolved_module = match module {
        ModuleRefV1::Local { module } => base
            .modules
            .get(module.0 as usize)
            .map(|module| &module.identity)
            .expect("local function route module"),
        ModuleRefV1::External { module } => base.external_modules.get(module.0 as usize).expect("external function route module"),
    };
    assert_eq!(resolved_module, target_module, "linked function target preserves stable module identity");
    assert_eq!(selector.as_str(), target_selector.encode(), "linked function target preserves exact selector identity");
}

fn module_function_callable(module: &StableModuleRef, selector: &str) -> StableCallableRef {
    StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["<module-behavior>".into()]),
        }),
        side: StableDispatchSide::Instance,
        selector: selector.into(),
    }
}

#[test]
fn p11_module_functions_execute_from_source_denied_v8_package_chain() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let provider = package(
        &root,
        "routeprov",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            (
                "api.telos",
                "export fn identity<T>(_ value: T) -> T { value }\nexport fn answer -> Int { 41 }\n",
            ),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "routecaller",
        &["routeprov"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from routeprov.api import identity(_), answer\nSystem.print(identity(7))\nSystem.print(answer)\n",
            ),
        ],
    );

    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider with generic Method and Getter module functions")
        .bytes;
    let provider_authority = authority_of(&provider_bytes, &limits);
    let api = module_named(&provider_authority, "api");

    let identity_selector =
        telos_common::selector::Selector::method("identity", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    let answer_selector = telos_common::selector::Selector::getter("answer").unwrap();
    assert_linked_function_route(
        &provider_bytes,
        &limits,
        "api",
        identity_selector.clone(),
        &api,
        identity_selector.clone(),
    );
    assert_linked_function_route(
        &provider_bytes,
        &limits,
        "api",
        answer_selector.clone(),
        &api,
        answer_selector,
    );

    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build consumer over exact module-function routes")
        .bytes;
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let identity_callable = module_function_callable(&api, &identity_selector.encode());
    let environment = consumer_authority
        .environments
        .iter()
        .find(|environment| environment.callable == identity_callable)
        .unwrap_or_else(|| {
            panic!(
                "consumer artifact must retain a generic call environment for provider module function: {:?}",
                consumer_authority.environments
            )
        });
    assert_eq!(
        environment.parameters,
        vec![ParameterObservation {
            owner: ParameterOwner::Callable(identity_callable),
            index: 0,
        }],
        "generic module-function specialization keeps callable-owned binder identity"
    );

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("load consumer and provider with all package source denied");
    assert_eq!(loaded.modules(), consumer_authority.modules);
    assert_eq!(
        run_loaded(&loaded, &universe),
        b"7\n41\n",
        "V8 function routes, generic specialization and Getter/Method selector distinction survive source denial"
    );
}

#[test]
fn p11_reexported_generic_module_function_keeps_provider_origin_source_free() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let provider = package(
        &root,
        "routeorigin",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            ("api.telos", "export fn parse<T>(_ value: T) -> T { value }\n"),
            ("main.telos", ""),
        ],
    );
    let bridge = package(
        &root,
        "routebridge",
        &["routeorigin"],
        &[
            (".telos", "expose .relay\nexpose .main\n"),
            ("relay.telos", "export parse(_) as decode from routeorigin.api\n"),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "routeleaf",
        &["routebridge"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from routebridge.relay import decode(_)\nSystem.print(decode(9))\n"),
        ],
    );

    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build module-function origin artifact")
        .bytes;
    let provider_authority = authority_of(&provider_bytes, &limits);
    let api = module_named(&provider_authority, "api");
    let canonical = telos_common::selector::Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    let public = telos_common::selector::Selector::method("decode", [telos_common::selector::SelectorSlot::Positional]).unwrap();

    let bridge_bytes = build_full_package_telosc(&bridge, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build exact selector alias artifact")
        .bytes;
    assert_linked_function_route(
        &bridge_bytes,
        &limits,
        "relay",
        public.clone(),
        &api,
        canonical.clone(),
    );

    let consumer_bytes = build_full_package_telosc(
        &consumer,
        &universe,
        &[provider_bytes.clone(), bridge_bytes.clone()],
        &limits,
    )
    .expect("build leaf over re-exported generic module function")
    .bytes;
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let provider_callable = module_function_callable(&api, &canonical.encode());
    let environment = consumer_authority
        .environments
        .iter()
        .find(|environment| environment.callable == provider_callable)
        .unwrap_or_else(|| {
            panic!(
                "leaf specialization must retain the origin provider callable through the alias: {:?}",
                consumer_authority.environments
            )
        });
    assert_eq!(
        environment.parameters,
        vec![ParameterObservation {
            owner: ParameterOwner::Callable(provider_callable),
            index: 0,
        }],
        "alias rebasing must not re-own the provider callable's generic binder"
    );

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(
        &consumer_bytes,
        &universe,
        &[provider_bytes, bridge_bytes],
        &limits,
    )
    .expect("load two-hop module-function artifact chain after source denial");
    assert_eq!(loaded.modules(), consumer_authority.modules);
    assert_eq!(
        run_loaded(&loaded, &universe),
        b"9\n",
        "re-exported exact module-function route executes with canonical provider authority"
    );
}

#[test]
fn p11_labeled_module_function_executes_from_source_denied_v8_package_chain() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let provider = package(
        &root,
        "labelprov",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            ("api.telos", "export fn scale(_ value: Int, by factor: Int) -> Int { value * factor }\n"),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "labelcaller",
        &["labelprov"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from labelprov.api import scale(_,by)\nSystem.print(scale(6, by: 7))\n"),
        ],
    );

    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider with labeled module function")
        .bytes;
    let provider_authority = authority_of(&provider_bytes, &limits);
    let api = module_named(&provider_authority, "api");
    let scale_selector = telos_common::selector::Selector::method(
        "scale",
        [
            telos_common::selector::SelectorSlot::Positional,
            telos_common::selector::SelectorSlot::Label("by".into()),
        ],
    )
    .unwrap();
    assert_eq!(scale_selector.encode(), "scale(_,by)", "labeled module function selector renders positional then label");
    assert_linked_function_route(
        &provider_bytes,
        &limits,
        "api",
        scale_selector.clone(),
        &api,
        scale_selector.clone(),
    );

    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build consumer over labeled module-function route")
        .bytes;
    let consumer_authority = authority_of(&consumer_bytes, &limits);

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("load consumer and provider with all package source denied");
    assert_eq!(loaded.modules(), consumer_authority.modules);
    assert_eq!(
        run_loaded(&loaded, &universe),
        b"42\n",
        "labeled module-function route executes from artifacts after source denial"
    );
}

#[test]
fn f04_alias_01_reexport_keeps_lexical_binding_and_origin_owner() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let origin = package(
        &root,
        "aliasorigin",
        &[],
        &[
            (".telos", "expose .values\nexpose .main\n"),
            ("values.telos", ORIGIN_VALUES),
            ("main.telos", ""),
        ],
    );
    let bridge = package(
        &root,
        "aliasbridge",
        &["aliasorigin"],
        &[
            (".telos", "expose .relay\nexpose .main\n"),
            ("relay.telos", "export original as forwarded from aliasorigin.values\n"),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "aliasconsumer",
        &["aliasbridge"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from aliasbridge.relay import forwarded\nSystem.print(forwarded)\n"),
        ],
    );
    let origin = build_full_package_telosc(&origin, &universe, &[], &limits)
        .expect("build origin artifact")
        .bytes;
    let bridge = build_full_package_telosc(&bridge, &universe, std::slice::from_ref(&origin), &limits)
        .expect("build bridge artifact")
        .bytes;
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, &[origin.clone(), bridge.clone()], &limits)
        .expect("build consumer artifact over origin and bridge")
        .bytes;
    let origin_authority = authority_of(&origin, &limits);
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let origin_values = module_named(&origin_authority, "values");
    assert_external_linked_binding_route(&bridge, &limits, "relay", "forwarded", &origin_values, "original");

    // Lexical identity: the consumer spells `forwarded`.
    let lexical: Vec<&ImportObservation> = consumer_authority
        .imports
        .iter()
        .filter(|import| import.local_name.as_ref() == "forwarded")
        .collect();
    assert_eq!(
        lexical.len(),
        1,
        "consumer declares one lexical `forwarded` binding: {:?}",
        consumer_authority.imports
    );
    // Canonical identity: the same binding resolves to the origin-owned `original`,
    // not to the bridge module that re-exported it.
    assert_eq!(
        lexical[0].target,
        ImportTarget::Binding {
            module: origin_values.clone(),
            name: "original".into(),
        },
        "re-export must keep the origin as canonical owner",
    );
    assert!(
        consumer_authority.external_modules.contains(&origin_values),
        "consumer references origin module by its artifact-own identity: {:?}",
        consumer_authority.external_modules
    );

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[origin, bridge], &limits).expect("load consumer over origin and bridge");
    assert_eq!(
        loaded.modules(),
        consumer_authority.modules,
        "artifact-loaded module identity equals build-time authority"
    );
    assert_eq!(run_loaded(&loaded, &universe), b"17\n");
}

#[test]
fn f04_static_constant_getter_stays_lazy_after_source_denied_install() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "lazyprovider",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            ("api.telos", "const delayed = [10, 20]\nexport delayed\n"),
            ("main.telos", ""),
        ],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact with a static Getter")
        .bytes;
    remove_package_source(&root);

    let loaded = load_package_telosc_from_bytes(&provider_bytes, &universe, &[], &limits)
        .expect("load provider through the source-free package artifact path");
    let api_id = telos_modules::ModuleId::resolved(
        loaded.project,
        telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("api").expect("valid module component"),
        ]),
    );
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    loaded.install_into(&mut vm).expect("materialize source-free provider routes");
    let api_object = vm
        .module_registry
        .get(&api_id)
        .expect("provider api module materialized")
        .object;
    let delayed = vm.interner.intern("delayed");
    let receiver = Value::obj(api_object);

    assert!(
        receiver.lookup_method(&vm, delayed).is_some(),
        "installing the artifact installs the module Getter projection"
    );
    assert!(
        !vm.heap.module(api_object).static_constants.contains_key(&delayed),
        "installing an exported static Getter does not materialize its value"
    );

    let first = vm.send_dynamic(receiver, delayed, &[]).expect("first dynamic Getter read");
    assert!(
        vm.heap.module(api_object).static_constants.contains_key(&delayed),
        "the first Getter read materializes the value in its canonical owner"
    );
    let second = vm.send_dynamic(receiver, delayed, &[]).expect("repeated dynamic Getter read");
    assert_eq!(first, second, "repeated reads reuse the owner-cached value");
    assert!(
        matches!(
            vm.heap.get(first.as_obj().expect("static vector is heap-backed")),
            Object::Vector(_)
        ),
        "the source-free Getter returns the artifact-backed Vector"
    );
}

#[test]
fn f04_evidence_01_trait_witness_is_provider_owned_across_one_boundary() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "evidenceprov",
        &[],
        &[
            (".telos", "expose .measure\nexpose .main\n"),
            ("measure.telos", EVIDENCE_MEASURE),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "evidencecaller",
        &["evidenceprov"],
        &[(".telos", "expose .main\n"), ("main.telos", EVIDENCE_CALLER)],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let provider_authority = authority_of(&provider_bytes, &limits);
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build consumer artifact over provider")
        .bytes;
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let measure = module_named(&provider_authority, "measure");
    let requirement = declaration(&measure, &["Measurable"]);

    // Statically resolved call: exact witness selected from the provider impl.
    let witnesses = consumer_authority.evidence_from(&measure);
    assert_eq!(witnesses.len(), 1, "exactly one provider witness: {:?}", consumer_authority.trait_evidence);
    let witness = witnesses[0];
    assert_eq!(
        witness.requirement_owner, requirement,
        "witness discharges the provider-owned trait requirement"
    );
    assert_eq!(witness.requirement_selector.as_ref(), "scaled(_)");
    assert_eq!(witness.requirement_side, StableDispatchSide::Instance);
    assert!(!witness.selection_is_trait_default, "the impl's own body is selected, not the trait default");
    assert_eq!(witness.selection, SelectionObservation::Callable(witness_callable(&witness.source_impl)));

    // Bounded generic call: the same requirement is discharged through a conformance slot,
    // and the slot's witness is that same provider impl.
    assert!(
        consumer_authority.requirements.contains(&RequirementObservation {
            owner: requirement,
            selector: "scaled(_)".into(),
            side: StableDispatchSide::Instance,
            slot: 0,
        }),
        "bounded call names the provider requirement by slot: {:?}",
        consumer_authority.requirements
    );
    assert_eq!(
        specialization(&consumer_authority, "scale(_,_)").witnesses,
        vec![witness_callable(&witness.source_impl)],
        "bounded slot is filled by the same provider impl as the static call",
    );

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[provider_bytes], &limits).expect("load consumer over provider");
    assert_eq!(loaded.modules(), consumer_authority.modules);
    assert_eq!(run_loaded(&loaded, &universe), b"12\n12\n");
}

#[test]
fn f04_evidence_02_forwarded_witness_keeps_origin_owner_at_depth_three() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "evidenceprov",
        &[],
        &[
            (".telos", "expose .measure\nexpose .main\n"),
            ("measure.telos", EVIDENCE_MEASURE),
            ("main.telos", ""),
        ],
    );
    let relay = package(
        &root,
        "evidencerelay",
        &["evidenceprov"],
        &[
            (".telos", "expose .surface\nexpose .main\n"),
            ("surface.telos", EVIDENCE_RELAY),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "evidencedepth",
        &["evidencerelay", "evidenceprov"],
        &[(".telos", "expose .main\n"), ("main.telos", DEPTH_CALLER)],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let relay_bytes = build_full_package_telosc(&relay, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build relay artifact")
        .bytes;
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, &[provider_bytes.clone(), relay_bytes.clone()], &limits)
        .expect("build depth-three consumer")
        .bytes;
    let provider_authority = authority_of(&provider_bytes, &limits);
    let relay_authority = authority_of(&relay_bytes, &limits);
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let measure = module_named(&provider_authority, "measure");
    let surface = module_named(&relay_authority, "surface");

    assert!(
        consumer_authority.external_modules.contains(&measure),
        "consumer references the provider's measure module by its own identity: {:?}",
        consumer_authority.external_modules
    );
    assert!(
        consumer_authority.evidence_from(&surface).is_empty(),
        "a re-exporting relay never becomes the witness owner"
    );

    let witnesses = consumer_authority.evidence_from(&measure);
    assert_eq!(
        witnesses.len(),
        1,
        "exactly one forwarded provider witness: {:?}",
        consumer_authority.trait_evidence
    );
    assert_eq!(
        witnesses[0].requirement_owner,
        declaration(&measure, &["Measurable"]),
        "forwarded requirement remains the provider trait"
    );
    assert_eq!(
        witnesses[0].selection,
        SelectionObservation::Callable(witness_callable(&witnesses[0].source_impl))
    );
    assert_eq!(
        specialization(&consumer_authority, "scale(_,_)").witnesses,
        vec![witness_callable(&witnesses[0].source_impl)],
        "bounded slot resolves to the original provider impl, not a relay copy",
    );

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[provider_bytes, relay_bytes], &limits).expect("load depth-three consumer");
    assert_eq!(loaded.modules(), consumer_authority.modules);
    assert_eq!(run_loaded(&loaded, &universe), b"12\n12\n");
}

#[test]
fn f04_generic_01_bounded_generic_call_selects_exact_provider_callable() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "evidenceprov",
        &[],
        &[
            (".telos", "expose .measure\nexpose .main\n"),
            ("measure.telos", EVIDENCE_MEASURE),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "genericcaller",
        &["evidenceprov"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from evidenceprov.measure import Length, Scaler\nSystem.print(Scaler.twice(Length(3), 4).value)\n",
            ),
        ],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let provider_authority = authority_of(&provider_bytes, &limits);
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build generic consumer")
        .bytes;
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let measure = module_named(&provider_authority, "measure");

    // The exact specialized callable: provider `Scaler`'s class-side `twice`.
    let twice = twice_callable(&measure);
    let environment = consumer_authority
        .environments
        .iter()
        .find(|environment| environment.callable == twice)
        .unwrap_or_else(|| panic!("consumer specializes the exact provider callable: {:?}", consumer_authority.environments));
    // Exact generic bindings: one parameter, owned by `twice` itself, not by a consumer-local owner.
    assert_eq!(
        environment.parameters,
        vec![ParameterObservation {
            owner: ParameterOwner::Callable(twice.clone()),
            index: 0,
        }],
    );
    // Exact conformance evidence: the slot resolves to the provider impl's `scaled`, not Dynamic.
    assert_eq!(
        environment.witnesses.len(),
        1,
        "conformance slot resolved to one witness: {:?}",
        environment.witnesses
    );
    let StableCallableOwnerRef::Conformance(implementation) = &environment.witnesses[0].owner else {
        panic!("witness must be a conformance-owned callable: {:?}", environment.witnesses[0]);
    };
    assert_eq!(implementation.module, measure, "witness is owned by the provider module");
    assert_eq!(environment.witnesses[0], witness_callable(implementation));

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[provider_bytes], &limits).expect("load generic consumer");
    assert_eq!(run_loaded(&loaded, &universe), b"12\n");
}

#[test]
fn f04_hostile_01_missing_provider_artifact_fails_closed() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let origin = package(
        &root,
        "aliasorigin",
        &[],
        &[
            (".telos", "expose .values\nexpose .main\n"),
            ("values.telos", ORIGIN_VALUES),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "aliasconsumer",
        &["aliasorigin"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from aliasorigin.values import original\nSystem.print(original)\n"),
        ],
    );
    let origin_bytes = build_full_package_telosc(&origin, &universe, &[], &limits)
        .expect("build origin artifact")
        .bytes;
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&origin_bytes), &limits)
        .expect("build consumer over origin")
        .bytes;
    remove_package_source(&root);
    let error = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[], &limits)
        .err()
        .expect("consumer without its provider artifact must not load");
    assert!(
        error.to_string().contains("package dependency is missing its exact artifact authority"),
        "fails at dependency resolution, not by guessing a local owner: {error}"
    );
}

#[test]
fn f04_hostile_02_wrong_provider_identity_fails_closed() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let origin = package(
        &root,
        "aliasorigin",
        &[],
        &[
            (".telos", "expose .values\nexpose .main\n"),
            ("values.telos", ORIGIN_VALUES),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "aliasconsumer",
        &["aliasorigin"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from aliasorigin.values import original\nSystem.print(original)\n"),
        ],
    );
    let origin_bytes = build_full_package_telosc(&origin, &universe, &[], &limits)
        .expect("build origin artifact")
        .bytes;
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&origin_bytes), &limits)
        .expect("build consumer over origin")
        .bytes;

    // Same module names, different exact package identity: the artifact is valid but is not the provider.
    let impostor_root = scratch.path().join("impostor");
    let impostor = package(
        &impostor_root,
        "aliasorigin",
        &[],
        &[
            (".telos", "expose .values\nexpose .main\n"),
            ("values.telos", ORIGIN_VALUES),
            ("main.telos", ""),
        ],
    );
    let manifest = std::fs::read_to_string(impostor.join("Archon.toml")).expect("read impostor manifest");
    std::fs::write(impostor.join("Archon.toml"), manifest.replace("version = \"0.1.0\"", "version = \"0.2.0\"")).expect("bump impostor version");
    let impostor_bytes = build_full_package_telosc(&impostor, &universe, &[], &limits)
        .expect("build impostor artifact")
        .bytes;
    assert_ne!(
        authority_of(&origin_bytes, &limits).project,
        authority_of(&impostor_bytes, &limits).project,
        "impostor carries a different exact project identity"
    );

    remove_package_source(&root);
    let error = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[impostor_bytes], &limits)
        .err()
        .expect("consumer must not accept a same-named provider with a different identity");
    // A same-named artifact with another exact identity is not the provider: its authority is absent.
    assert!(
        error.to_string().contains("package dependency is missing its exact artifact authority"),
        "wrong identity is rejected at dependency resolution: {error}"
    );
}

#[test]
fn f04_cold_warm_01_rebuilt_authority_is_identical_and_load_preserves_it() {
    let limits = ValidationLimits::default();
    let build_chain = |scratch: &std::path::Path| -> (Vec<u8>, Vec<u8>, ArtifactAuthority) {
        let universe = full_universe(&limits, scratch);
        let root = scratch.join("packages");
        let provider = package(
            &root,
            "evidenceprov",
            &[],
            &[
                (".telos", "expose .measure\nexpose .main\n"),
                ("measure.telos", EVIDENCE_MEASURE),
                ("main.telos", ""),
            ],
        );
        let consumer = package(
            &root,
            "evidencecaller",
            &["evidenceprov"],
            &[(".telos", "expose .main\n"), ("main.telos", EVIDENCE_CALLER)],
        );
        let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
            .expect("build provider artifact")
            .bytes;
        let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
            .expect("build consumer artifact")
            .bytes;
        let authority = authority_of(&consumer_bytes, &limits);
        (provider_bytes, consumer_bytes, authority)
    };

    let cold_scratch = tempfile::tempdir().expect("cold scratch directory");
    let (_, cold_bytes, cold) = build_chain(cold_scratch.path());
    let warm_scratch = tempfile::tempdir().expect("warm scratch directory");
    let (provider, warm_bytes, warm) = build_chain(warm_scratch.path());
    assert_eq!(cold, warm, "a second cold build observes the same canonical authority");
    assert_eq!(authority_of(&cold_bytes, &limits), cold, "re-reading the same bytes is stable");

    let universe = full_universe(&limits, warm_scratch.path());
    remove_package_source(&warm_scratch.path().join("packages"));
    let loaded = load_package_telosc_from_bytes(&warm_bytes, &universe, &[provider], &limits).expect("load warm build");
    assert_eq!(loaded.modules(), cold.modules, "loaded identity equals the cold build's identity");
}

/// Provider `condprov`: a conditional inherent `doubled` on `Cell<T>`, applicable only
/// where `T` conforms to the provider's `Doubling` trait.
const CONDITIONAL_CELLS: &str = "trait Doubling {\n  twice -> Self\n}\n\
data Scalar(_ value: Int)\nimpl Doubling for Scalar {\n  twice -> Scalar { Scalar(self.value * 2) }\n}\n\
data Cell<T>(_ value: T)\nimpl<T> Cell<T> where T |= Doubling {\n  doubled -> Cell<T> { Cell<T>(self.value.twice) }\n}\n\
export Doubling\nexport Scalar\nexport Cell\n";

#[test]
fn f04_cond_01_conditional_inherent_selection_survives_boundary() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "condprov",
        &[],
        &[
            (".telos", "expose .cells\nexpose .main\n"),
            ("cells.telos", CONDITIONAL_CELLS),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "condcaller",
        &["condprov"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from condprov.cells import Cell, Scalar\nSystem.print(Cell(Scalar(4)).doubled.value.value)\n",
            ),
        ],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let provider_authority = authority_of(&provider_bytes, &limits);
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build consumer over provider")
        .bytes;
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let cells = module_named(&provider_authority, "cells");
    let cell = declaration(&cells, &["Cell"]);

    // Selected callable: exactly the provider's conditional `Cell.doubled`.
    let doubled = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(cell.clone()),
        side: StableDispatchSide::Instance,
        selector: "doubled".into(),
    };
    let environment = consumer_authority
        .environments
        .iter()
        .find(|environment| environment.callable == doubled)
        .unwrap_or_else(|| panic!("consumer selects the provider's conditional `doubled`: {:?}", consumer_authority.environments));
    // Selected implementation: the conditional inherent impl that carries the applicability proof.
    let conditional_impl = environment
        .parameters
        .iter()
        .find_map(|parameter| match &parameter.owner {
            ParameterOwner::Implementation(implementation) => Some(implementation.clone()),
            ParameterOwner::Declaration(_) | ParameterOwner::Callable(_) => None,
        })
        .expect("conditional impl owns a bound parameter");
    assert_eq!(conditional_impl.module, cells, "applicability is proven by the provider's own impl");
    // Exact specialization: `Cell`'s `T` and the conditional impl's `T` are both bound.
    assert!(
        environment.parameters.contains(&ParameterObservation {
            owner: ParameterOwner::Declaration(cell),
            index: 0,
        }),
        "Cell's parameter is bound: {:?}",
        environment.parameters
    );
    assert!(
        environment.parameters.contains(&ParameterObservation {
            owner: ParameterOwner::Implementation(conditional_impl.clone()),
            index: 0,
        }),
        "conditional impl's parameter is bound: {:?}",
        environment.parameters
    );
    // Exact capability evidence: the slot is the trait conformance on `Scalar`, not the inherent impl.
    assert_eq!(environment.witnesses.len(), 1, "one witness: {:?}", environment.witnesses);
    let StableCallableOwnerRef::Conformance(witness_impl) = &environment.witnesses[0].owner else {
        panic!("witness must be a conformance-owned callable: {:?}", environment.witnesses[0]);
    };
    assert_eq!(witness_impl.module, cells);
    assert_ne!(witness_impl, &conditional_impl, "witness is the Doubling conformance, not the conditional impl");
    assert_eq!(environment.witnesses[0].selector.as_ref(), "twice");
    assert!(
        !consumer_authority.modules.contains(&cells),
        "consumer never owns the provider's conditional impl"
    );

    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[provider_bytes], &limits).expect("load consumer over provider");
    assert_eq!(loaded.modules(), consumer_authority.modules);
    assert_eq!(run_loaded(&loaded, &universe), b"8\n");
}

#[test]
fn f04_cond_02_inapplicable_conditional_selects_nothing_on_both_paths() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "condprov",
        &[],
        &[
            (".telos", "expose .cells\nexpose .main\n"),
            ("cells.telos", CONDITIONAL_CELLS),
            ("main.telos", ""),
        ],
    );
    // `Int` does not conform to `Doubling`, so the conditional `doubled` is not applicable.
    let consumer = package(
        &root,
        "condrejected",
        &["condprov"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from condprov.cells import Cell\nSystem.print(Cell(4).doubled.value)\n"),
        ],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;

    // Source-full reference: the same consumer, provider source still present.
    let source_full = ProgramCompiler::compile_entry_selection(EntrySelection::Project(consumer.clone())).expect("source-full consumer compiles");
    let source_run = VM::new_with_output(Box::new(BufferedOutput::new()))
        .run_compiled(&source_full)
        .expect_err("source-full run must reject the inapplicable call");
    assert!(
        source_run.to_string().contains("does not understand 'doubled'"),
        "source-full rejects by missing applicability: {source_run}"
    );

    // Artifact path: no conditional selection may be fabricated for an inapplicable candidate.
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("artifact consumer builds without fabricating a selection")
        .bytes;
    let consumer_authority = authority_of(&consumer_bytes, &limits);
    let cells = module_named(&authority_of(&provider_bytes, &limits), "cells");
    assert!(
        consumer_authority
            .environments
            .iter()
            .all(|environment| environment.callable.selector.as_ref() != "doubled"),
        "no exact `doubled` specialization is fabricated: {:?}",
        consumer_authority.environments
    );
    assert!(
        consumer_authority.trait_evidence.is_empty(),
        "no witness is fabricated: {:?}",
        consumer_authority.trait_evidence
    );
    assert!(
        !consumer_authority.modules.contains(&cells),
        "consumer never owns the provider's conditional impl"
    );

    // Artifact runtime: the same rejection as the source-full path.
    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer_bytes, &universe, &[provider_bytes], &limits).expect("load consumer over provider");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    vm.set_output(Box::new(BufferedOutput::new()));
    let artifact_run = loaded.install_into(&mut vm).expect_err("artifact run must reject the inapplicable call");
    assert!(
        artifact_run.to_string().contains("does not understand 'doubled'"),
        "artifact path rejects with the same missing applicability: {artifact_run}"
    );
}

/// RED: admission accepts a dangling conformance witness; install then fails with
/// "internal error (this is a Telos bug ...)". Owner: executable artifact admission
/// (witness references must validate against the admitted semantic world). Not weakened here.
#[test]
fn f04_hostile_03_dangling_witness_callable_fails_closed() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "condprov",
        &[],
        &[
            (".telos", "expose .cells\nexpose .main\n"),
            ("cells.telos", CONDITIONAL_CELLS),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "condcaller",
        &["condprov"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from condprov.cells import Cell, Scalar\nSystem.print(Cell(Scalar(4)).doubled.value.value)\n",
            ),
        ],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build consumer over provider")
        .bytes;
    // The serialized witness names an implementation that does not exist in the provider.
    let dangling = with_edited_executable(&consumer_bytes, &limits, |image| {
        rewrite_conformance_witnesses(image, |implementation| implementation.local_id = 999);
    });
    remove_package_source(&root);
    assert!(
        load_package_telosc_from_bytes(&dangling, &universe, &[provider_bytes], &limits).is_err(),
        "a dangling witness callable must not be admitted"
    );
}

/// RED: admission accepts a witness whose owner is a non-conformance impl. Same owner as
/// `f04_hostile_03`: executable artifact admission. Not weakened here.
#[test]
fn f04_hostile_04_wrong_conformance_owner_fails_closed() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "condprov",
        &[],
        &[
            (".telos", "expose .cells\nexpose .main\n"),
            ("cells.telos", CONDITIONAL_CELLS),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "condcaller",
        &["condprov"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from condprov.cells import Cell, Scalar\nSystem.print(Cell(Scalar(4)).doubled.value.value)\n",
            ),
        ],
    );
    let provider_bytes = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let consumer_bytes = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_bytes), &limits)
        .expect("build consumer over provider")
        .bytes;
    // The conditional inherent impl is an implementation of `Cell`, not a trait conformance.
    let inherent = authority_of(&consumer_bytes, &limits)
        .environments
        .iter()
        .flat_map(|environment| environment.parameters.iter())
        .find_map(|parameter| match &parameter.owner {
            ParameterOwner::Implementation(implementation) => Some(implementation.local_id),
            ParameterOwner::Declaration(_) | ParameterOwner::Callable(_) => None,
        })
        .expect("consumer binds the conditional impl's parameter");
    let wrong_owner = with_edited_executable(&consumer_bytes, &limits, |image| {
        rewrite_conformance_witnesses(image, |implementation| implementation.local_id = inherent);
    });
    remove_package_source(&root);
    assert!(
        load_package_telosc_from_bytes(&wrong_owner, &universe, &[provider_bytes], &limits).is_err(),
        "a witness owned by a non-conformance impl must not be admitted"
    );
}
