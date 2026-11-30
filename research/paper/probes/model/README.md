# Shared finite reference model

The Python modules in this directory form a common research model for both papers. They are not the Telos implementation.

## Module strata

### Shared dispatch kernel

`core.py`, `semantic.py`, `checker.py`, `projection.py`, and related generators encode the finite typed-dispatch substrate: exact types, route arms, unique-least selection, call domains, result monotonicity, structural certificates, and reference checking.

### Set-theoretic region route oracle

`regions.py` is standalone. It models Boolean regions (top, bottom, atom, union, intersection, complement) over a finite exact-tag universe, with two independent layers: a rule layer mirroring `formal/RegionRouteCore.v` (MEET, DISTINCT, MONOTONE admission; least-arm selection; enumerated call check) and a brute-force oracle deciding coherence over explicit runtime tuple sets. `test_regions_model.py` checks that every rule-admitted route set is oracle-coherent (exhaustive one-slot, sampled two-slot), that selection agrees with the oracle, that additive publication keeps checked calls, that removing any admission rule admits an incoherent route set, and that the explicit-meet rule is conservative. The calculus is specified in `docs/spec/lang/dispatch/formal-core.md`. These tests were executed on 2026-11-17.

### Behavior-world extension

`machine.py`, `incremental.py`, `retention.py`, `reclamation.py`, `history.py`, and associated modules model P1 concerns: immutable/current worlds, publication, retained dependencies, code/body linkage, mixed-world execution, incremental validation, and lifetime.

### Interception extension

`interception.py` adds P3-only concepts on top of the shared kernel, following the dispatch suite ratified 2026-11-16: Site/Arm keys, machine-constructed invocation evidence for proven (`Call<S>`) and checked (`CallSite<S>`) sites, uniform `(FA, FR)` type maps, `TransformedSurface` derivation whose admitted exposed route set the VM selects in, compiler-owned `MappedArmOf` provenance that supplies `ExposedArm::Source`, Proceed reselection under the source arm, the PROXY-TARGET-PROOF check, stack chains, finality as metadata only, rest boundaries, finite result-transform/join witnesses, and safe versus exact caller-Result representation. There is no Rekey lookup and no final-route bypass. `interception_examples.py` contains the canonical admitted site-only counterexample fixture (source site, exposed site and transformed surface). `interception_machine.py` is the executable reference model of `formal/TypedInterceptionMachine.v`: mediation events carrying Site/ExposedArm/Source and a site mode, the Stub/Handler/Target/Returned/Delivered/BoundaryRejected control states, the `ProgramWellTyped` handler judgment, unchecked proven delivery and the checked-site boundary test, the `WellTypedControl` reference invariant, an exhaustive explorer/sweep over enumerated handler programs, `MachineRules` for the mutation controls, and an arbitrary-depth stack driver in which each inner Site is the enclosing retained source arm. `interception_transformed_stack.py` is the static transformed-stack boundary certificate and `interception_transformed_stack_machine.py` runs the same stack driver with mapped frames admitted; a child delivers inside its own exposed arm, which must refine the enclosing source arm, while the parent applies its own exposed-arm bound later. These modules must not implement a second route selector. Execution evidence: `../evidence/runs/2026-11-18-p3-model/`.

`proxy.py` predates the P3 split and models bounded fixed-shape forwarding/`Proceed` for the behavior-world paper. P3 should reuse only the parts whose semantics agree with the typed-interception specification; otherwise the interception extension owns the stricter rule.

## Authority rule

The model distinguishes:

- declarative/static premises;
- independently computed reference selection;
- hypothetical unsound rules used only for negative witnesses;
- positive dual-index construction.

Do not create an `InvocationEvidence` directly in a paper example and then treat its invariants as tested. Production correspondence must show that the compiler/runtime derives it from the actual selected arm.

`interception_live_proceed.py` composes P3 escaped Proceed with the shared P1 finite publication registry: a live capability registers an Arm-derived `CallCert`, accepted later worlds preserve it, and invocation performs fresh target selection in `MachineState.current`. `test_interception_live_proceed.py` covers compatible new specialization, incompatible publication rejection, dependency retention, and compatible body replacement.

`interception_runtime_rekey.py` models the missing production result-only Rekey construction using compiler-certified result-map derivation plus a pre-lowered mapped-result recipe bound to the actual source Arm. Runtime construction no longer scans a normalized target surface or trusts handler return typing as authority. A separate `audit_rekey_against_normalized_surface` oracle can compare the constructed key with semantic target arms for evidence purposes; row order, wrong/missing/ambiguous/final target arms remain audit failures rather than minting authority. `test_interception_runtime_rekey.py` also rejects Site-result substitution, derivation mismatch, non-result-map derivations, and non-intercepted source keys.

`test_interception_result_representation.py` contains authored controls showing that a broad nominal caller Result can be preservation-safe while imprecise, and that a narrowed one-branch caller can have an exact nominal representation. `test_interception_transformed_stack.py` and `test_interception_transformed_stack_machine.py` cover static and operational transformed-stack boundaries, including rejection of a child mapped result that widens the enclosing Proceed source-Arm result. `interception_production_bridge.py` mirrors the audited production `RuntimeCallKey`/`InterceptionCall` structure and refuses to promote mapped handler correspondence without an explicit runtime Rekey-result witness; its controls also record the current Arm-pack representation drift.

`gen_route_fixture.py` encodes single-inheritance class trees in the region model (every class is one exact tag; a nominal type is the atom of its inheriting tags) and writes oracle verdicts for nominal and union route sets to `telos-semantic/tests/fixtures/route_oracle_differential.json`. The Rust test `telos-semantic/tests/semantic/capabilities/route_oracle_differential.rs` replays them against `form_declared_route_set` and `apply_route`: soundness directions are asserted, completeness gaps are counted and pinned. `test_route_fixture.py` fails when the committed fixture is stale; regenerate with `python3 -m model.gen_route_fixture`.

## Execution status

The interception model and its controls were executed on 2026-11-18 (`../evidence/runs/2026-11-18-p3-model/`). Other interception source introduced by the paper reorganization is authored but not run unless a run record says otherwise. Existing historical execution claims, where any, remain documented under the behavior-world paper's moved status files.


## Post-ratification typed-interception extension controls

The current paper-side extension layer includes several intentionally narrow models that complement, rather than replace, the central mediation machine:

- `interception_generators.py` — deterministic nonidentity-FA transformed-route families used to check exposed-first selection, retained provenance and declaration-order independence.
- `interception_generic_families.py` — symbolic generic arm families with one fixed binder environment `G`; mapping and instantiation commute structurally and a deliberate mapped-side reinference mutant is observable.
- `interception_forward_authority.py` — explicit-forward confused-deputy model separating hidden creator authority from explicit-target grants.
- `interception_lower_arguments.py` — typed `LowerArguments<FA>` pack traversal preserving order, labels, rest topology, assigned RHS lane and source slot types without requiring a value-level inverse law.
- `interception_evidence_roles.py` — authority-role separation for proven/checked sites, declared/selected arms and mapped provenance.
- `interception_artifact_recipe.py` — portable proxy semantic-recipe round trip for surface/target type identities, handler requirement, FA/FR maps, mapped provenance and exact rest-selector topology; process-local identities are rejected.
- `interception_live_proceed.py` — escaped Proceed retention, fresh-world invocation, dependency-protected publication and explicit release.
- `interception_live_handler.py` — live semantic handler requirement retention and current-world resolution, with frozen-body and selector-text lookup mutants.
- `interception_structural_surface.py` — adversarial structural promised-surface selection: target-only routes cannot become the initial intercepted Arm, while later `Proceed` may select a refining target specialization.
- `test_interception_mapped_admission_negatives.py` — negative transformed-surface formation corpus: missing FA/FR rows, unknown mapped types, result-monotonicity breakage, domain collapse, and guarded nonidentity-FA routes.

These modules are research correspondence controls. They do not establish production behavior, and the symbolic generic/authority Coq extensions remain separately gated.

The standalone generic-family, forward-authority, LowerArguments, evidence-role and portable artifact-recipe controls were checked in `../evidence/runs/2026-11-19-p3-extension-model/`: 37/37 tests passed from byte-identical `next` blobs. Dispatch-dependent extension tests remain outside that bounded run.

The live-handler and structural promised-surface controls were checked in `../evidence/runs/2026-11-19-p3-live-handler-structural-model/`: 12/12 tests passed from byte-identical `next` blobs. This is model evidence only; the corresponding production experiments remain open.
