# P02 — Certificate validation and atomic state transitions

**Status:** procedure and tests authored; not run.

## Claim under probe

For the metadata-only finite state machine, code is installed only after its dependencies hold in the current world. A candidate world is published only after global route coherence and the union of all retained code dependencies have been checked. Rejection preserves the exact prior immutable state.

## Why it matters

Checking only old code misses obligations introduced by code loaded since the last publication. Checking only call result bounds misses exact direct-binding or body assumptions. A non-atomic update could expose a candidate world after validation failure or drop the registry entry that made the validation necessary.

## Hypotheses

- **H1:** code registration checks all new certificates before installing the image and its dependencies together.
- **H2:** publication checks dependencies from both old and newly registered code.
- **H3:** rejected publication returns the original state object unchanged.
- **H4:** a `CallCert` can permit a body change that remains within its contract, while `BindingCert` rejects a changed exact body digest.
- **H5:** duplicate code identity registration is rejected without changing epoch, current world, or the installed registry.
- **H6:** every rejected registration or publication preserves the exact prior state object; an accepted publication advances the epoch while preserving the retained code registry.

## Prerequisites and procedure

From `research/paper/probes`, run the focused transaction controls:

```sh
python3 -m unittest model.test_transactions
python3 -m unittest model.test_certificates
```

The transaction cases attempt an incompatible specialization after loading a caller, attempt to insert a selector whose absence was recorded by subsequently loaded code, mutate a body protected by an exact `BindingCert`, attempt duplicate code registration, and try to load code with an uncovered call. The certificate cases compare a retained call-only contract with an exact binding/body dependency.

## Positive and negative controls

Positive controls: register code whose `CallCert` holds; publish the unchanged current world and observe exactly one epoch advance while retaining the same current-world object and code registry; change a live-indirect body while keeping coverage, unique selection, and result bound. Negative controls: widen a specialized result to `Socket`; load an uncovered selector; insert a previously absent selector while its `SelectorAbsentCert` is active; change the body digest under an active `BindingCert`; and register a duplicate code identity. Every negative transition checks its reason code and exact prior-state identity, with unchanged epoch/current world/registry.

## Oracle and interpretation

`check_call` enumerates the exact finite domain; `check_dependency` separately handles exact binding and absence identities; `check_dependencies` evaluates the retained dependency collection; `register_code` and `publish` create new immutable states only on success. This provides a small executable definition of the intended metadata contract. It is not independent of the model's type relation and must not be described as an external implementation oracle. P01's distinct selector definition addresses the narrower route-selection circularity risk.

## Pass, fail, and unavailable

- **Pass:** each positive transition is accepted, each negative one is rejected for the expected reason, rejected transitions preserve the exact old state, duplicate registration cannot replace an installed image, exact-body dependencies block mutation, and accepted publication advances the epoch without dropping retained code.
- **Fail:** an image installs before its obligations are checked, a new code dependency is absent from publication validation, a direct-body mutation passes, or failed publication changes the epoch/current world/registry.
- **Unavailable:** command not run or setup fails before the transition under study.

## Evidence to retain

Retain the unittest transcript and identify the state before and after each named case. Preserve full reasons, epoch, world ID, loaded code IDs, and dependency IDs in any later machine-readable result. Current status remains `not run`.

## Limitations

The model is sequential; it does not establish CAS linearizability or cover load/publication races. Body contents are opaque, so “body checked” is an external premise, not a result of this artifact. It cannot prove result metadata agrees with execution, portable artifact identities are authentic, or the current Telos VM implements this state machine.

## Code map

- Atomic registration/publication: [`model/core.py`](../../probes/model/core.py), `register_code` and `publish`.
- Certificate cases: [`model/test_certificates.py`](../../probes/model/test_certificates.py).
- State-transition cases: [`model/test_transactions.py`](../../probes/model/test_transactions.py).
