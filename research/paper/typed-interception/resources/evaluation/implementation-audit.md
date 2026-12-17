# Native typed argument lowering: production correspondence audit

Scope: frozen dirty-source snapshot at 50f88bba8, branch
feat/interception-isolated. The Coq proofs describe an abstract total typed
slot function; executable qualification must prove its premises in the VM.
This audit is source-based, not a certification of the unexecuted helper.

## Findings and actions

| ID | Priority | Source | Finding / disposition |
|---|---|---|---|
| LA-01 | Critical | vm/argument_lowering.rs, vm/send.rs | Traversal originally returned EnteredFrame directly; native send attaches its checked result boundary to the first callback frame, although the result is a complete tuple. Corrected traversal to report EnteredControl for entered callbacks, following the existing Proceed pattern. Requires runtime qualification. |
| LA-02 | High | vm/argument_lowering.rs::lowering_witness | Stable callable identity is checked, FA is compared with retained creation evidence, and the requirement slot is selected by canonical trait/requirement identity. However, semantic-snapshot fallback, owner FA reification, alias/overlay identity map handling and dynamically overriding mapper witnesses remain unqualified. No search by arbitrary selector is permitted. |
| LA-03 | High | vm/argument_lowering.rs::begin_argument_lowering | Every source T comes from the selected source contract, not actual mapped values. All input/result templates are grounded and compared before callbacks. Method-generic T is bound through witness environment; receiver-owner specialization and nested generic obligations for an overriding mapper need explicit qualification. |
| LA-04 | High | vm/argument_lowering.rs::trace_roots, vm/control.rs, vm/gc.rs | Traversal state roots mapper, target, captured arguments, previously lowered values and the selected method. GC roots also include conformance handles. The first newly created lane must survive a forced collection during a later callback. Added native-lowering-gc.telos. No claim of measured GC safety before execution. |
| LA-05 | High | vm/control.rs::step_control_transfer_above | Raises and nonlocal returns pop the traversal without publishing partial products; the mapper's earlier effects are not transactional. Failed second lane and subsequent successful invocation are required by native-typed-lowering.telos. Need separate cross-fiber yield and nonlocal return tests before general qualification. |
| LA-06 | High | vm/proxy.rs, vm/interception.rs | Previously, a structural nonidentity send rebuilt source/exposed arm pairs at activation; nominal source had no pair publication. Added fixed_source_arms beside exposed_arms, and capture uses immutable aligned pairs. Nominal candidate acquires fixed public methods from the declared source class, not the target. Runtime fails closed for missing pairs or collapsed equal mapped domains. |
| LA-07 | Medium | vm/argument_lowering.rs::advance_argument_lowering | Reconstructed product uses exact selector labels and original physical argument order via message_argument_pack. The fixed subset does not prove symbolic rest topology or assigned setter lanes. The source/exposed distinction must be maintained throughout generic and rest expansion. |
| LA-08 | Medium | vm/argument_lowering.rs, vm/interception.rs | Lowering never invokes a target, but arbitrary guest mapper callbacks may have unrelated effects. A successful typed product is not authentication or a proof that the mapper is an inverse. Existing explicit Dynamic bridges remain available only as comparison baselines. |
| LA-09 | High | vm/send.rs, vm/control.rs | SwitchedFiber outcome remains distinct. Native caller boundary attachment on fiber switches and same-floor nested controls needs dedicated runtime testing, not an assumption based on ordinary frame return. |

## Proof-to-code correspondence

`research/paper/probes/formal/TypedInterceptionLowerArguments.v`
independently passes Coq 8.20.1 and assumption audit for all eight
theorems (see evidence/lowering-proof.log).

| Theorem | Production obligation | Status |
|---|---|---|
| lower_slot_shape | One retained source slot shape for each mapped slot | Fixed pairs implemented; integrated test pending |
| lower_slot_type | T from retained source arm | Preflight implemented; dynamic execution pending |
| lower_pack_position | Exactly one result per successfully lowered lane | Control traversal implemented; runtime pending |
| lower_pack_shape | Preserve full slot shape | Fixed selector reconstruction only |
| lower_pack_labels | Preserve exact labels/order | Fixed fixture plus mixed labeled/positional test pending |
| lower_pack_rest | Preserve symbolic rest topology | Not supported by nonidentity fixed slice |
| lower_pack_assigned | Preserve setter-assigned topology | Not established by nominal fixed method slice |
| lower_pack_typed | Every delivered value satisfies source type | Per-lane membership implemented; runtime pending |

The proof assumes lower_value is total and type-correct. It neither proves
that arbitrary guest code terminates nor models exceptions, allocation,
GC, receiver effects, authority revocation, suspension or method publication.
Do not promote production soundness solely from its assumption audit.

## Regression matrix

All new fixtures reside under telos/aegis/fixtures and are registered as
strict expected outcomes in qualify.py. They have NOT been counted as passes
against an updated Universe.

| Fixture | Obligation |
|---|---|
| native-typed-lowering | empty product; typed heterogeneous lanes; failed second lane; recovery |
| native-lowering-overloads | same generic mapper across distinct fixed structural selectors |
| native-lowering-nominal | disjoint nominal overloads, exact mapped union and matched effects |
| native-lowering-gc | fresh first result exists only in traversal state during forced collection in next lane |
| native-lowering-nested | independent inner proxies, outer mapping, exact counts across four workers |
| native-lowering-wrong-mapper | reject mapper without canonical LowerArguments evidence |
| nonidentity-map | singleton nominal source without generic or rest |
| nonidentity-unsupported-generic | guard remains closed for method-generic nominal family |

Further required: override-specific mapper generic environment, stale or
foreign evidence, receiver/source incompatibility, zero-argument map whose
contract is incompatible, nonlocal return, guest fiber switch, setter lane,
rest domains, collapsed/incomparable mapped domains, fresh publication
compatibility, and serialization/fingerprint admission. The compiler's
known restriction on duplicate structural protocol selectors is distinct
from the nominal overload candidate.

## Merge and qualification boundary

This branch contains a dirty snapshot of the concurrent Stable Tuples
tree. Do not merge the whole branch or stage all changes. Export selective
interception changes only after reconciling the source snapshot and live
upstream changes. Use evidence/snapshot.json for the original path hashes.
Native work must be qualified with a fresh, compatible isolated Universe,
never by altering or disabling Stable Tuples validation. No production
artifact or original worktree has been replaced.

## Final verification of this slice

The isolated Cargo check (two jobs, separate target) reached telos-core but
failed at artifact/capture.rs:2036 with E0004, uncovered
MaterializationDescriptor::Range. This is inherited Stable Tuples snapshot
work; it was not edited. No diagnostics were reported in the changed
interception files, but the build did not pass. See
evidence/isolated-cargo-check.log. The five preserved compiler/artifact
qualification cases passed (four positive executions and one expected
selected-result rejection). Those use the prior driver, not the new candidate.
The full native gate remains unexecuted.

## Reconciled kernel qualification

The debug CLI and test executable build after upstream reconciliation. Two new paired-domain kernel tests passed; the extended run passed nine tests and was blocked on one source-dependent rest test by Universe semantic availability. See evidence/native-reconciled/README.md. Native mapper execution remains outstanding.
