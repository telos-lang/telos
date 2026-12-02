# Portable static-definition descriptor values

Status: implemented / focused-tested for value-result definitions and named
descriptor-valued static application arguments. C1 and TASK-0458 remain open.

## Implementation

- CanonicalStaticProgram lowering distinguishes value-result denotations
  (TypeValue) from kinded-result denotations (TypeForm), retaining the
  latter operation for existing kinded definitions and kinded arguments.
- Value-result lexical binding reads take precedence over attached type
  denotations, including the parser's neutral bare-name TypeForm bridge.
- Checked value-domain application arguments may consume exact type
  denotations without a lexical binding. Canonical lowering emits TypeValue;
  the source evaluator's EvaluateStaticValueReference work item likewise
  distinguishes actual bindings from checked descriptor denotations.
- Shared evaluate_reified_type_value performs frame and kinded specialization,
  condition normalization, bounded closedness checking and value interning.
  New descriptor-reference evaluation charges guest fuel.
- Existing semantic schema V38 suffices; no new wire tag or ABI change.
- Source-denied regression proves conditional descriptor selection, lexical
  binding, kinded identity, value-domain argument forwarding and generic
  specialization. The consumer artifact's static values retain the precise
  nominal identities; subsequent certification and membership execute.

## Verification

- Initial descriptor result integration: PASS
  (/tmp/telos-c1-static-definition-value-integration.log).
- Expanded descriptor arguments and generic specialization: PASS
  (/tmp/telos-c1-static-definition-value-arguments.log).
- Final portable-static package integration filter: 3 PASS
  (/tmp/telos-c1-static-definition-value-final.log).
- Static-definition body suite: 15 PASS
  (/tmp/telos-c1-static-definition-value-regressions-final.log).
  Three stale fixture assumptions were corrected in the existing test file:
  Option fixture declared const data to retain static capability; zero
  guest fuel replaces zero query steps for execution-budget testing;
  closed Int/String equivalence expects a refuted Bool false, not an
  unresolved symbolic predicate (Static Evaluation section 7).
  No production validation or budget limits were relaxed.
- git diff --check PASS; 17 staged entries preserved.

## Boundaries

This is not general position-sensitive lowering throughout a kinded-result
body: ordinary local descriptor values in such a body still need explicit
value-lane propagation. General computed/nested expression arguments,
static-definition portable Match (pattern-table ownership), additional
native type operations, executable structural reification and TASK-0457
remain outstanding. Generic callable frame specialization still needs
dedicated verification. No fresh full-Universe generation performed.
