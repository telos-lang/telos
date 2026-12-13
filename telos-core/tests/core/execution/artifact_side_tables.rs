//! Chunk side tables that must survive the portable executable artifact:
//! structural-surface type tests (`TypeTestSurface`) and resolved
//! module-function call environments (`InvokeResolvedAssociated`).
//! Each test runs a package only through its built artifact, with the
//! source removed, so a dropped table fails at execution.

use std::path::{Path, PathBuf};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::SectionKind;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::BufferedOutput;
use telos_type_meta::allocation::AllocationBudget;

fn create_temp_package(root: &Path, name: &str, main: &str) -> PathBuf {
    let pkg = root.join(name);
    let src = pkg.join("src");
    std::fs::create_dir_all(&src).expect("create source dir");
    let manifest =
        format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n");
    std::fs::write(pkg.join("Archon.toml"), manifest).expect("write manifest");
    std::fs::write(src.join(".telos"), "expose .main\n").expect("write module manifest");
    std::fs::write(src.join("main.telos"), main).expect("write main");
    pkg
}

fn decode_image(bytes: &[u8], limits: &ValidationLimits) -> ExecutableImageV1 {
    let view = TeloscContainerView::parse(bytes, limits).expect("parse package artifact");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).expect("package executable section"),
        limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode package executable image")
}

fn with_edited_executable(bytes: &[u8], limits: &ValidationLimits, edit: impl FnOnce(&mut ExecutableImageV1)) -> Vec<u8> {
    let view = TeloscContainerView::parse(bytes, limits).expect("parse package artifact");
    let mut image = decode_image(bytes, limits);
    edit(&mut image);
    let payload = image.encode_unchecked().expect("re-encode package executable image");
    let mut header = view.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in view.directory() {
        let section = if entry.kind == SectionKind::Executable {
            payload.clone()
        } else {
            view.require_section(entry.kind).expect("package section").to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    builder.build().expect("rebuild package artifact")
}

/// Builds `main` as a package artifact, removes the source, installs the
/// artifact into a fresh Universe VM, and returns the program output.
fn run_from_artifact(name: &str, main: &str) -> (Vec<u8>, ExecutableImageV1, String) {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let pkg_dir = create_temp_package(scratch.path(), name, main);
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits)
        .expect("build package artifact")
        .bytes;
    let image = decode_image(&built, &limits);
    std::fs::remove_dir_all(pkg_dir.join("src")).expect("remove source");
    let loaded = load_package_telosc_from_bytes(&built, &universe, &[], &limits).expect("load package from bytes");
    let mut vm = universe.new_vm().expect("universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("install loaded package into VM");
    let text = String::from_utf8(captured.bytes().to_vec()).expect("utf-8 output");
    (built, image, text)
}

const SURFACE_PROGRAM: &str = r#"
protocol Measured { area -> Int }
class Square { area -> Int { 4 } }
class Rock { weight -> Int { 1 } }
let square: Any = Square()
let rock: Any = Rock()
System.print(square is Measured)
System.print(rock is Measured)
System.print(rock is not Measured)
"#;

#[test]
fn constructor_factory_preserves_instance_parameter_from_artifact() {
    let (_, _, output) = run_from_artifact(
        "constructor_parameter_pkg",
        r#"
class Holder {
  _value: Int
  init Self(instance: Int) { _value = instance }
  value -> Int = _value
}
System.print(Holder(instance: 41).value)
"#,
    );
    assert_eq!(output, "41\n");
}

#[test]
fn canonical_for_in_match_branch_preserves_executable_frame_height() {
    let (_, _, output) = run_from_artifact(
        "for_match_frame_pkg",
        r#"
data Snapshot {
  Node(_ fields: List<Int>) -> Snapshot
  Empty -> Snapshot
}

let inspect = |snapshot: Snapshot| {
  let mut count = 0
  match snapshot {
    Snapshot::Node(fields) => {
      let names = List<String>()
      for field in fields {
        names.append("\(field)")
      }
      count = names.size
    }
    _ => { count = -1 }
  }
  System.print(count)
}

inspect(Snapshot::Node([1, 2, 3]))
"#,
    );
    assert_eq!(output, "3\n");
}

#[test]
fn structural_surface_type_test_runs_from_artifact() {
    let (_, image, output) = run_from_artifact("surface_test_pkg", SURFACE_PROGRAM);
    assert!(
        image.semantic_pools.iter().any(|pool| !pool.type_test_surfaces.is_empty()),
        "the artifact must persist the structural-surface type-test table"
    );
    assert_eq!(
        image.compatibility.executable_schema,
        telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V12
    );
    assert_eq!(output, "true\nfalse\ntrue\n");
}

#[test]
fn structural_surface_type_test_index_out_of_bounds_fails_validation() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let pkg_dir = create_temp_package(scratch.path(), "surface_bad_pkg", SURFACE_PROGRAM);
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits)
        .expect("build package artifact")
        .bytes;
    let edited = with_edited_executable(&built, &limits, |image| {
        let mut edited = false;
        for prototype in &mut image.prototypes {
            let pool = &image.semantic_pools[prototype.semantics.0 as usize];
            let len = u16::try_from(pool.type_test_surfaces.len()).expect("table fits u16");
            for instruction in &mut prototype.code {
                if let PortableInstructionV1::TypeTestSurface { index, .. } = instruction {
                    *index = len;
                    edited = true;
                }
            }
        }
        assert!(edited, "the program must lower to TypeTestSurface");
    });
    let error = match load_package_telosc_from_bytes(&edited, &universe, &[], &limits) {
        Ok(_) => panic!("an out-of-bounds TypeTestSurface operand must fail closed"),
        Err(error) => format!("{error:?}"),
    };
    assert!(error.contains("structural-surface type test"), "unexpected error: {error}");
}

#[test]
fn family_restriction_site_runs_source_free_from_artifact() {
    let (_, image, output) = run_from_artifact(
        "family_restriction_site_pkg",
        r#"
from universe.callable.family import Family
protocol IntegerTransfer {
  transfer(_ value: Int) -> Int
}
class Channel {
  init Self() {}
  transfer(_ value: Int) -> Int { value + 1 }
  transfer(_ value: String, limit: Int) -> String { value }
}
let channel = Channel()
let broad = &channel.transfer(...)
let restricted = broad.restrict<IntegerTransfer>()
System.print(restricted(42))
"#,
    );
    assert_eq!(
        image.compatibility.executable_schema,
        telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V21
    );
    assert!(
        image.semantic_pools.iter().any(|pool| !pool.family_restriction_specs.is_empty()),
        "V21 artifact must persist Family restriction scopes"
    );
    assert!(
        image.prototypes.iter().any(|prototype| !prototype.family_restriction_sites.is_empty()),
        "V21 artifact must attach restriction evidence to the exact send"
    );
    assert_eq!(output, "43\n");
}

#[test]
fn tampered_family_restriction_scope_is_rejected_against_checked_q() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let pkg_dir = create_temp_package(
        scratch.path(),
        "family_restriction_tamper_pkg",
        r#"
from universe.callable.family import Family
protocol IntegerTransfer { transfer(_ value: Int) -> Int }
class Channel {
  init Self() {}
  transfer(_ value: Int) -> Int { value }
  transfer(_ value: String, limit: Int) -> String { value }
}
let channel = Channel()
let restricted = (&channel.transfer(...)).restrict<IntegerTransfer>()
System.print(restricted(1))
"#,
    );
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits)
        .expect("build restriction artifact")
        .bytes;
    let edited = with_edited_executable(&built, &limits, |image| {
        let site = image
            .prototypes
            .iter()
            .find_map(|prototype| prototype.family_restriction_sites.first().map(|site| (prototype.semantics, *site)))
            .expect("restriction site");
        let spec = &mut image.semantic_pools[site.0.0 as usize].family_restriction_specs[site.1.spec as usize];
        assert_eq!(spec.domains.len(), 1);
        // Preserve canonical selector spelling so this reaches semantic recertification.
        spec.domains[0].fixed = "transfer(_,limit)".into();
    });
    let error = match load_package_telosc_from_bytes(&edited, &universe, &[], &limits) {
        Ok(_) => panic!("tampered restriction scope must fail semantic recertification"),
        Err(error) => format!("{error:?}"),
    };
    assert!(
        error.contains("restriction scope disagrees") || error.contains("Family restriction evidence"),
        "unexpected error: {error}"
    );
}

#[test]
fn family_restriction_site_out_of_bounds_fails_validation() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let pkg_dir = create_temp_package(
        scratch.path(),
        "family_restriction_bad_pkg",
        r#"
from universe.callable.family import Family
protocol IntegerTransfer { transfer(_ value: Int) -> Int }
class Channel {
  init Self() {}
  transfer(_ value: Int) -> Int { value }
}
let channel = Channel()
let restricted = (&channel.transfer(...)).restrict<IntegerTransfer>()
System.print(restricted(1))
"#,
    );
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits)
        .expect("build restriction artifact")
        .bytes;
    let edited = with_edited_executable(&built, &limits, |image| {
        let mut edited = false;
        for prototype in &mut image.prototypes {
            if let Some(site) = prototype.family_restriction_sites.first_mut() {
                site.spec = u32::MAX;
                edited = true;
                break;
            }
        }
        assert!(edited, "the program must persist a Family restriction site");
    });
    let error = match load_package_telosc_from_bytes(&edited, &universe, &[], &limits) {
        Ok(_) => panic!("an out-of-bounds Family restriction spec must fail closed"),
        Err(error) => format!("{error:?}"),
    };
    assert!(error.contains("Family restriction"), "unexpected error: {error}");
}

#[test]
fn family_restriction_noncanonical_scope_fails_validation() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let pkg_dir = create_temp_package(
        scratch.path(),
        "family_restriction_noncanonical_pkg",
        r#"
from universe.callable.family import Family
protocol IntegerTransfer { transfer(_ value: Int) -> Int }
class Channel {
  init Self() {}
  transfer(_ value: Int) -> Int { value }
}
let channel = Channel()
let restricted = (&channel.transfer(...)).restrict<IntegerTransfer>()
System.print(restricted(1))
"#,
    );
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits)
        .expect("build restriction artifact")
        .bytes;
    let edited = with_edited_executable(&built, &limits, |image| {
        let mut edited = false;
        for pool in &mut image.semantic_pools {
            if let Some(spec) = pool.family_restriction_specs.first_mut()
                && let Some(domain) = spec.domains.first().cloned()
            {
                spec.domains.push(domain);
                edited = true;
                break;
            }
        }
        assert!(edited, "the program must persist a nonempty Family restriction scope");
    });
    let error = match load_package_telosc_from_bytes(&edited, &universe, &[], &limits) {
        Ok(_) => panic!("duplicate Family restriction domains must fail closed"),
        Err(error) => format!("{error:?}"),
    };
    assert!(error.contains("Family restriction selector domains"), "unexpected error: {error}");
}

#[test]
fn generic_module_function_call_environment_runs_from_artifact() {
    let (_, image, output) = run_from_artifact(
        "call_env_pkg",
        r#"
fn probe<T>(_ value: Any, _ witness: T) -> Bool { value is T }
System.print(probe(1, 0))
System.print(probe(1, "text"))
"#,
    );
    let has_resolved_invoke = image
        .prototypes
        .iter()
        .flat_map(|prototype| &prototype.code)
        .any(|instruction| matches!(instruction, PortableInstructionV1::InvokeResolvedAssociated { .. }));
    assert!(has_resolved_invoke, "module-function calls lower to InvokeResolvedAssociated");
    assert!(
        image.prototypes.iter().any(|prototype| !prototype.resolved_call_environments.is_empty()),
        "the artifact must persist the resolved call-environment rows"
    );
    assert_eq!(output, "true\nfalse\n");
}

#[test]
fn structural_surface_type_test_on_generated_proxy_runs_from_artifact() {
    let (_, _, output) = run_from_artifact(
        "surface_proxy_pkg",
        r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Ledger {
  deposit(_ id: String, amount: Int) -> Int
  balance(_ id: String) -> Option<Int>
}
class Accounts {
  init Self() {}
  deposit(_ id: String, amount: Int) -> Int { amount }
  balance(_ id: String) -> Option<Int> { Option::None }
}
class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
class Wrap {
  Self.over<T, I>(_ target: T, via interceptor: I) -> T::Surface where I |= Intercept<T::Surface> {
    Proxy(of: target, via: interceptor)
  }
}
let direct = Proxy(of: Accounts(), via: Gate())
let wrapped = Wrap.over(Accounts(), via: Gate())
let directAny: Any = direct
let wrappedAny: Any = wrapped
System.print(directAny is Ledger)
System.print(wrappedAny is Ledger)
System.print(wrappedAny is Accounts)
"#,
    );
    assert_eq!(output, "true\ntrue\nfalse\n");
}

/// A proxy created in a class-generic frame (`P::Surface` has no reified
/// form, so the stub shape comes from the target class) must not stub the
/// class's instance-side initializer body. That stray `init call()` entry
/// made the proxy's surface wider than a closed protocol the target
/// satisfies.
#[test]
fn generic_class_proxy_surface_excludes_initializer_bodies() {
    let (_, _, output) = run_from_artifact(
        "surface_weaver_pkg",
        r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Ledger {
  deposit(_ id: String, amount: Int) -> Int
  balance(_ id: String) -> Option<Int>
}
class Accounts {
  init Self() {}
  deposit(_ id: String, amount: Int) -> Int { amount }
  balance(_ id: String) -> Option<Int> { Option::None }
}
class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
class Weaver<P> {
  _value: P
  init Self(_ value: P) { _value = value }
  with<I>(_ interceptor: I) -> Weaver<P::Surface> where I |= Intercept<P::Surface> {
    Weaver<P::Surface>(Proxy(of: _value, via: interceptor))
  }
  build -> P { _value }
}
class Weave {
  Self.of<T>(_ target: T) -> Weaver<T::Surface> { Weaver<T::Surface>(target) }
}
let woven = Weave.of(Accounts()).with(Gate()).build
let wovenAny: Any = woven
System.print(wovenAny is Ledger)
System.print(wovenAny is Accounts)
System.print(woven.deposit("a", amount: 3))
"#,
    );
    assert_eq!(output, "true\nfalse\n3\n");
}

#[test]
fn exact_variant_descriptor_survives_source_denied_artifact() {
    let (_, _, output) = run_from_artifact(
        "exact_descriptor_pkg",
        r#"
from universe.reflect.type_descriptor import TypeDescriptor
from universe.reflect.structural import StructuralObservation

data Offering {
  Physical(_ value: Int)
  Digital
}
let root = TypeDescriptor.reflect<Offering>()
let exact = TypeDescriptor(of: Offering::Physical(7))
System.print(exact != root)
System.print(match exact {
  TypeDescriptor::Variant(sum, _) => sum == root
  _ => false
})
System.print(match root.structural(viewedFrom: __module__) {
  StructuralObservation::Sum(_, _) => true
  _ => false
})
System.print(match exact.structural(viewedFrom: __module__) {
  StructuralObservation::Product(_, _) => true
  _ => false
})
"#,
    );
    assert_eq!(output, "true\ntrue\ntrue\ntrue\n");
}

#[test]
fn value_classified_type_arguments_survive_source_denied_artifact() {
    let (_, _, output) = run_from_artifact(
        "value_argument_pkg",
        r#"
from universe.reflect.type_descriptor import TypeDescriptor

const data Currency { USD EUR }
const data Amount<C: Currency>(_ value: Int)
fn forward<C: Currency>(_ amount: Amount<C>) -> Amount<C> { return amount }
let usd = Amount<Currency::USD>(7)
let eur = Amount<Currency::EUR>(7)
let forwarded = forward(usd)
System.print(usd.value)
System.print(TypeDescriptor(of: usd) != TypeDescriptor(of: eur))
System.print(TypeDescriptor(of: usd) == TypeDescriptor.reflect<Amount<Currency::USD>>())
System.print(TypeDescriptor(of: forwarded) == TypeDescriptor(of: usd))
"#,
    );
    assert_eq!(output, "7\ntrue\ntrue\ntrue\n");
}

#[test]
fn variant_construction_specializations_survive_artifact() {
    let (_, image, output) = run_from_artifact(
        "variant_spec_pkg",
        r#"
from universe.reflect.type_descriptor import TypeDescriptor

class Boxed {
  Self.ok<R>(_ value: R) -> Result<R, Error> {
    Result<R, Error>::Ok(value)
  }
}

let opt: Any = Option::Some(1)
let ok: Any = Result<Int, Error>::Ok(1)
let err: Any = Result<Int, Error>::Error(Error("x"))
let genOk: Any = Boxed.ok<Int>(42)

System.print(opt is Option<Int>)
System.print(opt is Option<String>)
System.print(ok is Result<Int, Error>)
System.print(ok is Result<String, Error>)
System.print(err is Result<Int, Error>)
System.print(genOk is Result<Int, Error>)
System.print(TypeDescriptor(of: opt) == TypeDescriptor(of: Option::Some(2)))
System.print(TypeDescriptor(of: opt) != TypeDescriptor(of: Option::Some("a")))
System.print(TypeDescriptor(of: opt).isSubtype(of: TypeDescriptor.reflect<Option<Int>>(), viewedFrom: __module__))
match TypeDescriptor(of: opt) {
  TypeDescriptor::Variant(sum, sel) => {
    System.print(sum == TypeDescriptor.reflect<Option<Int>>())
    System.print("\(sel)")
  }
  _ => {
    System.print("not-variant")
  }
}
"#,
    );
    assert!(
        image.semantic_pools.iter().any(|pool| !pool.variant_constructions.is_empty()),
        "the artifact must persist variant-construction specializations"
    );
    assert!(image.compatibility.executable_schema >= telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V13);
    assert_eq!(output, "true\nfalse\ntrue\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\nSome(_)\n");
}

#[test]
fn rest_and_getter_surface_reflection_from_artifact() {
    let (_, _, output) = run_from_artifact(
        "rest_getter_refl_pkg",
        r#"
from universe.reflect.type_descriptor import TypeDescriptor
from universe.reflect.routes import SurfaceEntry, RestSurfaceEntry
from universe.selector import Selector

base class Shape {
  area -> Int
  name -> String { "shape" }
}
class Circle is Shape {
  _radius: Int
  init Self(radius: Int) {
    super()
    _radius = radius
  }
  radius -> Int { _radius }
  area -> Int { 3 * _radius * _radius }
  name -> String { "circle" }
}
class Accounts {
  init Self() {}
  sum(*values: Int) -> Int { 0 }
}

let shapeSurface = TypeDescriptor.reflect<Shape>().surface(viewedFrom: __module__)
let circleSurface = TypeDescriptor(of: Circle(radius: 2)).surface(viewedFrom: __module__)
let accSurface = TypeDescriptor(of: Accounts()).surface(viewedFrom: __module__)
System.print(shapeSurface.lookup(Selector.parse("name").unwrap).isSome)
System.print(shapeSurface.lookup(Selector.parse("area").unwrap).isSome)
System.print(circleSurface.lookup(Selector.parse("radius").unwrap).isSome)
System.print(circleSurface.lookup(Selector.parse("area").unwrap).isSome)
System.print(accSurface.resolve(Selector.parse("sum(_,_)").unwrap).isSome)
"#,
    );
    assert_eq!(output, "true\ntrue\ntrue\ntrue\ntrue\n");
}

#[test]
fn declared_rest_surface_reflection_from_artifact() {
    let main = format!(
        "from universe.selector import Selector\n{}\nSystem.print(res)\n",
        super::reflection_conformance::DECLARED_REST_REFLECTION_SOURCE
    );
    let (_, _, output) = run_from_artifact("declared_rest_reflection_pkg", &main);
    assert_eq!(output, "true\n");
}

fn create_temp_package_with_deps(root: &Path, name: &str, deps: &[(&str, &Path)], main: &str) -> PathBuf {
    let pkg = root.join(name);
    let src = pkg.join("src");
    std::fs::create_dir_all(&src).expect("create source dir");
    let mut manifest = format!(
        "[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n\n[dependencies]\n"
    );
    for (dep_name, dep_path) in deps {
        manifest.push_str(&format!("{dep_name} = {{ path = \"{}\" }}\n", dep_path.display()));
    }
    std::fs::write(pkg.join("Archon.toml"), manifest).expect("write manifest");
    std::fs::write(src.join(".telos"), "expose .main\n").expect("write module manifest");
    std::fs::write(src.join("main.telos"), main).expect("write main");
    pkg
}

#[test]
fn symbolic_and_generic_proxy_survives_multi_package_source_free_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let src_a = r#"
export type Same<T> = T
export class Boxed<+T> {
  _v: T
  init Self(_ v: T) { _v = v }
  value -> T { _v }
}
export protocol Collector {
  exactShadow(_ flag: Bool) -> Int
  collect(*items: Int) -> Int
  ...
}
export base class Container<T> {
  init Self() {}
  collect(*items: T) -> Int { items.positionalSize }
}
export class ImplTarget {
  init Self() {}
  exactShadow(_ flag: Bool) -> Int { if flag { 99 } else { 11 } }
  collect(*items: Any) -> Int {
    let twenty: Int = 20
    twenty + items.positionalSize + items.labeledSize
  }
}
"#;
    let src_b = r#"
from pkg_a.main import Same, Boxed, Collector, Container, ImplTarget
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf
from universe.reflect.type_descriptor import TypeDescriptor
from universe.selector import Selector

class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
class Mapper {}
impl<S> TransformSend<S, Same, Boxed> for Mapper {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Boxed, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= MappedArmOf<S, Same, Boxed>
  {
    Boxed(t.proceed(with: t.arguments))
  }
}
class Replacer {}
impl<S> Intercept<S> for Replacer {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed(with: Pack(1, 2, 3))
  }
}

let t = ImplTarget()
let ord = Proxy<Collector>(of: t, via: Gate())
let rep = Proxy<Collector>(of: t, via: Replacer())
let xform = Proxy.transforming<Collector, ImplTarget, Same, Boxed, Mapper>(of: t, via: Mapper())
let cont = Proxy<Container<Int>::Surface>(of: t, via: Gate())
let surf = TypeDescriptor(of: ord).surface(viewedFrom: __module__)
System.print(ord.exactShadow(true))
System.print(ord.collect(7, 8))
System.print(rep.collect(7, 8, 9))
System.print(xform.collect(4, 5, 6).value)
System.print(cont.collect(1, 2, 3, 4))
System.print(surf.resolve(Selector.parse("collect(_,_)").unwrap).isSome)
System.print(surf.resolve(Selector.parse("collect(bad:_)").unwrap).isNone)
"#;
    let pkg_a = create_temp_package_with_deps(scratch.path(), "pkg_a", &[], src_a);
    let art_a = build_full_package_telosc(&pkg_a, &universe, &[], &limits).expect("build pkg_a").bytes;
    let pkg_b = create_temp_package_with_deps(scratch.path(), "pkg_b", &[("pkg_a", &pkg_a)], src_b);
    let art_b = build_full_package_telosc(&pkg_b, &universe, &[art_a.clone()], &limits)
        .expect("build pkg_b")
        .bytes;

    // Delete BOTH source directories before loading artifacts into a fresh VM.
    std::fs::remove_dir_all(pkg_a.join("src")).expect("remove pkg_a src");
    std::fs::remove_dir_all(pkg_b.join("src")).expect("remove pkg_b src");

    let loaded = load_package_telosc_from_bytes(&art_b, &universe, &[art_a], &limits).expect("load source-free pkg_b + pkg_a");
    let mut vm = universe.new_vm().expect("fresh universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute multi-package source-free proxy suite");
    let text = String::from_utf8(captured.bytes().to_vec()).expect("utf-8");
    assert_eq!(text, "99\n22\n23\n23\n24\ntrue\ntrue\n");
}

#[test]
fn tampered_symbolic_proxy_metadata_is_rejected_across_ten_mutations() {
    use telos_compiler_artifact::executable::semantic::{PortableProxyCreationHandlerV1, PortableRuntimeTypeRecipeV1, PortableTypeRecipeId};
    use telos_compiler_artifact::metadata::{MetadataPreflightLimits, MetadataSectionV1};
    use telos_type_meta::SemanticMetadataBundle;
    use telos_type_meta::type_node::{SurfaceRowTailRef, TypeNode};

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let main = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf

type Same<T> = T
class Boxed<+T> { _v: T; init Self(_ v: T) { _v = v } value -> T { _v } }
protocol ExactOnlyProto {
  exactOne(_ flag: Bool) -> Int
}
class ExactTarget {
  init Self() {}
  exactOne(_ flag: Bool) -> Int { 1 }
}
protocol SourceProto {
  exactOne(_ flag: Bool) -> Int
  finite(*items: *Pack<Int>) -> Int
  openPos(*items: Int) -> Int
  ...
}
class ImplTarget {
  init Self() {}
  exactOne(_ flag: Bool) -> Int { 1 }
  finite(*items: Int) -> Int { items.positionalSize }
  openPos(***items: Any) -> Int { items.positionalSize }
  targetOnly() -> Int { 77 }
}
class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  { inv.proceed() }
}
class Mapper {}
impl<S> TransformSend<S, Same, Boxed> for Mapper {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Boxed, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= MappedArmOf<S, Same, Boxed>
  { Boxed(t.proceed(with: t.arguments)) }
}
class Probe { Self.id<T>(_ x: T) -> T { x } }

let p0 = Proxy<ExactOnlyProto>(of: ExactTarget(), via: Gate())
let p1 = Proxy<SourceProto>(of: ImplTarget(), via: Gate())
let p2 = Proxy.transforming<SourceProto, ImplTarget, Same, Boxed, Mapper>(of: ImplTarget(), via: Mapper())
let g = Probe.id<Int>(5)
System.print(p0.exactOne(true))
System.print(p1.openPos(1, 2))
System.print(p2.openPos(1).value)
System.print(g)
"#;
    let pkg_dir = create_temp_package(scratch.path(), "symbolic_tamper_pkg", main);
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits).expect("build tamper pkg").bytes;
    std::fs::remove_dir_all(pkg_dir.join("src")).expect("remove src");

    let run_bytes = |bytes: &[u8]| -> Result<(), String> {
        let loaded = load_package_telosc_from_bytes(bytes, &universe, &[], &limits).map_err(|e| format!("load: {e:?}"))?;
        let mut vm = universe.new_vm().map_err(|e| format!("vm: {e:?}"))?;
        loaded.install_into(&mut vm).map_err(|e| format!("run: {e:?}"))
    };
    run_bytes(&built).expect("intact artifact runs cleanly");

    let with_edited_metadata = |edit: Box<dyn FnOnce(&mut SemanticMetadataBundle) -> bool>| -> (bool, Vec<u8>) {
        let view = TeloscContainerView::parse(&built, &limits).expect("parse container");
        let meta_bytes = view.require_section(SectionKind::Metadata).expect("metadata section");
        let mut section = MetadataSectionV1::decode(meta_bytes, &limits).expect("decode metadata section");
        let mut bundle: SemanticMetadataBundle = serde_json::from_slice(&section.encoded_bundle).expect("decode metadata bundle json");
        let mutated = edit(&mut bundle);
        section.encoded_bundle = serde_json::to_vec(&bundle).expect("encode metadata json");
        let preflight = MetadataPreflightLimits {
            max_metadata_bytes: 64 * 1024 * 1024,
            max_token_count: 1_000_000,
            max_container_count: 1_000_000,
            max_nesting_depth: 512,
        };
        let counts = telos_compiler_artifact::metadata::inspect_metadata_json(&section.encoded_bundle, &preflight).expect("preflight counts");
        section.preflight_tokens = counts.tokens;
        section.preflight_containers = counts.containers;
        section.preflight_nesting = counts.nesting;
        let payload = section.encode().expect("re-encode metadata section");
        let mut header = view.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in view.directory() {
            let bytes = if entry.kind == SectionKind::Metadata {
                payload.clone()
            } else {
                view.require_section(entry.kind).expect("section").to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, bytes);
        }
        (mutated, builder.build().expect("rebuild tampered metadata container"))
    };

    let assert_tampered_exec = |label: &str, mutator: Box<dyn FnOnce(&mut ExecutableImageV1) -> bool>| {
        let mut mutated = false;
        let edited = with_edited_executable(&built, &limits, |image| {
            mutated = mutator(image);
        });
        assert!(mutated, "tamper case `{label}` did not mutate any artifact structure");
        assert!(run_bytes(&edited).is_err(), "tamper case `{label}` must be rejected at load or execution");
    };
    let assert_tampered_meta = |label: &str, mutator: Box<dyn FnOnce(&mut SemanticMetadataBundle) -> bool>| {
        let (mutated, edited) = with_edited_metadata(mutator);
        assert!(mutated, "tamper case `{label}` did not mutate any artifact structure");
        assert!(run_bytes(&edited).is_err(), "tamper case `{label}` must be rejected at load or execution");
    };

    // 1. Opening a closed positional rest lane to Complete (`openPos()*` -> `openPos()***`).
    assert_tampered_meta(
        "1_open_rest_lane",
        Box::new(|bundle| {
            let mut mutated = false;
            for ty in &mut bundle.types {
                if let TypeNode::Surface(row) = &mut ty.form {
                    for rest in &mut row.rest_entries {
                        if rest.pattern.contains("openPos") {
                            rest.pattern = "openPos()***".into();
                            mutated = true;
                        }
                    }
                }
            }
            mutated
        }),
    );

    // 2. Widening finite Pack domain in surface rest entry.
    assert_tampered_meta(
        "2_widen_finite_pack",
        Box::new(|bundle| {
            let mut mutated = false;
            for ty in &mut bundle.types {
                if let TypeNode::Surface(row) = &mut ty.form
                    && let Some(open_arm) = row
                        .rest_entries
                        .iter()
                        .find(|r| r.pattern.contains("openPos"))
                        .and_then(|r| r.arms.first())
                        .copied()
                {
                    for rest in &mut row.rest_entries {
                        if rest.pattern.contains("finite") {
                            rest.arms = Box::new([open_arm]);
                            mutated = true;
                        }
                    }
                }
            }
            mutated
        }),
    );

    // 3. Substituting exact shadow selector with unrelated selector.
    assert_tampered_meta(
        "3_substitute_exact_shadow",
        Box::new(|bundle| {
            let mut mutated = false;
            for ty in &mut bundle.types {
                if let TypeNode::Surface(row) = &mut ty.form {
                    for entry in &mut row.entries {
                        if entry.selector.as_ref() == "exactOne(_)" {
                            entry.selector = "bogusExact(_)".into();
                            mutated = true;
                        }
                    }
                }
            }
            mutated
        }),
    );

    // 4. Removing required declaration from source surface row.
    assert_tampered_meta(
        "4_remove_required_entry",
        Box::new(|bundle| {
            let mut mutated = false;
            for ty in &mut bundle.types {
                if let TypeNode::Surface(row) = &mut ty.form
                    && !row.entries.is_empty()
                {
                    row.entries = Box::new([]);
                    mutated = true;
                }
            }
            mutated
        }),
    );

    // 5. Introducing a target-only selector into ProxyCreationSpec.selectors.
    assert_tampered_exec(
        "5_inject_target_only_selector",
        Box::new(|image| {
            let mut mutated = false;
            for pool in &mut image.semantic_pools {
                for spec in &mut pool.proxy_creation_specs {
                    if let Some(selectors) = &mut spec.selectors {
                        selectors.push("targetOnly()".into());
                        mutated = true;
                    }
                }
            }
            mutated
        }),
    );

    // 6. Substituting callable identity in call environment recipe.
    assert_tampered_exec(
        "6_substitute_callable_identity",
        Box::new(|image| {
            let mut mutated = false;
            for pool in &mut image.semantic_pools {
                for recipe in &mut pool.call_environments {
                    recipe.callable.selector = "tamperedCallable(_)".into();
                    mutated = true;
                }
            }
            mutated
        }),
    );

    // 7. Altering fixed generic type arguments in call environment recipe.
    assert_tampered_exec(
        "7_alter_fixed_generics",
        Box::new(|image| {
            let mut mutated = false;
            for pool in &mut image.semantic_pools {
                for recipe in &mut pool.call_environments {
                    if !recipe.bindings.is_empty() {
                        recipe.bindings.clear();
                        mutated = true;
                    }
                }
            }
            mutated
        }),
    );

    // 8. Replacing handler witness slot / invocation index in ProxyCreationSpec.
    assert_tampered_exec(
        "8_replace_handler_witness",
        Box::new(|image| {
            let mut mutated = false;
            for pool in &mut image.semantic_pools {
                for spec in &mut pool.proxy_creation_specs {
                    if let Some(
                        PortableProxyCreationHandlerV1::Exact { handler_invocation, .. } | PortableProxyCreationHandlerV1::ExactAt { handler_invocation, .. },
                    ) = &mut spec.handler
                    {
                        *handler_invocation = handler_invocation.saturating_add(999);
                        mutated = true;
                    }
                }
            }
            mutated
        }),
    );

    // 9. Changing result transform recipe in ProxyCreationSpec.
    assert_tampered_exec(
        "9_change_result_transform",
        Box::new(|image| {
            let mut mutated = false;
            for pool in &mut image.semantic_pools {
                for spec in &mut pool.proxy_creation_specs {
                    if spec.transform.is_some() {
                        spec.transform = Some(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) });
                        mutated = true;
                    }
                }
            }
            mutated
        }),
    );

    // 10. Closing open surface tail in source metadata.
    assert_tampered_meta(
        "10_close_open_surface_tail",
        Box::new(|bundle| {
            let mut mutated = false;
            for ty in &mut bundle.types {
                if let TypeNode::Surface(row) = &mut ty.form
                    && row.tail == SurfaceRowTailRef::Open
                {
                    row.tail = SurfaceRowTailRef::Closed;
                    mutated = true;
                }
            }
            mutated
        }),
    );
}
