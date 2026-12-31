# W3. Production correspondence

**Goal:** every implementation claim the paper keeps has production evidence at the frozen revision.
**Due:** M2; W3.6 and W3.7 by M4. **Depends on:** W1.1, W1.2.

Method: write the expected manifest first, acquire the trace, then run the offline oracle. Expected manifests already exist in [future-manifests](../../../probes/evidence/future-manifests/README.md) and [future-experiments](../../../probes/evidence/future-experiments/README.md). Do not edit one after seeing its trace.

## Tasks

### W3.1 Re-acquire the November traces
Run the four existing fixtures (`plain`, `stacked`, `final-route`, `checked-reject`) through the ignored test `emit_production_interception_traces`.
*Closes:* TI-P1b, e, f; TI-P6; TI-P10.

### W3.2 Trace checked sites completely
Add a checked call whose result is accepted. Add one checked path that is not a Dynamic receiver, such as a `Message` send or an artifact-loaded call.
*Closes:* TI-P5C. *Manifest:* `checked-boundary.json`.

### W3.3 Trace result-transforming mediation
Add three fixtures: the `Dual` builder, a generic transformed family and a transformed stack. Each trace must show the exposed arm, its source arm and the target arm chosen by `proceed`.
*Closes:* TI-P2 for the identity argument map, and TI-P6T. *Manifests:* `mapped-provenance-collision.json`, `generic-transformed-family.json`, `transformed-stack.json`.

Record `transform-nonidentity-fa.json` as out of scope under [D3](../decisions.md#d3-non-identity-argument-maps). TI-P2d then stays scoped to the identity map.

### W3.4 Close the smaller Site and Arm gaps
| Gap | Fixture |
|---|---|
| Structural `S` with a target that has extra arms (TI-P1d) | `structural-surface-selection.json` |
| Caller pack differs from arm pack (TI-P1e, re-acquire) | `site-arm-pack-separation.json` |
| `G` is never re-inferred (TI-P1c) | a generic call where re-inference would pick a different `G` |
| Rest selectors stay exact (TI-P9) | `rest-exact-selectors.json` |
| `proceed` picks a more specific arm (TI-P3) | `proceed-more-specific.json` |
| Live handler override (TI-P4) | `live-handler-override.json` |

### W3.5 Run the republication experiment
Follow `live-proceed-world.json`. Keep an escaped `Proceed`, publish a compatible world and observe the new arm. Then have an incompatible publication refused, release the continuation, and publish successfully.
*Closes:* TI-P8. If guest code cannot trigger publication, drive it from the test harness and say so.

### W3.6 Show dispatch agreement (G5)
Generate route families and calls from a recorded seed. For each, compare the arm chosen by a direct send, a proxied send, the Python reference model, and a warm inline cache. Include generic and rest routes. Report the number of cases and every disagreement.

### W3.7 Attack the capability boundary (G6)
Try to reach the hidden target or skip the handler through reflection, `perform` and message sends, method and family values, final routes, stacked proxies, downcasts, and `forward(to:)` with the creator's private authority. Each attempt needs a control that shows the same operation works without a proxy.

## Exit

Each task produces a run record under `probes/evidence/runs/` with the revision, command, raw output and digests. W1.5 then updates the ledgers.
