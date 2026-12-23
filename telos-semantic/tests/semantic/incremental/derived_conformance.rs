//! Incremental invalidation and cross-module publication for guarded derived conformance rules (Spec 03.11 / LANG005.C6.P4 / CV-53..60).

use std::sync::Arc;
use telos_common::selector::SelectorBase;
use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
use telos_semantic::checker::analysis::CallableAnalysisStatus;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::snapshot::SemanticSnapshot;

fn location(path: &std::path::Path) -> SourceLocation {
    SourceLocation {
        source_id: SourceId(path.to_string_lossy().into()),
        display_path: path.to_path_buf(),
    }
}

#[test]
fn generic_witness_call_bindings_and_proofs_match_cold_after_source_edit() {
    use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_callable_with_context};
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let path = root.path().join("provider.telos");
    let source = location(&path);
    let text = r#"
trait Supplies { value -> Int }
class Input {}
impl Supplies for Input { value -> Int { 9 } }
trait Apply { apply<A>(_ input: A) -> Int where A |= Supplies }
class Worker {}
impl Apply for Worker { apply<B>(_ input: B) -> Int where B |= Supplies { input.value } }
class Caller { Self.run(_ worker: Worker, _ input: Input) -> Int { worker.apply(input) } }
let result = Worker().apply(Input())
"#;
    let mutation = |revision, text: &str| WorkspaceSourceBatchMutation::SetOverlay {
        source: source.clone(),
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let facts = |snapshot: &SemanticSnapshot| {
        let context = StableIdentityContext::new(&snapshot.module_products.universe);
        let mut facts = Vec::new();
        for (_, analysis) in snapshot
            .callable_analyses
            .iter()
            .filter(|(callable, _)| callable.module() == snapshot.module_for_display_path(&path).unwrap())
        {
            for expression in analysis.expressions.values() {
                let Some(specialization) = expression
                    .call_specialization
                    .as_ref()
                    .filter(|specialization| specialization.callable.selector.encode() == "apply(_)")
                else {
                    continue;
                };
                let generics = snapshot.callable_signatures.get(&specialization.callable).unwrap().generics.as_ref().unwrap();
                assert_eq!(specialization.bindings[0].0, generics.parameters[0]);
                let telos_semantic::types::store::StaticArgument::Term(bound_type) = specialization.bindings[0].1 else {
                    panic!("derived conformance subject must remain a proper type term")
                };
                assert_eq!(
                    specialization.conformances[0].callee_conformance.subject,
                    telos_semantic::types::parameter::TypeTerm::Canonical(bound_type)
                );
                let telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { evidence } = &specialization.conformances[0].source else {
                    panic!("exact Input proof")
                };
                let witness = evidence
                    .requirements
                    .values()
                    .filter_map(telos_semantic::trait_dispatch::selected_callable)
                    .map(|callable| to_stable_callable_with_context(&callable, &context))
                    .collect::<Vec<_>>();
                facts.push((to_stable_callable_with_context(&specialization.callable, &context), witness));
            }
        }
        facts.sort();
        facts
    };
    let mut session = SemanticWorkspaceSession::new();
    let initial = session.apply_module_mutations([mutation(1, text)]).unwrap();
    assert!(!initial.snapshot.has_errors(), "{:?}", initial.snapshot.diagnostics);
    assert_eq!(facts(&initial.snapshot).len(), 2);
    let edited = format!("{text}\n// unrelated source edit\n");
    let incremental = session.apply_module_mutations([mutation(2, &edited)]).unwrap();
    let cold = SemanticWorkspaceSession::new().apply_module_mutations([mutation(2, &edited)]).unwrap();
    assert!(!incremental.snapshot.has_errors(), "{:?}", incremental.snapshot.diagnostics);
    assert!(!cold.snapshot.has_errors(), "{:?}", cold.snapshot.diagnostics);
    assert_eq!(facts(&incremental.snapshot).len(), 2);
    assert_eq!(facts(&incremental.snapshot), facts(&cold.snapshot));
}

#[test]
fn adding_exact_trait_header_prerequisite_refreshes_a_negative_conformance_root() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_source = location(&provider_path);
    let consumer_source = location(&consumer_path);
    let provider_without_gate = r#"
trait Gate {}
trait Owner where Self::Item |= Gate { type Item }
class Box<T> {}
class Carrier {}
impl Owner for Carrier { type Item = Box<Int> }
export Gate
export Owner
export Box
export Carrier
"#;
    let consumer = r#"
from .provider import Owner, Carrier
class Caller {
  Self.require<T>(_ value: T) -> Int where T |= Owner { 1 }
  Self.run(_ value: Carrier) -> Int { Caller.require(value) }
}
"#;
    let provider_with_gate = format!("{provider_without_gate}\nimpl Gate for Box<Int> {{}}\n");
    let provider_mutation = |revision, text: &str| WorkspaceSourceBatchMutation::SetOverlay {
        source: provider_source.clone(),
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let consumer_mutation = WorkspaceSourceBatchMutation::SetOverlay {
        source: consumer_source.clone(),
        text: Arc::from(consumer),
        revision: SourceRevision(1),
        recovered_program: None,
    };

    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .apply_module_mutations([provider_mutation(1, provider_without_gate), consumer_mutation.clone()])
        .expect("initial negative proof");
    assert!(initial.snapshot.has_errors(), "the missing Gate proof should reject the call");
    let consumer_module = initial.snapshot.module_for_display_path(&consumer_path).expect("consumer module");
    let consumer_callable = initial
        .snapshot
        .callable_analyses
        .keys()
        .find(|callable| callable.module() == consumer_module && callable.selector.encode() == "run(_)")
        .expect("Caller.run callable");
    let consumer_body = telos_semantic::db::QueryKey::CallableBody(consumer_callable.clone());
    let initial_body_revision = session.db().query_state(&consumer_body).and_then(|state| state.revision());
    assert!(
        initial_body_revision.is_some(),
        "Caller.run body must have been analyzed under the negative prerequisite"
    );

    let incremental = session
        .apply_module_mutations([provider_mutation(2, &provider_with_gate)])
        .expect("incremental prerequisite addition");
    let cold = SemanticWorkspaceSession::new()
        .apply_module_mutations([provider_mutation(2, &provider_with_gate), consumer_mutation])
        .expect("cold reconstruction after prerequisite addition");
    assert!(
        !incremental.snapshot.has_errors(),
        "the new exact Gate proof should discharge Owner's trait contract: {:?}",
        incremental.snapshot.diagnostics
    );
    assert!(
        !cold.snapshot.has_errors(),
        "cold reconstruction should accept the completed exact proof: {:?}",
        cold.snapshot.diagnostics
    );
    assert_eq!(incremental.snapshot.diagnostics, cold.snapshot.diagnostics);
    let updated_body_revision = session.db().query_state(&consumer_body).and_then(|state| state.revision());
    assert!(
        updated_body_revision.is_some(),
        "Caller.run body query must exist after the antecedent is added"
    );
    assert_ne!(
        initial_body_revision, updated_body_revision,
        "adding the cross-module antecedent must recompute Caller.run's formerly rejected body; stats={:?}",
        incremental.stats
    );
    assert!(
        incremental.stats.callable_bodies_recomputed > 0,
        "body recomputation count: {:?}",
        incremental.stats
    );
}

#[test]
fn generic_conformance_stable_callable_is_source_owned_and_matches_cold_reconstruction() {
    use telos_semantic::identity::CallableOwnerId;
    use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_callable_with_context};
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let path = root.path().join("provider.telos");
    let source = location(&path);
    let text = r#"
trait Value { value -> Int }
class Box<T> {}
impl<T> Value for Box<T> { value -> Int { 7 } }
class Consumer {
  Self.integers(_ box: Box<Int>) -> Int { box.value }
  Self.strings(_ box: Box<String>) -> Int { box.value }
}
"#;
    let mutation = |revision, text: &str| WorkspaceSourceBatchMutation::SetOverlay {
        source: source.clone(),
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let witnesses = |snapshot: &SemanticSnapshot| {
        snapshot
            .callable_signatures
            .iter()
            .map(|(callable, _)| callable)
            .filter(|callable| {
                matches!(callable.owner, CallableOwnerId::Conformance(_)) && callable.owner.module() == snapshot.module_for_display_path(&path).unwrap()
            })
            .map(|callable| to_stable_callable_with_context(callable, &StableIdentityContext::new(&snapshot.module_products.universe)))
            .collect::<Vec<_>>()
    };
    let mut session = SemanticWorkspaceSession::new();
    let initial = session.apply_module_mutations([mutation(1, text)]).unwrap();
    assert!(!initial.snapshot.has_errors(), "{:?}", initial.snapshot.diagnostics);
    let before = witnesses(&initial.snapshot);
    assert_eq!(before.len(), 1, "both exact Box applications share one source witness");
    let edited = format!("{text}\n// source-only edit\n");
    let incremental = session.apply_module_mutations([mutation(2, &edited)]).unwrap();
    let cold = SemanticWorkspaceSession::new().apply_module_mutations([mutation(2, &edited)]).unwrap();
    assert!(!incremental.snapshot.has_errors(), "{:?}", incremental.snapshot.diagnostics);
    assert!(!cold.snapshot.has_errors(), "{:?}", cold.snapshot.diagnostics);
    assert_eq!(before, witnesses(&incremental.snapshot));
    assert_eq!(witnesses(&incremental.snapshot), witnesses(&cold.snapshot));
}

fn callable_id(snapshot: &SemanticSnapshot, module: &telos_modules::ModuleId, owner: &str, name: &str, side: DispatchSide) -> CallableId {
    let owner = DeclarationId::new(module.clone(), owner.into());
    snapshot
        .callable_signatures
        .iter()
        .map(|(callable, _)| callable)
        .find(|callable| {
            callable.owner == owner && callable.side == side && matches!(&callable.selector.base, SelectorBase::Named(base) if base.as_str() == name)
        })
        .cloned()
        .unwrap_or_else(|| panic!("missing callable {owner:?}.{name} on {side:?}"))
}

#[test]
fn cross_module_guarded_rule_proves_downstream_goal() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_loc = location(&provider_path);
    let consumer_loc = location(&consumer_path);

    let provider_src = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Stream
export Counter
"#;

    let consumer_src = r#"
from .provider import Stream, Counter
class Consumer {
  Self.consume<S>(_ s: S) -> Int where S |= Stream {
    s.next_item()
  }
  Self.run(_ c: Counter) -> Int {
    Consumer.consume(c)
  }
}
export Consumer
"#;

    let mut session = SemanticWorkspaceSession::new();
    let result = session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider_loc.clone(),
                text: Arc::from(provider_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer_loc.clone(),
                text: Arc::from(consumer_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("initial session");

    assert!(!result.snapshot.has_errors(), "diagnostics: {:?}", result.snapshot.diagnostics);

    let provider_module = result.snapshot.module_for_display_path(&provider_path).expect("provider module").clone();
    let consumer_module = result.snapshot.module_for_display_path(&consumer_path).expect("consumer module").clone();

    let stream_decl = DeclarationId::new(provider_module, "Stream".into());
    let rules = result.snapshot.derived_conformance_rules.rules_for_trait(&stream_decl);
    assert_eq!(rules.len(), 1, "provider derived rule must be published in snapshot");

    let run_fn = callable_id(&result.snapshot, &consumer_module, "Consumer", "run", DispatchSide::Class);
    let run_analysis = result.snapshot.callable_analyses.get(&run_fn).expect("run analysis");
    assert_eq!(run_analysis.status, CallableAnalysisStatus::Complete);
}

#[test]
fn cross_module_guarded_rule_runtime_products_are_publishable() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let provider_loc = location(&provider_path);

    let provider_src = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
export Stepper
export Stream
"#;

    let mut session = SemanticWorkspaceSession::new();
    let result = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .expect("initial session");

    let provider_module = result.snapshot.module_for_display_path(&provider_path).expect("provider module").clone();
    let stream_decl = DeclarationId::new(provider_module.clone(), "Stream".into());
    let rules = result.snapshot.derived_conformance_rules.rules_for_trait(&stream_decl);
    assert_eq!(rules.len(), 1);
    let rule = &rules[0];
    assert_eq!(rule.source_module, provider_module);
    assert_eq!(rule.generic_signature.parameters.len(), 1);
    assert_eq!(rule.associated_type_plan.bindings.len(), 1);
}

#[test]
fn antecedent_conformance_removal_invalidates_derived_consumer() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_loc = location(&provider_path);
    let consumer_loc = location(&consumer_path);

    let provider_src_a = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Stream
export Counter
"#;

    let consumer_src = r#"
from .provider import Stream, Counter
class Consumer {
  Self.consume<S>(_ s: S) -> Int where S |= Stream {
    s.next_item()
  }
  Self.run(_ c: Counter) -> Int {
    Consumer.consume(c)
  }
}
export Consumer
"#;

    let mut session = SemanticWorkspaceSession::new();
    let out_a = session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider_loc.clone(),
                text: Arc::from(provider_src_a),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer_loc.clone(),
                text: Arc::from(consumer_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("session 1");
    assert!(!out_a.snapshot.has_errors(), "initial positive proof: {:?}", out_a.snapshot.diagnostics);
    let provider_module = out_a.snapshot.module_for_display_path(&provider_path).expect("provider module");
    let consumer_module = out_a.snapshot.module_for_display_path(&consumer_path).expect("consumer module");
    let run = out_a
        .snapshot
        .callable_analyses
        .keys()
        .find(|callable| callable.module() == consumer_module && callable.selector.encode() == "run(_)")
        .expect("Consumer.run callable")
        .clone();
    let run_key = telos_semantic::db::QueryKey::CallableBody(run.clone());
    let initial_body = out_a.snapshot.callable_analyses.get(&run).expect("initial Consumer.run").clone();
    let retired_heads = session
        .db()
        .query_keys()
        .filter_map(|key| {
            let telos_semantic::db::QueryKey::ConformanceDispatch(head) = key else {
                return None;
            };
            let contribution = out_a.snapshot.conformance_index.get(head)?;
            (contribution.trait_ref.declaration.module == *provider_module && contribution.trait_ref.declaration.name.as_ref() == "Stepper")
                .then(|| key.clone())
        })
        .collect::<Vec<_>>();
    assert!(!retired_heads.is_empty(), "initial explicit Stepper dispatch must be published");

    // Remove `impl Stepper for Counter`
    let provider_src_b = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
export Stepper
export Stream
export Counter
"#;

    let out_b = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src_b),
            revision: SourceRevision(2),
            recovered_program: None,
        }])
        .expect("session 2");
    assert!(
        out_b.snapshot.has_errors(),
        "consumer should fail when antecedent conformance is removed; diags: {:?}",
        out_b.snapshot.diagnostics
    );
    assert!(session.db().is_current(&run_key), "negative consumer analysis must publish");
    let negative_body = out_b.snapshot.callable_analyses.get(&run).expect("negative Consumer.run");
    assert!(!Arc::ptr_eq(&initial_body, negative_body), "the positive body must not be reused");
    let edges = session.db().index().dependencies_of(&run_key).expect("current body dependencies");
    for retired in &retired_heads {
        assert!(session.db().query_state(retired).is_none(), "removed dispatch must retire: {retired:?}");
        assert!(
            !edges.iter().any(|edge| &edge.dependency == retired),
            "body must not retain a retired positive observation"
        );
    }

    // The same session must recover from the negative result when the exact
    // antecedent is reintroduced, rather than retaining a negative cache row.
    let out_c = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc,
            text: Arc::from(provider_src_a),
            revision: SourceRevision(3),
            recovered_program: None,
        }])
        .expect("session 3: re-add antecedent");
    assert!(
        !out_c.snapshot.has_errors(),
        "readdition must restore positive proof: {:?}",
        out_c.snapshot.diagnostics
    );
    assert!(session.db().is_current(&run_key));
    assert!(!Arc::ptr_eq(
        negative_body,
        out_c.snapshot.callable_analyses.get(&run).expect("restored Consumer.run")
    ));
}

#[test]
fn antecedent_conformance_readd_restores_derived_consumer() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_loc = location(&provider_path);
    let consumer_loc = location(&consumer_path);

    let provider_src_a = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
export Stepper
export Stream
export Counter
"#;

    let consumer_src = r#"
from .provider import Stream, Counter
class Consumer {
  Self.consume<S>(_ s: S) -> Int where S |= Stream {
    s.next_item()
  }
  Self.run(_ c: Counter) -> Int {
    Consumer.consume(c)
  }
}
export Consumer
"#;

    let mut session = SemanticWorkspaceSession::new();
    let out_a = session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider_loc.clone(),
                text: Arc::from(provider_src_a),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer_loc.clone(),
                text: Arc::from(consumer_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("session 1");
    assert!(out_a.snapshot.has_errors());

    // Re-add `impl Stepper for Counter`
    let provider_src_b = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Stream
export Counter
"#;

    let out_b = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src_b),
            revision: SourceRevision(2),
            recovered_program: None,
        }])
        .expect("session 2");
    assert!(
        !out_b.snapshot.has_errors(),
        "re-adding antecedent should restore consumer: {:?}",
        out_b.snapshot.diagnostics
    );
}

#[test]
fn derived_rule_condition_edit_invalidates_consumer() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_loc = location(&provider_path);
    let consumer_loc = location(&consumer_path);

    let provider_src_a = r#"
trait Stepper {
  step() -> Int
}
trait Extra {}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Extra
export Stream
export Counter
"#;

    let consumer_src = r#"
from .provider import Stream, Counter
class Consumer {
  Self.consume<S>(_ s: S) -> Int where S |= Stream {
    s.next_item()
  }
  Self.run(_ c: Counter) -> Int {
    Consumer.consume(c)
  }
}
export Consumer
"#;

    let mut session = SemanticWorkspaceSession::new();
    let out_a = session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider_loc.clone(),
                text: Arc::from(provider_src_a),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer_loc.clone(),
                text: Arc::from(consumer_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("session 1");
    assert!(!out_a.snapshot.has_errors(), "init diagnostics: {:?}", out_a.snapshot.diagnostics);

    // Tighten rule to require Extra
    let provider_src_b = r#"
trait Stepper {
  step() -> Int
}
trait Extra {}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper, I |= Extra {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Extra
export Stream
export Counter
"#;

    let out_b = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src_b),
            revision: SourceRevision(2),
            recovered_program: None,
        }])
        .expect("session 2");
    assert!(
        out_b.snapshot.has_errors(),
        "consumer should fail when rule condition is tightened to require un-satisfied Extra"
    );
}

#[test]
fn derived_rule_constraint_reorder_is_semantic_noop() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let provider_loc = location(&provider_path);

    let provider_src_a = r#"
trait Stepper {
  step() -> Int
}
trait Extra {}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper, I |= Extra {
  type Element = Int
  next_item() -> Int { self.step() }
}
export Stepper
export Extra
export Stream
"#;

    let provider_src_b = r#"
trait Stepper {
  step() -> Int
}
trait Extra {}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Extra, I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
export Stepper
export Extra
export Stream
"#;

    let mut session_a = SemanticWorkspaceSession::new();
    let out_a = session_a
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src_a),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .expect("session A");

    let mut session_b = SemanticWorkspaceSession::new();
    let out_b = session_b
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src_b),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .expect("session B");

    let provider_module = out_a.snapshot.module_for_display_path(&provider_path).expect("provider module").clone();
    let stream_decl = DeclarationId::new(provider_module, "Stream".into());
    let rules_a = out_a.snapshot.derived_conformance_rules.rules_for_trait(&stream_decl);
    let rules_b = out_b.snapshot.derived_conformance_rules.rules_for_trait(&stream_decl);
    let rule_a = &rules_a[0];
    let rule_b = &rules_b[0];

    assert_eq!(
        rule_a.fingerprint, rule_b.fingerprint,
        "derived rule fingerprint must be identical across constraint reorders"
    );
}

#[test]
fn trait_contract_edit_invalidates_derived_evidence() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_loc = location(&provider_path);
    let consumer_loc = location(&consumer_path);

    let provider_src_a = r#"
trait Stepper {
  step() -> Int
}
trait Bound {}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Bound
export Stream
export Counter
"#;

    let consumer_src = r#"
from .provider import Stream, Counter
class Consumer {
  Self.consume<S>(_ s: S) -> Int where S |= Stream {
    s.next_item()
  }
  Self.run(_ c: Counter) -> Int {
    Consumer.consume(c)
  }
}
export Consumer
"#;

    let mut session = SemanticWorkspaceSession::new();
    let out_a = session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider_loc.clone(),
                text: Arc::from(provider_src_a),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer_loc.clone(),
                text: Arc::from(consumer_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("session 1");
    assert!(!out_a.snapshot.has_errors(), "init diagnostics: {:?}", out_a.snapshot.diagnostics);

    // Edit Stream trait contract to require `where Self::Element |= Bound`
    let provider_src_b = r#"
trait Stepper {
  step() -> Int
}
trait Bound {}
trait Stream where Self::Element |= Bound {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Bound
export Stream
export Counter
"#;

    let out_b = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src_b),
            revision: SourceRevision(2),
            recovered_program: None,
        }])
        .expect("session 2");
    assert!(
        out_b.snapshot.has_errors(),
        "editing Stream trait contract to require Bound on Element should invalidate derived conformance when Int does not conform to Bound; diags: {:?}",
        out_b.snapshot.diagnostics
    );
}

#[test]
fn derived_rule_incremental_matches_cold() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_loc = location(&provider_path);
    let consumer_loc = location(&consumer_path);

    let provider_src_1 = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 42 }
}
impl Stepper for Counter {}
export Stepper
export Stream
export Counter
"#;

    let provider_src_2 = r#"
trait Stepper {
  step() -> Int
}
trait Stream {
  type Element
  next_item() -> Int
}
impl<I> Stream for I where I |= Stepper {
  type Element = Int
  next_item() -> Int { self.step() }
}
class Counter {
  step() -> Int { 100 }
}
impl Stepper for Counter {}
export Stepper
export Stream
export Counter
"#;

    let consumer_src = r#"
from .provider import Stream, Counter
class Consumer {
  Self.consume<S>(_ s: S) -> Int where S |= Stream {
    s.next_item()
  }
  Self.run(_ c: Counter) -> Int {
    Consumer.consume(c)
  }
}
export Consumer
"#;

    let mut session = SemanticWorkspaceSession::new();
    let _ = session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider_loc.clone(),
                text: Arc::from(provider_src_1),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer_loc.clone(),
                text: Arc::from(consumer_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("session 1");

    let inc_out = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: provider_loc.clone(),
            text: Arc::from(provider_src_2),
            revision: SourceRevision(2),
            recovered_program: None,
        }])
        .expect("incremental session 2");

    let mut cold_session = SemanticWorkspaceSession::new();
    let cold_out = cold_session
        .apply_module_mutations([
            WorkspaceSourceBatchMutation::SetOverlay {
                source: provider_loc.clone(),
                text: Arc::from(provider_src_2),
                revision: SourceRevision(1),
                recovered_program: None,
            },
            WorkspaceSourceBatchMutation::SetOverlay {
                source: consumer_loc.clone(),
                text: Arc::from(consumer_src),
                revision: SourceRevision(1),
                recovered_program: None,
            },
        ])
        .expect("cold session");

    assert_eq!(inc_out.snapshot.has_errors(), cold_out.snapshot.has_errors());
    let provider_module = inc_out.snapshot.module_for_display_path(&provider_path).expect("provider module").clone();
    let stream_decl = DeclarationId::new(provider_module, "Stream".into());
    let inc_rules = inc_out.snapshot.derived_conformance_rules.rules_for_trait(&stream_decl);
    let cold_rules = cold_out.snapshot.derived_conformance_rules.rules_for_trait(&stream_decl);
    assert_eq!(inc_rules.len(), cold_rules.len());
    assert_eq!(inc_rules[0].fingerprint, cold_rules[0].fingerprint);
}

#[test]
fn consumer_body_edit_reuses_generic_conformance_before_provider_execution() {
    use telos_semantic::db::QueryKind;

    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider_source = location(&provider_path);
    let consumer_source = location(&consumer_path);

    let provider = r#"
trait Gate {}
class Input {}
impl Gate for Input {}
export Gate
export Input
"#;
    let consumer_before = r#"
from .provider import Gate, Input
class Caller {
  Self.require<T>(_ value: T) -> Int where T |= Gate { 1 }
  Self.run(_ value: Input) -> Int { Caller.require(value) }
}
"#;
    let consumer_after = r#"
from .provider import Gate, Input
class Caller {
  Self.require<T>(_ value: T) -> Int where T |= Gate { 1 }
  Self.run(_ value: Input) -> Int { Caller.require(value) + 1 }
}
"#;

    let provider_mutation = WorkspaceSourceBatchMutation::SetOverlay {
        source: provider_source,
        text: Arc::from(provider),
        revision: SourceRevision(1),
        recovered_program: None,
    };
    let consumer_mutation = |revision, text: &str| WorkspaceSourceBatchMutation::SetOverlay {
        source: consumer_source.clone(),
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let execution_count = |session: &SemanticWorkspaceSession| {
        session
            .db()
            .metrics()
            .provider_executions()
            .get(&QueryKind::GenericConformance)
            .copied()
            .unwrap_or(0)
    };

    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .apply_module_mutations([provider_mutation, consumer_mutation(1, consumer_before)])
        .expect("initial exact generic proof");
    assert!(!initial.snapshot.has_errors(), "{:?}", initial.snapshot.diagnostics);
    let before = execution_count(&session);
    assert!(before > 0, "fixture must execute at least one global conformance proof");

    let incremental = session
        .apply_module_mutations([consumer_mutation(2, consumer_after)])
        .expect("consumer body-only edit");
    assert!(!incremental.snapshot.has_errors(), "{:?}", incremental.snapshot.diagnostics);
    let after = execution_count(&session);
    assert_eq!(
        after, before,
        "an unchanged exact conformance root must reuse before entering the proof evaluator"
    );
}

/// The antecedent owner is neither the receiver owner nor the guarded rule
/// owner. An edge to its catalog proves nested contextual reads are observed,
/// rather than merely recording the top-level candidate proposition.
#[test]
fn rejected_dispatch_observes_cross_module_antecedent_owner() {
    use telos_common::selector::Selector;
    use telos_semantic::db::QueryKey;
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let subject = root.path().join("subject.telos");
    let gate = root.path().join("gate.telos");
    let provider = root.path().join("provider.telos");
    let consumer = root.path().join("consumer.telos");
    let unrelated = root.path().join("unrelated.telos");
    let subject_src = "class Subject {}\nexport Subject\n";
    let gate_base = "from .subject import Subject\ntrait Gate {}\nexport Gate\n";
    let gate_present = format!("{gate_base}\nimpl Gate for Subject {{}}\n");
    let provider_src = "from .gate import Gate\ntrait Tagged { tag -> String { \"tagged\" } }\nimpl<T> Tagged for T where T |= Gate {}\nexport Tagged\n";
    let consumer_src = "from .subject import Subject\nfrom .provider import Tagged\nclass Caller { read(_ value: Subject) -> String { value.tag } }\n";
    let unrelated_base = "trait Unrelated {}\nclass Other {}\n";
    let unrelated_edit = format!("{unrelated_base}\nimpl Unrelated for Other {{}}\n");
    let mutation = |path: &std::path::Path, text: &str, rev| WorkspaceSourceBatchMutation::SetOverlay {
        source: location(path),
        text: Arc::from(text),
        revision: SourceRevision(rev),
        recovered_program: None,
    };
    let all = |gate_src: &str, unrelated_src: &str, rev| {
        [
            mutation(&subject, subject_src, rev),
            mutation(&gate, gate_src, rev),
            mutation(&provider, provider_src, rev),
            mutation(&consumer, consumer_src, rev),
            mutation(&unrelated, unrelated_src, rev),
        ]
    };
    let mut session = SemanticWorkspaceSession::new();
    let mut prior = None;
    for (index, (gate_src, unrelated_src)) in [
        (gate_base, unrelated_base),
        (gate_base, unrelated_edit.as_str()),
        (&gate_present, unrelated_edit.as_str()),
        (gate_base, unrelated_edit.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        let revision = index as u64 + 1;
        let update = session
            .apply_module_mutations(all(gate_src, unrelated_src, revision))
            .unwrap_or_else(|e| panic!("step {index}: {e:?}"));
        let cold = SemanticWorkspaceSession::new()
            .apply_module_mutations(all(gate_src, unrelated_src, revision))
            .unwrap();
        let gate_module = update.snapshot.module_for_display_path(&gate).unwrap();
        let consumer_module = update.snapshot.module_for_display_path(&consumer).unwrap();
        let unrelated_module = update.snapshot.module_for_display_path(&unrelated).unwrap();
        let callable = callable_id(&update.snapshot, consumer_module, "Caller", "read", DispatchSide::Instance);
        let body = QueryKey::CallableBody(callable.clone());
        let catalog = QueryKey::ConformanceCandidateCatalog(gate_module.clone());
        let gate_fp = session.db().ready_product_fingerprint(&catalog).unwrap();
        let edges = session.db().index().dependencies_of(&body).unwrap();
        assert!(
            edges.iter().any(|edge| edge.dependency == catalog && edge.observed_fingerprint == gate_fp),
            "nested antecedent owner catalog at step {index}"
        );
        assert!(
            !edges
                .iter()
                .any(|edge| edge.dependency == QueryKey::ConformanceCandidateCatalog(unrelated_module.clone())),
            "unrelated module not observed"
        );
        assert!(!edges.iter().any(|edge| matches!(edge.dependency, QueryKey::GenericConformance(_))));
        let discovery = QueryKey::DerivedDispatchCandidates(Selector::getter("tag").unwrap(), DispatchSide::Instance);
        let fp = session.db().ready_product_fingerprint(&discovery).unwrap();
        let count = |snapshot: &SemanticSnapshot| {
            snapshot
                .callable_analyses
                .get(&callable)
                .unwrap()
                .expressions
                .values()
                .filter(|expr| expr.trait_dispatch.is_some())
                .count()
        };
        assert_eq!(update.snapshot.diagnostics, cold.snapshot.diagnostics, "cold diagnostics at {index}");
        assert_eq!(count(&update.snapshot), count(&cold.snapshot), "cold selection at {index}");
        assert_eq!(count(&update.snapshot), usize::from(index == 2));
        let body_revision = session.db().query_state(&body).and_then(|state| state.revision()).unwrap();
        if let Some((old_fp, old_gate, old_revision)) = prior {
            assert_eq!(fp, old_fp, "rule discovery is unchanged");
            if index == 1 {
                assert_eq!(gate_fp, old_gate);
                assert_eq!(body_revision, old_revision, "unrelated owner must not execute consumer");
            } else {
                assert_ne!(gate_fp, old_gate);
                assert_ne!(body_revision, old_revision);
            }
        }
        prior = Some((fp, gate_fp, body_revision));
    }
}

/// Global generic-call proof publication must observe the same inherited
/// discovery authority as contextual dispatch, including an empty bucket.
#[test]
fn global_conformance_observes_third_module_inheritance_and_surface_changes() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::generic_evidence::{GenericConformanceKey, GenericConformanceProof};
    use telos_semantic::impls::{ConformanceDiscoveryKey, ConformanceTarget};
    use telos_semantic::traits::TraitRef;
    use telos_semantic::types::parameter::TypeTerm;

    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let subject = root.path().join("subject.telos");
    let parent = root.path().join("parent.telos");
    let child = root.path().join("child.telos");
    let consumer = root.path().join("consumer.telos");
    let subject_src = "class Subject {}
export Subject
";
    let parent_src = "trait Parent {}
export Parent
";
    let child_empty = "from .parent import Parent
from .subject import Subject
trait Child |= Parent {}
export Child
";
    let child_present = format!(
        "{child_empty}
impl Child for Subject {{}}
"
    );
    let child_unrelated = child_present.replace("Child |= Parent {}", "Child           {}");
    let consumer_src = r#"
from .subject import Subject
from .parent import Parent
class Caller {
    Self.require<T>(_ value: T) -> Int where T |= Parent { 1 }
    Self.run(_ value: Subject) -> Int { Caller.require(value) }
}
"#;
    let mutation = |path: &std::path::Path, text: &str, revision| WorkspaceSourceBatchMutation::SetOverlay {
        source: location(path),
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let all = |child_src: &str, rev| {
        [
            mutation(&subject, subject_src, rev),
            mutation(&parent, parent_src, rev),
            mutation(&child, child_src, rev),
            mutation(&consumer, consumer_src, rev),
        ]
    };
    let mut session = SemanticWorkspaceSession::new();
    let mut prior = None;
    for (step, child_src) in [
        child_empty,
        child_present.as_str(),
        child_unrelated.as_str(),
        child_present.as_str(),
        child_empty,
    ]
    .into_iter()
    .enumerate()
    {
        let rev = step as u64 + 1;
        let update = session
            .apply_module_mutations(all(child_src, rev))
            .unwrap_or_else(|e| panic!("step {step}: {e:?}"));
        let snapshot = &update.snapshot;
        let subject_decl = DeclarationId::new(snapshot.module_for_display_path(&subject).unwrap().clone(), "Subject".into());
        let parent_decl = DeclarationId::new(snapshot.module_for_display_path(&parent).unwrap().clone(), "Parent".into());
        let child_decl = DeclarationId::new(snapshot.module_for_display_path(&child).unwrap().clone(), "Child".into());
        let target = snapshot.declarations.form(&subject_decl).expect("subject type");
        let key = QueryKey::GenericConformance(GenericConformanceKey::new(
            TypeTerm::Canonical(target),
            TraitRef::new(parent_decl.clone(), vec![]),
        ));
        let product = session
            .db()
            .product(&key)
            .and_then(|product| product.as_generic_conformance())
            .unwrap_or_else(|| panic!("global proof product at step {step}: {:?}", session.db().query_state(&key)));
        let proven = matches!(step, 1 | 3);
        if proven {
            assert!(product.proof.is_proven(), "step {step}: {:?}", product.proof);
        } else {
            assert_eq!(product.proof, GenericConformanceProof::Missing, "step {step}");
        }
        assert!(session.db().is_current(&key), "current root at {step}");
        let targets = Some(vec![ConformanceTarget::Declaration(subject_decl)]);
        let exact = QueryKey::ConformanceDiscovery(ConformanceDiscoveryKey::Exact {
            trait_key: (parent_decl, 0),
            targets: targets.clone(),
        });
        let wide = QueryKey::ConformanceDiscovery(ConformanceDiscoveryKey::Target { targets });
        let exact_fp = session.db().ready_product_fingerprint(&exact).expect("exact discovery root");
        let wide_fp = session.db().ready_product_fingerprint(&wide).expect("wide discovery root");
        let edges = session.db().index().dependencies_of(&key).unwrap();
        for (root, fp) in [(&exact, exact_fp), (&wide, wide_fp)] {
            assert!(
                edges.iter().any(|edge| &edge.dependency == root && edge.observed_fingerprint == fp),
                "root must consume {root:?} at {step}"
            );
        }
        if (1..=3).contains(&step) {
            assert!(
                edges.iter().any(|edge| edge.dependency == QueryKey::TraitSurface(child_decl.clone())),
                "inspected child surface at {step}"
            );
        }
        let proof_rev = session.db().query_state(&key).and_then(|state| state.revision()).unwrap();
        if let Some((previous_exact, previous_wide, previous_rev)) = prior {
            assert_eq!(exact_fp, previous_exact, "direct parent bucket did not change");
            if matches!(step, 1 | 4) {
                assert_ne!(wide_fp, previous_wide, "membership changed");
            } else {
                assert_eq!(wide_fp, previous_wide, "only implication changed");
            }
            assert_ne!(proof_rev, previous_rev, "global proof recomputed at {step}");
        }
        assert_eq!(snapshot.has_errors(), !proven, "call diagnostics at {step}: {:?}", snapshot.diagnostics);
        prior = Some((exact_fp, wide_fp, proof_rev));
    }
}

/// An implied parent can emerge in a third module that owns a subtrait.
/// Neither the requested parent trait owner nor receiver owner changes.
#[test]
fn rejected_guard_observes_target_wide_subtrait_emergence() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::DeclarationId;
    use telos_semantic::impls::{ConformanceDiscoveryKey, ConformanceTarget};
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let subject = root.path().join("subject.telos");
    let gate = root.path().join("gate.telos");
    let child = root.path().join("child.telos");
    let provider = root.path().join("provider.telos");
    let consumer = root.path().join("consumer.telos");
    let subject_src = "class Subject {}\nexport Subject\n";
    let gate_src = "trait Gate {}\nexport Gate\n";
    let child_base = "from .gate import Gate\nfrom .subject import Subject\ntrait Child |= Gate {}\nexport Child\n";
    let child_present = format!("{child_base}\nimpl Child for Subject {{}}\n");
    let provider_src = "from .gate import Gate\ntrait Tagged { tag -> String { \"tagged\" } }\nimpl<T> Tagged for T where T |= Gate {}\nexport Tagged\n";
    let consumer_src = "from .subject import Subject\nfrom .provider import Tagged\nclass Caller { read(_ value: Subject) -> String { value.tag } }\n";
    let mutation = |path: &std::path::Path, text: &str, rev| WorkspaceSourceBatchMutation::SetOverlay {
        source: location(path),
        text: Arc::from(text),
        revision: SourceRevision(rev),
        recovered_program: None,
    };
    let all = |child_src: &str, rev| {
        [
            mutation(&subject, subject_src, rev),
            mutation(&gate, gate_src, rev),
            mutation(&child, child_src, rev),
            mutation(&provider, provider_src, rev),
            mutation(&consumer, consumer_src, rev),
        ]
    };
    let mut session = SemanticWorkspaceSession::new();
    let mut prior = None;
    for (index, child_src) in [child_base, child_present.as_str(), child_base].into_iter().enumerate() {
        let revision = index as u64 + 1;
        let update = session
            .apply_module_mutations(all(child_src, revision))
            .unwrap_or_else(|e| panic!("step {index}: {e:?}"));
        let cold = SemanticWorkspaceSession::new().apply_module_mutations(all(child_src, revision)).unwrap();
        let gate_module = update.snapshot.module_for_display_path(&gate).unwrap();
        let subject_module = update.snapshot.module_for_display_path(&subject).unwrap();
        let consumer_module = update.snapshot.module_for_display_path(&consumer).unwrap();
        let callable = callable_id(&update.snapshot, consumer_module, "Caller", "read", DispatchSide::Instance);
        let body = QueryKey::CallableBody(callable.clone());
        let targets = Some(vec![ConformanceTarget::Declaration(DeclarationId::new(
            subject_module.clone(),
            "Subject".into(),
        ))]);
        let exact = QueryKey::ConformanceDiscovery(ConformanceDiscoveryKey::Exact {
            trait_key: (DeclarationId::new(gate_module.clone(), "Gate".into()), 0),
            targets: targets.clone(),
        });
        let wide = QueryKey::ConformanceDiscovery(ConformanceDiscoveryKey::Target { targets });
        let exact_fp = session.db().ready_product_fingerprint(&exact).expect("exact discovery");
        let wide_fp = session.db().ready_product_fingerprint(&wide).expect("target-wide discovery");
        let edges = session.db().index().dependencies_of(&body).unwrap();
        assert!(edges.iter().any(|edge| edge.dependency == exact && edge.observed_fingerprint == exact_fp));
        assert!(edges.iter().any(|edge| edge.dependency == wide && edge.observed_fingerprint == wide_fp));
        let gate_fp = session
            .db()
            .ready_product_fingerprint(&QueryKey::ConformanceCandidateCatalog(gate_module.clone()))
            .unwrap();
        let subject_fp = session
            .db()
            .ready_product_fingerprint(&QueryKey::ConformanceCandidateCatalog(subject_module.clone()))
            .unwrap();
        let selected = |snapshot: &SemanticSnapshot| {
            snapshot
                .callable_analyses
                .get(&callable)
                .unwrap()
                .expressions
                .values()
                .filter(|expr| expr.trait_dispatch.is_some())
                .count()
        };
        assert_eq!(update.snapshot.diagnostics, cold.snapshot.diagnostics, "cold diagnostics at {index}");
        assert_eq!(selected(&update.snapshot), selected(&cold.snapshot), "cold dispatch at {index}");
        assert_eq!(selected(&update.snapshot), usize::from(index == 1), "implied parent at {index}");
        let body_revision = session.db().query_state(&body).and_then(|state| state.revision()).unwrap();
        if let Some((old_exact, old_wide, old_gate, old_subject, old_revision)) = prior {
            assert_eq!(exact_fp, old_exact, "no exact Gate candidate introduced");
            assert_ne!(wide_fp, old_wide, "target-wide discovery must change");
            assert_eq!(gate_fp, old_gate);
            assert_eq!(subject_fp, old_subject);
            assert_ne!(body_revision, old_revision);
        }
        prior = Some((exact_fp, wide_fp, gate_fp, subject_fp, body_revision));
    }
}

#[test]
fn rejected_guard_observes_existing_subtrait_contract_change() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::DeclarationId;
    use telos_semantic::impls::{ConformanceDiscoveryKey, ConformanceTarget};
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let subject = root.path().join("subject.telos");
    let gate = root.path().join("gate.telos");
    let child = root.path().join("child.telos");
    let provider = root.path().join("provider.telos");
    let consumer = root.path().join("consumer.telos");
    let subject_src = "class Subject {}\nexport Subject\n";
    let gate_src = "trait Gate {}\nexport Gate\n";
    let child_base = "from .gate import Gate\nfrom .subject import Subject\ntrait Child         {}\nexport Child\nimpl Child for Subject {}\n";
    let child_present = child_base.replace("Child         {}", "Child |= Gate {}");
    let provider_src = "from .gate import Gate\ntrait Tagged { tag -> String { \"tagged\" } }\nimpl<T> Tagged for T where T |= Gate {}\nexport Tagged\n";
    let consumer_src = "from .subject import Subject\nfrom .provider import Tagged\nclass Caller { read(_ value: Subject) -> String { value.tag } }\n";
    let mutation = |path: &std::path::Path, text: &str, rev| WorkspaceSourceBatchMutation::SetOverlay {
        source: location(path),
        text: Arc::from(text),
        revision: SourceRevision(rev),
        recovered_program: None,
    };
    let all = |child_src: &str, rev| {
        [
            mutation(&subject, subject_src, rev),
            mutation(&gate, gate_src, rev),
            mutation(&child, child_src, rev),
            mutation(&provider, provider_src, rev),
            mutation(&consumer, consumer_src, rev),
        ]
    };
    let mut session = SemanticWorkspaceSession::new();
    let mut prior = None;
    for (index, child_src) in [child_base, child_present.as_str(), child_base].into_iter().enumerate() {
        let revision = index as u64 + 1;
        let update = session
            .apply_module_mutations(all(child_src, revision))
            .unwrap_or_else(|e| panic!("step {index}: {e:?}"));
        let cold = SemanticWorkspaceSession::new().apply_module_mutations(all(child_src, revision)).unwrap();
        let gate_module = update.snapshot.module_for_display_path(&gate).unwrap();
        let subject_module = update.snapshot.module_for_display_path(&subject).unwrap();
        let consumer_module = update.snapshot.module_for_display_path(&consumer).unwrap();
        let callable = callable_id(&update.snapshot, consumer_module, "Caller", "read", DispatchSide::Instance);
        let body = QueryKey::CallableBody(callable.clone());
        let targets = Some(vec![ConformanceTarget::Declaration(DeclarationId::new(
            subject_module.clone(),
            "Subject".into(),
        ))]);
        let exact = QueryKey::ConformanceDiscovery(ConformanceDiscoveryKey::Exact {
            trait_key: (DeclarationId::new(gate_module.clone(), "Gate".into()), 0),
            targets: targets.clone(),
        });
        let wide = QueryKey::ConformanceDiscovery(ConformanceDiscoveryKey::Target { targets });
        let exact_fp = session.db().ready_product_fingerprint(&exact).expect("exact discovery");
        let wide_fp = session.db().ready_product_fingerprint(&wide).expect("target-wide discovery");
        let child_module = update.snapshot.module_for_display_path(&child).unwrap();
        let child_surface = QueryKey::TraitSurface(DeclarationId::new(child_module.clone(), "Child".into()));
        let edges = session.db().index().dependencies_of(&body).unwrap();
        assert!(
            edges.iter().any(|edge| edge.dependency == child_surface),
            "must observe rejected child contract at {index}"
        );
        assert!(edges.iter().any(|edge| edge.dependency == exact && edge.observed_fingerprint == exact_fp));
        assert!(edges.iter().any(|edge| edge.dependency == wide && edge.observed_fingerprint == wide_fp));
        let gate_fp = session
            .db()
            .ready_product_fingerprint(&QueryKey::ConformanceCandidateCatalog(gate_module.clone()))
            .unwrap();
        let subject_fp = session
            .db()
            .ready_product_fingerprint(&QueryKey::ConformanceCandidateCatalog(subject_module.clone()))
            .unwrap();
        let selected = |snapshot: &SemanticSnapshot| {
            snapshot
                .callable_analyses
                .get(&callable)
                .unwrap()
                .expressions
                .values()
                .filter(|expr| expr.trait_dispatch.is_some())
                .count()
        };
        assert_eq!(update.snapshot.diagnostics, cold.snapshot.diagnostics, "cold diagnostics at {index}");
        assert_eq!(selected(&update.snapshot), selected(&cold.snapshot), "cold dispatch at {index}");
        assert_eq!(selected(&update.snapshot), usize::from(index == 1), "implied parent at {index}");
        let body_revision = session.db().query_state(&body).and_then(|state| state.revision()).unwrap();
        if let Some((old_exact, old_wide, old_gate, old_subject, old_revision)) = prior {
            assert_eq!(exact_fp, old_exact, "no exact Gate candidate introduced");
            assert_eq!(wide_fp, old_wide, "candidate membership remains unchanged");
            assert_eq!(gate_fp, old_gate);
            assert_eq!(subject_fp, old_subject);
            assert_ne!(body_revision, old_revision);
        }
        prior = Some((exact_fp, wide_fp, gate_fp, subject_fp, body_revision));
    }
}

/// An existing exact antecedent can become usable without adding a head.
#[test]
fn rejected_guard_observes_existing_witness_plan_change() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::impls::{ConformanceCompleteness, ConformanceDiscoveryKey, ConformanceTarget};
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let subject = root.path().join("subject.telos");
    let gate = root.path().join("gate.telos");
    let provider = root.path().join("provider.telos");
    let consumer = root.path().join("consumer.telos");
    let subject_base = "class Subject {}\nexport Subject\n";
    let subject_present = "class Subject { value -> Int { 1 } }\nexport Subject\n";
    let gate_src = "from .subject import Subject\ntrait Gate { value -> Int }\nexport Gate\nimpl Gate for Subject {}\n";
    let provider_src = "from .gate import Gate\ntrait Tagged { tag -> String { \"tagged\" } }\nimpl<T> Tagged for T where T |= Gate {}\nexport Tagged\n";
    let consumer_src = "from .subject import Subject\nfrom .provider import Tagged\nclass Caller { read(_ value: Subject) -> String { value.tag } }\n";
    let mutation = |path: &std::path::Path, text: &str, rev| WorkspaceSourceBatchMutation::SetOverlay {
        source: location(path),
        text: Arc::from(text),
        revision: SourceRevision(rev),
        recovered_program: None,
    };
    let all = |subject_src: &str, rev| {
        [
            mutation(&subject, subject_src, rev),
            mutation(&gate, gate_src, rev),
            mutation(&provider, provider_src, rev),
            mutation(&consumer, consumer_src, rev),
        ]
    };
    let mut session = SemanticWorkspaceSession::new();
    let mut prior = None;
    for (index, subject_src) in [subject_base, subject_present, subject_base].into_iter().enumerate() {
        let revision = index as u64 + 1;
        let update = session
            .apply_module_mutations(all(subject_src, revision))
            .unwrap_or_else(|e| panic!("step {index}: {e:?}"));
        let cold = SemanticWorkspaceSession::new().apply_module_mutations(all(subject_src, revision)).unwrap();
        let gate_module = update.snapshot.module_for_display_path(&gate).unwrap();
        let subject_module = update.snapshot.module_for_display_path(&subject).unwrap();
        let impl_module = gate_module;
        let consumer_module = update.snapshot.module_for_display_path(&consumer).unwrap();
        let callable = callable_id(&update.snapshot, consumer_module, "Caller", "read", DispatchSide::Instance);
        let body = QueryKey::CallableBody(callable.clone());
        let (head, plan) = update
            .snapshot
            .conformance_witness_plans
            .iter()
            .find(|(_, plan)| plan.source_module == *impl_module)
            .unwrap_or_else(|| panic!("existing witness plan at {index}: {:?}", update.snapshot.diagnostics));
        let dispatch = QueryKey::ConformanceDispatch(head.clone());
        let incomplete = matches!(plan.completeness, ConformanceCompleteness::Incomplete { .. });
        assert_eq!(incomplete, index != 1, "plan completeness at {index}");
        let targets = Some(vec![ConformanceTarget::Declaration(DeclarationId::new(
            subject_module.clone(),
            "Subject".into(),
        ))]);
        let exact = QueryKey::ConformanceDiscovery(ConformanceDiscoveryKey::Exact {
            trait_key: (DeclarationId::new(gate_module.clone(), "Gate".into()), 0),
            targets,
        });
        let exact_fp = session.db().ready_product_fingerprint(&exact).expect("exact discovery");
        let gate_fp = session
            .db()
            .ready_product_fingerprint(&QueryKey::ConformanceCandidateCatalog(gate_module.clone()))
            .unwrap();
        let subject_fp = session
            .db()
            .ready_product_fingerprint(&QueryKey::ConformanceCandidateCatalog(subject_module.clone()))
            .unwrap();
        let selected = |snapshot: &SemanticSnapshot| {
            snapshot
                .callable_analyses
                .get(&callable)
                .unwrap()
                .expressions
                .values()
                .filter(|expr| expr.trait_dispatch.is_some())
                .count()
        };
        let edges = session.db().index().dependencies_of(&body).unwrap();
        let observed = edges
            .iter()
            .any(|edge| edge.dependency == dispatch && edge.observed_fingerprint == plan.fingerprint);
        assert!(observed, "consulted plan must be observed at {index}");
        assert_eq!(
            session.db().ready_product_fingerprint(&dispatch),
            Some(plan.fingerprint),
            "plan authority at {index}"
        );
        eprintln!(
            "step {index}: incomplete={incomplete} selected={} cold={} observed_plan={observed} plan_fp={:?}",
            selected(&update.snapshot),
            selected(&cold.snapshot),
            plan.fingerprint
        );
        assert_eq!(update.snapshot.diagnostics, cold.snapshot.diagnostics, "cold diagnostics at {index}");
        assert_eq!(selected(&update.snapshot), selected(&cold.snapshot), "cold selection at {index}");
        assert_eq!(selected(&update.snapshot), usize::from(index == 1), "selected guarded dispatch at {index}");
        let body_revision = session.db().query_state(&body).and_then(|state| state.revision()).unwrap();
        if let Some((old_head, old_exact, old_gate, old_subject, old_plan, old_revision)) = prior {
            assert_eq!(*head, old_head, "stable exact head");
            assert_eq!(exact_fp, old_exact, "stable exact discovery");
            assert_eq!(gate_fp, old_gate, "stable trait catalog");
            assert_eq!(subject_fp, old_subject, "stable receiver catalog");
            assert_ne!(plan.fingerprint, old_plan, "changed witness plan");
            assert_ne!(body_revision, old_revision, "consumer invalidation");
        }
        prior = Some((head.clone(), exact_fp, gate_fp, subject_fp, plan.fingerprint, body_revision));
    }
}

#[test]
fn header_item_equality_edit_refreshes_explicit_cursor_result() {
    use telos_semantic::checker::analysis::SemanticDependency;
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider = r#"
trait Stepper {
    type Item
    next -> Option<Self::Item>
}
trait Stream where Self::Cursor |= Stepper, <Self::Cursor as Stepper>::Item == Self::Item {
    type Item
    type Cursor
}
export Stepper
export Stream
"#;
    let changed = provider.replace(", <Self::Cursor as Stepper>::Item == Self::Item", "");
    let consumer = r#"
from .provider import Stepper, Stream
class Sink<T> {
    Self.read<S>(_ cursor: <S as Stream>::Cursor) -> Dynamic
        where S |= Stream, <S as Stream>::Cursor |= Stepper, <S as Stream>::Item == T
    {
        cursor.next
    }
}
"#;
    let mutation = |path: &std::path::Path, revision, text: &str| WorkspaceSourceBatchMutation::SetOverlay {
        source: location(path),
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let inspect = |snapshot: &SemanticSnapshot| {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let consumer_module = snapshot.module_for_display_path(&consumer_path).unwrap();
        let provider_module = snapshot.module_for_display_path(&provider_path).unwrap();
        let body = snapshot
            .callable_analyses
            .iter()
            .find(|(id, _)| id.module() == consumer_module && id.selector.encode() == "read(_)")
            .unwrap()
            .1;
        let result = body
            .expressions
            .values()
            .find(|expression| {
                expression.trait_dispatch.as_ref().is_some_and(|site| {
                    matches!(site,
                        telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(selection) if selection.requirement.selector.encode() == "next"
                    )
                })
            })
            .expect("checked explicit cursor dispatch");
        let ty = result.knowledge.ty().expect("typed result");
        let rendered = snapshot.store.format_type(ty);
        let observed = body
            .semantic_dependencies
            .contains(&SemanticDependency::TraitSurface(DeclarationId::new(provider_module.clone(), "Stream".into())));
        (rendered, observed)
    };
    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .apply_module_mutations([mutation(&provider_path, 1, provider), mutation(&consumer_path, 1, consumer)])
        .unwrap();
    assert_eq!(inspect(&initial.snapshot), ("Option<T>".into(), true));
    let edited = session.apply_module_mutations([mutation(&provider_path, 2, &changed)]).unwrap();
    let cold = SemanticWorkspaceSession::new()
        .apply_module_mutations([mutation(&provider_path, 2, &changed), mutation(&consumer_path, 1, consumer)])
        .unwrap();
    let after = inspect(&edited.snapshot);
    assert_ne!(after.0, "Option<T>", "removed header equality must not preserve refined result");
    assert_eq!(after, inspect(&cold.snapshot));
}
