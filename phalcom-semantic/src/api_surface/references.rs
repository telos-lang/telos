use std::collections::BTreeMap;

use phalcom_compiler_artifact::presentation::{PortableApiEntityRefV1, PortableApiReferenceIndex, PortableApiReferenceKindV1, PortableApiReferenceV1};

use super::ApiSurfaceError;

pub(super) struct ReferenceTableBuilder {
    by_target: BTreeMap<PortableApiEntityRefV1, PortableApiReferenceIndex>,
    records: Vec<PortableApiReferenceV1>,
}

impl ReferenceTableBuilder {
    pub(super) fn new() -> Self {
        Self {
            by_target: BTreeMap::new(),
            records: Vec::new(),
        }
    }

    pub(super) fn intern(
        &mut self,
        target: PortableApiEntityRefV1,
        display_name: &str,
        qualified_name: Option<&str>,
    ) -> Result<PortableApiReferenceIndex, ApiSurfaceError> {
        let kind = match &target {
            PortableApiEntityRefV1::Module(_) | PortableApiEntityRefV1::ModuleBinding { .. } => PortableApiReferenceKindV1::Module,
            PortableApiEntityRefV1::Declaration(_) | PortableApiEntityRefV1::Metaclass(_) => PortableApiReferenceKindV1::Declaration,
            PortableApiEntityRefV1::TypeParameter { .. } => PortableApiReferenceKindV1::TypeParameter,
            PortableApiEntityRefV1::Foundation(_) => PortableApiReferenceKindV1::Foundation,
            PortableApiEntityRefV1::Callable(_)
            | PortableApiEntityRefV1::Field(_)
            | PortableApiEntityRefV1::DataComponent(_)
            | PortableApiEntityRefV1::Variant(_)
            | PortableApiEntityRefV1::VariantField(_)
            | PortableApiEntityRefV1::AssociatedType { .. }
            | PortableApiEntityRefV1::TypeMember(_)
            | PortableApiEntityRefV1::StaticDomain(_)
            | PortableApiEntityRefV1::StaticCase { .. } => PortableApiReferenceKindV1::Member,
        };
        let qualified = qualified_name.map(str::to_owned).unwrap_or_else(|| stable_entity_name(&target));
        if let Some(index) = self.by_target.get(&target) {
            let existing = &mut self.records[*index as usize];
            if existing.qualified_name.as_ref() != qualified || existing.kind != kind {
                return Err(ApiSurfaceError::ConflictingReferenceMetadata {
                    target: format!("{target:?}").into(),
                });
            }
            // Display spelling is presentation metadata, not identity. Pick a
            // stable representative so references are independent of discovery order.
            if display_name < existing.display_name.as_ref() {
                existing.display_name = display_name.into();
            }
            return Ok(*index);
        }
        let index = u32::try_from(self.records.len()).expect("presentation reference count is bounded by artifact limits");
        self.by_target.insert(target.clone(), index);
        self.records.push(PortableApiReferenceV1 {
            target,
            display_name: display_name.into(),
            qualified_name: qualified.into(),
            kind,
        });
        Ok(index)
    }

    pub(super) fn finish(self) -> (Vec<PortableApiReferenceV1>, Vec<PortableApiReferenceIndex>) {
        let mut order = (0..self.records.len()).collect::<Vec<_>>();
        order.sort_unstable_by(|left, right| self.records[*left].target.cmp(&self.records[*right].target));
        let mut old_to_new = vec![0; self.records.len()];
        let sorted = order
            .into_iter()
            .enumerate()
            .map(|(new, old)| {
                old_to_new[old] = new as u32;
                self.records[old].clone()
            })
            .collect();
        (sorted, old_to_new)
    }
}

pub(super) fn stable_entity_name(entity: &PortableApiEntityRefV1) -> String {
    match entity {
        PortableApiEntityRefV1::Module(module) => module.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join("."),
        PortableApiEntityRefV1::Declaration(declaration) | PortableApiEntityRefV1::Metaclass(declaration) => {
            let module = declaration.module.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join(".");
            let path = declaration.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join(".");
            if module.is_empty() { path } else { format!("{module}.{path}") }
        }
        PortableApiEntityRefV1::Callable(callable) => format!("{}::{}", stable_callable_owner_name(&callable.owner), callable.selector),
        PortableApiEntityRefV1::Field(field) => format!(
            "{}::{}",
            stable_entity_name(&PortableApiEntityRefV1::Declaration(field.owner.clone())),
            field.name
        ),
        PortableApiEntityRefV1::DataComponent(component) => format!(
            "{}#{}",
            stable_entity_name(&PortableApiEntityRefV1::Declaration(component.owner.clone())),
            component.index
        ),
        PortableApiEntityRefV1::Variant(variant) => format!(
            "{}::{}",
            stable_entity_name(&PortableApiEntityRefV1::Declaration(variant.owner.clone())),
            variant.selector
        ),
        PortableApiEntityRefV1::VariantField(field) => format!(
            "{}#{}",
            stable_entity_name(&PortableApiEntityRefV1::Variant(field.variant.clone())),
            field.index
        ),
        PortableApiEntityRefV1::AssociatedType { owner, name } => {
            format!("{}::{name}", stable_entity_name(&PortableApiEntityRefV1::Declaration(owner.clone())))
        }
        PortableApiEntityRefV1::TypeMember(member) => format!(
            "{}::{}",
            stable_entity_name(&PortableApiEntityRefV1::Declaration(member.owner.clone())),
            member.selector
        ),
        PortableApiEntityRefV1::TypeParameter { index, .. } => format!("type parameter {index}"),
        PortableApiEntityRefV1::StaticDomain(domain) => format!("{domain:?}"),
        PortableApiEntityRefV1::StaticCase { domain, selector } => format!("{domain:?}::{selector}"),
        PortableApiEntityRefV1::ModuleBinding { module, name } => {
            format!("{}::{name}", module.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join("."))
        }
        PortableApiEntityRefV1::Foundation(value) => format!("{value:?}"),
    }
}

fn stable_callable_owner_name(owner: &phalcom_type_meta::identity::StableCallableOwnerRef) -> String {
    match owner {
        phalcom_type_meta::identity::StableCallableOwnerRef::Declaration(value) => stable_entity_name(&PortableApiEntityRefV1::Declaration(value.clone())),
        phalcom_type_meta::identity::StableCallableOwnerRef::Variant(value) => stable_entity_name(&PortableApiEntityRefV1::Variant(value.clone())),
        phalcom_type_meta::identity::StableCallableOwnerRef::Conformance(value) => format!("conformance:{}", value.local_id),
    }
}
