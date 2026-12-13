//! Hostile source-free `.telosc` artifact matrix for opt.proof.guaranteed-representation-proofs checked-entry
//! authorization.
//!
//! Each mutation must either be rejected by formal artifact admission or load
//! with zero materialized entry guards and zero unchecked opt.proof.guaranteed-representation-proofs sites.

use super::modules_package_chain_support::{full_universe, package};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
use telos_compiler_artifact::executable::semantic::{
    PortableRuntimeIntrinsicOperationV1, PortableRuntimeRepresentationGuaranteeBasisV1, PortableRuntimeRepresentationProofV1,
};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::SectionKind;
use telos_core::heap::{ClassId, Object};
use telos_core::method::MethodKind;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::VM;
use telos_type_meta::allocation::AllocationBudget;

fn rebuild_executable_container(bytes: &[u8], limits: &ValidationLimits, edit: impl FnOnce(&mut ExecutableImageV1)) -> Vec<u8> {
    let view = TeloscContainerView::parse(bytes, limits).expect("parse package artifact");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let mut image = ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).expect("package executable section"),
        limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode package executable image");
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

fn assert_all_probe_methods_have_no_entry_guards(vm: &VM) {
    let probe_sym = vm.interner.find("Probe").expect("Probe symbol");
    let mut found_probe = false;
    for (_, info) in vm.module_registry.iter() {
        if let Some(probe_val) = vm.heap.module(info.object).get(probe_sym) {
            let probe_id = ClassId::from(probe_val.as_obj().expect("Probe class object"));
            for &method_ref in vm.heap.class(probe_id).methods.values() {
                if let Object::Method(method) = vm.heap.get(method_ref)
                    && let MethodKind::Closure(closure_ref) = method.kind
                {
                    let chunk = &vm.heap.closure(closure_ref).callable.chunk;
                    assert_eq!(
                        chunk.runtime_intrinsic_entry_guard_count(),
                        0,
                        "hostile artifact must not materialize entry guards"
                    );
                    assert_eq!(
                        chunk.runtime_intrinsic_unchecked_site_count(),
                        0,
                        "hostile artifact must not authorize unchecked sites"
                    );
                }
            }
            found_probe = true;
        }
    }
    assert!(found_probe, "Probe class must exist in loaded package");
}

#[test]
fn entry_domain_hostile_source_free_artifact_matrix_rejects_or_denies_unchecked_entry() {
    let source = r#"
class Probe {
  isNanDynamic(_ x: Dynamic) -> Bool { x is Float and x.isNaN }
  isNanFloat(_ x: Float) -> Bool { x.isNaN }
  isBoolNot(_ x: Bool) -> Bool { x.not }
  isCharUpper(_ x: Char) -> Bool { x.isAsciiUppercase }
}
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "entry_domain_hostile",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build baseline package");
    std::fs::remove_dir_all(project.join("src")).expect("remove package source");

    let assert_hostile = |label: &str, mutator: Box<dyn FnOnce(&mut ExecutableImageV1)>| {
        let mutated = rebuild_executable_container(&artifact.bytes, &limits, mutator);
        match load_package_telosc_from_bytes(&mutated, &universe, &[], &limits) {
            Err(_) => {}
            Ok(loaded) => {
                let mut vm = universe.new_vm().expect("source-free VM");
                if loaded.install_into(&mut vm).is_ok() {
                    assert_all_probe_methods_have_no_entry_guards(&vm);
                }
            }
        }
        let _ = label;
    };

    // 1. Dynamic-domain entry slot with forged Guaranteed proof.
    assert_hostile(
        "dynamic_entry_forged_guaranteed",
        Box::new(|image| {
            for pool in &mut image.semantic_pools {
                for site in &mut pool.runtime_intrinsics {
                    site.representation = PortableRuntimeRepresentationProofV1::Guaranteed {
                        shape: telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicFastShapeV1::Float,
                        basis: PortableRuntimeRepresentationGuaranteeBasisV1::CanonicalDomain,
                    };
                }
            }
        }),
    );

    // 2. Proof shape swapped (Float <-> Bool <-> Char).
    assert_hostile(
        "proof_shape_swapped",
        Box::new(|image| {
            for pool in &mut image.semantic_pools {
                for site in &mut pool.runtime_intrinsics {
                    if let PortableRuntimeRepresentationProofV1::Guaranteed { shape, .. } = &mut site.representation {
                        use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicFastShapeV1 as Shape;
                        *shape = match *shape {
                            Shape::Float => Shape::Bool,
                            Shape::Bool => Shape::Char,
                            _ => Shape::Float,
                        };
                    }
                }
            }
        }),
    );

    // 3. Proof operation swapped (FloatIsNaN <-> BoolNot).
    assert_hostile(
        "proof_operation_swapped",
        Box::new(|image| {
            for pool in &mut image.semantic_pools {
                for site in &mut pool.runtime_intrinsics {
                    site.operation = match site.operation {
                        PortableRuntimeIntrinsicOperationV1::FloatIsNaN => PortableRuntimeIntrinsicOperationV1::BoolNot,
                        _ => PortableRuntimeIntrinsicOperationV1::FloatIsNaN,
                    };
                }
            }
        }),
    );

    // 4. Parameter shape / slot coordinates altered.
    assert_hostile(
        "parameter_shape_altered",
        Box::new(|image| {
            for proto in &mut image.prototypes {
                if proto.name.contains("isNanFloat") || proto.name.contains("isBoolNot") {
                    proto.parameters.fixed_positionals = proto.parameters.fixed_positionals.saturating_add(1);
                }
            }
        }),
    );

    // 5. SetLocal inserted on entry slot.
    assert_hostile(
        "set_local_inserted",
        Box::new(|image| {
            for proto in &mut image.prototypes {
                if let Some(pos) = proto
                    .code
                    .iter()
                    .position(|inst| matches!(inst, PortableInstructionV1::RuntimeIntrinsic { .. }))
                {
                    let len = proto.spans.len();
                    if len > 0 {
                        let span = proto.spans[pos.min(len - 1)].clone();
                        proto.code.insert(pos, PortableInstructionV1::SetLocal { operand0: 1 });
                        proto.spans.insert(pos.min(len), span);
                    }
                }
            }
        }),
    );

    // 6. ReserveScratchLocal inserted below entry slot.
    assert_hostile(
        "scratch_local_inserted",
        Box::new(|image| {
            for proto in &mut image.prototypes {
                if let Some(pos) = proto
                    .code
                    .iter()
                    .position(|inst| matches!(inst, PortableInstructionV1::RuntimeIntrinsic { .. }))
                {
                    let len = proto.spans.len();
                    if len > 0 {
                        let span = proto.spans[pos.min(len - 1)].clone();
                        proto.code.insert(pos, PortableInstructionV1::ReserveScratchLocal { operand0: 0 });
                        proto.spans.insert(pos.min(len), span);
                    }
                }
            }
        }),
    );

    // 7. Branch target landing between GetLocal and RuntimeIntrinsic.
    assert_hostile(
        "branch_target_into_sequence",
        Box::new(|image| {
            for proto in &mut image.prototypes {
                if let Some(pos) = proto
                    .code
                    .iter()
                    .position(|inst| matches!(inst, PortableInstructionV1::RuntimeIntrinsic { .. }))
                    && pos > 0
                {
                    let len = proto.spans.len();
                    if len > 0 {
                        let span = proto.spans[0].clone();
                        proto.code.insert(0, PortableInstructionV1::JumpIfFalse { operand0: pos as i32 });
                        proto.spans.insert(0, span);
                    }
                }
            }
        }),
    );

    // 8. Closure opcode added to prototype.
    assert_hostile(
        "closure_opcode_added",
        Box::new(|image| {
            for proto in &mut image.prototypes {
                if proto.code.iter().any(|inst| matches!(inst, PortableInstructionV1::RuntimeIntrinsic { .. })) && !proto.constants.is_empty() {
                    let len = proto.spans.len();
                    if len > 0 {
                        let span = proto.spans[0].clone();
                        proto.code.insert(0, PortableInstructionV1::Closure { operand0: 0 });
                        proto.spans.insert(0, span);
                    }
                }
            }
        }),
    );

    // 9. Callable identity changed.
    assert_hostile(
        "callable_identity_changed",
        Box::new(|image| {
            for pool in &mut image.semantic_pools {
                for site in &mut pool.runtime_intrinsics {
                    site.callable.selector = format!("{}_tampered", site.callable.selector).into_boxed_str();
                }
            }
        }),
    );
}
