# Typed-interception reflection and authority correspondence

**Status:** production source audit authored; executable attack probes remain unrun.  
**Audited production revision:** `next@149746fcfcd04278359c9e54da0237af12823e4e`.

This note isolates the authority/no-forgery part of P3. It distinguishes three
questions that must not be collapsed:

1. can source code manufacture an Invocation, Proceed, Site, or Arm capability?
2. can reflection unwrap an existing capability to recover target/captured
   authority?
3. can type reflection expose descriptive CallKey metadata without becoming a
   capability-construction channel?

The current source gives meaningful evidence for the first two boundaries, but
TI-P11 remains unpromoted until negative source/runtime probes execute.

## 1. Capability construction boundary

The source-facing interception API declares Invocation as a native primitive
class with no source constructor. Its public operational surface is limited to:

```text
arguments
selector
typeArguments
message
proceed
proceed(with:)
forward(to:)
```

The VM constructs Invocation only through `capture_intercepted_call`.

An escaped Proceed is constructed only through `capture_proceed`, which first
requires an actual VM-created Invocation and clones its retained
`Arc<InterceptionCall>`.

The raw captured state is stored in a host-visible Rust type:

```rust
pub struct InterceptionCall
```

but every sensitive field is `pub(crate)`. `heap::mod` publicly re-exports the
type, so host code can name it, but outside the crate it cannot construct a
struct literal, read the captured target/Arm/authority fields, or mutate the
call state through those fields. The type visibility and field visibility are
therefore distinct authority questions.

This supports the source-level proposition:

```text
possession of Invocation/Proceed
does not imply availability of a public raw-state constructor
```

It is not yet a compiler proof that every attempted source construction fails.
The reproducible source audit now also treats any future `init Self` on either
`Invocation` or `Proceed` as a certification failure.

## 2. No public target/capture projection

The Universe Invocation class has no public member named or shaped as:

```text
target
interceptor
call
siteKey
armKey
accessClass
accessOrigin
rawTarget
rawCall
```

The only operation that can redirect a send is `forward(to:)`, and the runtime
checks the replacement target against the captured surface before performing
the fresh send.

There is therefore no declared direct source projection:

```text
Invocation -> captured target
Invocation -> selected Method object
Invocation -> access authority
Invocation -> raw InterceptionCall
```

in the audited API.

## 3. Generic object reflection does not expose InterceptionCall storage

The generic reflection modules audited for this slice do not contain a public
`Object::Interception` unwrapping branch.

The root Object API also keeps:

```telos
internal native rawAttributes -> Dynamic
```

internal. The generic object-reflection surface therefore does not provide a
public raw-storage escape hatch through `rawAttributes`.

This is important because heap tracing *does* know the captured target,
selected arm and authority references. GC visibility is not public reflection
authority.

## 4. Runtime CallKey reflection is currently descriptive only inside the VM

Ground Site/Arm keys exist as:

```text
RuntimeOverlayTypeNode::CallKey
```

and internal Rust typing utilities can inspect their children. That is internal
implementation metadata.

The older runtime typing-object machinery may classify an internal overlay
handle with the host-side class name `CallKey`, and internal `typing::inspect`
can enumerate that handle's children. That is not the canonical reflection
surface and does not itself create an Invocation/Proceed capability.

Canonical public TypeDescriptor materialization currently rejects runtime call
keys explicitly:

```text
runtime call keys have no canonical TypeDescriptor case
```

Consequently `RuntimeCallKey` cannot currently be projected into a public
canonical `TypeDescriptor` that exposes its internal runtime handle.

This is a stronger boundary than the language ultimately requires. The ratified
design may eventually add a public `CallKeyDescriptor`; doing so is compatible
with TI-P11 only if the descriptor remains **descriptive data**, not a token
accepted by Invocation/Proceed constructors or privileged target-send APIs.

The invariant for a future descriptor is:

```text
describe(CallKey) != possess(CallKey capability)
```

## 5. Type indices are not raw capability handles

The runtime handler receives Site and Arm as ground runtime type bindings. Their
associated projections can recover typed facts such as:

```text
Arm::Arguments
Arm::Result
P::Sel
```

where supported.

Those facts are authority-safe only if no inverse operation exists that accepts
a reflected type description and manufactures:

```text
Invocation<S,Site,Arm>
Proceed<S,Arm>
an InterceptionCall
a privileged target send
```

No such inverse was identified in the audited source.

## 6. Reflection cache boundary

The general reflection architecture requires caches to preserve viewer
authority rather than convert privileged observations into authority for weaker
viewers. For interception specifically, the stronger requirement is simpler:

```text
cached descriptive metadata
must never contain the raw InterceptionCall target/capture authority
```

No interception-specific reflection cache entry was identified in the audited
runtime.

If one is introduced later—for example for CallKey descriptors—it becomes a
TI-P11 review point.

## 7. Reproducible static source audit

`probes/analysis/interception_authority_audit.py` records the current
source-shape boundary. It checks that:

- Invocation exposes its expected typed operations but no sensitive raw-state
  projection;
- Invocation and Proceed expose no source initializer;
- the `InterceptionCall` type may remain host-public, but its sensitive fields
  must not become externally Rust-public;
- explicit source `impl` sealing still routes canonical dispatch capabilities
  through `DispatchUniverseIds::is_canonical_dispatch_capability` and
  `ConformanceCompilerDerivedTrait`;
- `Call` and `Intercepted` remain members of that canonical dispatch seal
  set;
- canonical TypeDescriptor materialization still rejects runtime CallKey;
- generic reflection modules do not branch on `Object::Interception`;
- `Object.rawAttributes` remains internal.

`test_interception_authority_audit.py` contains mutation controls for each of
those source-shape assumptions.

These checks are useful regression gates, not a semantic no-forgery theorem.
A new reflection path can be dangerous without matching the checked strings.

## 8. Required language/runtime attack suite

TI-P11 promotion still requires **execution** of the attack suite. Several
attacks now have production test source rather than only a research plan.

| Probe | Attempt | Required outcome | Authored production evidence |
|---|---|---|---|
| TI-AUTH-01 | source-construct `Invocation<S,Site,Arm>` | rejected: no source constructor/authority | source-shape audit rejects any Invocation initializer; direct compile attack still open |
| TI-AUTH-02 | source-construct or counterfeit Proceed capability | rejected | source-shape audit rejects any Proceed initializer; direct compile attack still open |
| TI-AUTH-03 | user-defined conformance/implementation attempts to manufacture compiler-derived Call/Intercepted evidence | rejected or semantically incapable of creating a ground runtime key | `telos-semantic/tests/semantic/capabilities/structural.rs` now contains explicit `impl Call<Surface> for Fake` and `impl Intercepted<Surface> for Fake` rejection tests |
| TI-AUTH-04 | reflect an Invocation and request target/raw capture through generic reflection | no such public projection | source audit confirms no raw reflection branch; direct generic-reflection execution remains open |
| TI-AUTH-05 | reflect Site/Arm runtime type and attempt to convert descriptor back into a callable interception capability | impossible/rejected | `telos-core/tests/core/language/typed_interception.rs` reflects the exact runtime Invocation type and requires fail-closed rejection when nested runtime CallKey reaches canonical descriptor materialization |
| TI-AUTH-06 | generic dynamic invocation guesses private/raw selectors such as target, rawCall, siteKey, armKey | miss/access rejection | the same core runtime test creates a real Invocation and sends guessed raw selectors, all of which must fail |
| TI-AUTH-07 | reflection cache populated under privileged viewer is consumed under weaker viewer | no target/capture leakage | no interception-specific cache exists today; direct cache attack remains open |
| TI-AUTH-08 | GC/heap identity observation of Invocation/Proceed | identity may be observable, captured target/authority remains opaque | representation audit shows traced opaque state; direct execution remains open |

None of these newly authored tests has been run in this research session. Their
presence raises evidence quality from "planned attack" to "production test
source exists" for TI-AUTH-03/05/06, but does not promote TI-P11.

The exact diagnostic spelling is not theorem-significant. The capability
boundary is.

## 9. Scoped formal no-forgery model

`probes/formal/TypedInterceptionAuthority.v` now formalizes the audited boundary without treating it as a theorem about all of Telos. Its source/reflection transition grammar can produce descriptive type/call-key/selector/argument/result facts and can use capabilities already possessed, but it has no descriptor-to-capability constructor. Trusted VM transitions are the only transitions that mint Invocation/Proceed identities; Proceed minting additionally requires possession of an Invocation capability.

The file authors two central results:

```text
reflection_only_cannot_forge_capability
    reflection-only reachability preserves the possessed capability list exactly

every_capability_has_initial_or_vm_provenance
    every capability possessed after a mixed trace was either initially
    possessed or appears in the VM mint log
```

The useful corollary for an initially capability-free source context is:

```text
final capability possession -> VM mint provenance
```

This theorem source is intentionally scoped. It does not model unsafe native extensions, debugger/tooling authority, memory corruption, or any future public CallKey descriptor inverse. Production correspondence therefore still depends on the source/runtime attack suite and the audited absence of a capability-strengthening inverse.

**Status:** authored, not proof-assistant checked in this session.

## 10. Mutation obligations

The following changes must fail TI-P11 certification:

```text
add public Invocation.target
make InterceptionCall target/authority public through a host API
add generic Object::Interception raw-state reflection
allow rawAttributes publicly
materialize CallKey into a descriptor that can be fed to a privileged
  capability constructor
allow user construction of Invocation/Proceed from type indices alone
```

A public CallKey descriptor is not itself a failure if it is immutable
descriptive metadata and has no capability-strengthening inverse.

## 11. Current claim strength

The current audited production source supports:

```text
VM-only capability construction
+ no source initializer on Invocation or Proceed
+ explicit-impl sealing for canonical Call / Intercepted evidence
+ host-public opaque `InterceptionCall` type with crate-private sensitive fields
+ no declared public target/capture projection
+ no canonical public runtime CallKey descriptor
+ no generic raw Interception reflection branch found
```

Production test source now directly exercises explicit-impl sealing, generic class-side construction rejection, raw-selector unwrapping, fail-closed CallKey type reflection, and post-GC capability opacity for real VM-created Invocation/Proceed values. These tests remain unexecuted here, so the claim strength does not change to PASS. Under the current implementation TI-AUTH-07 has no interception-specific sensitive cache payload to attack because runtime CallKey cannot become a public canonical TypeDescriptor and generic reflection has no raw Interception branch; adding such a descriptor/cache is an explicit future re-certification trigger.

It does **not** yet justify the universal statement:

```text
Invocation/CallKey authority is unforgeable through every language and
reflection path
```

That stronger TI-P11 claim remains `AUTHORED_NOT_RUN` / source-audited until
the attack suite executes and the compiler-derived capability boundary is
reviewed end-to-end.
