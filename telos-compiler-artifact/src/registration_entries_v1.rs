//! Private registration authority. The public catalog never supplies a callable.
//! Each row must agree with both the executable ATTRIBUTES publication and
//! the callable signature from the same semantic world.

use crate::attribute::{PortableAttributeApplicationIdV1, PortableExecutableAttributeSectionV1};
use crate::executable::semantic::PortableConformanceSlotV1;
use crate::module_world::{Decode, Wire, invalid, record};
use crate::semantic::world::SemanticWorldV4;
use crate::{ArtifactError, BinaryReader, BinaryWriter, ValidationLimits};
use std::collections::BTreeMap;
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{StableCallableRef, StableDeclarationRef, StableModuleRef};

pub const REGISTRATION_ENTRIES_SCHEMA_V1: u32 = 1;

record!(RegistrationWitnessV1 {
    trait_owner: StableDeclarationRef,
    callable: StableCallableRef,
});
record!(RegistrationEntryV1{
    module:StableModuleRef,
    application:PortableAttributeApplicationIdV1,
    handler:StableCallableRef,
    arm:u32,
    signature_fingerprint:[u8;32],
    witnesses:Vec<RegistrationWitnessV1>,
});
record!(RegistrationEntriesSectionV1{
    entries:Vec<RegistrationEntryV1>,
});

impl RegistrationEntriesSectionV1 {
    /// Only executable registrations carry the selected witness recipes.
    /// The caller supplies the semantic layer's canonical arm decoder.
    pub fn project(
        attributes: &PortableExecutableAttributeSectionV1,
        world: &SemanticWorldV4,
        arm_of: impl Fn(&str) -> Option<u32>,
    ) -> Result<Self, ArtifactError> {
        let signatures = world.callable_signatures.iter().map(|s| (&s.callable, s)).collect::<BTreeMap<_, _>>();
        let mut entries = Vec::new();
        for row in &attributes.registrations {
            for spec in &row.specs {
                let signature = signatures.get(&spec.target).ok_or_else(|| invalid("registration has no callable signature"))?;
                if signature.owner.module != row.module || spec.target.owner.try_declaration() != Some(&signature.owner) {
                    return Err(invalid("registration handler owner or module mismatch"));
                }
                let arm = arm_of(&spec.target.selector).ok_or_else(|| invalid("registration has malformed source callable selector"))?;
                let mut writer = BinaryWriter::new();
                signature.write(&mut writer)?;
                let signature_fingerprint = blake3::derive_key("telos.registration.signature.v1", &writer.into_vec());
                let witnesses = spec
                    .evidence
                    .conformance_slots
                    .iter()
                    .filter_map(|binding| {
                        let callable = match &binding.slot_recipe {
                            PortableConformanceSlotV1::Selection { callable, .. } | PortableConformanceSlotV1::DerivedConditional { callable, .. } => callable,
                            PortableConformanceSlotV1::Forwarded { .. } | PortableConformanceSlotV1::Packed { .. } => return None,
                        };
                        Some(RegistrationWitnessV1 {
                            trait_owner: binding.trait_owner.clone(),
                            callable: callable.clone(),
                        })
                    })
                    .collect();
                entries.push(RegistrationEntryV1 {
                    module: row.module.clone(),
                    application: spec.application.clone(),
                    handler: spec.target.clone(),
                    arm,
                    signature_fingerprint,
                    witnesses,
                });
            }
        }
        entries.sort_by(|a, b| {
            (&a.handler, &a.application.declaration, a.application.occurrence).cmp(&(&b.handler, &b.application.declaration, b.application.occurrence))
        });
        let section = Self { entries };
        section.validate()?;
        Ok(section)
    }

    fn validate(&self) -> Result<(), ArtifactError> {
        let mut previous = None;
        for entry in &self.entries {
            let key = (&entry.handler, &entry.application.declaration, entry.application.occurrence);
            if previous.is_some_and(|p| p >= key) {
                return Err(invalid("duplicate or unordered registration entry"));
            }
            previous = Some(key);
            if entry.handler.selector.is_empty() || entry.handler.owner.try_declaration().is_none_or(|owner| owner.module != entry.module) {
                return Err(invalid("invalid registration handler identity"));
            }
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate()?;
        let mut out = BinaryWriter::new();
        out.write_u32(REGISTRATION_ENTRIES_SCHEMA_V1);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    pub fn decode_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, budget: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let mut child = budget.child(budget.remaining().min(limits.max_decoded_section_bytes as usize));
        let mut input = Decode {
            reader: BinaryReader::new(bytes),
            limits: *limits,
            allocations: &mut child,
            items_left: limits.max_semantic_entries_per_family,
            depth: 0,
            semantic_world_schema: None,
        };
        if input.reader.read_u32()? != REGISTRATION_ENTRIES_SCHEMA_V1 {
            return Err(invalid("unsupported registration entry schema"));
        }
        let section = Self::read(&mut input)?;
        if input.reader.has_remaining() {
            return Err(invalid("trailing registration entry bytes"));
        }
        section.validate()?;
        budget.commit_child(child).map_err(ArtifactError::Allocation)?;
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attribute::PortableAttributeOwnerV1;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableDispatchSide, StableProjectRef};

    #[test]
    fn registration_identity_roundtrip_and_rejection() {
        let module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "demo".into(),
                version: "1".into(),
            },
            path: vec!["main".into()].into(),
        };
        let declaration = StableDeclarationRef {
            module: module.clone(),
            path: vec!["Commands".into()].into(),
        };
        let handler = StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(declaration.clone()),
            side: StableDispatchSide::Class,
            selector: "run(_)".into(),
        };
        let entry = RegistrationEntryV1 {
            module,
            application: PortableAttributeApplicationIdV1 {
                owner: PortableAttributeOwnerV1::Callable { callable: handler.clone() },
                declaration,
                name: "command".into(),
                occurrence: 0,
            },
            handler,
            arm: 0,
            signature_fingerprint: [3; 32],
            witnesses: vec![],
        };
        let mut section = RegistrationEntriesSectionV1 { entries: vec![entry.clone()] };
        let wire = section.encode().unwrap();
        let limits = ValidationLimits::default();
        let decode = |bytes: &[u8], cap| RegistrationEntriesSectionV1::decode_with_allocation_budget(bytes, &limits, &mut AllocationBudget::new(cap));
        assert_eq!(decode(&wire, 65536).unwrap(), section);
        assert!(decode(&wire, 1).is_err());
        assert!(decode(&wire[..wire.len() - 1], 65536).is_err());
        section.entries[0].module.path = vec!["other".into()].into();
        assert!(section.encode().is_err());
        section.entries = vec![entry.clone(), entry];
        assert!(section.encode().is_err());
    }
}
