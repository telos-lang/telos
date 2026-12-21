# G4 / W3 — open Tuple owner specialization and portable execution

## Disposition

Partial G4. The previously ignored open receiver regression is recovered.
The semantic and runtime broad-result paths now retain both open lanes.
Source-denied full package artifact capture, admission and execution pass
for the new focused fixture. Precise checked result ABI remains open.

## Root cause and retained implementation

The temporary native activation trace in /tmp/telos-g4-open-trace.log
showed an empty RuntimeTypeEnvironment, not a failed populated binding.
types/specialization.rs: receiver_parts explicitly excluded open Tuple.
The ordinary dispatch then lost exact specialization and result authority.
structural_complete_pack_argument now constructs kinded open positional
and labeled packs directly for a proper open Tuple; closed-only projection
APIs remain unchanged. The actual source receiver is the binding premise.
Semantic regression verifies exact canonical owner binder, both tails,
broad Option<Int | String | Bool | Symbol> and exact at(0) candidate.

typing/environment.rs: TupleFromPacks keeps its existing closed lane path.
The new instantiate_tuple_lane fallback reifies private kinded base lanes
through owner parameter and canonical complete-pack lane projections;
closed overlay lane terms are supported. Retains fixed order and both
remainders, then uses existing finish_tuple_recipe canonicalization.
Ground base metadata is qualified; arbitrary substituted open-lane
templates, concatenation and overlay open kinded packs are not certified.
No physical shape fallback and no return-type inference from payload.

Initial corrected runtime test performed all three lookups successfully,
then failed a non-normative union display-order comparison. Replaced that
assertion with semantic identity against explicitly specialized Option
control cases; expanded to both typed remainders and removed ignore marker.
Temporary trace removed from primitive/tuple.rs.

package_executable.rs: new package fixture under TELOS_DENY_SOURCE_BOOTSTRAP
exposed the previously unqualified package freeze registry fallback.
Backtrace shows freeze_full_package -> project_runtime_intrinsics -> canonical
registry source bootstrap. Reuse the exact verified host receipt scope in
freeze_full_package, admit_package_set_with_target and AdmittedPackageSet
installation. This does not establish arbitrary revisions or worker-thread
propagation; same authenticated Universe scope as previous tranche.
Package test deletes package source before loading and asserts zero
canonical source builds under the deny flag. Hit and miss both match
Option<Int | String | Bool | Symbol>, not Option<Symbol> or Option<Never>.

## Verification

- /tmp/telos-g4-open-owner-semantic.log: 5/5 G4 semantic tests.
- /tmp/telos-g4-open-owner-final-core.log: 4/4 ordinary G4 core tests.
- /tmp/telos-g4-open-owner-source-denied.log: 4/4 artifact-backed source-denied.
- /tmp/telos-g4-open-owner-package2.log: 1/1 full portable package regression
  with source denial; original failure/backtrace recorded in
  /tmp/telos-g4-open-owner-package-backtrace.log.
- Combined retained-state run: /tmp/telos-g4-open-owner-retained-qual.log.
- 10 distinct passing focused tests across semantic/core; ordinary and
  source-denied repetitions not double-counted. No ignored G4 core tests
  in the combined filter. Full suites and performance qualification not run.
- git diff --check passes. Existing staged and dirty edits preserved.

## Remaining G4 work

Next implement the exact/dependent call-site native result descriptor,
including semantic receiver bounds, key producer/checked expression
identity, current canonical arm and revision, payload/result recipes,
portable executable validation and native consumption. V61 candidate
alone is not executable authority. Publish precise return during the
ordinary checker transaction only once the executable path is coherent.
A common canonical union route needs one invariant Option<joined payload>
with aggregate checked receiver authority; do not union separate Options.
Implicit complete-pack inference, contextual Family erasure, general
open kinded template/overlay reification, get(Symbol), raising subscripts,
Range and precise first/last remain unqualified or unimplemented.
No commit, staging, reset or cleanup.
