# Cross-paper probe architecture

## Naming

Shared dispatch probes use `SH-*`. Behavior-world probes retain their historical P01–P25 identifiers inside the P1 paper directory. Typed-interception probes use `TI-<family>-NN`.

Every executable probe record must identify: paper/claim ID, shared-kernel revision, implementation revision, generator seed when applicable, exact command, tool versions, raw artifacts, status, and a human-reviewed conclusion.

## Shared probe families

| Family | Required checks |
|---|---|
| SH-SEL | unique-least selection, ambiguity, miss, guard unknown, result monotonicity |
| SH-DOM | exact static call-domain enumeration, receiver/argument provenance, generic identity |
| SH-DIFF | reference selector versus production selector/cache differential checks |
| SH-MUT | mutation controls that deliberately violate one semantic law |
| SH-ENC | exact structural call identity versus runtime encoding/canonical key |
| SH-ART | source/artifact round-trip of dispatch-relevant metadata |

The typed-interception paper must reuse these rather than implementing a second selector oracle.

## Typed-interception families

### TI-KEY — dual-index key construction

- **TI-KEY-01:** repeated construction of the same structural call tuple yields the same canonical site key.
- **TI-KEY-02:** two distinct static argument packs may produce distinct `Site` keys while selecting the same runtime `Arm`.
- **TI-KEY-03:** `Site::Sel == Arm::Sel == Invocation.selector`.
- **TI-KEY-04:** `Site::Generics == Arm::Generics`; no second inference during arm selection.
- **TI-KEY-05:** rest dispatch preserves the exact incoming selector.
- **TI-KEY-06:** source code cannot construct or forge `CallKey`/`Invocation`.
- **TI-KEY-07:** only compiler/runtime selection evidence can establish `Intercepted<S>`.

### TI-NEG — negative theorem witnesses

- **TI-NEG-01:** construct a finite result family and monotone admitted transform where `F(join Ri)` contains a witness outside `join F(Ri)`.
- **TI-NEG-02:** show the site-only handler can return that witness under the hypothetical rule.
- **TI-NEG-03:** show arm-indexed typing excludes the witness for every selected arm.
- **TI-NEG-04:** use a join-preserving transform as the positive boundary control.
- **TI-NEG-05:** reject a candidate transform that is already illegal because it destroys route-result monotonicity; do not count that as the paper's unsoundness witness.

### TI-REKEY

Identity, result-only mapping, selector/generic/argument preservation, corresponding-arm uniqueness, final/sacred preservation, ambiguity rejection, composition, and the critical check that the transform is indexed by `Arm`, never by `Site`.

### TI-PROCEED

Direct proceed, proceed with replacement `Arm::Arguments`, target reselection to a more-specific arm, repeatability policy, zero-proceed handlers, escaped proceed, later-world proceed, and incompatible-world rejection by the P1 publication gate.

### TI-STACK

Outer handler before inner handler before target; return path in reverse; inner site equals outer arm for same-surface stacking; nested result transforms compose over the selected arm result; final target routes bypass all handlers.

### TI-GENERIC

Monomorphic empty `G`, explicit generic arguments, inferred ground `G`, dynamic inference exactly once per route family, and no arm discrimination by re-running inference.

### TI-REST

One symbolic rest stub serving many selectors, exact call key per incoming selector, constant generated stub count with growing selector space, and cache separation by exact selector.

### TI-FINAL / TI-REFL / TI-AUTH

Finality must be classified on the actual entry target-selected Arm, not merely the retained source/proxy Arm. Required controls include the case where a broad source Arm is nonfinal while a more-specific target Arm is final; that call must bypass every handler and return directly within the caller contract. Also cover transformed final-route result identity/compatibility, no view erasing target finality, generated proxy descriptor reflection without target/interceptor/captured-state exposure, and reflective `perform`, message conversion, families, or method acquisition not providing an untyped bypass.

### TI-ALLOC

No-op nonescaping interception should permit zero heap allocations for argument view, message, invocation, and proceed. Escaping or identity-observing paths may materialize. Evidence records allocation count, bytes, promotion reason, GC roots across guest reentry, and nested-proxy behavior.

### TI-GEN — generative route fuzzing

Generate finite subtype DAGs, admitted monotone route sets, static union-like result families, runtime exact tuples, rekey maps, proxy stacks, finality flags, generics, and rest selectors. Cross-check:

1. selection is unique when the world is well formed;
2. the selected arm admits the exact arguments;
3. `Arm::Result <: Site::Result`;
4. rekey finds the corresponding transformed arm;
5. handler result is within the transformed caller result;
6. target reselection stays below the retained arm result;
7. identity interception agrees with direct fixed-world execution.

Shrink every failure to a minimal route/type counterexample and preserve the seed.

## Required mutation suite

At minimum, independently mutate the model/adapter to:

- use `Rekey<Site,T>` instead of `Rekey<Arm,T>`;
- drop `Arm::Result <: Site::Result`;
- select the first admitting arm instead of the least arm;
- allow a non-monotone mapped route;
- allow interception of target-final routes;
- replace an exact rest selector by a wildcard/pseudo selector;
- let an escaped invocation retain a raw stack pointer rather than promoted state;
- reuse a cache entry across generic descriptors or exact selectors.

Each mutation must be killed by a named probe. A mutation that survives means either the probe suite is incomplete or the purported invariant is not operationally relevant.
