# ATTR001.C1.P3 — Partial implementation handoff

Status: IN_PROGRESS. Completion: PARTIAL. Verification: UNVERIFIED for P3 as a whole.

## Current checkout

Continue on `feat-attributes`. Both adjacent ATTR001 worktrees were consolidated
and removed. The notes below describe the earlier bilateral slice.

The T4/T5 input now allows dynamic rest and class-side source methods. The
transaction rejects a class-side callable's hidden instance reservation before
publishing either the slot or its chain. Source data declarations still reject
chains they cannot lower. The class-side transaction test passed; the full
CV-08–13 matrix remains open.

T6 is still a semantic draft. Certification carries source finality and
intrinsic status and returns the input permutation, so composition binds
surviving inherited arms by their original parent positions, not by a second
search over parameter domains. Two focused kernel tests passed. They do not
prove source dispatch or execution. Next, admit singleton and inherent
contributions, publish and invalidate effective routes with ordinary dispatch,
and bind descendant exact-arm aliases before implementing `interceptAll` over
the same frozen products. The kernel now has a two-generation inherited-only
regression: descendants retain the parent's certified predicates and ranks,
and each binding points to its immediate parent. Checker class registration
now enumerates the parent's frozen effective rows for both dispatch sides and
publishes empty-local receiver products when the child has no local selector
row. The focused `effective_route` filter passed 5/5 and
`cargo check -p telos-semantic` passed. This does not yet establish checker
ordering, incremental invalidation, source/runtime parity, or G3/G4.

## Established slice

Bilateral direct and reflected source sends publish separate instruction-indexed
`ExecutableSendSite` rows. `TryInvokeExact` activates the selected method through
`call_selected_method_at_site`, retaining its binding and frozen world. The
existing metadata-pool relocation loop handles both ordinary and bilateral rows.
The reflected-only lowering branch uses the reflected orientation.

The source regression checks the declared caller surface with subclass receivers
and asserts results for direct, reflected-only, and direct-decline/reflected
fallback sends. A missing relocation initially produced unavailable membership
evidence; extending the existing relocation loop resolved that failure.

The same source integration ownership now also contains a constrained generic
bilateral case. The direct candidate is declared on `GenericLeft<T>` under
`T |= Marker`, its body actively invokes `_value.mark()`, and the declaration
mediator proceeds through the selected call. This proves the compiler-emitted
generic bilateral candidate consumes its required witness. The decline case now
decorates the first direct candidate itself; its mediator calls `unsupported()`
and the reflected orientation executes.

## Verification acquired

All commands used `RUSTFLAGS=''`:

- `cargo check -p telos-core`: passes with existing repository warnings.
- `cargo test -p telos-core --test core bilateral_dynamic_attribute_preserves_declared_caller_surface -- --nocapture`: 1 passed.
- `cargo test -p telos-core --test core bilateral_dynamic_attribute_consumes_constrained_generic_witness -- --nocapture`: 1 passed.
- `cargo test -p telos-core --test core modules_universe::dynamic_attribute_mediators_repeat_proceed_forward_and_mutate_hidden_slots -- --nocapture`: 1 passed.
- `cargo test -p telos-core --test core modules_universe::implementation_attributes_execute_chains_replacements_and_providers -- --nocapture`: 1 passed.
- `cargo test -p telos-core --test core language::native_decline:: -- --nocapture`: 19 passed.

The combined focused bilateral filter
`modules_universe::bilateral_dynamic_attribute_` also passes with 2 tests.

No workspace or release certification was run. No unsupported-shape guard was
removed. Executable schema and bytecode operands were unchanged.

## Remaining work

The bilateral CV-04..CV-07 slice is focused-tested. T2 target-certified
forwarding, T4 dynamic rest, T5 class-side mediation, and T6 frozen effective
publication closure remain open. INC-04 now fixes the architecture for the
remaining work: T2 consumes compiler-certified target recipes before route
admission; T4 keeps the logical `Arm::Arguments` Pack authoritative over the
physical `InvocationLayout`; and T6 projects semantic `EffectiveRouteSet`
products into descendant-local installation rows. No unsupported-shape guard
was removed.
The checkpoint records pre-existing architectural stops for T2, T4, and T6;
resolve those under the consultation protocol before changing their authority
boundaries. P5 must wait for P3 acceptance.

## Remaining architectural-stop handoff

P3 is intentionally handed off as `IN_PROGRESS / PARTIAL / UNVERIFIED`.
The bilateral evidence slice is complete for the covered cases; the following
stops still block Milestone C and P5.

### T2 — constrained forwarded-target evidence

**Required invariant:** `DeclarationInvocation.forward(to:)` must perform a fresh
ordinary send while preserving the initiating fixed route generics and giving
the selected target its own compiler-certified type/conformance environment.
The target and initiating result boundaries must both remain active.

**Relevant path:**

```text
telos-core/src/vm/attribute.rs
  forward_attribute_declaration
    → resolve_interception_target
    → target activation
```

The earlier constrained reproducer failed with `BoundUndecided { constraint: 0 }`.
The live compiler now attaches recipes keyed by exact target callable to the
initiating chain. The VM materializes them for target candidates; the direct
and nested reordered-bound regression passes. Admission when required
certified evidence is missing remains a separate negative case to verify.

**INC-04 decision:** consume the target callable's `RuntimeCallEnvironmentRecipe`
before admission. Support reordered target requirements through semantic
`Forwarded(slot)` or selected/derived recipes; do not copy witness slots by
ordinal or perform runtime trait search.

**Do not:** fill the empty environment, search traits at runtime, match proof
meaning by selector text, or copy the initiating environment positionally.

**Next evidence:** retain the reordered-requirement forward fixture and make its
body invoke both constrained requirements. Do not remove the forwarding guard or
claim G1 until CV-01..CV-03 pass.

### T4 — dynamic rest Pack authority

**Required invariant:** the selected `Arm::Arguments` Pack is the logical
replacement/observation contract, while `InvocationLayout` remains the physical
activation contract. Positional, labeled, split, and complete open lanes must
retain order and labels through replacement and repeated `proceed()`.

**Relevant paths:**

```text
telos-core/src/compiler/lib/class_decl.rs
  AttributeChainLoweringUnimplemented guard
telos-core/src/vm/attribute.rs
  enter_method_attribute_chain
  enter_attribute_implementation
  resume_attribute_implementation
  selector_pack_arguments
```

Implementation-tier rest tests pass, and positional and labeled dynamic rest
have same-shape repeated-`proceed` evidence. The canonical declared Pack is
now transported as a compiler root and grounded for concrete dynamic rest
arms. The focused tests cover positional same-shape reuse and a labeled
changed-shape replacement followed by plain `proceed()`.
Split/complete lanes and rest forwarding remain unverified. Generic
substitution that must preserve an open Pack is a separate runtime typing
boundary: current strict grounding cannot rebuild an open Base Pack when a
remainder child changes handles.

**INC-04 decision:** use the selected arm's declared Pack for membership and
the ordinary `InvocationLayout` path for physical activation. The exact
callable's Pack is rooted and carried on the in-memory attribute chain; the VM
grounds it under the selected arm environment. Preserve fixed and remainder
lanes, labels, ordering, replacement validation, and repeated cursor behavior
without introducing a second rest ABI.

**Do not:** treat the entire Pack as one raw positional argument, flatten
labels, validate only against the initial concrete arguments, or remove the
dynamic-rest guard early.

**Next evidence:** CV-08..CV-11 covering positional, labeled, split/complete,
invalid replacements, generic-open grounding, and forwarding with replacement
Pack. Positional changed-shape replacement still needs its own assertion.

### T5 — stateless class-side mediation

**Required invariant:** legal stateless class-side declarations may own and
execute a frozen dynamic chain through ordinary class-side dispatch. No instance
hidden slot may be reinterpreted as class/metaclass storage.

**Relevant paths:**

```text
telos-core/src/compiler/lib/class_decl.rs
  class-side method/getter chain attachment
telos-core/src/vm/attribute.rs
  enter_method_attribute_chain
    → class-side rejection at the chain entry
```

Compiler lowering already creates class-side `MethodObject`s and attaches the
projected chain. Runtime entry currently rejects every class-side chain with
`attribute implementation frames require a nominal instance receiver`.

**Decision/implementation boundary:** allow only stateless class-side dynamic
mediation through the exact class-side method object and class-object receiver;
reject any class-side `DynamicLayoutSlot` request before runtime under the
current API.

**Do not:** use `ClassObject.static_slots`, metaclass-local slots, process-global
storage, or a new public storage host. If the accepted specification requires
class-side hidden state, stop and consult before editing.

**Next evidence:** CV-12 stateless class-side execution and CV-13 compile/staging
rejection of class-side hidden state.

### T6 — descendant-local effective publication closure

**Required invariant:** `interceptAll` freezes a deterministic effective closure
of interceptable `CallableId`s for the publication snapshot. Inherited behavior
must be mediated for the descendant without mutating the base method object or a
sibling's behavior; later publication must not alter the frozen closure.

**Relevant paths:**

```text
telos-semantic/src/attribute_context.rs
  InterceptAll staged effect
telos-core/src/compiler/attribute_plan.rs
  DeclarationTransaction::commit
  class-wide mediator assembly
telos-core/src/compiler/lib/class_decl.rs
  chain installation on source MethodObjects
```

The current transaction assembles class-wide mediators over the declaration
surface available to that transaction. Adding inherited `CallableId` values to
an owner-local closure is insufficient if chain installation mutates the
inherited base `MethodObject`.

**INC-04 decision:** ordinary sends and `interceptAll` consume the same
receiver-relative semantic `EffectiveRouteSet`. Compiler installation rows
retain the exact callable and, for inherited arms, the parent route key and
rank. The compiler must not rebuild inheritance from local AST members, and
runtime must not enumerate members on first call.

**Do not:** mutate inherited base methods, deduplicate by selector text, scan
the runtime method dictionary at first call, or subscribe to later publication.

**Next evidence:** CV-14..CV-16 plus a multi-arm/typed-route case covering
inherited behavior, effective override exactly once, and no-late publication.

## Takeover sequence

1. Apply INC-04's target-recipe, logical-Pack, and effective-publication
   contracts in dependency order: T2, T4, then T6.
2. Implement T5 only within the stateless/no-hidden-storage boundary above.
3. Run the smallest new reproducer after each decision-driven slice; keep Cargo
   commands serial and use `RUSTFLAGS=''`.
4. Preserve `AttributeChainLoweringUnimplemented` until the corresponding
   complete source/runtime case passes.
5. Do not start P5. Do not mark G1, G3, or G4 complete from the bilateral
   evidence alone.

The unrelated untracked `packages/http/` work in this checkout belongs to
another work unit and must be preserved.
