# Semantic contract — provisional IASR architecture

Status: SOURCE/NORMATIVE-GROUNDED. These are correctness constraints, not profitability policy.

## 1. Representation freedom

Transparent immutable products do not expose allocation identity merely by existing. The compiler may avoid, delay, split, or reconstruct their backing representation when every observable language operation remains equivalent.

Representation freedom is not effect freedom. A canonical representation path can execute guest code or raise even when the final allocation identity is unobservable.

## 2. Exact semantic identity

A virtual value must retain the exact semantic product identity required to reconstruct or reflect it:
- exact Data declaration and applied type;
- exact general variant identity where applicable;
- Tuple ordered/labeled topology;
- Record canonical field-key topology and exact structural type;
- phantom/generic arguments even when no payload leaf encodes them.

Never substitute physical layout equality for semantic identity.

## 3. Complete structural state

Data semantic value includes complete structural state, not merely the projectable source surface. Hidden/slot-only structural components remain part of equality/hash/sameness obligations where the language defines them as such.

IASR may omit a physical backing object, not semantic components.

## 4. Construction evaluation order

For currently executable Data construction, explicit arguments evaluate exactly once in source/call order before publication.

The authoritative NEXT model additionally specifies omitted defaults and body structural initializers. Those are not yet carried by the live Data AST/semantic constructor model. When implemented, IASR must preserve their canonical ordering and partial-initialization rules.

Tuple/Record literal expressions likewise preserve source expression/key evaluation order.

## 5. Publication

A lexical binding does not exist in its own initializer environment.

Virtual storage may be reserved early under compiler-private names, but the source binding is published only after initializer success. E011 shows this is required even for current direct constructor scalar replacement.

Mutable reassignment publishes a new semantic value only after all fallible RHS work is complete.

## 6. Rebinding versus mutation

A mutable binding to an immutable product is not a mutable product object.

Reassignment:

    x = Product(new leaves)

changes which immutable semantic value x denotes. Physical leaf storage may be reused, but semantic value/version identity changes.

Aliases that snapshot the previous value must not observe subsequent overwrites of reusable storage.

## 7. Exceptions and non-local control

No partially committed product value may become source-visible if construction/RHS evaluation raises or exits non-locally.

Private destination storage and staged mutable commits are the required mechanism.

Materialization itself must preserve failures from canonical constructors/representation adapters.

## 8. Represented Data

StorageRepresentation.initialize/read/write are ordinary Telos callables under the live runtime. Existing tests observe mutations and throws from them.

Therefore represented Data is effect-sensitive:
- do not skip initialize merely because final backing storage is avoided;
- do not skip read merely because the logical leaf value is already known;
- do not reorder adapter calls across observable source operations.

Current first-slice policy: reject represented Data virtualization unless an explicit effect-preserving bridge is used.

## 9. Equality, hash and exact sameness

For materialized Data, equality/hash/=== drive logical component reads. Represented slots can therefore run read adapters.

A structural result being derivable from virtual leaves is insufficient proof that the canonical operation is effect-independent.

For Tuple/Record, exact structural fast paths still require authority over dispatch/override semantics; selector spelling is not proof.

## 10. Reflection/type observations

Exact class/type observations that depend only on retained semantic identity may be answerable without materialization.

Any operation that canonically reads components, dispatches user code, or can fail for representation reasons requires separate proof.

## 11. Capture and lifetime

Source closure capture remains a representation boundary until T0152.

Compiler-synthesized deopt closures are also representation boundaries even though no source Block exists in the semantic AST. E010 demonstrates this for while.

A qualified leaf-upvalue bridge may preserve virtual representation across that synthetic boundary.

## 12. Control-flow joins

Joining values requires exact semantic compatibility on every reaching predecessor.

A predecessor that never reaches the join need not establish leaves.

Leaf transfers must happen before predecessor-local storage is released.

## 13. Materialization cache

A cached canonical aggregate belongs to one semantic virtual value/version.

Reusing physical leaf storage for a later value invalidates the cache relationship. It does not mutate an old materialized aggregate.

Leaf availability and cache existence are independent facts.

## 14. GC/root safety

Current Value-leaf virtualization inherits ordinary VM stack/upvalue tracing.

Any future raw/native scalar lane must provide precise root/non-root metadata rather than assuming every lane is a Value.

## 15. Artifact/separate compilation

Optimization facts must derive from canonical exported semantic authority, not source-only re-resolution.

Representation-sensitive facts such as represented Data components must survive source-free dependency loading and invalidate consumers when they change.
## Canonical construction validation

Current static product materialization performs defensive layout, mapping and physical-slot checks. Failures are internal runtime/compiler invariant errors.

IASR need not emit a backing aggregate only to replay those defensive checks when it consumes the same validated canonical lowering authority and stays within the admitted static shape.

Dynamic duplicate-label/key checks, expansion type checks, represented adapters and future Data initialization expressions are different: they are ordinary semantic/effectful operations and must be preserved at their source-defined point even if final storage is eliminated.
