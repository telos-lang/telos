# Virtual exact Family integration — Ecom pricing path

Status: SOURCE-GROUNDED / DERIVED. This refines T0023 for the concrete `priceBatch` path; no implementation is authorized.

## Source path

`examples/ecom/src/stress.telos::priceBatch`:

    let policy = DiscountPolicy(1000, Money(0))
    let apply = &policy.apply(_)
    let mut total = Money(0)
    ...
    total = total.plus(apply(Money(...)))

The callable reference syntax uses one exact selector specification, `apply(_)`.

Semantic callable-reference analysis:
- analyzes `policy` once;
- builds `BehavioralFamilySpec::Exact(apply(_))`;
- resolves the current behavioral member and callable contract;
- records `CallableReferenceResolutionKind::BoundFamily`.

Semantic application analysis can retain a static single-member `FamilyApplicationSelection::Static` for the invocation shape/result while preserving live Family behavior.

## Current lowering

For a concrete exact bound Family with no trait invocation and no conditional member:
- `CallableReferenceLoweringSpec::MakeBoundFamily`;
- compiler evaluates receiver once;
- emits `Bytecode::MakeFamily { spec, kind=Exact }`.

At runtime `MakeFamily`:
1. reads the receiver `Value`;
2. captures the current dispatch world;
3. calls `acquire_exact_family_authority`;
4. validates that the exact selector currently exists and is accessible;
5. stores only selector/access/origin as `ExactFamilyAuthority`;
6. allocates `Object::Family` containing receiver + live authority.

The acquired authority does **not** retain the selected Method or acquisition world.

## Current invocation

Behavioral Family application intentionally does not lower through `InvokeResolvedAssociated`. It executes as a first-class callable through the Family object.

For an exact Family invocation, the VM:
1. captures the invocation-time dispatch world;
2. uses the retained selector;
3. looks up the current live binding for the receiver class;
4. applies conditional/trait logic where present;
5. rechecks access using the acquisition authority;
6. validates the selected method shape still admits the acquired selector;
7. enters the current selected method.

Thus a live exact Family is:

    acquisition-time authorization
    +
    invocation-time live selection

It is not a frozen bound method.

Existing runtime tests explicitly prove live Family behavior observes later replacements while frozen bound methods do not.

## Source-derived Ecom frequency

For one `priceBatch(N)` invocation on the written path:

    exact Family acquisitions = 1
    FamilyObject allocations  = 1
    Family invocations        = N
    exact live selector lookups >= N

The allocation count above is source/runtime-path derived, not a measured counter result.

For the 100,000 benchmark:
- one Family object is created;
- the Family live invocation path is entered 100,000 times.

Therefore T0023's performance value is not primarily removing one Family allocation. Its high-value role is removing the representation/dispatch boundary that prevents:
- `policy` from remaining a virtual Data value;
- `DiscountPolicy.apply` from becoming a guarded exact-inline region;
- input/result Money values from remaining leaf-resident.

## Current policy materialization barrier

ProductPlanner treats the receiver of `CallableReferenceTarget::Bound` as `UseContext::Value`.

For:

    let policy = DiscountPolicy(...)
    let apply = &policy.apply(_)

`policy` therefore has a whole-value use at acquisition. With no direct projections before that point, transparent-product policy rejects it as `NoProfitableVirtualUse`.

So T0023 must introduce a new virtual-safe use category:

    CallableCapabilityReceiver(acquisition_site)

when the capability itself is proven virtualizable.

Do not simply stop counting the use: acquisition still has runtime semantics.

## E003 prerequisite

`DiscountPolicy` has two logical components:

    0 basisPoints: Int
    1 minimum: Money

The nested `Money` is a direct nested constructor at nonzero flattened offset.

Once T0023 stops forcing `policy` materialization, this shape enters exactly the E003 coordinate case.

Therefore corrected child-relative coordinates are a hard correctness prerequisite for the intended virtual pricing receiver.

## First Ecom capability lane

Restrict initial T0023 pricing support to:

- `MakeBoundFamily`;
- `BehavioralFamilySpec::Exact`;
- one concrete nominal receiver;
- no conditional members;
- no trait/assumed/existential evidence;
- immutable local binding;
- invoke-only uses (plus normalized immutable aliases);
- no reflection/restriction/identity;
- no ordinary source closure capture;
- exact invocation operation/result type;
- receiver exact type known.

This matches the concrete `DiscountPolicy.apply` target and avoids general Family evidence lifetime.

## No-object acquisition validation

Virtualization cannot delete acquisition-time failure.

A new compiler/runtime seam is required conceptually:

    ValidateExactFamilyAcquisition {
        receiver_class_authority,
        selector,
        source_range
    }

It must execute at the original `&policy.apply(_)` point and perform the same:
- selector-exists check;
- access/viewer authorization;
- exact selector-domain authentication.

It must not freeze the selected method.

### Materialized receiver

The validation helper may reuse current receiver-class lookup directly.

### Virtual exact Data receiver

No backing Data object is semantically required merely to know the receiver's exact behavior class.

The virtual Data shape retains exact declaration/type authority. Validation can use the canonical runtime class for `DiscountPolicy` plus current dispatch world.

Do not materialize `policy` solely to call `Value::class`.

## Acquisition authority representation

For this first nonescaping lane, selector and acquisition source are compiler-known.

The access authority is lexical:
- current access class;
- module/package/project origin.

A source literal block compiled from the same lexical context retains its module and lexical class.

Therefore the compiler can treat the authority source as:

    AcquisitionAuthoritySource::LexicalCurrentFrame

provided qualification proves that every virtual-capability invocation executes in:
- the acquiring activation; or
- a compiler-synthesized fallback closure preserving the same lexical module/class authority.

General escaping/source-captured Families must retain concrete runtime authority/evidence and remain out of first scope.

If this lexical reconstruction is not proven for a lane, materialize/retain an explicit authority carrier instead of guessing.

## Invocation without a Family object

### Guarded exact-inline hit

Preferred hot path:

    virtual exact capability
      -> T0070 current-world target guard
      -> T0022 inline DiscountPolicy.apply
      -> receiver BindingId -> VirtualProductRef(policy)
      -> amount BindingId -> VirtualProductRef(Money)
      -> T0026 virtual Money result

This does not need an Object::Family or materialized policy.

The inline guard must validate the executable target/world authority required by T0070; acquisition validation and inline target validation are distinct events.

### Guard miss

On miss:
1. materialize `policy` only if the existing live resolver requires a receiver Value;
2. use the stored/reconstructable exact acquisition authority;
3. capture the current dispatch world;
4. execute the same exact Family live resolver / selected direct fallback;
5. bridge the materialized result back to caller virtual leaves if profitable.

A rare miss may allocate `policy`; correctness dominates miss-path allocation.

Do **not** allocate a FamilyObject merely to call the live resolver if the runtime helper can accept:
- receiver Value;
- selector;
- acquisition access/origin;
- call layout/environment.

## Semantic-while fallback boundary

`apply` is used inside semantic `while`.

The compiler's guarded `whileTrue` lowering also materializes fallback condition/body blocks. A compiler-only virtual capability must therefore be available to that fallback.

This is the callable-capability analogue of E010.

For the first exact pricing lane, compile the fallback body's `apply(...)` from virtual capability metadata rather than expecting an upvalue containing Object::Family.

The fallback must capture:
- the receiver representation (policy virtual leaves via synthetic product leaf upvalues);
- exact selector/operation as compiler metadata;
- any runtime acquisition authority not reconstructable from lexical context.

Because overridden `Block.whileTrue` can retain the body block, this representation must remain valid after the parent frame returns.

For the evidence-free exact lane, captured policy leaves + lexical authority + static selector are sufficient candidates; qualify this explicitly before relying on it.

Trait/conditional/assumed/existential Families require additional retained evidence and stay out of scope.

## Acquisition versus fallback materialization timing

Never defer the actual acquisition validation to the while fallback.

Canonical source acquires `apply` before entering the loop. Even if the loop executes zero times or the sacred Block path is never taken, a missing/inaccessible selector must fail at acquisition.

The virtual path must therefore validate before loop entry.

If a later fallback needs a concrete Family object, it must be constructed from already-acquired authority rather than reacquired in the later dispatch world. Otherwise acquisition semantics change.

The preferred first implementation avoids that object and invokes from the virtual capability authority directly.

## Live replacement semantics

Mandatory differential:

1. acquire virtual live exact Family while M1 exists;
2. publish/replace legal M2 after acquisition;
3. invoke capability;
4. observe M2/live behavior exactly as Object::Family would.

A frozen target from acquisition is incorrect.

Likewise, later removal/incompatibility must fail according to the canonical exact Family live resolver rather than silently call M1.

## Receiver virtual shape in DiscountPolicy.apply

After exact inline:

    policy.basisPoints
      -> policy leaf 0

    policy.minimum.minorUnits
      -> nested policy leaf path

The fast path needs no `DiscountPolicy` DataObject.

Branches returning original `amount` or a fresh discounted `Money` feed one T0026/T0147 result leaf destination.

The nested minimum path depends on E003-correct coordinates.

## Source-free boundary

The capability acquisition/application lowering authority survives semantic compilation/artifacts.

However, inlining `DiscountPolicy.apply` has the separate T0022 source-free body limitation:
- source-backed provider -> inline lane available;
- source-free general SourceBody -> selected live invocation fallback until a portable inline-body product exists.

T0023 can still remove or defer the Family object in a source-free consumer if the virtual capability/live resolver seam is available, but without inline body propagation it may need a materialized receiver at each live invocation or a cached materialized receiver.

That is a weaker win and must be measured separately.

## Profitability

For `priceBatch(100000)`:

Family object elimination alone:
- removes one object allocation.

Virtual capability + inline:
- removes up to 100,000 Family activation/live lookup boundaries on the guarded hit path;
- unlocks virtual `DiscountPolicy`;
- unlocks leaf-level `Money` input/result flow through `apply`.

Therefore attribute T0023 benefit to:
1. capability allocation avoided;
2. dispatch/live lookup avoided on inline hit;
3. receiver product materialization avoided;
4. downstream product propagation enabled.

Do not report those as one undifferentiated allocation win.

## Measurement additions

T0019/call attribution should record:

    callable_capability.acquisitions
    callable_capability.family_allocations
    callable_capability.exact_live_invocations
    callable_capability.live_lookup_count
    callable_capability.inline_hits
    callable_capability.inline_guard_misses
    callable_capability.receiver_materializations
    callable_capability.fallback_family_materializations
    callable_capability.synthetic_fallback_captures

For Ecom specifically correlate these with Money/DiscountPolicy product materialization sites.

## Implementation dependency for priceBatch

    C0-C4
      -> E003 fixed in C1
      -> T0019 attribution
      -> T0070 selected/direct seam
      -> T0022 exact inline
      -> T0023 exact virtual capability
      -> T0145 mutable total
      -> T0026 receiver/argument/result product propagation

T0023 and T0022 can stage independently, but the headline pricing result requires their composition.

No T0031 ABI change is required for the guarded inline hit path.
