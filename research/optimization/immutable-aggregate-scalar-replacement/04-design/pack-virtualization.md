# Pack virtualization — provisional architecture

Status: SOURCE-GROUNDED / DERIVED. Pack belongs to the immutable-product model, but its dominant optimization surfaces differ from Data/Tuple/Record.

## Semantic status

Pack is an authoritative recognized immutable product, distinct from Tuple and Record.

It has:
- an ordered positional lane;
- an ordered labeled lane;
- unique labels within the argument shape;
- exact recognized Pack type identity;
- ordinary data value laws;
- representation freedom.

Pack() is a distinct nullary immediate value, not Unit or empty Record.

The callable specification explicitly permits:
- fixed calls to use direct argument windows with no Pack allocation;
- expanded nonescaping argument shapes to remain virtual/segmented;
- rest capture to use a view where lifetime permits;
- captured/escaping Pack values to materialize.

This is already a language-level optimization contract.

## Three different Pack optimization problems

Do not model all Pack traffic as one VirtualProductKind extension.

### 1. Argument-shape transport

A call's semantic argument product is Pack-shaped, but ordinary fixed calls should not materialize a Pack.

Current Telos already implements much of this:
- fixed-shape calls use the ordinary Value argument window;
- dynamic expansion uses a private ArgumentPackBuilderObject;
- InvokePack consumes the builder's vectors and extends the call stack directly;
- it does not allocate a final Pack root merely to invoke the target.

This is argument-lowering/dispatch optimization, not local IASR.

### 2. Rest capture

A source rest parameter is an ordinary immutable Pack value.

Current bytecode method activation:
- copies the incoming argument window to Vec<Value>;
- rewrites fixed arguments;
- constructs one or two root Pack values for nonempty rest lanes.

Closure rest similarly copies the residual values and constructs a Pack.

The specification permits a view instead, but the current Pack slice representation only references an existing heap Pack root. It cannot point into a live activation window.

A true activation-backed rest view therefore needs lifetime/escape handling:
- nonescaping/read-only use may borrow the call window;
- escaping/returned/captured rest must materialize before the window disappears;
- mutation is irrelevant because Pack is immutable, but the backing Values must remain GC-rooted.

This is partial escape/materialization analysis specialized to argument windows.

### 3. First-class Pack values

Explicit Pack(...) construction creates an ordinary immutable Pack value.

Static Pack lowering uses BuildStaticPack and an AnonymousProductConstructionLoweringSpec.

Current ProductPlanner does not recognize Pack construction:
- VirtualProductKind has Data/Tuple/Record/Variant only;
- build_virtual_shape handles static Tuple and Record literals, but no AnonymousProductConstructionKind::Pack;
- Pack(...) is an UnqualifiedCall lowered specially by expr.rs.

First-class Pack scalar replacement is therefore currently absent.

## First-class Pack virtual representation

If later justified, use a Pack-specific shape rather than pretending Pack is Tuple:

    VirtualPackValue {
        exact_type
        positional_leaves
        labels
        labeled_leaves
    }

Labels are semantic shape metadata, not Value leaves.

The two lanes remain independent.

A static Pack with no expansions can be represented without a backing PackObject while:
- rawPositionalSize/rawLabeledSize answer from shape;
- constant rawPositionalAt/rawLabelAt/rawLabeledValueAt answer from metadata/leaves;
- exact type remains retained;
- whole-value boundaries materialize canonically.

Public Pack methods are ordinary Telos code over internal raw primitives. Optimize the proven raw structural operations or their exact inlined bodies, not selector spelling alone.

## Dynamic Pack construction

Dynamic Pack items and expansions have additional observable obligations:
- source expression evaluation order;
- duplicate-label detection;
- computed-label Symbol checks;
- star operand type/shape errors;
- lane contribution order.

ArgumentPackBuilderObject is private/unobservable, but its error timing is semantic.

Do not scalar-replace a dynamic Pack by collecting leaves while dropping duplicate detection or changing when an invalid contribution fails.

A future segmented virtual Pack can retain:
- ordered positional segments;
- ordered labeled segments;
- duplicate-detection state for dynamic labels;
- eventual materialization recipe.

That is a separate extension after static Pack evidence.

## Current materialization costs

Nonempty Pack root:
- guest heap arena insertion;
- Box<PackObject>;
- ProductStorage;
- ProductWords::Heap when storage exceeds two u64 words.

BuildStaticPack:
- allocates a temporary Vec<Value>;
- rebuilds/registers shape/layout/descriptor like static Tuple/Record;
- materializes exact type.

Dynamic Pack(...):
- allocates Box<ArgumentPackBuilderObject>;
- builder owns multiple Vecs and may allocate a HashSet at 8 labels;
- FinishPack transfers parts and allocates the final root Pack;
- finish_pack combines labeled values into the positional storage vector and builds/registers product metadata.

Pack slice:
- avoids copying ProductStorage;
- still allocates a Box<PackObject> slice object containing root reference and ranges.

EmptyPack is immediate and requires no object allocation.

## Rest-capture optimization ladder

Prefer incremental steps.

### R0 — discarded/unobserved rest

When semantic analysis proves the rest binding is absent/discarded and no runtime reflection requires it, do not build Pack merely to throw it away.

Preserve argument-shape acceptance and duplicate-label validation performed before activation.

### R1 — immediately expanded/forwarded rest

Represent rest as an internal argument-window/segment descriptor through the forwarding operation and avoid Pack root allocation.

The descriptor is compiler/runtime internal and must materialize if it becomes a language value.

### R2 — nonescaping rest view

Permit an activation-backed Pack view while the owning frame/window is live.

Requires explicit lifetime proof and GC rooting.

### R3 — general escaping rest

Materialize canonically. Do not introduce stack-backed language Pack handles that can outlive their frame.

## Relationship to IASR

IASR should include first-class Pack in its semantic architecture because Pack is a recognized immutable product.

However, the highest-value Pack work may be argument-window virtualization/rest escape analysis rather than generic leaf scalar replacement.

Keep ownership distinct:
- local first-class Pack elimination -> IASR/product optimizer;
- call argument builder/window fusion -> callable/argument lowering;
- rest capture/view -> call ABI + escape/lifetime analysis;
- physical Pack ProductStorage narrowing -> representation/layout work.

## Measurement

Before adding VirtualProductKind::Pack, measure:
- BuildStaticPack executions;
- FinishPack/root allocations;
- Pack slice allocations;
- PackBuilder allocations;
- rest Pack allocations by callable/site;
- immediately re-expanded Pack values;
- Pack raw operation frequencies;
- dynamic expansion label counts/duplicate checks;
- Pack ProductWords heap allocations.

A workload dominated by rest capture should not be used to justify generic local Pack scalar replacement.
