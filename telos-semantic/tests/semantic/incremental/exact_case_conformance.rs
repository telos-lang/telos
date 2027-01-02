//! Exact-case conformance products track every authority they were derived
//! from: each edit in a long-lived session must publish what a cold analysis
//! of the same source publishes, including after a failed revision.

use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::snapshot::SemanticSnapshot;

use super::support::single_module_input;

fn module_id() -> ModuleId {
    ModuleId::resolved(ResolvedProjectId::from_raw(916), ModulePath::root())
}

/// One revision of the fixture, described by the authorities the consumer
/// depends on.
#[derive(Clone)]
struct Revision {
    step: &'static str,
    trait_body: &'static str,
    cases: &'static str,
    conformance: &'static str,
    bound: &'static str,
    subject: &'static str,
    expected_errors: bool,
}

const BASE: Revision = Revision {
    step: "valid exact-case conformance",
    trait_body: "type Output\n  tag() -> Self::Output",
    cases: "Dot Box(_ n: Int)",
    conformance: "impl Tag for Shape::Dot { type Output = String\n  tag() -> String { \"dot\" } }",
    bound: "T |= Tag",
    subject: "let exact: Shape::Dot = Shape::Dot",
    expected_errors: false,
};

fn revisions() -> Vec<Revision> {
    vec![
        BASE,
        Revision { step: "conformance removed", conformance: "", expected_errors: true, ..BASE },
        Revision { step: "conformance restored", ..BASE },
        Revision {
            step: "conformance moved to another case",
            conformance: "impl Tag for Shape::Box(_) { type Output = String\n  tag() -> String { \"box\" } }",
            expected_errors: true,
            ..BASE
        },
        Revision {
            step: "subject follows the moved conformance",
            conformance: "impl Tag for Shape::Box(_) { type Output = String\n  tag() -> String { \"box\" } }",
            subject: "let exact: Shape::Box(_) = Shape::Box(1)",
            ..BASE
        },
        Revision {
            step: "conformance widened to the whole data type",
            conformance: "impl Tag for Shape { type Output = String\n  tag() -> String { \"any\" } }",
            ..BASE
        },
        Revision {
            step: "associated output changed",
            conformance: "impl Tag for Shape::Dot { type Output = Int\n  tag() -> Int { 1 } }",
            expected_errors: true,
            ..BASE
        },
        Revision {
            step: "associated bound follows the output",
            conformance: "impl Tag for Shape::Dot { type Output = Int\n  tag() -> Int { 1 } }",
            bound: "T |= Tag<Output = Int>",
            ..BASE
        },
        Revision { step: "consumer bound strengthened", bound: "T |= Tag, T |= Other", expected_errors: true, ..BASE },
        Revision { step: "variant payload changed", cases: "Dot Box(_ n: String)", ..BASE },
        Revision { step: "variant removed", cases: "Square Box(_ n: Int)", expected_errors: true, ..BASE },
        Revision {
            step: "overlapping conformance added",
            conformance: "impl Tag for Shape::Dot { type Output = String\n  tag() -> String { \"dot\" } }\nimpl Tag for Shape { type Output = String\n  tag() -> String { \"any\" } }",
            expected_errors: true,
            ..BASE
        },
        Revision { step: "overlap resolved, original revision again", ..BASE },
    ]
}

fn source(revision: &Revision) -> String {
    let bound = if revision.bound == BASE.bound { "T |= Tag<Output = String>" } else { revision.bound };
    format!(
        "trait Tag {{\n  {}\n}}\ntrait Other {{ other() -> Int }}\ndata Shape {{ {} }}\n{}\nclass Consumer {{\n  Self.show<T>(_ value: T) -> Int where {} {{ 1 }}\n  Self.forward<T>(_ value: T) -> Int where {} {{ Consumer.show(value) }}\n  Self.use() -> Int {{\n    {}\n    let many = [Consumer.forward(exact), 1]\n    Consumer.forward(exact)\n  }}\n}}\n",
        revision.trait_body, revision.cases, revision.conformance, bound, bound, revision.subject
    )
}

fn observable(snapshot: &SemanticSnapshot) -> (Vec<String>, Vec<String>) {
    let mut diagnostics = snapshot
        .diagnostics
        .iter()
        .flat_map(|(_, diagnostics)| diagnostics.iter())
        .map(|diagnostic| format!("{:?} {:?} {}", diagnostic.code, diagnostic.primary_range, diagnostic.message))
        .collect::<Vec<_>>();
    diagnostics.sort();
    let conformances = snapshot
        .conformance_witness_plans
        .iter()
        .map(|(head, plan)| format!("{head:?} {:?}", plan.fingerprint))
        .collect();
    (diagnostics, conformances)
}

#[test]
fn exact_case_authority_edits_agree_with_cold_analysis() {
    let mut session = SemanticWorkspaceSession::new();
    for (index, revision) in revisions().iter().enumerate() {
        let source = source(revision);
        let warm = session
            .update(single_module_input(module_id(), &source, index as u64 + 1))
            .unwrap_or_else(|error| panic!("{}: {error:?}", revision.step));
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module_id(), &source, 1))
            .unwrap_or_else(|error| panic!("cold {}: {error:?}", revision.step));
        assert_eq!(
            cold.snapshot.has_errors(),
            revision.expected_errors,
            "{}: {:?}",
            revision.step,
            cold.snapshot.diagnostics
        );
        assert_eq!(observable(&warm.snapshot), observable(&cold.snapshot), "{} diverged from cold analysis", revision.step);
    }
}
