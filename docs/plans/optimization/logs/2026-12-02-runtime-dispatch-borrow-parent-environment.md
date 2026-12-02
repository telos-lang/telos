# Runtime dispatch — borrow the caller's type environment

Date: 2026-12-02
Subplan/task: [OPT-T20.3](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED
Source: `feat/const-data`, HEAD `d7cde8d1c`, dirty checkout; [source and binary hashes](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/provenance.txt).

## Problem and baseline

Call-entry binding materialization cloned the complete caller environment before evaluating each recipe. This copied the binding slice even for caller-dependent recipes that are not eligible for the closed-recipe cache. The baseline is the prior code path; no timing or allocation sample was taken.

## Implemented change

`VM::materialize_type_bindings_against` borrows the parent environment directly while the separate typing context is mutated. The borrow ends before the result is interned. Parent validation, caller bindings, dynamic `Self` and the existing instantiation mode are unchanged.

## Verification

The instrumented [call-entry regression](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/call-entry-final.log) passed 1/1 on the updated source. It includes template recipes against parents with different `Self` values and checks missing parents. The before/after control flow establishes one fewer parent payload clone for each nonempty materialization miss; no independent allocation counter or matched elapsed-time comparison was captured.

## Remaining risks and follow-up

Caller-relative recipes still execute on every request and remain outside the closed-recipe cache. Broader captured-world, cross-pool and source-denied paths remain to be tested. This change does not establish a bound on environment storage or qualify the complete optimization plan.
