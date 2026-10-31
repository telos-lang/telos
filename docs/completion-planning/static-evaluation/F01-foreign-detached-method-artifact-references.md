# F01 — Foreign Detached-Method Artifact References

**Repository:** `telos-lang/telos`  
**Baseline:** `d70b637c841a82deff47f92c19f16b25e8ba805b`  
**Document type:** patch-grade implementation plan  
**Program:** static-callable / `measure` completion foundation  
**Work package:** F01  
**Status:** ready for implementation after review  
**Primary scope:** executable artifact capture/materialization of dependency-owned canonical detached methods  
**Primary blocker addressed:** dependency method capture recursively serializing foreign closure/source state instead of preserving canonical callable identity  
**Parallelism:** may be implemented in parallel with C00 and the remaining static-callable planning work

---

## 1. Objective

Implement portable references for **canonical detached method objects owned by dependency projects** so executable artifact capture does not recursively serialize dependency-owned method closures by value.

The required end state is:

```text
local canonical method
    -> serialize owned implementation by value

foreign canonical detached method
    -> serialize StableCallableRef
    -> resolve against already-installed dependency canonical method object
       during materialization
```

This work package fixes an executable-artifact identity and ownership problem. It is not a static-evaluation feature and must not depend on the unfinished general static-call IR architecture.

The principal invariant is:

> **A canonical detached method owned by another project is represented by stable callable identity, not recursively captured as if it were owned by the current artifact.**

The corresponding identity invariant is:

> **Materializing a foreign detached-method reference must recover the canonical dependency-owned method object, not construct a semantically equivalent duplicate.**

---

## 2. Why F01 is required

The current artifact capture path can encounter a method object whose actual implementation belongs to a dependency.

The current effective behavior is:

```text
foreign canonical method object
    -> ConstantRecipeV1::Method
    -> capture MethodRecipeV1
    -> capture closure body
    -> capture closure initializer/module/source context
```

That behavior is architecturally incorrect for dependency-owned canonical methods because:

1. the consumer artifact does not own the implementation;
2. the implementation may already exist canonically in the dependency artifact/runtime registry;
3. recursively serializing the foreign closure duplicates ownership;
4. recursive capture may require dependency source or initializer state that is intentionally absent;
5. materialization can construct duplicate method objects rather than preserve canonical identity;
6. source-denied artifact execution becomes fragile or impossible.

The correct model is reference-based:

```text
foreign canonical method object
    -> DetachedMethodRef(StableCallableRef)
```

At load/materialization time:

```text
DetachedMethodRef(callable)
    -> stable callable lookup
    -> dependency canonical detached-method object
```

---

## 3. Current repository architecture

### 3.1 Portable callable identity already exists

The repository already defines stable callable identity through:

```rust
pub struct StableCallableRef {
    pub owner: StableCallableOwnerRef,
    pub side: StableDispatchSide,
    pub selector: Box<str>,
}
```

F01 must reuse this authority.

Do not invent a second executable-artifact-specific callable identity.

---

### 3.2 Executable artifact detached-method rows already use stable callable identity

The executable artifact model includes a detached-method row equivalent to:

```rust
PortableDetachedMethodV1 {
    callable: StableCallableRef,
    method_constant: ConstantId,
}
```

Therefore the executable schema already acknowledges that detached methods have stable semantic identity independent of process-local object identity.

F01 extends this model to foreign references.

---

### 3.3 Runtime canonical detached-method registry already exists

`telos-core` maintains canonical detached-method objects keyed by callable identity.

Artifact materialization already contains logic that converts stable callable references into runtime callable identity and consults the detached-method registry.

This existing registry must remain the unique runtime authority for resolving a foreign detached-method reference.

F01 must not introduce a parallel map.

---

### 3.4 Current capture serializes methods by value

The current method capture path serializes method snapshots as `ConstantRecipeV1::Method`.

For closure-backed methods, method capture recursively captures the closure.

For a foreign canonical method this can transitively require:

- a foreign closure initializer;
- foreign module source/initializer state;
- foreign object graph;
- dependency-owned runtime data.

This is the concrete failure mode F01 removes.

---

### 3.5 Current validation/canonicalization assumes embedded method constants

Existing executable image validation and canonicalization expect detached-method rows to point to constants whose recipe is `ConstantRecipeV1::Method`.

F01 must deliberately update those assumptions.

The new model must admit a foreign-reference recipe without weakening validation for local embedded methods.

---

# 4. Scope

F01 owns the following changes.

## 4.1 Artifact schema

Add a portable representation for a foreign canonical detached-method reference.

Recommended conceptual representation:

```rust
ConstantRecipeV1::DetachedMethodRef {
    callable: StableCallableRef,
}
```

The exact enum name/version is implementation-dependent, but the semantic distinction is mandatory.

---

## 4.2 Capture

During constant capture:

- retain the original `ObjRef` long enough to determine canonical object identity;
- determine whether the object is exactly the runtime's canonical detached-method object for a callable;
- determine whether that callable belongs to another project;
- emit a stable reference only when both conditions hold;
- otherwise preserve normal by-value capture.

---

## 4.3 Validation

Validate:

- stable callable identity;
- dependency ownership;
- recipe category;
- dangling references;
- malformed/mismatched detached-method rows;
- illegal local self-reference through the foreign-reference path.

---

## 4.4 Materialization

Resolve a `DetachedMethodRef` against the canonical detached-method registry populated by loaded dependencies.

Do not instantiate a new method object.

---

## 4.5 Canonicalization

Update executable image canonicalization so it no longer assumes every detached-method entry is backed by an embedded `Method` recipe.

---

## 4.6 Schema compatibility

Determine and implement the correct executable artifact schema evolution.

Do not bump the bytecode ABI unless bytecode instructions or encoding actually change.

---

## 4.7 Regression tests

Add direct executable artifact tests plus the `measure` regression that originally exposed the problem.

---

# 5. Non-goals

F01 does not implement:

- static callable IR;
- `const` modifier semantics;
- static eligibility;
- static body publication;
- semantic-world static body sections;
- static evaluation of dependency code;
- generic dispatch changes;
- conditional dispatch terminal changes;
- source-level visibility changes;
- method reflection redesign;
- arbitrary object deduplication;
- lazy dependency loading.

F01 is specifically about **portable identity of dependency-owned canonical detached method objects**.

---

# 6. Required semantic model

## 6.1 Ownership classification

Every captured canonical detached method must be classified relative to the artifact currently being built.

Conceptually:

```rust
enum CapturedDetachedMethodOwnership {
    Local,
    Foreign,
}
```

The actual implementation may derive this directly from callable/module/project identity.

The rule is:

```text
callable.owner.project == current_artifact.project
    -> local

callable.owner.project != current_artifact.project
    -> foreign
```

Use canonical project/module ownership, not source availability, static-binding presence, or incidental cache state.

---

## 6.2 Canonical-object proof

A foreign method object is reference-serializable only if:

```text
captured ObjRef
    ==
runtime canonical detached-method ObjRef
for the exact callable
```

Metadata similarity is not enough.

The implementation must not infer canonical identity from:

- selector text;
- holder object;
- method signature;
- closure prototype;
- callable metadata alone.

Two distinct runtime method objects may carry equivalent metadata.

Only actual canonical registry identity authorizes reference serialization.

---

# 7. Artifact representation

## 7.1 Recommended recipe

Recommended conceptual addition:

```rust
enum ConstantRecipeV1 {
    ...
    Method {
        recipe: MethodRecipeV1,
    },

    DetachedMethodRef {
        callable: StableCallableRef,
    },
}
```

Alternative naming is acceptable:

```rust
ForeignDetachedMethod
CanonicalMethodRef
DetachedCallableRef
```

provided the semantics remain explicit and narrowly scoped.

Prefer a name that states the referenced runtime category rather than a generic `CallableRef`, because the recipe resolves to a canonical **method object**, not merely a callable metadata record.

---

## 7.2 Why a constant recipe is appropriate

The consumer constant graph needs to contain an object value that is the canonical dependency method.

Representing the reference as a constant recipe:

- preserves graph references through existing constant IDs;
- avoids a second object-reference encoding mechanism;
- allows ordinary constants to point at the resolved canonical object;
- keeps capture/materialization symmetric.

---

## 7.3 Required encoded fields

Minimum:

```text
callable: StableCallableRef
```

Do not redundantly encode:

- source path;
- source range;
- raw module ID;
- raw runtime object ID;
- closure prototype;
- method implementation bytes.

Additional ownership metadata should be added only if validation cannot derive it from the stable callable owner and loaded project metadata.

---

# 8. Capture architecture

## 8.1 Preserve original object identity

The existing capture path must retain the original object reference through method classification.

If the current code does something structurally equivalent to:

```rust
let snapshot = snapshot_constant(obj)?;
capture_method(snapshot)
```

then F01 should evolve it toward:

```rust
let snapshot = snapshot_constant(obj)?;
capture_method(obj, snapshot)
```

or another representation that preserves exact originating `ObjRef`.

This is required because the decision:

> Is this the canonical dependency detached method?

cannot be made safely from the snapshot alone.

---

## 8.2 Capture decision tree

Required behavior:

```text
capture constant object
        |
        v
is object a Method?
        |
       yes
        |
        v
does runtime metadata identify an exact callable?
        |
       yes
        |
        v
is obj exactly vm.detached_method_objects[callable]?
        |
   +----+----+
   |         |
  no        yes
   |         |
normal     compare owner project
capture      |
          +--+--+
          |     |
        local foreign
          |     |
       normal  DetachedMethodRef
       Method
```

---

## 8.3 Local canonical methods

A local canonical detached method remains owned by the artifact being built.

Its implementation may continue to be serialized by value according to the existing executable artifact model.

Do not convert all canonical detached methods to references in F01.

That would create self-resolution ordering and ownership problems beyond this patch.

---

## 8.4 Foreign canonical methods

For a foreign canonical detached method:

1. compute exact runtime callable identity;
2. verify canonical object identity;
3. convert callable to `StableCallableRef`;
4. verify owner project differs from current artifact project;
5. emit `DetachedMethodRef`;
6. do not recurse into the foreign method closure.

---

## 8.5 Noncanonical methods

If the method object is not the registered canonical detached object:

```text
normal method capture semantics apply
```

even if its metadata references a foreign callable.

This is mandatory.

F01 is not a general deduplication pass.

---

# 9. Capture API changes

The implementation audit should identify the narrowest API change that preserves original `ObjRef`.

Recommended direction:

```rust
fn capture_constant(
    &mut self,
    object: ObjRef,
) -> Result<ConstantId, ArtifactCaptureError>
```

dispatches to:

```rust
fn capture_method(
    &mut self,
    object: ObjRef,
    snapshot: MethodSnapshot,
) -> Result<ConstantRecipeV1, ArtifactCaptureError>
```

The method capture function should have access to:

- current artifact/project identity;
- runtime canonical detached-method table;
- stable callable conversion;
- existing constant graph cycle handling.

Do not spread foreign-reference detection across unrelated capture layers.

---

# 10. Stable callable conversion

## 10.1 Reuse canonical stable identity infrastructure

F01 must use the existing runtime/semantic conversion from runtime `CallableId` to `StableCallableRef`.

Do not manually reconstruct:

```text
owner name
+ selector text
+ side
```

from runtime objects.

The stable identity implementation must remain the unique encoding authority.

---

## 10.2 Conversion failure

If a canonical foreign method cannot be converted to stable callable identity, capture must fail closed.

Do not fall back to recursively capturing the foreign implementation merely because stable conversion failed.

That fallback would reintroduce the ownership bug.

The error should identify:

- runtime callable;
- owner project/module where available;
- reason stable identity could not be produced.

---

# 11. Materialization architecture

## 11.1 Resolution rule

Materializing:

```rust
DetachedMethodRef {
    callable: stable,
}
```

must:

1. convert `StableCallableRef` to the loaded runtime callable identity;
2. look up the canonical detached method object;
3. return that exact object;
4. fail if it does not exist.

Conceptually:

```rust
let callable = import_stable_callable(stable)?;
let method = vm
    .detached_method_objects
    .get(&callable)
    .copied()
    .ok_or(...)?;

return method;
```

---

## 11.2 No duplicate construction

The materializer must not:

- create a new method object;
- clone the foreign closure;
- synthesize a holder/selector method;
- reconstruct a closure from executable metadata.

The reference exists specifically to preserve canonical identity.

---

## 11.3 Load ordering

F01 should rely on the existing invariant that dependency executable state is installed before dependent materialization needs the reference.

If current artifact load order does not guarantee this, F01 must make the dependency ordering explicit.

Do not solve ordering by silently materializing duplicates.

---

## 11.4 Missing target

If the dependency callable exists semantically but its canonical detached method object is absent, materialization fails closed.

Recommended error class:

```text
artifact.missing-detached-method-target
```

or the repository's equivalent structured artifact error.

The diagnostic should include the stable callable identity.

---

# 12. Detached-method table interaction

The executable artifact already contains detached-method rows.

F01 must define the interaction between:

```text
PortableDetachedMethodV1
```

and:

```text
ConstantRecipe::DetachedMethodRef
```

## 12.1 Local rows

A local detached method row continues to bind:

```text
stable callable
    -> local embedded Method constant
```

and installs that object into the runtime canonical detached-method table.

## 12.2 Foreign references

A foreign reference constant does not define a new detached-method row for the foreign callable.

It consumes the dependency's already-defined row/object.

The dependent artifact must not claim ownership of the foreign detached callable.

---

# 13. Validation contract

Validation must distinguish local definitions from foreign references.

## 13.1 Embedded local method

For a locally owned detached-method row:

```text
method_constant
```

must still resolve to an embedded method recipe suitable for local canonical installation.

## 13.2 Foreign reference constant

A `DetachedMethodRef` may appear as an ordinary referenced constant in the dependent graph, but must not masquerade as the owning definition of a local detached-method row.

## 13.3 Required validation failures

Reject:

- malformed `StableCallableRef`;
- unresolved callable owner;
- reference to current artifact's own callable through foreign-reference recipe, unless explicitly supported by a later schema;
- duplicate/conflicting local detached-method definitions;
- detached-method row whose callable ownership disagrees with artifact project;
- foreign reference that resolves to a non-method runtime category;
- invalid section/reference index;
- cycles or reference shapes prohibited by existing constant graph rules.

---

# 14. Canonicalization changes

Current canonicalization logic may assume:

```text
detached row method_constant
    -> ConstantRecipeV1::Method
```

F01 must audit every such assumption.

Required result:

- local detached definitions still expose their closure/prototype where canonicalization needs it;
- foreign references are treated as external canonical objects;
- canonicalization does not try to promote a foreign method's embedded closure prototype because no embedded closure exists.

If canonicalization requires a local prototype only for executable image optimization, skip that operation for foreign references rather than reconstructing foreign implementation state.

---

# 15. Executable schema versioning

F01 must explicitly decide schema compatibility.

## 15.1 Bytecode ABI

Do **not** change bytecode ABI merely because `ConstantRecipe` gains a new tag.

Only change bytecode ABI if VM instruction encoding/semantics changes.

F01 should not require that.

---

## 15.2 Executable artifact schema

Audit:

```text
EXECUTABLE_SCHEMA_V1
```

and the tagged constant codec.

Determine whether an unknown recipe tag is already rejected in a way that means adding a new tag changes the schema vocabulary.

Likely outcomes:

### Option A — bump executable schema

Recommended if readers declaring schema V1 cannot safely claim to understand the expanded recipe vocabulary.

### Option B — additive compatible V1

Allowed only if the artifact versioning policy explicitly defines new tagged variants as backward-compatible and old readers have defined skip behavior.

Do not assume additive enum tags are compatible without verifying decoder policy.

---

## 15.3 Required compatibility tests

At minimum:

- new reader reads new artifact;
- new reader reads supported old artifact;
- old schema payload behavior is explicitly tested/documented;
- unknown recipe tag fails deterministically;
- schema mismatch reports an artifact compatibility error, not a runtime panic.

---

# 16. Error model

F01 should use structured artifact/capture/materialization errors.

Required categories conceptually include:

```text
ForeignDetachedMethodStableIdentityUnavailable
ForeignDetachedMethodTargetMissing
ForeignDetachedMethodOwnershipMismatch
ForeignDetachedMethodTargetCategoryMismatch
InvalidDetachedMethodRecipe
ExecutableSchemaUnsupported
```

Use existing repository error families where possible.

Do not introduce user-facing compiler diagnostics for conditions that are internal artifact integrity failures unless source input can directly cause them.

---

# 17. Security and hostile-artifact behavior

Foreign references cross an ownership boundary and must be validated defensively.

A malicious artifact must not be able to:

- resolve an arbitrary runtime object by guessed index;
- reinterpret a class/object as a method;
- create cross-project method aliases without a valid stable callable;
- bypass dependency/project ownership;
- cause unchecked indexing/panic during materialization.

Stable callable resolution plus canonical registry lookup must remain the only accepted path.

---

# 18. Required tests

## 18.1 Unit: foreign canonical capture emits reference

Fixture:

1. load dependency with a canonical detached method;
2. capture that exact method object while building another project;
3. inspect recipe.

Expected:

```text
DetachedMethodRef(stable callable)
```

and no recursive foreign closure capture.

---

## 18.2 Unit: local canonical method remains embedded

Fixture:

1. create/capture canonical detached method owned by current project.

Expected:

```text
Method { ... }
```

under the existing local ownership model.

---

## 18.3 Unit: noncanonical duplicate does not become reference

Create a distinct method object carrying equivalent callable metadata.

Expected:

```text
normal Method capture
```

not `DetachedMethodRef`.

This test is critical because it proves identity is based on actual canonical object identity rather than metadata equality.

---

## 18.4 Unit: missing foreign target fails

Encode or construct:

```text
DetachedMethodRef(stable_callable)
```

without installing the dependency canonical method.

Expected:

- deterministic artifact/materialization error;
- no duplicate synthesis;
- no panic.

---

## 18.5 Unit: wrong category fails

Attempt to resolve a stable reference whose runtime target is not a canonical detached method.

Expected:

- validation/materialization failure.

---

## 18.6 Round-trip identity

Run:

```text
capture
-> encode
-> decode
-> materialize
```

Expected:

```text
materialized ObjRef
    ==
dependency canonical detached-method ObjRef
```

Object identity, not just semantic equality, must be asserted.

---

## 18.7 Dependency source denied

Build dependency artifact.

Remove/deny dependency source.

Load dependent artifact containing a foreign detached-method reference.

Expected:

- materialization succeeds;
- no source initializer is requested;
- canonical dependency method is reused.

---

## 18.8 Multiple consumers

Two dependent projects reference the same dependency detached method.

Expected after load:

```text
consumer A reference
consumer B reference
dependency canonical method
```

all resolve to the same canonical runtime object.

---

## 18.9 GC durability

If detached method objects participate in GC/root relocation:

1. load dependency;
2. materialize dependent foreign reference;
3. trigger relevant GC/root movement;
4. resolve/use method again.

Expected:

- canonical registry remains valid;
- object identity semantics remain correct.

Use the repository's actual handle/GC invariants rather than assuming raw pointer stability.

---

# 19. `measure` regression gate

F01 exists partly because `packages/measure` exposed this artifact ownership defect.

The final F01 gate must reproduce the original failure shape.

## 19.1 Precondition

A dependency method used by the `measure` runtime test is represented by a canonical detached method object.

## 19.2 Build/capture

The `measure` artifact or test overlay captures that method object.

Expected:

```text
foreign canonical method
    -> DetachedMethodRef
```

not recursive closure capture.

## 19.3 Fresh-process test

Run the relevant Archon package test path in a fresh process with dependency source not required for method materialization.

Expected:

- no `MissingInitializer` caused by foreign closure capture;
- package test proceeds to its actual semantic/runtime assertions.

F01 is complete only when the original blocker is eliminated for the architectural reason above, not because source lookup was broadened.

---

# 20. Prohibited fixes

The following approaches are explicitly rejected.

## 20.1 Copy dependency source into the consumer capture environment

Rejected.

It hides the ownership bug and prevents reliable source-free artifact execution.

---

## 20.2 Fall back to recursive method capture when stable identity conversion fails

Rejected.

A canonical foreign method that cannot be referenced stably is an artifact error, not permission to duplicate foreign implementation state.

---

## 20.3 Identify canonical methods by selector/holder equality

Rejected.

Metadata equivalence does not establish object identity.

---

## 20.4 Serialize every detached method as a reference

Rejected for F01.

Local canonical methods are still owned by the current artifact and require a definition.

A future schema may generalize ownership differently, but this patch should be minimal.

---

## 20.5 Change source visibility or export rules

Rejected.

Executable referenceability does not alter language-level access.

---

## 20.6 Bump bytecode ABI without bytecode changes

Rejected.

Artifact constant schema and VM instruction ABI are separate compatibility domains.

---

# 21. File-level implementation map

The exact line numbers will move; use semantic anchors.

## `telos-compiler-artifact/src/executable/constant.rs`

Required:

- add portable detached-method reference recipe;
- encode/decode tag;
- validation-aware codec;
- documentation.

---

## `telos-compiler-artifact/src/executable/image.rs`

Required:

- relax/update detached-method validation assumptions;
- preserve strict validation for local definitions;
- validate foreign reference form where relevant.

---

## `telos-compiler-artifact/src/executable/module.rs`

Audit:

- `PortableDetachedMethodV1`;
- ownership semantics;
- whether any documentation assumes every row points to an embedded method recipe.

Likely no structural row change is necessary.

---

## `telos-core/src/artifact/capture.rs`

Primary implementation site.

Required:

- preserve originating `ObjRef`;
- detect exact canonical detached object;
- determine local/foreign ownership;
- emit stable foreign reference;
- prevent recursive foreign closure capture.

---

## `telos-core/src/artifact/materialize.rs`

Required:

- materialize `DetachedMethodRef`;
- resolve stable callable;
- retrieve canonical detached object;
- fail closed on missing target;
- avoid constructing duplicates.

---

## `telos-core/src/artifact/canonicalize.rs`

Required:

- audit `ConstantRecipeV1::Method` assumptions;
- distinguish embedded local definitions from foreign references;
- avoid trying to canonicalize foreign closure prototypes.

---

## Stable identity conversion modules

Audit only unless missing functionality is discovered.

Reuse existing callable stable identity conversion.

Do not introduce a new identity codec.

---

# 22. Implementation sequence

## F01.1 — codec inventory

Before changing schema:

1. enumerate `ConstantRecipeV1` tags;
2. inspect executable schema compatibility policy;
3. identify every exhaustive match over recipe variants;
4. identify every detached-method validation assumption.

Deliverable:

```text
recipe/schema change ledger
```

---

## F01.2 — preserve capture object identity

Modify capture plumbing so method classification has:

```text
original ObjRef
+ decoded/snapshotted method data
```

Add a unit test proving two distinct method objects with equivalent metadata remain distinguishable.

---

## F01.3 — canonical foreign classification

Implement helper conceptually equivalent to:

```rust
fn foreign_canonical_detached_method(
    &self,
    object: ObjRef,
    method: &MethodSnapshot,
) -> Result<Option<StableCallableRef>, CaptureError>;
```

Required logic:

1. derive exact callable;
2. look up canonical object;
3. compare identity;
4. compare project ownership;
5. convert to stable callable.

---

## F01.4 — add artifact recipe

Add and document the new portable recipe.

Update:

- encoder;
- decoder;
- debug/display if applicable;
- budget/validation decoding;
- exhaustive matches.

---

## F01.5 — capture reference emission

Emit the new recipe for verified foreign canonical detached methods.

Verify closure capture is not entered.

---

## F01.6 — materializer resolution

Add reference materialization using the existing canonical detached-method registry.

Add missing-target and wrong-category errors.

---

## F01.7 — canonicalization/validation

Update executable image validation and canonicalization.

Do not weaken local definition validation.

---

## F01.8 — compatibility decision

Finalize executable schema version behavior.

Update artifact documentation and compatibility tests.

---

## F01.9 — regression suite

Add all F01 tests.

Run targeted artifact tests before package tests.

---

## F01.10 — `measure` gate

Run the affected `measure`/Archon test path and verify the failure no longer follows the foreign closure/source capture path.

---

# 23. Parallel implementation boundaries

F01 can run in parallel with:

- C00 finalization;
- F02;
- F03;
- F04;
- F05;
- S01;
- S02 design;
- S05 inventory.

F01 should avoid editing static-body semantic artifact files unless necessary.

Potential shared-file conflicts:

| File | Likely other owner | Coordination |
|---|---|---|
| `capture.rs` | artifact/runtime fixes | F01 primary |
| `materialize.rs` | artifact/runtime fixes | F01 primary |
| executable constant codec | schema owners | F01 primary for this change |
| executable image validation | artifact schema | serialize merge |
| `canonicalize.rs` | artifact optimization | F01 primary for detached-method logic |

---

# 24. Acceptance criteria

F01 is complete only when all of the following hold.

## Identity

- foreign canonical method capture emits a stable reference;
- local canonical method remains locally owned;
- noncanonical method objects are not reference-folded;
- round-trip resolves to the exact dependency canonical object.

## Source independence

- foreign reference materialization requires no dependency source;
- capture does not recursively follow the foreign closure.

## Validation

- missing target fails closed;
- malformed reference fails closed;
- ownership mismatch fails closed;
- wrong target category fails closed.

## Compatibility

- executable schema behavior is explicit;
- bytecode ABI is unchanged unless actual bytecode changed;
- old/new artifact behavior is tested.

## Regression

- affected `measure` test no longer fails because of foreign method closure/source capture.

## Workspace safety

Relevant artifact/core tests pass, followed by workspace gates.

---

# 25. Required command gates

Use the repository's pinned toolchain.

At minimum:

```text
cargo +nightly-2026-07-10 test -p telos-compiler-artifact
cargo +nightly-2026-07-10 test -p telos-core
```

Then the relevant Archon/measure acceptance path.

Finally:

```text
cargo +nightly-2026-07-10 build --workspace --all-targets
cargo +nightly-2026-07-10 test --workspace --all-targets
```

Run repository-standard formatting and lint gates as required by CI.

Do not substitute a nonexistent root `scripts/test.sh` workflow.

---

# 26. Documentation requirements

Update executable artifact documentation to define:

1. embedded local method definitions;
2. foreign canonical detached-method references;
3. dependency load requirement;
4. canonical identity preservation;
5. schema/version compatibility.

The documentation must explicitly state:

> A foreign detached-method reference does not transfer implementation ownership to the referencing artifact.

---

# 27. Rustdoc obligations

New public/internal artifact recipe types and materialization errors must document:

- semantic meaning;
- ownership requirements;
- stable identity requirements;
- failure behavior;
- compatibility expectations.

If a helper proves canonical object identity, document that it compares actual canonical object identity and must not be replaced with metadata equality.

---

# 28. Completion evidence

The F01 implementation report should include:

```text
1. baseline commit
2. changed files
3. executable schema decision
4. before/after capture shape
5. unit test results
6. round-trip identity assertion
7. source-denied dependency test
8. measure regression result
9. workspace build/test result
```

It should explicitly show that the fix works because foreign canonical methods are referenced by stable identity, not because dependency source became available.

---

# 29. Handoff to later work

F01 provides a clean executable-artifact ownership model that later source-free static execution can rely on.

It does **not** itself publish static callable bodies.

Later A01 work will separately define semantic static-body transport.

The distinction is:

```text
F01
    runtime executable object identity

A01
    compile-time canonical static program transport
```

Both may use `StableCallableRef`, but they solve different problems and must keep separate schemas and compatibility decisions.

---

# 30. Definition of done

F01 is done when this end-to-end statement is true:

> When a project captures the canonical detached method object of a dependency, its executable artifact stores only the dependency callable's stable identity. In a fresh process, after dependencies are loaded, materialization resolves that identity to the dependency's existing canonical detached method object. No dependency closure implementation is copied, no dependency source initializer is required, no duplicate method object is constructed, and source-level visibility is unchanged.

That behavior must be proven by artifact-level tests and by the `measure` regression that motivated the work package.
