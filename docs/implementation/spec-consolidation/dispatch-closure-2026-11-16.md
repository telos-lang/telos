# Dispatch audit D-01–D-11: normative repair and implementation certification

Status: **normative repair committed on a feature branch; compiler/runtime
migration and executable certification remain open**.

Baseline: `next` at `9ab7ef2c4d7414a945a022bd2b47fa1aec74948d`.
Review branch: `codex/dispatch-closure-d01-d10-20261116`.

This is non-normative coordination evidence. The accepted semantic owners are
`docs/spec/lang/dispatch/`, `docs/spec/lang/reflection/runtime-typing.md`,
`docs/spec/lang/callables/functions.md` and the diagnostic owner. The
`docs/spec/arch/typed-dispatch/` pages own implementation composition, not
new language semantics.

## Normative repairs made on this branch

| Finding | Spec disposition | Owning changes |
|---|---|---|
| D-01 | Descriptive MethodTable/DynamicRoute versus frozen exact DynamicMethod reconciled | runtime-typing, callable-reflection, reflection-reification |
| D-02 | Module reflected arm entries are MethodDescriptors | callables/functions |
| D-03 | MethodAcquisitionError data identity and uniqueness/failure rules defined | diagnostic/method-acquisition-errors, callable-reflection |
| D-04 | Checked bilateral runtime-only candidate result; never backtrack on result TypeError | bilateral-operators, checked-boundaries, execution |
| D-05 | Cross-view bare structural proof exportability judgment | authority, surfaces, soundness |
| D-06 | One captured world across bilateral candidate attempts | bilateral-operators, worlds, execution |
| D-07 | Required existential pattern witness and symbolic rest intersection | surfaces, selectors, soundness |
| D-08 | Captured exact selector authorization for rest-backed Methods | callable-reflection, typed-callables, authority, checked-boundaries |
| D-09 | Message.decode classified as typed-data recovery; MethodFamily extraction as authority acquisition | checked-boundaries, typed-dispatch |
| D-10 | Persistent semantic proof dependencies and before-observation publication handling | worlds, artifacts, worlds-authority, verification |
| D-11 | Current next ordering owner link is already repaired | traits/ordering (no additional edit) |

The route-sets owner also had a duplicate `ROUTE-NO-OVERLOAD-MARKER`
definition; the repeated wording was converted to a reference to its owner.

## Source implementation evidence and gaps

The source code was **not rewritten** as part of this normative patch. In
particular, at the baseline:

- `packages/universe/src/callable/family.telos` defines
  `MethodFamily.methodFor(_ selector: Selector) -> Method`, rather than the
  required `methodFor<A,Sel>() -> Result<DynamicMethod, MethodAcquisitionError>`.
- `telos-core/src/primitive/method_family.rs` resolves the selector to a
  `binding.head()`, checks `authorize_method_access_as`, and returns a
  `Method` object or `None`. It does not identify the unique least arm
  covering a static pack, acquire an explicit frozen selector-scoped
  `DynamicMethod`, or return the structured acquisition error.
- `telos-core/src/primitive/method.rs` implements the older
  `Method.invokeOn` exact invocation surface. Replacing it independently
  would break the current callable ABI.
- The new `MethodAcquisitionError` definition is normative specification;
  its corresponding Universe and runtime value representation must be
  implemented and tested before treating the API as available.
- Compiler/VM bilateral candidate result checks, operator-frame world leases,
  cross-view proof-export enforcement, symbolic `understands` witnesses and
  persistent proof manifests require dedicated source work and tests.

These points establish **implementation lag**, not permission to weaken the
new specification or assume behavior from documentation edits.

## Required source migration order

1. **Semantic identities and public types.** Add the real
   MethodAcquisitionError and DynamicMethod callable/descriptor separation
   in Universe and runtime. Establish safe representation, exact selector
   scope and immutable implementation identity.
2. **Acquisition and reflection.** Replace MethodTable's executable arm
   projection with MethodDescriptors, implement separate Behavior.acquire
   and MethodFamily.methodFor unique-cover acquisition, and update the
   compiler/native ABI together. Keep exact rest specialization bounded.
3. **Static proof/export rules.** Implement cross-view bare Protocol
   exportability through returns, exported storage, generic specialization,
   closures, and import/artifact interfaces. Preserve authorized proxy
   delegation via generated stubs.
4. **Selector-pattern evidence.** Implement admitted symbolic intersection,
   exact precedence, required presence, viewer and conditional guards and
   world-guarded refinement without enumerating infinite selectors.
5. **Bilateral execution boundary.** Retain operator-frame DispatchWorld;
   preserve per-candidate G; check any runtime-only result against the
   enclosing site R before typed delivery; TypeError must not fall back.
6. **World and artifact dependencies.** Emit and index persistent proof
   products, validate affected dependencies before atomic publication,
   invalidate/deopt safe assumptions before use and re-admit portable
   dependencies on fresh-process artifact load.
7. **Certification.** Implement the named negative fixtures from
   `docs/implementation-spec/architecture-history/typed-dispatch/verification.md` and run the required
   compiler/runtime/reflection/artifact matrix, recording exact commands,
   revisions, passes and skips.

## Certification disposition

- Normative ownership/document consistency: checked for modified owners.
- Targeted duplicate-rule scan: performed; the pre-existing repeated
  `ROUTE-NO-OVERLOAD-MARKER` was corrected.
- Executable Rust/Telos tests: **not run**; source implementation is not
  represented as completed.
- Cross-process artifact, world-race and authority negative cases:
  **not run**.
- Full NEXT dispatch closure: **not certified**.

Do not merge this documentation-only repair under a claim of completed
compiler/VM feature implementation. Link subsequent executable changes and
revision-specific gate results to this ledger.
