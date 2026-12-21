---
status: READY
completion: IMPLEMENTED
verification: FOCUSED_TESTED
branch: feat/const-data
retired_plan: dbaf71907:docs/plans/unblock-ecom/telos-patch-1-luna-implementation-plan.md
next_plan: telos-patch-2-luna-implementation-plan.md
---

# Patch 1 handoff

## Current state

Patch 1's semantic certificate path is implemented and focused-tested on
`feat/const-data`. Patch 1 introduced semantic-world schema V48; the later Patch 2 continuation advances the branch source to V51. Imported
callable analyses restore the certificate, including owner-bearing parameter
identity and callable-local expression references. The executable capture
guard remains unchanged and still rejects case-trait invocation.

The two previously open Patch 1 acceptance gaps were closed and focused-tested
in the continuation recorded by the Patch 2 handoff:
`source_free_import_restores_case_trait_dispatch` compares native and portable
evidence keys and slots, and
`complete_v47_callable_records_preserve_alignment_and_absent_case_authority`
covers a complete legacy callable record. These are historical focused
results, not a fresh test run against the V51 continuation. Patch 1 remains
implemented; it does not authorize executable capture or establish Ecom
runtime success.

## Next work

Continue with the supplied Patch 2 plan. Reconcile its assumptions against the
live tree, then bind the V48 semantic authority to the exact executable
prototype, instruction, and operand provenance described there. Keep capture
fail-closed until that proof is complete. Patch 1 does not establish runtime
execution or Ecom success.

## Verification limits

The core negative capture test passed. Focused semantic and artifact checks,
crate checks, changed-hunk formatting, and `git diff --check` passed. The
workspace-wide `cargo fmt --all -- --check` failed on existing formatting
differences outside this patch's scoped hunks; preserve those files and resolve
the formatting baseline in an appropriately scoped task. Workspace tests and
the Ecom runtime suite remain unrun.

No checkpoint record or stable plan ID was present beside the supplied plan.
These records are colocated with it so Patch 2 can inherit the exact state
without adding a competing checkpoint ledger.
