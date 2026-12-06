//! Offline diagnostic inventory of emitted RIF opcodes in an existing package artifact.
//! Compile with rustc against the matching checkout's existing decoder rlibs,
//! not the live VM. Pass `--cfg legacy` for ABI 18 (inline executor operands);
//! omit it for ABI 19 (resolved semantic site indices). Use the matching
//! telos_type_meta dependency identity. Counts are STATIC instructions, not
//! runtime retirement or hit counts. Decode errors fail closed.
//! See the M6 evidence document for the exact measured artifact hashes.

use std::collections::BTreeMap;
use telos_compiler_artifact::{
    ValidationLimits,
    container::TeloscContainerView,
    executable::{
        image::{ExecutableImageLimitsV1, ExecutableImageV1},
        instruction::PortableInstructionV1,
    },
    section::SectionKind,
};
use telos_type_meta::allocation::AllocationBudget;
fn main() {
    let path = std::env::args().nth(1).expect("artifact path");
    let data = std::fs::read(&path).unwrap();
    let limits = ValidationLimits::default();
    let view = TeloscContainerView::parse(&data, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(256 * 1024 * 1024),
    )
    .unwrap();
    println!(
        "artifact={path} schema={} abi={} prototypes={}",
        image.compatibility.executable_schema,
        image.compatibility.portable_bytecode_abi,
        image.prototypes.len()
    );
    let mut counts = BTreeMap::new();
    for p in &image.prototypes {
        for (ip, op) in p.code.iter().enumerate() {
            #[cfg(legacy)]
            let operation = match op {
                PortableInstructionV1::TryRuntimeIntrinsic { executor, .. } => format!("{executor:?}"),
                _ => continue,
            };
            #[cfg(not(legacy))]
            let operation = match op {
                PortableInstructionV1::TryRuntimeIntrinsic { site, .. } | PortableInstructionV1::RuntimeIntrinsic { site, .. } => format!(
                    "{:?}",
                    image.semantic_pools[p.semantics.0 as usize].runtime_intrinsics[*site as usize].operation
                ),
                _ => continue,
            };
            *counts.entry(operation.clone()).or_insert(0usize) += 1;
            println!("site\t{}\t{}\t{}\t{:?}", p.name, ip, operation, p.owner);
        }
    }
    println!("static_sites={counts:?}");
}
