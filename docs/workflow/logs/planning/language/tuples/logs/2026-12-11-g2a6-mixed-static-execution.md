# G2a6 — Mixed definition-to-callable execution and qualification recovery

## Disposition

Focused-tested local definition-to-callable execution closure at HEAD c444b3e76 on feat/const-data. This is directional support (static definition -> ordinary callable), not arbitrary bidirectional static execution or full G2a6 closure.

## Implementation

- tests/semantic/integration/static_definition_bodies.rs: registered per-test-thread synthetic project authority with retained source root; local fixture builder and manually linked provider/consumer inputs now share that authority. All ten previously identity-blocked tests now pass without weakening production identity validation.
- tests/semantic/foundations/static_constants.rs: extended definition-backed constant-read test to both demand and bulk phases (8 warm scenarios plus independent cold counterparts). Added mixed definition/callable regression (8 warm scenarios plus independent cold counterparts), verifying precise nested definition and callable dependency sets, constant reads, obsolete edge replacement, reduced Symbol and exact Tuple label.
- static_definition.rs: shared StaticDefinitionExecutionFrontier now includes checked callable sites from reachable checked source bodies, excluding already-authorized static intrinsic rows. No name resolution or fabricated imported executable roots.
- static_callable.rs: extend_execution_roots expands checked definition call sites into ordinary callable roots, including possible assumed witnesses in bulk.
- static_constant_demand.rs: feeds definition-selected call sites into exact local callable acquisition and removes the previous blanket rejection of callable execution inside definitions. Early assumed dispatch remains blocked.
- session.rs: bulk graph discovery and final checked initializer publication include the definition-selected callable roots, their transitive constant reads and local body observations.
- session.rs: serviced static-constant demands distinguish locally current queries from immutable leaves. A repeated demand on a local query invalidated by later convergence can be acquired again; unchanged/current local authority and immutable leaf repetition remain terminal. This resolves the first early warm mixed-producer edit failure. Existing iteration budgets and closed-path rejection remain in force.

## Qualification

- Fixture-recovery suite: 29/29 static-definition bodies passed, 19.18s.
- Extended early/bulk transitive read regression: passed, 27.04s.
- Mixed regression baseline: bulk revision 1 failed UnsupportedExpression. After shared call-site frontier, all bulk revisions and first early revision passed, but early warm revision 2 failed UnavailableSemanticOwner(StaticConstant(key)). Replay trace identified repeated acquisition; after invalidated-local reacquisition correction, the full mixed test passed, 26.35s.
- Final compiled integration binary semantic-4d370bac0a56ce40, RUST_MIN_STACK=16777216, six test threads, combined filter semantic::foundations::static_constants semantic::integration::static_callable_execution semantic::integration::static_definition_bodies: 118 passed, 0 failed, 71.76s (42 constants + 47 callables + 29 definitions). Focused tests are included in these totals. git diff --check passed.
- No full workspace/release/unit/portable source-denied rerun. Existing host stack expansion remains a qualification workaround.

## Remaining gates

- Reverse ordinary callable -> value-domain static definition execution is not established; ordinary callable operational lowering still requires checked application representation for that path.
- Mixed closure is currently definition-to-callable directional and conservative; family activation, early generic/assumed witness acquisition, imported canonical execution and dedicated executable fingerprint authority remain unqualified.
- General deferred header/checked-body prerequisite scheduling and mixed-owner diagnostic publication remain open. Existing fail-closed mixed constant/callable cycle regression passes; no general new mixed cycle claim.
- Temporary early definition composition and preliminary module-binding authority still need broader cross-module and type-refinement tests.
- G2a7 durable checked Tuple construction evidence and subsequent portability/runtime/variadic gates remain open.

No staging, commit, push, reset or cleanup. Existing unrelated changes preserved.
