# W1. Evidence rebaseline

**Goal:** the ledgers, audits and supporting documents describe one frozen revision, and nothing in them is stale.
**Due:** M0 for W1.1 and W1.2; M2 for the rest. **Depends on:** nothing.

## Tasks

### W1.1 Freeze an evidence revision
Choose a commit where the Universe builds and the interception tests pass. Create a dedicated worktree from it. Collect all production evidence there, not in a tree that others are editing.

*Done when:* the commit hash, toolchain versions and Universe digest are in a new run record.

### W1.2 Run the focused production tests
```bash
RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception -- --test-threads=2
```
Classify every failure as caused by interception, by the environment or by a stale fixture.

*Done when:* the raw log and the classification are recorded. The current result is unusable ([F8](../baseline.md#f8-the-production-tests-are-blocked-by-unrelated-work)).

### W1.3 Repair the static audits
Rewrite the detectors in `probes/analysis/interception_ratified_surface_audit.py` and `interception_artifact_portability_audit.py` for the current names. Report `LowerArguments` separately from the rest of the transformation surface. Limit the handler-text rule to dispatch by text.

*Done when:* each remaining blocker matches a real gap, and each detector has one passing and one failing control.

### W1.4 Re-audit the production path
Write a successor to [production-correspondence-ratified.md](../../production-correspondence-ratified.md) that covers each obligation in [F2](../baseline.md#f2-the-implementation-has-moved-past-the-paper) with file and line. Settle these two questions:

- Which proven sends still have `caller_contract: None`, and what does the VM use as `Site` for them? (TI-P1a)
- For a nominal `S`, does the VM select in the exposed route set, or select the source arm and then map it? The two agree when the argument map is the identity (Corollary 11), but the paper must describe what runs.

*Done when:* every row says met, partial or missing, with a source reference.

### W1.5 Update the ledgers
Update `typed-interception-subclaim-status.json` first, then the subclaim ledger and the claim ledger. Promote only from W3 records, and run `validate_typed_interception_subclaims.py`.

*Done when:* the validator passes and no blocker text describes removed code.

### W1.6 Archive superseded documents
Move the pre-ratification documents listed in the [paper README](../../README.md) to an `archive/` folder and fix links. Reduce [CHECKPOINT.md](../../CHECKPOINT.md) to current state plus a link to this plan.

*Done when:* the top level holds only current documents and a link check passes.
