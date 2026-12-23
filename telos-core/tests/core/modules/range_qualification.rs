//! Native Range and whole-constant key authority across source-denied package artifacts.
//! Run with an explicit freshly built Universe artifact and source bootstrap denied.

use super::modules_package_chain_support::{full_universe, package};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{LoadedUniverseArtifact, load_universe_telosc};
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::BufferedOutput;

fn load_qualification_universe(limits: &ValidationLimits, scratch: &Path) -> Arc<LoadedUniverseArtifact> {
    if let Some(path) = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH").map(PathBuf::from) {
        // An explicitly chosen qualification artifact must exist. Never build
        // or fall back to a different artifact when this path was supplied.
        return load_universe_telosc(&path, limits).expect("load explicit Universe artifact");
    }
    assert_ne!(
        std::env::var("TELOS_DENY_SOURCE_BOOTSTRAP").as_deref(),
        Ok("1"),
        "source-denied qualification requires an explicit Universe artifact"
    );
    full_universe(limits, scratch)
}

#[test]
fn tuple_static_range_constants_survive_source_denied_roundtrip() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "rangecstatic",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const bounds = 1..2
const alias = bounds
const fractional = 0.5..=2.5
const big = 184467440737095516160000..=184467440737095516160002
const unbounded = ..2
const upperOpen = 1..
print(Range.hasInstance(alias) and alias.first == 1 and alias.last == 1)
print(fractional.first == 0.5 and fractional.last == 2.5)
print(big.first == 184467440737095516160000 and big.last == 184467440737095516160002)
print(unbounded.contains(-100) and not unbounded.contains(2))
print(upperOpen.contains(100) and not upperOpen.contains(0))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish static Range constants");
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("source-free static Range admission");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("materialize native Range constants without source");
    assert_eq!(captured.bytes(), b"true\ntrue\ntrue\ntrue\ntrue\n");
}

#[test]
fn tuple_whole_range_constant_source_denied_and_producer_substitution() {
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        executable::{
            constant::ConstantRecipeV1,
            image::{ExecutableImageLimitsV1, ExecutableImageV1},
            instruction::PortableInstructionV1 as Op,
            prototype::{ConstantId, PortableTupleOperationV1},
        },
        section::SectionKind,
        semantic::world::{CallableTupleAtKeyV1, SemanticWorldV4},
    };
    use telos_type_meta::allocation::AllocationBudget;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "rangekey",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const bounds = 1.0..2
const alias = bounds
const other = 1..2
const prefix = ..2
const empty = 2..1
class Probe {
  Self.pick(_ row: (Int, String, Bool)) -> (String,) { row[alias] }
  Self.head(_ row: (Int, String, Bool)) -> (Int, String) { row[prefix] }
  Self.empty(_ row: (Int, String, Bool)) -> Unit { row[empty] }
}
let row = (42, "tail", true)
print(Probe.pick(row) == ("tail",))
print(Probe.head(row) == (42, "tail"))
print(Probe.empty(row) == ())
print(other.contains(1))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish whole constant Range key package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(container.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    assert!(
        world
            .callable_analyses
            .iter()
            .flat_map(|analysis| &analysis.tuple_at.0)
            .any(|row| matches!(&row.key, CallableTupleAtKeyV1::RangeModuleConstant { symbol, .. } if symbol.name.as_ref() == "alias"))
    );
    let mut image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    let (index, ip) = image
        .prototypes
        .iter()
        .enumerate()
        .find_map(|(index, prototype)| {
            let site = prototype
                .send_sites
                .iter()
                .find(|site| site.tuple_at.as_ref().is_some_and(|at| at.operation == PortableTupleOperationV1::RangeSlice))?;
            let ip = site.instruction as usize;
            let Op::LoadStaticConstant { operand0 } = prototype.code.get(ip.checked_sub(1)?)? else {
                return None;
            };
            matches!(image.constants.get(prototype.constants.get(*operand0 as usize)?.0 as usize),
            Some(ConstantRecipeV1::Symbol { text }) if text == "alias")
            .then_some((index, ip))
        })
        .expect("mandatory alias read producer");
    let replacement = image.constants.len() as u32;
    image.constants.push(ConstantRecipeV1::Symbol { text: "other".into() });
    let prototype = &mut image.prototypes[index];
    let operand0 = u16::try_from(prototype.constants.len()).unwrap();
    prototype.constants.push(ConstantId(replacement));
    prototype.code[ip - 1] = Op::LoadStaticConstant { operand0 };
    let mut header = container.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    let mut builder = TeloscContainerBuilder::new(header);
    let bytes = image.encode().unwrap();
    for entry in container.directory() {
        let section = if entry.kind == SectionKind::Executable {
            bytes.clone()
        } else {
            container.require_section(entry.kind).unwrap().to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    let forged = builder.build().unwrap();
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let error = load_package_telosc_from_bytes(&forged, &universe, &[], &limits)
        .err()
        .expect("same-coordinate but different constant producer must not be admitted");
    assert!(format!("{error:?}").contains("Tuple at native result authority"), "{error:?}");
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("load original source-denied Range key package");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"true\ntrue\ntrue\ntrue\n");
}
