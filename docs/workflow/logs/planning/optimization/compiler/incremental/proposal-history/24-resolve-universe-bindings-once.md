> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 24 · Resolve Universe bindings once by full declaration identity

Canonical owner [T0203](../../../../../../tasks/open/opt.runtime.universe-binding-resolution.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

Definite duplicate work. Start with the two repeated lookups. Add a static identity index only if the remaining scan still costs enough on surviving VM paths after [04](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md).

Planning only, 2026-12-12. [Debug controls and limits](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md).

## Measured work and proof

[Export slots](../../../../../../../../telos-core/src/modules/materialize.rs#L842) and [linked reads](../../../../../../../../telos-core/src/modules/materialize.rs#L997) test `is_canonical_none_singleton_binding` before calling `resolve_universe_declaration_class`. [The predicate](../../../../../../../../telos-core/src/vm/associated.rs#L20) already performs that same resolution and compares the result with the VM's `none_class`. No binding changes between the calls. The resolver linearly scans `UNIVERSE_BINDINGS` and [constructs the complete module path and declaration](../../../../../../../../telos-semantic/src/core_surface/identity.rs#L5) at each visited row.

During each Universe linkage interval in `deeper`, 1,133 read sites and 1,234 export sites triggered 4,697 resolutions and 343,987 binding visits. That leaves 2,330 second resolutions per VM. Across three bootstraps the resolver ran 14,091 times, visited 1,031,961 rows and consumed 202.41 + 182.87 + 179.38 = 564.66 ms. This excludes prefix installation and package capture.

Grouping consecutive `DECL` rows by the following read or export timer gives 2,330 pairs and 37 singletons per VM. Every pair visited the same number of rows twice. The 6,990 second calls alone visited 514,149 rows and took 107.35 + 91.61 + 88.95 = 287.91 ms. The whole 564.66 ms bounds both changes together. Do not add it to VM construction or project the same cost onto a warm check without VM creation.

## Plan

1. Resolve once at each site. For `Some(class_id)` write the class handle only if `class_id != self.universe.classes.none_class`. For a miss or that hidden singleton leave the slot untouched. Preserve slot creation, access dispatch, overflow checks, interning and the order of fallible writes.
2. If needed, derive a read-only `DeclarationId → UniverseKey` table from the exact static binding slice in source order. Generate keys through the existing semantic helper. Keep the first entry for any duplicate to match `find`. Check the complete module and project identity. Include only rows in the binding slice. Do not infer eligibility from a name or from all enum variants.
3. Resolve each key through the requesting VM's current class table. Never store a VM handle globally. Count initialization time, retained bytes and lookups separately. Stop at step 1 if the index has no material net benefit.

## Oracle and gates

Keep the original scan under tests. Compare every binding, a wrong-module namesake, a foreign project, an absent key and the hidden singleton on two separate VMs. Verify ordered slots and runtime values, including the immediate absence value, before and after GC. Preserve first errors, allocation limits and source-denied behavior.

Use [canonical reads and reexports](../../../../../../../../telos-core/tests/core/modules/linking.rs#L346), [identity across GC](../../../../../../../../telos-core/tests/core/modules/parity.rs#L269), [unbound Proceed](../../../../../../../../telos-native-meta/src/universe.rs#L1700) and [nil privacy](../../../../../../../../telos-native-meta/src/universe.rs#L1752). Require one resolution per participating site and compare whole linkage time and cold command time against the reference.
