//! The metaclass projection of [`super::build_api_surface`].
//!
//! The semantic snapshot carries no metaclass data; the tower is maintained at runtime by
//! `VM::create_class`. [`metaclass_projection`] therefore *derives* it from the superclass edge
//! with the language rule, not a naming convention:
//!
//! * every `class X is Y` has a metaclass `X class` whose superclass is `Y class`;
//! * `Object`, which has no superclass, has a metaclass whose superclass is `Class`;
//! * every metaclass is an instance of `Metaclass`.
//!
//! Only `class` declarations have class objects; traits and data do not (docsite spec 02 §6 C5).

use phalcom_compiler_artifact::presentation::{
    PortableApiDeclarationShapeV1, PortableApiGroupRoleV1, PortableApiRelationship, PortableApiRelationshipKind, PortableApiSignature,
    PortableApiSignatureShapeV1, PortableApiSymbol, PortableApiSymbolKind, PortableApiTargetV1, PortableApiTokenRoleV1, PortableApiVisibility,
};
use phalcom_modules::{ModuleId, ModulePath};
use phalcom_modules::identity::ModuleComponent;

use super::{declaration_ref, metaclass_ref};
use crate::identity::DeclarationId;
use crate::metadata::stable_identity::to_stable_declaration;
use crate::presentation::type_presenter::{ElementSink, ReferenceTableBuilder};
use crate::snapshot::SemanticSnapshot;

/// A Universe declaration by module path and name, e.g. `object.class.Class`.
fn universe_declaration(module: &[&str], name: &str) -> Option<DeclarationId> {
    let components = module.iter().map(|part| ModuleComponent::from_identifier(part).ok()).collect::<Option<Vec<_>>>()?;
    Some(DeclarationId::new(ModuleId::universe(ModulePath::from_components(components)), name.into()))
}

/// Whether `decl` has a class object: a real class has a superclass, and the one class without
/// one is the Universe's `Object`. Intrinsic type declarations also reach the surface as classes
/// but have neither, so they get no metaclass.
pub(super) fn has_class_object(decl: &DeclarationId, superclass: Option<&DeclarationId>) -> bool {
    superclass.is_some() || universe_declaration(&["object", "object"], "Object").as_ref() == Some(decl)
}

/// What the projection adds for one class.
pub(super) struct MetaclassProjection {
    /// The `Metaclass` symbol, with no members of its own (spec 02 §6 C2).
    pub symbol: PortableApiSymbol,
    /// Its header signature.
    pub signature: PortableApiSignature,
    /// `X class -> Y class [Inherits]` (or `-> Class` for the root) and `X class -> Metaclass [InstanceOf]`.
    pub relationships: Vec<PortableApiRelationship>,
}

/// Derives the metaclass of class `decl`, whose superclass in the hierarchy is `superclass`.
pub(super) fn metaclass_projection(
    snapshot: &SemanticSnapshot,
    refs: &mut ReferenceTableBuilder,
    decl: &DeclarationId,
    superclass: Option<&DeclarationId>,
    symbol_id: &str,
    module: &[Box<str>],
    visibility: PortableApiVisibility,
) -> MetaclassProjection {
    let stable = to_stable_declaration(decl);
    let metaclass_target = PortableApiTargetV1::Metaclass(stable.clone());
    let instance_class = declaration_ref(snapshot, refs, decl);
    let own = metaclass_ref(refs, decl);

    // `Y class` for an ordinary class, `Class` for the root.
    let class_declaration = universe_declaration(&["object", "class"], "Class");
    let (parent_name, parent_ref, parent_target) = match (superclass, class_declaration.as_ref()) {
        (Some(parent), _) => (format!("{} class", parent.name), metaclass_ref(refs, parent), PortableApiTargetV1::Metaclass(to_stable_declaration(parent))),
        (None, Some(class)) => ("Class".to_owned(), declaration_ref(snapshot, refs, class), PortableApiTargetV1::Declaration(to_stable_declaration(class))),
        // Without a Universe `Class` the root's parent cannot be named; the metaclass points at itself's class.
        (None, None) => (format!("{} class", decl.name), own, metaclass_target.clone()),
    };

    let mut relationships = vec![PortableApiRelationship {
        source: metaclass_target.clone(),
        target: parent_target,
        kind: PortableApiRelationshipKind::Inherits,
    }];
    if let Some(metaclass) = universe_declaration(&["object", "metaclass"], "Metaclass") {
        declaration_ref(snapshot, refs, &metaclass);
        relationships.push(PortableApiRelationship {
            source: metaclass_target,
            target: PortableApiTargetV1::Declaration(to_stable_declaration(&metaclass)),
            kind: PortableApiRelationshipKind::InstanceOf,
        });
    }

    let name = format!("{} class", decl.name);
    let mut sink = ElementSink::new();
    sink.group(PortableApiGroupRoleV1::Declaration, |sink| {
        sink.push_keyword("class");
        sink.push_space();
        sink.push_token(PortableApiTokenRoleV1::Declaration, name.clone(), Some(own));
        sink.push_space();
        sink.push_keyword("is");
        sink.push_space();
        sink.push_token(PortableApiTokenRoleV1::NominalType, parent_name, Some(parent_ref));
    });
    let id = format!("{symbol_id}:class");
    let signature_id: Box<str> = format!("sig:{id}").into();
    let signature = PortableApiSignature {
        id: signature_id.clone(),
        shape: PortableApiSignatureShapeV1::Declaration,
        elements: sink.into_boxed_slice(),
    };
    let symbol = PortableApiSymbol {
        id: id.into(),
        module: module.to_vec().into_boxed_slice(),
        name: name.into(),
        kind: PortableApiSymbolKind::Metaclass,
        shape: PortableApiDeclarationShapeV1::Metaclass {
            instance_class,
            effective_superclass: parent_ref,
        },
        visibility,
        documented: false,
        signature_id: Some(signature_id),
        summary: None,
        body_markdown: None,
        members: Box::new([]),
    };
    MetaclassProjection { symbol, signature, relationships }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use phalcom_ast::parse;

    use super::*;
    use crate::analyze_single_module;

    #[test]
    fn only_a_class_with_a_superclass_or_the_universe_object_has_a_class_object() {
        let object = universe_declaration(&["object", "object"], "Object").unwrap();
        let record_fields = universe_declaration(&["collections", "record"], "RecordFields").unwrap();
        assert!(has_class_object(&object, None));
        assert!(has_class_object(&record_fields, Some(&object)));
        assert!(!has_class_object(&record_fields, None), "an intrinsic type declaration has no class object");
    }

    /// AT-GRAPH-2: the root class, which has no superclass, gets a metaclass inheriting `Class`.
    #[test]
    fn the_root_metaclass_inherits_class_and_is_an_instance_of_metaclass() {
        let source = "class Root {}\n";
        let parsed = parse(source, 0);
        let module = ModuleId::universe_root();
        let analysis = analyze_single_module(module.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis");
        let decl = DeclarationId::new(module, "Root".into());
        let mut refs = ReferenceTableBuilder::new();
        let projection = metaclass_projection(&analysis.snapshot, &mut refs, &decl, None, "Root", &[], PortableApiVisibility::Public);

        let target_name = |target: &PortableApiTargetV1| match target {
            PortableApiTargetV1::Declaration(d) => format!("{}.{}", d.module.path.join("."), d.path.join(".")),
            other => panic!("unexpected {other:?}"),
        };
        let inherits: Vec<_> = projection.relationships.iter().filter(|r| r.kind == PortableApiRelationshipKind::Inherits).collect();
        assert_eq!(inherits.len(), 1);
        assert_eq!(target_name(&inherits[0].target), "object.class.Class");
        let instance_of: Vec<_> = projection.relationships.iter().filter(|r| r.kind == PortableApiRelationshipKind::InstanceOf).collect();
        assert_eq!(target_name(&instance_of[0].target), "object.metaclass.Metaclass");
        // No edge from the class to itself.
        assert!(projection.relationships.iter().all(|r| r.source != PortableApiTargetV1::Declaration(to_stable_declaration(&decl))));
    }
}
