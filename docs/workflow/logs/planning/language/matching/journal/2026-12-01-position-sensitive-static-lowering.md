# Position-sensitive static operational lowering

Status: implemented / focused-tested for supported canonical definition
expressions; C1 and TASK-0458 remain open.

## Implementation

- Added ExpressionLane::{Value, Kinded} in artifact/operational.rs.
  The result domain sets only the root and explicit return lanes.
  Conditional branch results, lexical blocks and let bodies inherit their
  consumer's lane; predicates, local initializers, assignment operands,
  membership subjects, binary/unary operands, tuple/sequence elements and
  discarded statements consume ordinary values.
- Type denotations in value lanes emit TypeValue; kinded result lanes emit
  TypeForm. Lexical reads in value lanes use their checked binding identity.
- Existing canonical static application argument categories remain intact.
- Added opt-in TELOS_STATIC_PROGRAM_TRACE diagnostic tracing for failed
  canonical static program publication in session.rs, without turning
  unsupported portable lowering into a silent success.
- Expanded source-denied descriptor fixture with KindViaLocal<T> and
  KindViaDirect<T>, including mutable descriptor assignment, membership
  subjects, open proof-controlled explicit kinded returns, and two
  specializations (Bool and Int). Inspect published operational programs
  for the TypeValue operations and verify output after both source trees
  are removed.

## Evidence

- Static-definition body suite: 15 PASS
  (/tmp/telos-c1-position-sensitive-regressions.log).
- Expanded source-denied integration: PASS
  (/tmp/telos-c1-position-sensitive-integration-4.log).
- Earlier exploratory failures:
  - Implicit kinded conditional result rejected by checker as non-type
    value (/tmp/telos-c1-position-sensitive-integration.log).
  - Provably unreachable tail loses checked expression analysis; canonical
    lowering still attempts to lower the unreachable tail, so the program
    is omitted (/tmp/telos-c1-position-sensitive-trace.log).
  - Combined proof/membership and condition lacks checked static
    intrinsic authorization at the binary operation
    (/tmp/telos-c1-position-sensitive-integration-3.log).
  Passing fixture uses nested proof conditions and explicit returns with
  a reachable alternative path. Do not claim those three gaps resolved.
- git diff --check passes; 17 existing staged entries preserved.

## Remaining

General computed static application arguments and a kinded static
application consumed as a first-class descriptor still need explicit
result-category adaptation. Source-AST-only evaluator fallbacks are not
fully position-sensitive yet. Preserve canonical patterns and proof
authority when adding portable static-definition Match; the canonical
definition program has no independent pattern table yet. The ordinary
callable checker already records skipped unreachable statement ranges;
consider publishing the equivalent checked-static-body reachability
product rather than treating missing expression analysis as proof of
unreachability. Fresh Universe generation and TASK-0457 remain open.
