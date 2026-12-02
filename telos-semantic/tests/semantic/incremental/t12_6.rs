//! Cold/incremental parity for the LANG007.C3.P4 T12.6 fingerprint edit matrix.

use super::support::single_module_input;
use std::sync::Arc;
use telos_common::selector::Selector;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::{SourceId, SourceLocation, SourceRevision, UniverseSourceProvider, WorkspaceSourceBatchMutation};
use telos_semantic::SemanticWorkspaceSession;
use telos_semantic::db::{QueryKey, fingerprint::callable_signature_product_fingerprint};
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, WorkspaceId};
use telos_semantic::snapshot::SemanticSnapshot;

fn module(name: &str) -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(12_060),
        ModulePath::from_components(vec![ModuleComponent::from_identifier(name).expect("valid module")]),
    )
}

fn diagnostic_summary(snapshot: &SemanticSnapshot) -> Vec<(String, String, telos_common::range::SourceRange)> {
    snapshot
        .all_diagnostics()
        .map(|diagnostic| (format!("{:?}", diagnostic.code), diagnostic.message.clone(), diagnostic.primary_range))
        .collect()
}

fn alias_summary(snapshot: &SemanticSnapshot, declaration: &DeclarationId) -> (String, String, Option<String>) {
    let alias = snapshot.type_aliases.get(declaration).unwrap_or_else(|| {
        panic!(
            "published alias {declaration:?}; aliases={:?}; diagnostics={:?}; sources={:?}; resolved_imports={:?}",
            snapshot.type_aliases.iter().map(|(id, _)| id).collect::<Vec<_>>(),
            diagnostic_summary(snapshot),
            snapshot
                .sources
                .iter()
                .map(|(module, source)| (
                    module,
                    source
                        .program
                        .statements
                        .iter()
                        .filter_map(|statement| {
                            if let telos_ast::ast::Statement::TypeDefinition(alias) = statement {
                                Some((alias.name.as_str(), format!("{:?}", alias.type_form_body().map(|b| &b.expr))))
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>(),
            snapshot.module_products.resolved_imports
        )
    });
    let signature = alias.generic_signature.as_ref().map(|signature| {
        format!(
            "modes={:?}; kinds={:?}; shapes={:?}",
            signature.parameter_modes, signature.parameter_kinds, signature.parameter_kind_shapes
        )
    });
    (alias.kind_shape.to_string(), snapshot.store.format_type(alias.form), signature)
}

#[test]
fn t12_6_expansion_kind_mode_and_fixed_prefix_edits_match_cold_analysis() {
    let module = module("t12_6_pack_edits");
    let revisions = [
        "type Shape<*Ps> = (Int, *Ps)\n",
        "type Shape<**Ps> = (id: Int, **Ps)\n",
        "type Shape<**Ps> where Ps: LabeledTypePack = (id: Int, **Ps)\n",
        "type Shape<***Ps> = (Int, ***Ps)\n",
        "type Shape<**Fs> where Fs: RecordFields = { id: Int, **Fs }\n",
        "type Shape<**Fs> where Fs: RecordFields = { id: Int, tag: String, **Fs }\n",
        "type Shape<**Fs> where Fs: RecordFields = { **Fs }\n",
    ];
    let mut session = SemanticWorkspaceSession::new();
    for (index, source) in revisions.iter().enumerate() {
        let update = session
            .update(single_module_input(module.clone(), source, index as u64 + 1))
            .expect("semantic test update should succeed");
        assert!(
            !update.snapshot.has_errors(),
            "revision {index} must be valid: {:?}",
            update.snapshot.diagnostics
        );
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, 1))
            .expect("semantic test update should succeed");
        assert_eq!(
            diagnostic_summary(&update.snapshot),
            diagnostic_summary(&cold.snapshot),
            "revision {index} diagnostics must match cold analysis"
        );
        let declaration = DeclarationId::new(module.clone(), "Shape".into());
        assert_eq!(
            alias_summary(&update.snapshot, &declaration),
            alias_summary(&cold.snapshot, &declaration),
            "revision {index} generic shape must match cold analysis"
        );
    }
}

fn data_shape_summary(snapshot: &SemanticSnapshot, owner: &DeclarationId) -> Vec<(String, String, String)> {
    snapshot
        .data_semantics
        .data_info(owner)
        .expect("published data shape")
        .shape_template
        .contributions
        .iter()
        .map(|contribution| match contribution {
            telos_semantic::data_semantics::DataProductContribution::Component(component) => (
                "component".into(),
                component.local_name.to_string(),
                component
                    .declared_type
                    .known_term()
                    .and_then(|term| match term {
                        telos_semantic::types::parameter::TypeTerm::Canonical(ty) => Some(*ty),
                        _ => None,
                    })
                    .map(|ty| snapshot.store.format_type(ty))
                    .unwrap_or_else(|| "<noncanonical>".into()),
            ),
            telos_semantic::data_semantics::DataProductContribution::Expansion(expansion) => {
                ("expansion".into(), format!("{:?}", expansion.mode), format!("{:?}", expansion.operand))
            }
        })
        .collect()
}

#[test]
fn t12_6_data_fixed_components_around_expansion_match_cold_analysis() {
    let module = module("t12_6_data_shape");
    let revisions = [
        "data Envelope<**Fs> where Fs: RecordFields { id: Int, **Fs }\n",
        "data Envelope<**Fs> where Fs: RecordFields { id: Int, tag: String, **Fs }\n",
        "data Envelope<**Fs> where Fs: RecordFields { **Fs }\n",
    ];
    let owner = DeclarationId::new(module.clone(), "Envelope".into());
    let mut session = SemanticWorkspaceSession::new();
    let mut previous_fingerprint = None;
    for (index, source) in revisions.iter().enumerate() {
        let update = session
            .update(single_module_input(module.clone(), source, index as u64 + 1))
            .expect("semantic test update should succeed");
        assert!(!update.snapshot.has_errors(), "revision {index}: {:?}", update.snapshot.diagnostics);
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, 1))
            .expect("semantic test update should succeed");
        assert_eq!(diagnostic_summary(&update.snapshot), diagnostic_summary(&cold.snapshot));
        let incremental_shape = data_shape_summary(&update.snapshot, &owner);
        assert_eq!(incremental_shape, data_shape_summary(&cold.snapshot, &owner));

        let fingerprint = session
            .db()
            .ready_product_fingerprint(&QueryKey::DataDeclaration(owner.clone()))
            .expect("data declaration product fingerprint");
        if let Some(previous) = previous_fingerprint {
            assert_ne!(previous, fingerprint, "each fixed-shape edit must invalidate the data product");
        }
        previous_fingerprint = Some(fingerprint);
    }
}

fn type_member_summary(snapshot: &SemanticSnapshot, owner: &DeclarationId) -> Vec<(String, String, String)> {
    snapshot
        .type_member_declarations
        .iter()
        .filter(|(id, _)| &id.owner == owner)
        .map(|(id, product)| {
            (
                id.selector.name().to_string(),
                format!("{:?}", product.signature.result_domain),
                format!("{:?}", product.signature.intrinsic),
            )
        })
        .collect()
}

fn assert_universe_member_edit_parity(path: &[&str], owner_name: &str, source_a: &str, source_b: &str, member_name: &str) {
    let module = ModuleId::universe(ModulePath::from_components(
        path.iter()
            .map(|part| ModuleComponent::from_identifier(part).expect("valid path component"))
            .collect::<Vec<_>>(),
    ));
    let owner = DeclarationId::new(module.clone(), owner_name.into());
    let mut incremental = SemanticWorkspaceSession::new();
    let initial = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    let updated = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    assert_eq!(diagnostic_summary(&updated.snapshot), diagnostic_summary(&cold.snapshot));
    assert_eq!(
        type_member_summary(&updated.snapshot, &owner),
        type_member_summary(&cold.snapshot, &owner),
        "edited intrinsic member product must match cold source analysis"
    );
    assert!(
        initial.snapshot.has_errors() || !updated.snapshot.has_errors() || !cold.snapshot.has_errors(),
        "the source edit must publish either a member or a matching diagnostic"
    );
    assert!(
        updated.snapshot.all_diagnostics().any(|diagnostic| diagnostic.message.contains(member_name))
            || updated.snapshot.type_member_declarations.keys().any(|id| id.selector.name() == member_name),
        "the edited member must be represented by a product or its diagnostic"
    );
}

#[test]
fn t12_6_tuple_and_record_intrinsic_member_result_kind_edits_match_cold() {
    let tuple_a = r#"
intrinsic type data TypePack
intrinsic type data LabeledTypePack
intrinsic type data CompleteTypePack
intrinsic data Tuple<***Es>(***Es)
impl<***Es> Tuple<***Es> { intrinsic type Element: Type }
"#;
    let tuple_b = tuple_a.replace("Element: Type", "Element: CompleteTypePack");
    assert_universe_member_edit_parity(&["tuple"], "Tuple", tuple_a, &tuple_b, "Element");

    let record_a = r#"
intrinsic type data RecordFields
intrinsic data Record<**Fs> where Fs: RecordFields { **Fs }
impl<**Fs> Record<**Fs> where Fs: RecordFields { intrinsic type Value: Type }
"#;
    let record_b = record_a.replace("Value: Type", "Value: RecordFields");
    assert_universe_member_edit_parity(&["record"], "Record", record_a, &record_b, "Value");
}

fn callable_body_summary(snapshot: &SemanticSnapshot, source: &str, callable: &CallableId) -> Vec<(String, Option<String>, String)> {
    let analysis = snapshot.callable_analyses.get(callable).expect("callable analysis");
    let mut expressions = analysis
        .expressions
        .values()
        .filter_map(|expression| {
            let text = source.get(expression.range.start..expression.range.end)?.trim().to_owned();
            let ty = expression.knowledge.ty().map(|ty| snapshot.store.format_type(ty));
            Some((text, ty, format!("{:?}", expression.knowledge.status())))
        })
        .collect::<Vec<_>>();
    expressions.sort();
    expressions
}

#[test]
fn t12_6_record_literal_field_and_spread_edit_matches_cold_analysis() {
    let module = module("t12_6_record_body");
    let source_a = r#"
class Probe {
  Self.build() -> { name: String, age: Int } {
    let value = { name: "Ada", age: 42 }
    value
  }
}
"#;
    let source_b = r#"
class Probe {
  Self.build() -> { name: String, age: String, active: Bool } {
    let extra = { age: "42", active: true }
    let value = { name: "Ada", **extra }
    value
  }
}
"#;
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("build", []).expect("build selector"),
        DispatchSide::Class,
    );
    let body_key = QueryKey::CallableBody(callable.clone());
    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "initial diagnostics: {:?}", first.snapshot.diagnostics);
    let first_analysis = first.snapshot.callable_analyses.get(&callable).expect("initial body").clone();
    let first_fp = incremental.db().ready_product_fingerprint(&body_key).expect("initial body fingerprint");
    let updated = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    assert_eq!(diagnostic_summary(&updated.snapshot), diagnostic_summary(&cold.snapshot));
    assert_eq!(
        callable_body_summary(&updated.snapshot, source_b, &callable),
        callable_body_summary(&cold.snapshot, source_b, &callable)
    );
    assert!(!Arc::ptr_eq(
        &first_analysis,
        updated.snapshot.callable_analyses.get(&callable).expect("updated body")
    ));
    assert_ne!(
        first_fp,
        incremental.db().ready_product_fingerprint(&body_key).expect("updated body fingerprint")
    );
    assert!(incremental.db().revision_recomputed_keys().any(|key| key == &body_key));
}

#[test]
fn t12_6_unit_empty_record_alias_consumer_edit_matches_cold_analysis() {
    let root = tempfile::tempdir().expect("temporary semantic project");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let location = |path: &std::path::Path| SourceLocation {
        source_id: SourceId(path.to_string_lossy().into()),
        display_path: path.to_path_buf(),
    };
    let provider = location(&provider_path);
    let consumer = location(&consumer_path);
    let source_a = r#"
type Zero = Unit
export Zero
"#;
    let source_b = r#"
from universe.record import EmptyRecord
type Zero = EmptyRecord
export Zero
"#;
    let consumer_source = r#"
from .provider import Zero
class Consumer {
  Self.identity(_ value: Zero) -> Zero { value }
}
export Consumer
"#;
    std::fs::write(&provider_path, source_a).expect("initial alias source file");
    std::fs::write(&consumer_path, consumer_source).expect("consumer source file");
    for source in [source_a, source_b, consumer_source] {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    }

    let record_module = ModuleId::universe(ModulePath::from_components(vec![
        ModuleComponent::from_identifier("record").expect("valid component"),
    ]));
    let base_provider = UniverseSourceProvider::new();
    let new_session = || SemanticWorkspaceSession::with_universe_source_provider(WorkspaceId::from_raw(1), base_provider.clone());

    let mut incremental = new_session();
    let first = incremental
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider.clone(),
                text: Arc::from(source_a),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer.clone(),
                text: Arc::from(consumer_source),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("initial canonical-Universe consumer publication");
    assert!(!first.snapshot.has_errors(), "Unit consumer diagnostics: {:?}", first.snapshot.diagnostics);
    let owner = first
        .snapshot
        .callable_signatures
        .iter()
        .map(|(id, _)| id)
        .find(|id| id.declaration_owner().name.as_ref() == "Consumer")
        .map(|id| id.declaration_owner().clone())
        .unwrap_or_else(|| {
            let source_module = first.snapshot.sources.keys().find(|module| module.path.to_string().contains("consumer"));
            let local_aliases = first
                .snapshot
                .type_aliases
                .iter()
                .filter(|(id, _)| id.name.as_ref() == "Zero")
                .map(|(id, _)| id)
                .collect::<Vec<_>>();
            let local_declarations = source_module.map(|module| {
                ["Zero", "Consumer"]
                    .into_iter()
                    .map(|name| first.snapshot.declarations.get(&DeclarationId::new(module.clone(), name.into())).is_some())
                    .collect::<Vec<_>>()
            });
            panic!(
                "overlay source produced no Consumer signature; source ids={:?}; source paths={:?}; Zero aliases={local_aliases:#?}; local declaration presence [Zero, Consumer]={local_declarations:?}; diagnostics={:?}",
                first.snapshot.sources.keys().collect::<Vec<_>>(),
                first
                    .snapshot
                    .sources
                    .values()
                    .filter_map(|source| source.source.as_ref().map(|source| source.display_path.clone()))
                    .collect::<Vec<_>>(),
                first.snapshot.diagnostics
            )
        });
    let provider_module = first
        .snapshot
        .module_for_display_path(&provider_path)
        .expect("provider module identity")
        .clone();
    let alias = DeclarationId::new(provider_module.clone(), "Zero".into());
    let callable = CallableId::new(
        owner,
        Selector::method("identity", [telos_common::selector::SelectorSlot::Positional]).expect("identity selector"),
        DispatchSide::Class,
    );
    let first_alias = first.snapshot.type_aliases.form(&alias).expect("initial source alias Zero");
    assert_eq!(first_alias, first.snapshot.store.unit(), "Unit alias resolves to canonical zero-product Tuple");
    let first_signature = first.snapshot.callable_signatures.get(&callable).expect("initial Consumer signature");
    let first_parameter = first_signature
        .parameters
        .first()
        .and_then(|parameter| parameter.declared_type.canonical_type())
        .expect("initial Consumer parameter type");
    assert_eq!(
        first_parameter,
        first.snapshot.store.unit(),
        "Consumer parameter uses canonical Unit zero-product type"
    );
    let signature_key = QueryKey::CallableSignature(callable.clone());
    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    let alias_shell_key = QueryKey::DeclarationShell(alias.clone());
    let first_alias_shell_fingerprint = incremental
        .db()
        .ready_product_fingerprint(&alias_shell_key)
        .expect("initial Zero declaration-shell fingerprint");
    let first_alias_shell_revision = incremental
        .db()
        .query_state(&alias_shell_key)
        .and_then(|state| state.revision())
        .expect("initial Zero declaration-shell query revision");
    let first_signature_revision = incremental
        .db()
        .query_state(&signature_key)
        .and_then(|state| state.revision())
        .expect("initial Consumer signature query revision");
    let first_return = first_signature.declared_return.canonical_type().expect("initial return type");
    let updated = incremental
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider.clone(),
            text: Arc::from(source_b),
            revision: SourceRevision(2),
            recovered_program: None,
        }])
        .expect("updated canonical-Universe consumer publication");
    let mut cold_session = new_session();
    let cold = cold_session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider,
                text: Arc::from(source_b),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer,
                text: Arc::from(consumer_source),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("cold canonical-Universe consumer publication");
    assert!(
        updated.snapshot.type_aliases.get(&alias).is_some(),
        "updated Zero alias absent; sources={:?}; diagnostics={:?}",
        updated.snapshot.sources.keys().collect::<Vec<_>>(),
        diagnostic_summary(&updated.snapshot)
    );
    assert!(
        cold.snapshot.type_aliases.get(&alias).is_some(),
        "cold Zero alias absent; sources={:?}; diagnostics={:?}",
        cold.snapshot.sources.keys().collect::<Vec<_>>(),
        diagnostic_summary(&cold.snapshot)
    );
    assert_eq!(diagnostic_summary(&updated.snapshot), diagnostic_summary(&cold.snapshot));
    assert_eq!(
        alias_summary(&updated.snapshot, &alias),
        alias_summary(&cold.snapshot, &alias),
        "updated Unit/EmptyRecord alias consumer must match cold semantics"
    );
    let updated_signature = updated.snapshot.callable_signatures.get(&callable).expect("updated consumer signature");
    let cold_signature = cold.snapshot.callable_signatures.get(&callable).expect("cold consumer signature");
    let updated_return = updated_signature.declared_return.canonical_type().expect("updated return type");
    let cold_return = cold_signature.declared_return.canonical_type().expect("cold return type");
    let updated_signature_revision = incremental.db().query_state(&signature_key).and_then(|state| state.revision());
    let signature_was_recomputed = incremental.db().revision_recomputed_keys().any(|key| key == &signature_key);
    let signature_dependencies = incremental
        .db()
        .index()
        .dependencies_of(&signature_key)
        .map(|dependencies| dependencies.iter().map(|edge| edge.dependency.clone()).collect::<Vec<_>>())
        .unwrap_or_default();
    let contract_dependencies = incremental
        .db()
        .index()
        .dependencies_of(&contract_key)
        .map(|dependencies| dependencies.iter().map(|edge| edge.dependency.clone()).collect::<Vec<_>>())
        .unwrap_or_default();
    let contract_dependents = incremental
        .db()
        .index()
        .dependents_of(&contract_key)
        .map(|dependents| dependents.iter().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    let updated_alias_shell_fingerprint = incremental.db().ready_product_fingerprint(&alias_shell_key);
    let updated_alias_shell_revision = incremental.db().query_state(&alias_shell_key).and_then(|state| state.revision());
    let alias_shell_dependents = incremental
        .db()
        .index()
        .dependents_of(&alias_shell_key)
        .map(|dependents| dependents.iter().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut updated_store = (*updated.snapshot.store).clone();
    let canonical_empty_record = updated_store.record(Box::new([]));
    let canonical_empty_record_decl = DeclarationId::new(record_module.clone(), "EmptyRecord".into());
    assert_eq!(
        updated.snapshot.type_aliases.form(&alias),
        Some(canonical_empty_record),
        "EmptyRecord alias resolves to canonical zero-field Record"
    );
    assert_eq!(
        updated.snapshot.type_aliases.form(&canonical_empty_record_decl),
        Some(canonical_empty_record),
        "the imported declaration keeps the canonical EmptyRecord identity"
    );
    let updated_record_source = updated
        .snapshot
        .sources
        .get(&record_module)
        .expect("canonical overridden Record source is linked");
    assert_eq!(
        updated_record_source.source.as_ref().map(|source| source.source_id.clone()),
        Some(base_provider.source_id(&record_module).expect("canonical Record source identity")),
        "test source override does not change source identity"
    );
    assert!(updated_record_source.program.statements.iter().any(|statement| matches!(
        statement,
        telos_ast::ast::Statement::TypeDefinition(alias) if alias.name.as_str() == "EmptyRecord"
    )));
    let mut cold_store = (*cold.snapshot.store).clone();
    let cold_empty_record = cold_store.record(Box::new([]));
    let updated_parameter = updated_signature
        .parameters
        .first()
        .and_then(|parameter| parameter.declared_type.canonical_type())
        .expect("updated Consumer parameter type");
    let cold_parameter = cold_signature
        .parameters
        .first()
        .and_then(|parameter| parameter.declared_type.canonical_type())
        .expect("cold Consumer parameter type");
    assert_eq!(updated_parameter, canonical_empty_record, "updated Consumer parameter is the empty Record");
    assert_eq!(updated_return, canonical_empty_record, "updated Consumer return is the empty Record");
    assert_eq!(cold_parameter, cold_empty_record, "cold Consumer parameter is the empty Record");
    assert_eq!(cold_return, cold_empty_record, "cold Consumer return is the empty Record");
    assert_eq!(
        cold.snapshot
            .store
            .format_type(cold.snapshot.type_aliases.form(&alias).expect("cold Zero alias")),
        cold_store.format_type(cold_empty_record),
        "cold alias also resolves to canonical zero-field Record"
    );
    assert_eq!(
        updated.snapshot.store.format_type(updated_return),
        cold.snapshot.store.format_type(cold_return),
        "updated Consumer return must match cold B"
    );
    let updated_signature_revision = updated_signature_revision.expect("updated Consumer signature query revision");
    let updated_alias_shell_fingerprint = updated_alias_shell_fingerprint.expect("updated Zero declaration-shell fingerprint");
    let updated_alias_shell_revision = updated_alias_shell_revision.expect("updated Zero declaration-shell query revision");
    assert_ne!(
        first_alias_shell_fingerprint, updated_alias_shell_fingerprint,
        "Zero source form must update its canonical shell"
    );
    assert!(
        updated_alias_shell_revision > first_alias_shell_revision,
        "Zero alias shell must be republished"
    );
    // Source annotation resolution belongs to the declaration contract.
    // The effective signature composes that contract and must not duplicate
    // its source-shell observations.
    assert_eq!(signature_dependencies, vec![contract_key.clone()]);
    assert!(
        contract_dependents.contains(&signature_key),
        "contract must retain the effective signature consumer"
    );
    assert!(
        contract_dependencies.contains(&alias_shell_key),
        "Consumer declaration contract must depend on Zero's source declaration shell"
    );
    assert!(
        alias_shell_dependents.contains(&contract_key),
        "reverse dependency must retain Consumer's declaration contract as a Zero-shell consumer"
    );
    assert_eq!(
        callable_signature_product_fingerprint(updated_signature, &updated.snapshot.store),
        callable_signature_product_fingerprint(cold_signature, &cold.snapshot.store),
        "updated Consumer signature product must match a cold analysis"
    );
    assert!(
        updated_signature_revision > first_signature_revision,
        "Consumer signature must be recomputed for Unit -> EmptyRecord"
    );
    assert!(signature_was_recomputed);
    assert_ne!(
        first.snapshot.store.format_type(first_return),
        updated.snapshot.store.format_type(updated_return)
    );
}

#[test]
fn t12_6_forwarded_record_capture_preserves_identity_across_prefix_edits() {
    use telos_semantic::types::store::TypeData;

    let module = module("t12_6_forwarded_fields");
    let fields = DeclarationId::new(module.clone(), "Fields".into());
    let direct = DeclarationId::new(module.clone(), "Direct".into());
    let forwarded = DeclarationId::new(module.clone(), "ForwardedPayload".into());
    let mut warm = SemanticWorkspaceSession::new();
    let mut previous = None;
    for (index, prefix) in ["id: Int", "id: Int, tag: String", "id: Int"].into_iter().enumerate() {
        let source = format!(
            r#"
type Fields<**Fs> where Fs: RecordFields = {{ {prefix}, **Fs }}
type Forwarded<**Fs> where Fs: RecordFields = Fields<**Fs>
type Direct = Fields<**{{ z: Int, a: String }}>
type ForwardedPayload = Forwarded<**{{ a: String, z: Int }}>
"#
        );
        let update = warm
            .update(single_module_input(module.clone(), &source, index as u64 + 1))
            .expect("warm row forwarding");
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), &source, 1))
            .expect("cold row forwarding");
        assert!(!update.snapshot.has_errors(), "revision {index}: {:?}", diagnostic_summary(&update.snapshot));
        assert_eq!(diagnostic_summary(&update.snapshot), diagnostic_summary(&cold.snapshot));
        assert_eq!(alias_summary(&update.snapshot, &fields), alias_summary(&cold.snapshot, &fields));
        for snapshot in [&update.snapshot, &cold.snapshot] {
            let direct_form = snapshot.type_aliases.form(&direct).expect("direct alias");
            let forwarded_form = snapshot.type_aliases.form(&forwarded).expect("forwarded alias");
            assert_eq!(direct_form, forwarded_form, "row forwarding preserves canonical identity");
            let TypeData::Record(row) = snapshot.store.get(forwarded_form) else {
                panic!("expected a canonical record");
            };
            assert_eq!(snapshot.store.record_row(*row).fields.len(), if index == 1 { 4 } else { 3 });
        }
        let form = update.snapshot.type_aliases.form(&forwarded).unwrap();
        let cold_form = cold.snapshot.type_aliases.form(&forwarded).unwrap();
        assert_eq!(update.snapshot.store.format_type(form), cold.snapshot.store.format_type(cold_form));
        if let Some(previous) = previous {
            assert_ne!(form, previous, "prefix edit must change the forwarded alias");
        }
        previous = Some(form);
    }
}

#[test]
fn t12_6_imported_aggregate_capture_kind_transition_invalidates_exact_consumer() {
    use telos_semantic::types::store::TypeData;

    let root = tempfile::tempdir().expect("temporary semantic project");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let location = |path: &std::path::Path| SourceLocation {
        source_id: SourceId(path.to_string_lossy().into()),
        display_path: path.to_path_buf(),
    };
    let provider = location(&provider_path);
    let consumer = location(&consumer_path);
    let implicit = r#"
type Shape<**Ps> = (id: Int, **Ps)
type Payload = Shape<**(z: Int, a: String)>
export Shape, Payload
"#;
    let explicit = implicit.replace("type Shape<**Ps> =", "type Shape<**Ps> where Ps: LabeledTypePack =");
    let row = r#"
type Shape<**Ps> where Ps: RecordFields = { id: Int, **Ps }
type Payload = Shape<**{ z: Int, a: String }>
export Shape, Payload
"#;
    let consumer_source = r#"
from .provider import Payload
class Consumer {
    Self.identity(_ value: Payload) -> Payload { value }
}
class Unrelated {
    Self.keep(_ value: Int) -> Int { value }
}
export Consumer, Unrelated
"#;
    std::fs::write(&provider_path, implicit).expect("provider source");
    std::fs::write(&consumer_path, consumer_source).expect("consumer source");
    let new_session = || SemanticWorkspaceSession::with_universe_source_provider(WorkspaceId::from_raw(1), UniverseSourceProvider::new());
    let overlay = |source: &SourceLocation, text: &str, revision: u64| WorkspaceSourceBatchMutation::SetOverlay {
        source: source.clone(),
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let mut warm = new_session();
    let mut initial_fingerprints = None;
    let mut previous_consumer = None;
    for (index, source) in [implicit, explicit.as_str(), row, implicit].into_iter().enumerate() {
        let update = if index == 0 {
            warm.apply_module_mutations([overlay(&provider, source, 1), overlay(&consumer, consumer_source, 1)])
        } else {
            warm.apply_module_mutations([overlay(&provider, source, index as u64 + 1)])
        }
        .expect("incremental aggregate provider publication");
        let snapshot = &update.snapshot;
        assert!(!snapshot.has_errors(), "revision {index}: {:?}", diagnostic_summary(snapshot));
        let provider_module = snapshot.module_for_display_path(&provider_path).expect("provider identity").clone();
        let consumer_module = snapshot.module_for_display_path(&consumer_path).expect("consumer identity").clone();
        let shape = DeclarationId::new(provider_module, "Shape".into());
        let callable = |owner: &str, selector: &str| {
            CallableId::new(
                DeclarationId::new(consumer_module.clone(), owner.into()),
                Selector::method(selector, [telos_common::selector::SelectorSlot::Positional]).unwrap(),
                DispatchSide::Class,
            )
        };
        let identity = callable("Consumer", "identity");
        let unrelated = callable("Unrelated", "keep");
        let identity_key = QueryKey::CallableSignature(identity.clone());
        let unrelated_key = QueryKey::CallableSignature(unrelated.clone());
        let signature = snapshot.callable_signatures.get(&identity).expect("consumer signature");
        let parameter = signature.parameters[0].declared_type.canonical_type().expect("consumer parameter");
        assert_eq!(signature.declared_return.canonical_type(), Some(parameter));
        if index == 2 {
            assert!(
                matches!(snapshot.store.get(parameter), TypeData::Record(_)),
                "explicit row capture must form a record"
            );
        } else {
            assert!(matches!(snapshot.store.get(parameter), TypeData::Tuple(_)), "labeled capture must form a tuple");
        }
        let shape_fp = warm
            .db()
            .ready_product_fingerprint(&QueryKey::DeclarationShell(shape.clone()))
            .expect("Shape shell fingerprint");
        let identity_fp = warm.db().ready_product_fingerprint(&identity_key).expect("consumer signature fingerprint");
        let unrelated_fp = warm.db().ready_product_fingerprint(&unrelated_key).expect("unrelated signature fingerprint");
        if let Some((first_shape, first_identity, first_unrelated)) = initial_fingerprints {
            assert_eq!(unrelated_fp, first_unrelated, "unrelated signature stays stable");
            if index == 2 {
                assert_ne!(shape_fp, first_shape, "row classifier changes exported shell");
                assert_ne!(identity_fp, first_identity, "row classifier changes importing signature");
            } else {
                assert_eq!(shape_fp, first_shape, "implicit and explicit default classifiers have equal semantic identity");
                assert_eq!(identity_fp, first_identity, "restoring the default restores consumer identity");
            }
            if index >= 2 {
                assert_ne!(Some(identity_fp), previous_consumer);
                assert!(warm.db().revision_recomputed_keys().any(|key| key == &identity_key));
                assert!(
                    !warm.db().revision_recomputed_keys().any(|key| key == &unrelated_key),
                    "unrelated consumer signature must not be recomputed by the aggregate edit"
                );
            }
        } else {
            initial_fingerprints = Some((shape_fp, identity_fp, unrelated_fp));
        }
        previous_consumer = Some(identity_fp);

        let cold = new_session()
            .apply_module_mutations([overlay(&provider, source, 1), overlay(&consumer, consumer_source, 1)])
            .expect("cold aggregate provider publication");
        assert_eq!(diagnostic_summary(snapshot), diagnostic_summary(&cold.snapshot));
        assert_eq!(alias_summary(snapshot, &shape), alias_summary(&cold.snapshot, &shape));
        let cold_signature = cold.snapshot.callable_signatures.get(&identity).expect("cold consumer signature");
        assert_eq!(
            callable_signature_product_fingerprint(signature, &snapshot.store),
            callable_signature_product_fingerprint(cold_signature, &cold.snapshot.store),
            "revision {index} must agree with cold consumer signature",
        );
    }
}
