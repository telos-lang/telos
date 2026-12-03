---
status: READY
completion: IMPLEMENTED
verification: BASELINE_BLOCKED
branch: feat/const-data
plan: telos-patch-1-luna-implementation-plan.md
next_plan: telos-patch-2-luna-implementation-plan.md
---

# Patch 1 handoff

## Current state

Patch 1's semantic certificate path is implemented and focused-tested on
`feat/const-data`. The current semantic-world schema is V48. Imported
callable analyses restore the certificate, including owner-bearing parameter
identity and callable-local expression references. The executable capture
guard remains unchanged and still rejects case-trait invocation.

Patch 1 acceptance remains open. The current slot test does not compare every
portable `(key, slot)` pair with `GenericEvidenceLayout::build`, and the V47
test covers only the schema-gated row wrapper, not a complete legacy callable
record. Do not use Patch 1 as fully accepted until both evidence gaps close.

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
