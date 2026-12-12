# **Stable Tuples — structural typing, type algebra, and compiler specialization review**

## **1. Executive assessment**

The proposed direction is architecturally sound and represents a significant improvement over the existing Stable Tuple specifications. In particular, separating **structural component identity**, **successful lookup result typing**, and **runtime presence guarantees** is the right foundation for a powerful, statically typed ordered-product model.

The most important conceptual improvement in the proposal is that the compiler no longer needs to identify one particular component to derive a precise type for an operation. It can reason about the set of components that could satisfy an indexed access across all admissible inhabitants of a Tuple type.

That distinction allows Telos to support highly expressive open Tuple types without unnecessarily widening expressions to `Any`, `Dynamic`, or even `Self::Element`.

I reviewed the attached proposal against the Stable Tuple specifications in the specified `const-data` worktree, including the existing shape algebra, structural access rules, type-member normalization, public API, runtime intrinsic authority, and static evaluation model.

**My conclusion is that the proposal should be adopted with several substantive corrections.** There are soundness issues and underspecified interactions that need to be resolved before the revised specifications become implementation authority.

### **1.1. Summary of findings**

| Area                                                | Assessment                                                       | Priority |
| --------------------------------------------------- | ---------------------------------------------------------------- | -------- |
| Tuple and Pack semantic unification                 | Sound; preserve existing direction                               | Retain   |
| Behavioral members versus structural projections    | Sound separation                                                 | Retain   |
| Behavioral-first property precedence                | Desirable, but requires consistent generic resolution            | High     |
| Redefinition of `At<I>`                             | Major improvement; needs formal semantics                        | Critical |
| Presence analysis                                   | Correct direction; needs independently defined proofs            | Critical |
| Mandatory static-key specialization                 | Desirable; requires callable-level semantic authority            | Critical |
| Direct lane-relative projection                     | Sound under strict prefix-preserving subtyping                   | Critical |
| Dynamic computed-label inference                    | Existing specification admits an unsound construction case       | Critical |
| Symbol lookup result types                          | Correct and substantially more precise                           | High     |
| `first` and `last` source implementations           | Desirable; generic checking obligations remain                   | High     |
| Constant range typing                               | Correct for closed shapes; underspecified for open shapes        | Critical |
| Dynamic range typing                                | Unnecessarily imprecise for mixed Tuple shapes                   | High     |
| Uninhabited types and `Never`                       | Insufficiently specified                                         | High     |
| Union and generic receiver handling                 | Missing from proposal                                            | High     |
| Effect and error preservation during specialization | Insufficiently specified                                         | Critical |
| Static evaluation and runtime parity                | Existing architecture supports it; must extend checked authority | High     |
| Artifact validation and incremental reuse           | Requires additional semantic products                            | High     |

Several of these findings are not problems with the new proposal in isolation. They are existing weaknesses in the Stable Tuple specifications that become materially more dangerous once the compiler begins using shape information to eliminate bounds checks, bypass dispatch, or emit unchecked structural projections.

## **2. The correct conceptual foundation**

### **2.1. Four distinct layers of semantics**

The proposal identifies three mechanisms:

1. Behavioral members.
2. Structural component projections.
3. Lookup operations.

This is correct at the source-language level. Internally, however, I would establish four distinct layers, because lookup operations themselves produce semantic knowledge that needs to exist independently of callable resolution and lowering.

The shape calculus is shared semantic infrastructure. It determines what the compiler knows without prescribing one particular physical implementation.

This separation is essential to avoid turning the compiler into a collection of special cases for expressions such as `t[0]`, `t.first`, or `t.get(#name)`.

All of those expressions should consume one coherent Tuple shape algebra.

### **2.2. Structural identity is stronger than result-type identity**

Consider:

```
type A = (Int, *: String, ready: Bool)
type B = (Int, *: String, name: String)
```

For `A`, index `1` can produce either a positional `String` or the labeled `Bool`.

For `B`, index `1` can produce either a positional `String` or the labeled `String`.

Consequently:

| Property                    | `A` at index 1    | `B` at index 1 |
| --------------------------- | ----------------- | -------------- |
| Successful result type      | `String \\| Bool` | `String`       |
| Presence                    | Guaranteed        | Guaranteed     |
| Unique fixed component      | No                | No             |
| `.1` permitted              | No                | No             |
| `[1]` permitted             | Yes               | Yes            |
| Bounds check required       | No                | No             |
| Runtime component selection | Potentially       | Potentially    |

The second example is especially important.

Even when every possible component has **exactly the same type**, it does not follow that the compiler knows the component's identity.

```
let b: (Int, *: String, name: String) = ...

b[1]   // String
b.1    // Structural access error
```

A normalization result of `String` is not sufficient evidence to authorize `GetTupleSlot`.

This validates the proposal's central distinction and demonstrates why `At<I>` must no longer serve as structural projection authority by itself.&#x20;

Pasted text.txt



### **2.3. Semantic precision must not depend on optimization**

I strongly agree with making constant-key specialization mandatory semantic behavior.

There is a fundamental difference between these two statements:

- The optimizer may implement `t[0]` more efficiently.
- The semantic analyzer determines that `t[0]` has type `Int`.

The second statement changes the set of valid Telos programs.

```
let t: (Int, String) = ...

let n: Int = t[0]
```

Under the existing broad subscript signature, this assignment could fail type checking because the result is `Int | String`. Under the proposed model, it succeeds.

Therefore, specialization of the result type belongs to the language's normative typing rules. It must work regardless of:

- Debug or release compilation.
- Optimization level.
- Whether a native intrinsic is enabled.
- Whether the receiver is scalar-replaced.
- Whether the callable body is available locally or imported from a semantic artifact.
- Whether the expression is ultimately evaluated statically or at runtime.

Physical optimization is permitted to exploit semantic precision. It must not be responsible for establishing it.

# **3. Structural Tuple types need a rigorous mathematical interpretation**

Before specifying `At<I>`, I would formalize the underlying Tuple shape model more explicitly than the current `02-tuple-type-shape-and-open-lanes.md` does.

## **3.1. Canonical shape**

A concrete, non-symbolic Tuple type can be represented by four components:

```
struct TupleShape {
    positional_prefix: Vec<TypeId>,
    positional_tail: LaneRemainder,

    labeled_prefix: Vec<LabeledType>,
    labeled_tail: LaneRemainder,
}

struct LabeledType {
    label: CanonicalSymbol,
    ty: TypeId,
}

enum LaneRemainder {
    Closed,
    Typed(TypeId),
    Unconstrained,
}
```

This is a conceptual representation, not necessarily a replacement for the existing compact `TupleType` store.

Consider the type:

```
type T = (
    Int,
    String,
    *: Float,
    name: Symbol,
    ready: Bool,
    **: Bytes,
)
```

Its structural interpretation is:

Positional lane

**Int**

Required

**String**

Required

**Float ...**

0 or more

Labeled lane

**name: Symbol**

Required

**ready: Bool**

Required

**label: Bytes ...**

0 or more

Minimum total arity

**4**

Maximum total arity

**Unbounded**

The following properties must hold for every successfully constructed inhabitant of `T`:

1. The first two positional entries have types `Int` and `String`.
2. Every additional positional entry satisfies `Float`.
3. The first two labeled entries have exactly the labels `#name` and `#ready`, in that order.
4. Additional labeled entries have types satisfying `Bytes`.
5. Additional labels cannot duplicate either fixed label or one another.
6. All positional entries precede all labeled entries in the total-order indexing domain.

These are not merely descriptive properties. They are the premises from which the compiler derives safe direct projections.

## **3.2. The labeled lane is an ordered row with exclusions**

An important implicit property of:

```
(name: String, **: Bool)
```

is that its open labeled remainder excludes `#name`.

Conceptually, its structure is:

```
fixed:
    #name : String

remainder:
    zero or more unique (Symbol, Bool) entries
    excluding #name
```

The remainder cannot introduce a second `#name` entry.

This exclusion is what makes the following result exact:

```
t[#name]       // String
t[#anything]   // Bool, if present
```

Without the uniqueness and exclusion rule, `t[#name]` might theoretically produce either `String` or `Bool`, depending on duplicate-label resolution semantics.

The existing specifications already prohibit duplicate labels. I would make the resulting **implicit negative label constraint** an explicit part of the type algebra, rather than treating uniqueness solely as a runtime construction invariant.

This matters particularly for structural subtyping, label lookup, variadic substitution, construction by expansion, and future type-level operations over labeled lanes.

## **3.3. Required entries are prefixes, not merely required members**

This is a critical invariant.

Consider:

```
type T = (name: String, **: Bool)
```

For the compiler to lower `t.name` directly to `Labeled(0)`, it is not sufficient to know that every inhabitant has a `#name` label somewhere.

It must know that `#name` is always the **first labeled entry**.

These are fundamentally different structural typing models:

| Model                     | Guarantee                                                          |
| ------------------------- | ------------------------------------------------------------------ |
| Unordered structural row  | A particular label exists somewhere                                |
| Ordered structural prefix | A particular label exists at a particular lane-relative coordinate |

Telos Tuple must implement the second model.

This is precisely where Tuple differs from Record. A Tuple with labels is not an unordered structural record augmented with integer indexing. Its ordered topology is part of the type.

# **4. Structural subtyping and direct projection soundness**

## **4.1. Subtyping must preserve structural coordinates**

The existing `02-tuple-type-shape-and-open-lanes.md` establishes ordered-product subtyping, fixed required entries, and typed open remainders. That direction is correct, but the invariant needed for unchecked structural projection should be made normative.

For every subtype relation:

```
S <: T
```

and every fixed slot proven by `T`, every admissible inhabitant of `S` must contain a compatible component at the same lane-relative coordinate.

Formally, if the supertype proves:

```
T ⊢ Labeled(i) : V
```

then every admissible subtype must preserve that component's label and satisfy:

```
S ⊢ Labeled(i) : W
W <: V
```

The same rule applies to positional components.

### **Valid relations**

```
(Int, String)
    <: (Int, *: Any)

(name: String, enabled: Bool)
    <: (name: String, **: Bool)

(Int, String, name: Symbol)
    <: (Int, *: String, name: Symbol)

(Int, name: String, enabled: Bool)
    <: (Int, name: String, **: Bool)
```

### **Invalid relations**

```
(enabled: Bool, name: String)
    </: (name: String, **: Bool)

(String, Int)
    </: (Int, *: Any)

(name: String, enabled: Int)
    </: (name: String, **: Bool)
```

The first invalid relation is particularly important: both shapes contain `#name`, but its ordinal within the labeled lane differs.

Accepting that relation would make this lowering unsound:

```
let t: (name: String, **: Bool) = ...

t.name
```

```
GetTupleSlot {
    lane: Labeled,
    index: 0,
}
```

If a reordered subtype were admissible, that instruction could read `enabled: Bool` while the checker claims it returns `String`.

The issue is not merely inaccurate inference. It could violate runtime type safety, particularly after further specialization eliminates type assertions or selects an unboxed representation.

## **4.2. Lane-specific subtype algorithm**

For ordinary non-symbolic Tuple shapes, each lane should be checked independently.

Given a source lane and target lane:

```
Source = fixed_source ++ source_tail
Target = fixed_target ++ target_tail
```

The checker must establish:

1. The source guarantees at least the target's fixed-prefix length.
2. Every corresponding required component is covariantly type-compatible.
3. In the labeled lane, corresponding fixed labels are identical.
4. Every source component beyond the target prefix satisfies the target remainder.
5. Every possible source remainder component satisfies the target remainder.
6. A closed target remainder admits no additional source components.

Conceptually:

```
fn is_lane_subtype(source: &Lane, target: &Lane) -> bool {
    if source.fixed.len() < target.fixed.len() {
        return false;
    }

    for (s, t) in source.fixed.iter().zip(&target.fixed) {
        if s.label != t.label {
            return false;
        }

        if !is_subtype(s.ty, t.ty) {
            return false;
        }
    }

    let source_extras = &source.fixed[target.fixed.len()..];

    match target.tail {
        Closed => {
            source_extras.is_empty()
                && source.tail.is_effectively_closed()
        }

        Typed(bound) => {
            source_extras.iter().all(|e| is_subtype(e.ty, bound))
                && source.tail.is_bounded_by(bound)
        }

        Unconstrained => true,
    }
}
```

This algorithm assumes the ordinary fixed-prefix-plus-optional-remainder representation. Symbolic generic lanes require the existing variadic constraint-solving machinery.

## **4.3. A powerful consequence: stable projection under type widening**

Consider:

```
type Concrete = (Int, Float, name: String, ready: Bool)
type Abstract = (Int, *: Any, name: String, **: Any)
```

Given the subtype relationship:

```
Concrete <: Abstract
```

the following structural facts survive widening:

```
Positional(0) : Int
Labeled(0)    : String
```

But the following exact facts are lost:

```
Positional(1) : Float
Labeled(1)    : Bool
total size    : 4
```

This is excellent for compiler specialization. The compiler does not need the exact concrete Tuple type to emit a direct component projection. It only needs an appropriate structural lower bound.

This distinction should be preserved throughout the semantic store, runtime type relations, generic constraint solver, artifact validation, and optimizer.

# **5. Critical existing soundness issue: computed labels and ordered expansion**

This is one of the most important issues I identified in the current specifications, independently of the proposed amendments.

## **5.1. Unknown computed labels cannot arbitrarily become trailing remainders**

The current `02-tuple-type-shape-and-open-lanes.md` correctly identifies a current implementation defect: a computed runtime label can be misclassified as an unlabeled positional element.

Its proposed correction is to widen unknown computed labels into a labeled remainder, possibly combined with statically fixed labeled entries.

That correction is necessary, but it is **not sufficient to preserve ordered-prefix semantics**.

Consider this conceptual construction:

```
let key: Symbol = ...

let t = (
    [key]: true,
    name: "Altun",
)
```

Suppose `key` evaluates to `#enabled`.

The actual labeled lane is:

```
Labeled(0) = #enabled : Bool
Labeled(1) = #name    : String
```

The checker cannot infer:

```
(name: String, **: Bool)
```

because that type means:

```
Labeled(0) = #name : String
```

That is not the actual structure.

Consequently:

```
t.name
```

could be compiled as `Labeled(0)` while returning the Boolean value associated with `#enabled`.

This would be a direct type-soundness violation.

## **5.2. The same problem applies to positional and labeled expansion**

Consider:

```
let xs: (*: String) = ...

let t = (*xs, 42)
```

The following inferred type would be incorrect:

```
(Int, *: String)
```

That type promises an `Int` at positional coordinate zero.

However, when `xs` is nonempty:

```
Positional(0) = String
```

Similarly:

```
let fields: (**: Bool) = ...

let t = (**fields, name: "Altun")
```

cannot generally infer:

```
(name: String, **: Bool)
```

The fixed label comes after an unknown number of preceding labeled entries.

## **5.3. Correct conservative inference with the existing shape algebra**

Without introducing a richer Tuple type representation, the checker must conservatively widen everything after the first unknown-length contribution in the affected lane.

| Construction               | Unsound inference          | Sound conservative inference |
| -------------------------- | -------------------------- | ---------------------------- |
| `([key]: true, name: "A")` | `(name: String, **: Bool)` | `(**: Bool \\| String)`      |
| `(name: "A", [key]: true)` | —                          | `(name: String, **: Bool)`   |
| `(*xs, 42)`                | `(Int, *: String)`         | `(*: String \\| Int)`        |
| `(42, *xs)`                | —                          | `(Int, *: String)`           |
| `(**fields, name: "A")`    | `(name: String, **: Bool)` | `(**: Bool \\| String)`      |
| `(name: "A", **fields)`    | —                          | `(name: String, **: Bool)`   |

The first computed-label case assumes successful construction, with duplicate labels rejected according to the existing semantics.

More generally, once an unknown-length contribution obscures a lane's required prefix, subsequent entries cannot become part of that fixed prefix merely because their types or labels are statically known.

### **Recommended inference rule**

```
While assembling each lane:

1. Append exact contributions to its fixed prefix.

2. On the first unknown-length or unknown-label contribution
   that cannot be represented as a fixed entry:
       open the corresponding lane remainder.

3. After opening that remainder:
       merge subsequent contributions into its payload bound,
       unless exact symbolic concatenation can be retained.

4. Never move a later entry before an earlier contribution
   to make the inferred shape more convenient.
```

Both lanes are processed independently. An unknown-length positional expansion does not invalidate the fixed prefix of the labeled lane.

## **5.4. Should Telos support fixed suffixes in the future?**

A richer type algebra might express:

```
(*: String, Int)
```

as a positional sequence consisting of an arbitrary number of strings followed by one required integer.

Likewise, a labeled lane might contain an arbitrary labeled segment followed by a guaranteed named entry.

This would make constructions such as:

```
(*xs, 42)
```

significantly more precise:

```
first → Option<String | Int>
last  → Option<Int>
```

It would also require substantially more sophisticated reasoning about:

- Subtyping of variadic sequence patterns.
- Fixed prefix and suffix interactions.
- Generic lane concatenation.
- Multiple variadic segments.
- Stable label coordinates.
- Slicing and membership.
- Canonicalization and runtime type recipes.

The current Stable Tuple specifications describe each lane as a fixed required prefix followed by one remainder. I would **not extend the public shape algebra in this implementation milestone**.

Instead, preserve exact symbolic variadic concatenation internally where available and use sound conservative widening where the resulting shape cannot be expressed by the existing proper Tuple type.

The internal variadic lane IR retained by specification `03` provides a natural foundation for richer symbolic reasoning later.

# **6. Redefining&#x20;**`At<I>`**&#x20;correctly**

## **6.1. Normative semantics**

The current `05-tuple-type-member-algebra.md` states:

> `At<I>` projects the exact total-order component type at compile-time integer index `I`.

It additionally allows the operation to remain symbolic when an open remainder obscures the addressed coordinate, or to be rejected when the index is out of bounds.

I agree with replacing this definition.

The revised normative definition should be:

> For a Tuple type `T` and a compile-time integer `I`, `T::At<I>` denotes the canonical least upper bound of the types of all values that may be successfully returned by total-order integer lookup at index `I` on an inhabitant of `T`.

Let \\(\llbracket T\rrbracket\\) denote the set of values inhabiting `T`.

Then:

\\[ \operatorname{At}(T,I) = \bigsqcup \left\\{ t[I]\ \middle|\ t\in\llbracket T\rrbracket,\\; I\text{ is valid for }t \right\\} \\]

Here the join represents the type of the successful values, not the values themselves as compile-time constants.

In the absence of any successful result, the join is `Never`.

This definition establishes several useful properties.

| Property                            | Required relationship                             |
| ----------------------------------- | ------------------------------------------------- |
| Result bounded by element type      | `T::At<I> <: T::Element`                          |
| Covariance under receiver subtyping | If `S <: T`, then `S::At<I> <: T::At<I>`          |
| Empty successful-result domain      | `T::At<I> = Never`                                |
| Fixed component                     | `At<I>` equals the proven component's static type |
| Multiple candidates                 | `At<I>` is their canonical type join              |
| Unknown coordinate presence         | Does not require widening the successful payload  |

The subtype relationship is particularly important for generic soundness.

If a more specific Tuple type cannot produce lookup results outside the results admitted by its supertype, `At<I>` remains a monotonic type operation.

## **6.2. Presence and result type remain orthogonal**

Define lookup presence independently:

\\[ \operatorname{Presence}(T,I)= \begin{cases} \text{Guaranteed} & \text{if all inhabitants admit }I\\\ \text{Impossible} & \text{if no inhabitant admits }I\\\ \text{Conditional} & \text{otherwise} \end{cases} \\]

For ordinary inhabited Tuple shapes:

```
type A = (Int, String)
type B = (*: String)
type C = ()
```

we have:

| Query      | Payload type | Presence    |
| ---------- | ------------ | ----------- |
| `A::At<0>` | `Int`        | Guaranteed  |
| `A::At<5>` | `Never`      | Impossible  |
| `B::At<0>` | `String`     | Conditional |
| `B::At<5>` | `String`     | Conditional |
| `C::At<0>` | `Never`      | Impossible  |

Notice that `B::At<5>` is `String` even though a particular runtime Tuple may contain fewer than six elements.

This is exactly the appropriate interpretation of a successful-result type.

## **6.3. Positive integer analysis**

The canonical total-order type pattern is:

```
P₀ P₁ ... Pₚ₋₁
P_tail*
L₀ L₁ ... Lₗ₋₁
L_tail*
```

Where:

- `P` represents required positional entries.
- `L` represents required labeled entries.
- Each tail represents zero or more entries of its corresponding payload type.
- A closed tail contributes no entries.

For a known non-negative index, the checker determines every fixed component or remainder segment that could occupy that index.

Consider:

```
type T = (Int, *: String, ready: Bool)
```

Its possible inhabitants include:

Positional remainder length = 0

0

Int

1

Bool

Positional remainder length = 1

0

Int

1

String

2

Bool

Positional remainder length = 2

0

Int

1

String

2

String

3

Bool

Positional remainder length = 3

0

Int

1

String

2

String

3

String

4

Bool

Index 1 always exists, but it can identify either a String remainder entry or the required labeled Bool.

The exact successful-result types are:

```
T::At<0> = Int

T::At<1> = String | Bool
T::At<2> = String | Bool
T::At<3> = String | Bool
...
```

Presence is determined separately.

```
At index 0:
    Guaranteed

At index 1:
    Guaranteed

At index 2 and above:
    Conditional
```

The minimum arity is two. The maximum is unbounded.

The proposal's examples are correct here.&#x20;

Pasted text.txt



## **6.4. Negative integer analysis**

Negative indexing must be analyzed from the end of the shape.

For:

```
type T = (Int, *: String, ready: Bool)
```

the end-relative type pattern is conceptually:

```
Bool
String*
Int
```

Therefore:

```
T::At<-1> = Bool

T::At<-2> = Int | String

T::At<-3> = Int | String

...
```

At `-1`, the fixed labeled component is directly identifiable as `Labeled(0)`.

The arbitrary positional tail does not prevent that proof.

This is a very useful optimization opportunity:

```
t[-1]
```

can lower directly to the fixed labeled slot even though the receiver's total runtime arity is unknown.

It does not need to calculate `size - 1`.

## **6.5. Implementation algorithm without enumerating possible shapes**

The compiler should not enumerate possible Tuple lengths. That would be unnecessary and potentially disastrous for semantic-query budgets.

Instead, model the canonical shape as a sequence of segments:

```
enum ShapeSegment {
    Fixed {
        slot: TupleSlotCoordinate,
        ty: TypeId,
    },

    Repeat {
        lane: TupleLane,
        ty: TypeId,
    },
}
```

Each fixed segment contributes exactly one entry. Each repeat contributes any non-negative number of entries.

For positive lookup, traverse segments forward. For negative lookup, traverse them in reverse.

Maintain:

```
minimum number of preceding entries
maximum number of preceding entries
```

The maximum is either finite or unbounded.

A fixed segment is a candidate when the requested index can coincide with its preceding-entry count. A repeat segment is a candidate when some admissible repeat length can place an entry at that index.

Collect the types of those candidates and normalize their join.

The following conceptual Rust illustrates the approach:

```
fn analyze_lookup(
    shape: &TupleShape,
    key: IntegerIndex,
) -> TupleLookupResult {
    let distance = key.distance_from_selected_end();
    let segments = shape.segments_in_direction(key.direction());

    let cardinality = shape.cardinality();
    let presence = cardinality.classify_index(distance);

    let mut candidates = CandidateSet::new();
    let mut preceding = ArityInterval::exact(0);

    for segment in segments {
        match segment {
            ShapeSegment::Fixed { slot, ty } => {
                if preceding.contains(distance) {
                    candidates.add_fixed(slot, ty);
                }

                preceding = preceding.add_exact(1);
            }

            ShapeSegment::Repeat { lane, ty } => {
                if distance >= preceding.min
                    && segment.can_contain_entries()
                {
                    candidates.add_repeat(lane, ty);
                }

                preceding = preceding.add_remainder(segment);
            }
        }
    }

    TupleLookupResult {
        payload: candidates.join_types(),
        presence,
        projection: candidates.guaranteed_unique_fixed_slot(presence),
    }
}
```

A production implementation can avoid scanning unrelated entries in common cases and need not allocate a temporary segment vector.

For the existing fixed-prefix-plus-remainder algebra:

- Closed Tuple lookup can generally use direct indexed access.
- Open Tuple lookup can be implemented in time proportional to relevant fixed entries and candidate-type joins.
- Computational cost does not need to grow with the magnitude of the integer key.
- No symbolic expansion into thousands of hypothetical components is necessary.

The algorithm should also use checked or saturating index arithmetic where appropriate. For negative indices, avoid directly computing `abs(I)` in a signed integer representation that cannot represent the absolute value of its minimum integer.

# **7. A more rigorous lookup evidence model**

The proposed internal representation is:

```
struct StaticTupleLookup {
    result_type: TypeId,
    presence: LookupPresence,
    projection: Option<TupleSlotCoordinate>,
}
```

This is a good starting point.&#x20;

Pasted text.txt



However, I would strengthen it in three ways.

## **7.1. Separate the query result from the checked expression product**

A shape-analysis query should establish facts about a Tuple type and a key. It should not determine which public operation was invoked.

```
pub struct TupleLookupFacts {
    pub payload_type: TypeId,
    pub presence: LookupPresence,
    pub fixed_slot: Option<TupleSlotCoordinate>,
}

pub enum LookupPresence {
    Guaranteed,
    Conditional,
    Impossible,
}
```

A checked expression then combines those facts with the resolved operation and its semantic contract.

```
pub struct CheckedTupleAccess {
    pub owner_form: TypeId,
    pub authority: TupleAccessAuthority,
    pub key: CheckedTupleKey,
    pub facts: TupleLookupFacts,
    pub expression_type: TypeId,
}

pub enum TupleAccessAuthority {
    StructuralProjection,

    CanonicalCallable {
        callable: CallableId,
        operation: TupleLookupOperation,
    },
}

pub enum TupleLookupOperation {
    IntegerAt,
    IntegerSubscript,
    SymbolGet,
    SymbolSubscript,
}
```

The distinction between `payload_type` and `expression_type` is necessary.

For example:

```
t[0]      // Int
t.at(0)   // Option<Int>
```

Both operations may share the same underlying shape facts:

```
payload_type = Int
presence     = Guaranteed
fixed_slot   = Positional(0)
```

But they are not interchangeable expressions.

The raising subscript returns a value directly. `at` returns an `Option`.

The canonical callable identity is also indispensable for runtime intrinsic selection and semantic artifact validation.

## **7.2. Unresolved is not the same as conditional**

A generic Tuple subject may not yet have a sufficiently resolved shape.

Conceptually:

```
impl<***Es> Tuple<***Es> {
    first -> Option<Tuple<***Es>::At<0>>
        = self.at(0)
}
```

When checking this implementation generically, the compiler may not know:

```
payload_type = ?
presence     = ?
fixed_slot   = ?
```

This must not automatically become:

```
payload_type = Any
presence     = Conditional
fixed_slot   = None
```

The generic receiver may eventually specialize to a closed, nonempty Tuple. Replacing the unresolved `At<0>` projection with `Any` loses the dependent relationship between the receiver and the result.

I recommend distinguishing the normalization state from the lookup presence state:

```
enum TupleLookupAnalysis {
    Resolved(TupleLookupFacts),

    Symbolic {
        subject: TypeId,
        key: SymbolicLookupKey,
        payload_projection: TypeId,
    },
}
```

`Conditional` should mean that the actual admitted receiver domain includes both successful and unsuccessful lookups.

`Symbolic` means the compiler has not yet resolved the domain sufficiently to decide.

These are not equivalent.

## **7.3.&#x20;**`Never`**&#x20;must not become an accidental presence proof**

The proposal correctly suggests:

```
()::At<0> = Never
```

But it needs to account for uninhabited structural types.

Consider:

```
type A = (*: Never)
type B = (Int, *: Never)
type C = (Never, String)
```

Under the ordinary interpretation of `Never` as the bottom type:

- `A` has only the empty Tuple as a possible inhabitant.
- `B` has no possible additional positional entries.
- `C` has no normally constructible inhabitant at all.

This has consequences.

```
(*: Never)
```

is extensionally equivalent to an empty positional lane. A typed remainder of `Never` cannot contain an actual value.

I would recommend normalizing effectively empty remainders during canonical shape analysis:

```
Typed(Never) → effectively Closed
```

Whether this equivalence is also used for canonical type interning must be decided consistently with Telos's type identity and reflection semantics. If the language preserves the syntactic distinction for reflection, lookup analysis must still recognize the impossibility of a nonempty `Never` remainder.

The fixed `Never` case is different:

```
(Never, String)
```

does not denote an ordinary two-element inhabitable Tuple.

One must avoid the logical error of interpreting universal presence over an empty inhabitant set as practical authorization for unchecked executable operations.

A suitable initial implementation can conservatively handle uninhabited subjects through existing bottom-type machinery, rather than treating them as normal inhabited Tuple shapes.

# **8. Static Symbol lookup — correct direction, but make it algebraic**

## **8.1. The dynamic result bound should use only the labeled lane**

The proposal correctly changes:

```
native get(_ label: Symbol) -> Option<Self::Element>

native [_ label: Symbol] -> Self::Element
```

to:

```
native get(
    _ label: Symbol
) -> Option<Self::Labeled::Element>

native [
    _ label: Symbol
] -> Self::Labeled::Element
```

There is no legitimate successful Symbol lookup result originating from a positional component.

Therefore, including positional types in the return type is unnecessary widening.

For:

```
type T = (Int, Float, name: String, ready: Bool)
```

we obtain:

```
T::Element
    = Int | Float | String | Bool

T::Labeled::Element
    = String | Bool
```

This is a straightforward improvement with substantial consequences for downstream type inference.

## **8.2. Formal label lookup semantics**

For a known canonical Symbol `K`, the checker can use a particularly simple calculus:

```
fn lookup_label(
    shape: &TupleShape,
    key: CanonicalSymbol,
) -> TupleLookupFacts {
    if let Some((index, entry)) = shape.fixed_label(key) {
        return TupleLookupFacts {
            payload_type: entry.ty,
            presence: Guaranteed,
            fixed_slot: Some(Labeled(index)),
        };
    }

    match shape.labeled_tail {
        Closed => TupleLookupFacts {
            payload_type: NEVER,
            presence: Impossible,
            fixed_slot: None,
        },

        Typed(ty) if ty == NEVER => TupleLookupFacts {
            payload_type: NEVER,
            presence: Impossible,
            fixed_slot: None,
        },

        Typed(ty) => TupleLookupFacts {
            payload_type: ty,
            presence: Conditional,
            fixed_slot: None,
        },

        Unconstrained => TupleLookupFacts {
            payload_type: ANY,
            presence: Conditional,
            fixed_slot: None,
        },
    }
}
```

This reasoning relies on the canonical-label and uniqueness invariants established by the shape specification.

### **Example**

```
type T = (id: Int, name: String, **: Bool)

let t: T = ...
```

| Expression        | Static result                     | Presence    |
| ----------------- | --------------------------------- | ----------- |
| `t[#id]`          | `Int`                             | Guaranteed  |
| `t[#name]`        | `String`                          | Guaranteed  |
| `t[#enabled]`     | `Bool`                            | Conditional |
| `t.get(#id)`      | `Option<Int>`                     | Guaranteed  |
| `t.get(#enabled)` | `Option<Bool>`                    | Conditional |
| `t[symbol]`       | `Int \\| String \\| Bool`         | Conditional |
| `t.get(symbol)`   | `Option<Int \\| String \\| Bool>` | Conditional |

A fixed label must be checked before considering the remainder. It is not a union of the fixed entry's type and the remainder's payload.

## **8.3. Canonical Symbol identity is a soundness requirement**

The existing `02` specification already documents a significant implementation issue: certain checker paths discard selector structure and retain only the base name of a Symbol label.

For example, consider two distinct selector-shaped labels, where the product-label grammar permits them:

```
type T = (
    method(_): Int,
    method(_, to): String,
)
```

These are not the same label.

If both are normalized merely to the string `"method"`, the following can become incorrect:

- Duplicate-label checking.
- Tuple type identity.
- Structural membership.
- Symbol-based lookup specialization.
- Runtime descriptor lookup.
- Static evaluation.
- Artifact fingerprints.

The canonical Symbol identity must include the complete selector structure.

The new specialization machinery must consume that canonical identity directly. It must not perform lookup using a string extracted from AST syntax.

I would make resolving this existing defect a prerequisite for enabling constant Symbol projection optimizations.

## **8.4. Should there be a public label-type projection?**

The proposal deliberately postpones exposing a public equivalent of `At<I>` for Symbol lookup.&#x20;

Pasted text.txt



That is reasonable for an initial milestone, but I would make the long-term type algebra symmetrical:

```
intrinsic type At<I: Int>: Type

intrinsic type Lookup<K: Symbol>: Type
```

For example:

```
type T = (id: Int, name: String, **: Bool)
```

```
T::Lookup<#id>       = Int
T::Lookup<#name>     = String
T::Lookup<#enabled>  = Bool
```

And:

```
(id: Int)::Lookup<#missing> = Never
```

The important requirement is not introducing another API simply for symmetry. It is ensuring that a generic programmer can express the same relationship that the compiler knows when checking a direct lookup expression.

Conceptually, the following generic abstraction should eventually be expressible:

```
// Illustrative target syntax.
fn readLabel<T, K: Symbol>(
    _ value: T
) -> T::Lookup<K> {
    value[K]
}
```

The actual generic constraint, static argument syntax, and type-member projection syntax must conform to Telos's existing static-domain machinery.

I would implement the internal label lookup calculus now and expose its public type projection once Symbol-valued static arguments and their normalization are sufficiently mature.

# **9. Behavioral precedence: desirable, with an important resolution caveat**

## **9.1. The reversal is intentional and appropriate**

The current `07-structural-labeled-access.md` specifies:

> A fixed structural Tuple label is resolved before ordinary behavioral getter dispatch for the same bare property spelling.

The attached proposal reverses this order:

```
behavioral getter
    ↓ definitive miss
fixed structural label
```

I agree with that change for Tuple.

Consider:

```
let t: (Int, first: String, size: Bool) = ...
```

The result should be:

| Expression  | Type          | Resolution            |
| ----------- | ------------- | --------------------- |
| `t.first`   | `Option<Int>` | Tuple behavior        |
| `t.size`    | `Int`         | Tuple behavior        |
| `t[#first]` | `String`      | Symbol lookup         |
| `t[#size]`  | `Bool`        | Symbol lookup         |
| `t.1`       | `String`      | Structural projection |
| `t.2`       | `Bool`        | Structural projection |

There is no need to prohibit labels such as `first`, `last`, `size`, `positionals`, or `labeled`.

The language retains the full Symbol namespace for data components while keeping the behavioral namespace predictable.

## **9.2. The existing specifications require more than one amendment**

Changing only specification `07` would introduce another inconsistency.

The existing `08-structural-accessor-semantic-identity.md` independently specifies the following precedence:

```
1. fixed structural Tuple label
2. ordinary getter/member dispatch
3. unresolved/dynamic dispatch handling
```

Its verification section also explicitly requires a colliding fixed label to win.

Both must be amended.

Specification `09` states that structural projection lowering occurs before ordinary getter lowering. That statement can remain valid only if interpreted as a lowering rule for an **already-resolved structural projection**, not as a second property-resolution algorithm.

The lowerer must consume the checker's decision. It must never independently reconsider whether a structural label should take precedence over a callable.

## **9.3. What constitutes a definitive behavioral miss?**

The proposal says structural lookup takes place only after a definitive behavioral miss. That is the correct principle, but the meaning of a miss must be explicit.

| Behavioral resolution state                    | Required behavior                                     |
| ---------------------------------------------- | ----------------------------------------------------- |
| Exact applicable getter found                  | Use behavioral getter                                 |
| Applicable behavioral candidates are ambiguous | Report ambiguity                                      |
| Getter exists but access is prohibited         | Preserve access-control diagnostic                    |
| Required generic constraints are unresolved    | Defer resolution or reject according to generic rules |
| Receiver requires dynamic behavioral dispatch  | Preserve the dynamic boundary                         |
| No applicable bare-property getter exists      | Attempt fixed structural label                        |

A method with parameters does not automatically shadow a bare property.

```
t.map
t.map(f)
```

These may resolve through different selector shapes.

If `map(_)` exists, a data component named `map` can still be accessible through bare dot projection unless an applicable zero-argument property/getter also occupies that selector.

## **9.4. Generic resolution must not change after substitution**

Consider a generic implementation checked against a Tuple shape that proves a fixed label.

If the checker initially resolves:

```
t.foo
```

as a structural projection, the operation must not silently turn into a behavioral getter when the generic body is later specialized.

Conversely, a behavioral getter selected during generic checking must not become a structural projection merely because the specialized Tuple happens to contain a matching label.

The applicable rule is:

> Generic specialization may refine or optimize an already-resolved operation, but it must not change its semantic identity.

Where the generic checker cannot determine the operation because relevant behavioral constraints remain unresolved, it must preserve that unresolved obligation rather than publishing premature structural evidence.

This also matters for cross-module extension methods, traits, and receiver-dependent behavioral availability, wherever those are permitted by the existing Telos resolution model.

## **9.5. One deliberate trade-off: API evolution**

Behavioral-first precedence introduces a source-compatibility consideration.

Suppose an existing program contains:

```
let t = (count: "many")

t.count
```

If a future Universe version adds a `Tuple.count` getter, the same source could subsequently resolve behaviorally rather than structurally.

This is not a type-soundness issue, but it is an API-evolution issue.

The explicit Symbol form remains stable:

```
t[#count]
```

I consider this an acceptable trade-off given the collision policy you selected. The compiler and source tooling should nevertheless distinguish behavioral getters from structural components clearly, including in completion and hover information.

# **10. Mandatory specialization must be attached to semantic callable authority**

This is probably the most consequential compiler architecture requirement in the entire proposal.

## **10.1. The specialization cannot be a syntactic special case**

The proposal suggests that:

```
t.at(1)
```

should return:

```
Option<String>
```

despite the public declaration being:

```
native at(_ index: Int) -> Option<Self::Element>
```

That is sound only when the selected callable has the particular contract that justifies this refinement.

The compiler must not implement:

```
if method_name == "at" && argument_is_constant {
    refine_tuple_result();
}
```

Consider another object:

```
data Example {
    ...
}

impl Example {
    at(_ index: Int) -> Option<String> {
        ...
    }
}
```

The name `at` carries no semantic guarantee that the returned value corresponds to an indexed component.

Even a Tuple-shaped receiver is not sufficient if the language permits alternative applicable routes whose behavior differs from the canonical Tuple operation.

The correct order is:

```
1. Type-check receiver and arguments.

2. Resolve the actual behavioral callable/route.

3. Establish exact canonical Tuple-operation authority.

4. Determine the static key, if available.

5. Compute the specialized semantic result.

6. Publish the checked expression type and lookup proof.

7. Lower using the available representation evidence.
```

Specification `12-runtime-intrinsic-tuple-members.md` already establishes a compatible principle: runtime intrinsics are authorized by exact semantic operation identity rather than a matching method name.

The same authority model should now govern semantic result specialization.

## **10.2. Introduce semantic result contracts**

I would distinguish three contracts associated with the same public callable:

```
struct CallableSemantics {
    declared_signature: CallableSignature,
    result_refinement: Option<ResultRefinementContract>,
    runtime_intrinsic: Option<RuntimeIntrinsicContract>,
}
```

For the canonical Tuple API, the refinement contracts might be:

```
enum ResultRefinementContract {
    TupleIndexPayload,
    TupleIndexOption,

    TupleLabelPayload,
    TupleLabelOption,

    TupleSlice,
}
```

The declared signature describes the broad runtime domain.

The semantic refinement contract describes additional type relationships justified by the operation.

The runtime intrinsic contract describes how execution may be accelerated.

These contracts are related, but they are not the same.

| Callable            | Declared result            | Static-key refinement  |
| ------------------- | -------------------------- | ---------------------- |
| `Tuple.at(Int)`     | `Option<Element>`          | `Option<At<I>>`        |
| Integer subscript   | `Element`                  | `At<I>`                |
| `Tuple.get(Symbol)` | `Option<Labeled::Element>` | `Option<Lookup<K>>`    |
| Symbol subscript    | `Labeled::Element`         | `Lookup<K>`            |
| Range subscript     | Broad Tuple slice bound    | Specialized slice type |

This is effectively a small, compiler-authorized dependent result-type system for intrinsic operations.

It avoids introducing general arbitrary dependent typing into every method declaration merely to express Tuple lookup.

## **10.3. Static typing is not required to prove the same physical implementation**

For:

```
let t: (*: String) = ...

t.at(0)
```

the compiler establishes:

```
expression type = Option<String>
presence        = Conditional
fixed projection = None
```

The actual runtime execution may still use the ordinary canonical `Tuple.at` native callable.

Similarly:

```
t[0]
```

may be statically typed as `String` while retaining an ordinary runtime bounds check.

The compiler does not need to monomorphize the entire native implementation for every Tuple shape and every index.

One generic runtime implementation can serve many semantically specialized call sites.

## **10.4. Higher-order use and method references**

An important limitation of intrinsic call-site specialization concerns higher-order abstraction.

Conceptually:

```
let read = t.at

read(0)
```

If `read` is an ordinary callable value whose static type is:

```
(Int) -> Option<T::Element>
```

then the ordinary callable type does not retain the dependent relationship between its integer argument and result.

The compiler must not pretend that all calls through such a callable remain specialized.

There are two possible models:

| Model                           | Consequence                                              |
| ------------------------------- | -------------------------------------------------------- |
| Ordinary callable-value erasure | The result widens to the callable's declared return type |
| Dependent callable signatures   | The argument/result relationship survives abstraction    |

I recommend the first for Stable Tuples.

Direct calls to canonical Tuple operations should receive mandatory specialization. Indirect calls should receive it only if the language's existing semantic machinery preserves sufficient exact callable authority and the typing contract.

This gives a clear, implementable boundary without requiring a general dependent function-type system.

# **11. What counts as a statically known key?**

The proposal repeatedly uses the phrase *statically known*. This needs a precise definition.

There are several distinct levels of knowledge.

| Key expression                              | Potential knowledge                     |
| ------------------------------------------- | --------------------------------------- |
| `t[0]`                                      | Integer literal                         |
| `t[-1]`                                     | Statically evaluable integer expression |
| `t[1 + 2]`                                  | Constant arithmetic expression          |
| `t[INDEX]`                                  | Language-level static constant          |
| `t[i]` with `i: Int`                        | Unknown runtime value                   |
| `t[i]` after a flow proof                   | Potential flow-sensitive integer fact   |
| `t[i]` after optimizer constant propagation | Optimization-time knowledge             |

These must not all be treated identically.

## **11.1. Mandatory semantic static evaluation**

I recommend that the initial normative static-key domain include:

- Integer literals and their applicable unary forms.
- Canonical Symbol literals.
- Static/const values known under Telos's existing static evaluation rules.
- Range expressions whose complete relevant bounds and range semantics are statically established.
- Other expressions admitted by the normative static-expression contract.

For example:

```
t[1 + 1]
```

should receive the same static result as:

```
t[2]
```

when the expression qualifies as a statically evaluable integer expression under the language's actual rules.

## **11.2. Ordinary immutable bindings are not automatically static parameters**

Consider:

```
let index: Int = runtimeComputation()

t[index]
```

The binding is immutable, but its value is not necessarily known at compile time.

Even:

```
let index: Int = 2

t[index]
```

should receive specialized semantic typing only if Telos's normative checker establishes the exact value of the binding.

The fact that an optimizer can prove `index == 2` later is not, by itself, sufficient to alter the source-level type.

Otherwise, changing optimization settings or control-flow simplification could change whether a program type-checks.

## **11.3. Budget exhaustion is not an alternative semantic result**

This is particularly relevant to Telos's resource-bounded semantic querying.

Suppose a key is defined by a legal static computation.

The compiler must distinguish:

```
Known static value
```

from:

```
Expression is not in the normative static domain
```

and:

```
Required static evaluation exhausted its resource budget
```

The last case must not silently fall back to `Element` and present a misleading type mismatch.

If the language requires that particular static computation to establish the expression type, resource exhaustion should produce the appropriate static-evaluation or semantic-query diagnostic.

This preserves deterministic language semantics and prevents cache state, evaluation budgets, or incidental optimization decisions from silently changing inferred types.

# **12.&#x20;**`first`**&#x20;and&#x20;**`last`**&#x20;— source-level composition and generic typing**

## **12.1. The proposed signatures are correct**

I inspected the current `packages/universe/src/tuple.telos` source. The existing implementations are:

```
first -> Option<Tuple<***Es>::Element> {
  if self.size == 0 { return None }
  return Some(self.rawAt(0))
}

last -> Option<Tuple<***Es>::Element> {
  if self.size == 0 { return None }
  return Some(self.rawAt(self.size - 1))
}
```

The proposed replacements are substantially cleaner:

```
first -> Option<Tuple<***Es>::At<0>>
    = self.at(0)

last -> Option<Tuple<***Es>::At<-1>>
    = self.at(-1)
```

I have used the existing owner-qualified type-member spelling from the actual Universe source rather than assuming that every proposed `Self::...` projection is already supported by the checker.

These implementations are desirable because they compose the public primitive operation without introducing additional private native wrappers.

## **12.2. There is an essential generic checking obligation**

When the checker analyzes:

```
first -> Option<Tuple<***Es>::At<0>>
    = self.at(0)
```

the variadic binder `Es` is generally unresolved.

The compiler cannot evaluate the complete receiver shape at this point.

It must still derive:

```
type(self.at(0))
    = Option<Tuple<***Es>::At<0>>
```

rather than:

```
Option<Tuple<***Es>::Element>
```

Otherwise, the body cannot establish the declared result type.

This means the semantic specialization rule must work **symbolically**, not only on fully concrete Tuple shapes.

The correct process is:

```
Canonical Tuple.at callable
    +
Symbolic receiver Tuple<***Es>
    +
Statically known integer 0

    ↓

Symbolic type projection:
    Option<Tuple<***Es>::At<0>>
```

That projection subsequently normalizes under generic substitution.

This is one of the main reasons the new functionality cannot be implemented exclusively as a post-checking optimization.

## **12.3. The resulting type precision is excellent**

| Tuple type                      | `first`                   | `last`                    |
| ------------------------------- | ------------------------- | ------------------------- |
| `()`                            | `Option<Never>`           | `Option<Never>`           |
| `(Int,)`                        | `Option<Int>`             | `Option<Int>`             |
| `(Int, String)`                 | `Option<Int>`             | `Option<String>`          |
| `(*: String)`                   | `Option<String>`          | `Option<String>`          |
| `(Int, *: String)`              | `Option<Int>`             | `Option<Int \\| String>`  |
| `(*: String, ready: Bool)`      | `Option<String \\| Bool>` | `Option<Bool>`            |
| `(Int, *: String, ready: Bool)` | `Option<Int>`             | `Option<Bool>`            |
| `(ready: Bool, **: Float)`      | `Option<Bool>`            | `Option<Bool \\| Float>`  |
| `(*: String, **: Bool)`         | `Option<String \\| Bool>` | `Option<String \\| Bool>` |
| `(***: Any)`                    | `Option<Any>`             | `Option<Any>`             |

The asymmetry of:

```
(*: String, ready: Bool)
```

is particularly illustrative.

Its first component depends on whether the positional lane is empty. Its last component is always the fixed labeled `Bool`.

The compiler should exploit that asymmetry.

## **12.4. Do not confuse&#x20;**`Option<Never>`**&#x20;with&#x20;**`Never`

The existing Universe `Option` source declares:

```
export const native data Option<T> {
  Some(_ value: T)
  None
}
```

Therefore:

```
Option<Never>
```

is not itself uninhabited.

It has the `None` alternative.

This is exactly the correct result for:

```
().first
().last
().at(100)
().get(#unknown)
```

All of these operations return absence normally.

By contrast, a raising lookup with a `Never` payload cannot successfully return a value.

This distinction must be preserved in type normalization, Option construction, pattern matching, and bottom-type propagation.

## **12.5. Should nonempty Tuples return a non-optional type from&#x20;**`first`**?**

I would not change the public signature to return different outer types depending on presence.

For example, avoid making these two expressions follow different API contracts:

```
(Int, String).first   // Int
(*: String).first     // Option<String>
```

Although that would be more precise in one narrow sense, it would create an unstable API under generic abstraction and type widening.

The proposed uniform contract is better:

```
first -> Option<At<0>>
```

with an additional semantic fact that the result may be guaranteed to be `Some`.

A future flow-sensitive refinement system could exploit that fact without changing the public nominal result type.

# **13. Error semantics and impossible accesses**

The attached proposal makes `At<I>` total as a type function while allowing provably impossible raising expressions to be rejected.&#x20;

Pasted text.txt



I agree, but the distinction must become normative rather than discretionary.

## **13.1. Recommended operation contracts**

| Operation           | Guaranteed                  | Conditional                          | Impossible                                    |
| ------------------- | --------------------------- | ------------------------------------ | --------------------------------------------- |
| Structural `.I`     | Valid if fixed slot proven  | Structural error                     | Structural error                              |
| Structural `.label` | Valid if fixed label proven | Structural error                     | Structural error                              |
| `t[I]`              | Return payload              | Return payload or raise `IndexError` | Static diagnostic when proven during checking |
| `t.at(I)`           | `Some(payload)`             | `Some(payload)` or `None`            | `None`                                        |
| `t[#label]`         | Return payload              | Return payload or raise `KeyError`   | Static diagnostic when proven during checking |
| `t.get(#label)`     | `Some(payload)`             | `Some(payload)` or `None`            | `None`                                        |
| `T::At<I>`          | Payload type                | Successful payload type              | `Never`                                       |

I favor compile-time diagnostics for statically impossible raising lookups when that impossibility is established by normative checking at the source expression.

For example:

```
let t = (1, "x")

t[5]            // Compile-time diagnostic
t.at(5)         // Option<Never>, always None

t[#unknown]     // Compile-time diagnostic
t.get(#unknown) // Option<Never>, always None
```

However, a runtime lookup operation remains a raising operation, not a structural projection.

## **13.2. The generic specialization trap**

Consider a generic abstraction whose receiver shape is unresolved during body checking:

```
// Conceptual example.
fn head<***Es>(
    _ value: Tuple<***Es>
) -> Tuple<***Es>::At<0> {
    value[0]
}
```

The lookup is potentially valid during generic checking.

Now consider an instantiation with Unit:

```
head(())
```

Should the compiler reject this invocation merely because a later monomorphization proves that index zero is invalid?

That would make generic validity depend on whether the compiler specializes a particular body.

I recommend the following rule:

> Static impossible-access diagnostics are determined by normative checking and explicit generic obligations, not by incidental optimizer discoveries.

If a generic callable permits a potentially failing raising operation, specializing its body for an empty Tuple may reveal an always-raising operation. That does not automatically introduce a new source-level error at the invocation site.

If the programmer wants to guarantee that `head` succeeds, the generic constraint should establish a required nonempty shape.

For example, conceptually:

```
fn head<T, *Ts>(
    _ value: (T, *Ts)
) -> T {
    value.0
}
```

The exact binder spelling is illustrative, but the design principle is important: **nonemptiness should be expressed as a structural constraint**, not inferred retrospectively as an optimizer-dependent well-formedness condition.

# **14. Range typing — the largest remaining opportunity for inference**

The proposal correctly identifies constant ranges as static structural transformations.

However, its range model is substantially less complete than its integer and Symbol lookup model.

## **14.1. Closed Tuple slicing is a straightforward exact transformation**

For:

```
type T = (Int, String, name: Symbol, ready: Bool)
```

we should derive:

| Expression | Static result type            |
| ---------- | ----------------------------- |
| `t[0..<1]` | `(Int,)`                      |
| `t[0..<2]` | `(Int, String)`               |
| `t[1..<3]` | `(String, name: Symbol)`      |
| `t[2..]`   | `(name: Symbol, ready: Bool)` |
| `t[-1..]`  | `(ready: Bool)`               |
| `t[-2..]`  | `(name: Symbol, ready: Bool)` |
| `t[3..<3]` | `()`                          |
| `t[100..]` | `()`                          |
| `t[3..<1]` | `()`                          |

The singleton Tuple results must remain Tuple types. A one-element range is not equivalent to integer lookup.

```
t[0]       // Int
t[0..<1]   // (Int,)
```

This distinction matters for type identity, structural expansion, reflection, and subsequent projection.

These examples follow the existing `13`, `15`, and `20` specifications, which establish clamping, end-relative bounds, half-open normalization, and empty descending intervals.

## **14.2. Constant ranges over open Tuples may produce multiple shapes**

Consider:

```
type T = (Int, *: String, ready: Bool)
```

Now evaluate:

```
t[0..<2]
```

There are two possible resulting shapes:

```
When the positional remainder is empty:
    (Int, ready: Bool)

When the positional remainder is nonempty:
    (Int, String)
```

The precise result type is therefore representable as a union:

```
(Int, ready: Bool) | (Int, String)
```

This is considerably stronger than:

```
(***: Int | String | Bool)
```

It establishes that:

- The result always contains two entries.
- The first entry is always positional and of type `Int`.
- The second entry is either a positional `String` or a labeled `Bool`.
- The labeled component, when selected, preserves its label.

A subsequent indexed operation can infer:

```
let s = t[0..<2]

s[0]     // Int
s[1]     // String | Bool
```

Whether `s.0` can be projected directly depends on the union-receiver structural projection rule discussed below.

## **14.3. Some open Tuple slices have exact open result shapes**

Not all open-shape slicing is difficult.

For the same type:

```
type T = (Int, *: String, ready: Bool)
```

we have:

| Expression | Precise static result                          |
| ---------- | ---------------------------------------------- |
| `t[0..]`   | `(Int, *: String, ready: Bool)`                |
| `t[1..]`   | `(*: String, ready: Bool)`                     |
| `t[-1..]`  | `(ready: Bool)`                                |
| `t[0..<1]` | `(Int,)`                                       |
| `t[1..<2]` | `(String,) \\| (ready: Bool)`                  |
| `t[-2..]`  | `(Int, ready: Bool) \\| (String, ready: Bool)` |
| `t[0..<2]` | `(Int, String) \\| (Int, ready: Bool)`         |

These examples demonstrate why static range typing should be defined as its own shape transformation, not implemented merely by combining a series of `At<I>` projections.

For instance:

```
T::At<1> = String | Bool
```

does not contain enough information to reconstruct whether the resulting component is positional or labeled.

Slicing must preserve topology, not just payload types.

## **14.4. The exact range-image type may not be expressible compactly**

The normative mathematical definition is:

\\[ \operatorname{Slice}(T,R) = \left\\{ \operatorname{slice}(t,R) \mid t\in\llbracket T\rrbracket \right\\} \\]

But the current Tuple type algebra cannot necessarily represent every such set with one compact proper type.

For example:

```
type T = (*: Int)
```

A slice:

```
t[0..<3]
```

can have zero, one, two, or three positional entries.

An exact finite representation is:

```
() | (Int,) | (Int, Int) | (Int, Int, Int)
```

The broad open representation:

```
(*: Int)
```

is sound but admits lengths greater than three that the operation cannot produce.

For a range of length one million, enumerating every possible result arity would be unacceptable.

This exposes an important difference between the integer lookup algebra and the range algebra:

- Integer lookup joins a comparatively small set of possible payload types.
- Range lookup can produce a much larger family of distinct structural shapes.

Consequently, the specification should not promise unrestricted globally minimal slice types unless Telos adds a sufficiently expressive and compact shape representation.

## **14.5. Recommended precision hierarchy for static ranges**

I would establish a deterministic hierarchy.

| Level | Receiver/range relationship                   | Result                              |
| ----- | --------------------------------------------- | ----------------------------------- |
| 1     | Fully closed receiver, known range            | Exact closed Tuple                  |
| 2     | Whole-lane or whole-shape selection           | Exact projected Tuple type          |
| 3     | Open receiver, structurally determinate slice | Exact open or closed Tuple          |
| 4     | Small, representable set of possible shapes   | Canonical union of Tuple shapes     |
| 5     | General symbolic or unbounded slice           | Sound lane-preserving approximation |
| 6     | Unknown runtime range                         | Canonical dynamic slice envelope    |

The normalization rule for producing unions versus approximations must be deterministic and specified independently of optimization level or incidental cache state.

A compiler resource budget may limit whether semantic computation completes, but it should not arbitrarily change the normative inferred type.

For an initial implementation, Telos could require exact closed-shape slicing and several simple open-shape transformations, while deliberately deferring general finite-union slice analysis to a later milestone.

# **15. Dynamic range typing — a concrete precision defect in the proposal**

This is one place where I would directly correct the proposed result.

The proposal states that, for:

```
type T = (Int, *: String, ready: Bool, **: Float)
```

the general dynamic slice envelope should be:

```
(***: Int | String | Bool | Float)
```

That is sound, but unnecessarily imprecise.&#x20;

Pasted text.txt



A slice cannot move a labeled entry into the positional lane or convert a positional entry into a labeled entry.

The correct stronger envelope is:

```
(
    *: Int | String,
    **: Bool | Float,
)
```

This follows directly from the independent-lane semantics already established in specification `02`.

## **15.1. General lane-preserving result**

For an arbitrary Tuple type `T`, define:

```
P = T::Positionals::Element
L = T::Labeled::Element
```

Then the general dynamic range envelope is conceptually:

```
(*: P, **: L)
```

with empty or effectively impossible lanes canonicalized appropriately.

This gives:

| Receiver type                              | Dynamic range result                      |
| ------------------------------------------ | ----------------------------------------- |
| `(Int, String)`                            | `(*: Int \\| String)`                     |
| `(name: String, ready: Bool)`              | `(**: String \\| Bool)`                   |
| `(Int, name: String)`                      | `(*: Int, **: String)`                    |
| `(Int, *: Float, ready: Bool)`             | `(*: Int \\| Float, **: Bool)`            |
| `(Int, *: String, ready: Bool, **: Float)` | `(*: Int \\| String, **: Bool \\| Float)` |
| `()`                                       | `()`                                      |

The stronger envelope preserves useful information for subsequent operations.

```
let s = t[r]

s.positionals
// (*: Int | String)

s.labeled
// (**: Bool | Float)

s.get(symbol)
// Option<Bool | Float>
```

Under the proposed complete-lane union, all three expressions lose information unnecessarily.

## **15.2. Revised public range signature**

I would target:

```
native [_ range: Range] -> (
    *: Tuple<***Es>::Positionals::Element,
    **: Tuple<***Es>::Labeled::Element,
)
```

If the exact nested syntax is not supported conveniently, another intrinsic type member could encapsulate the transformation:

```
intrinsic type SliceEnvelope: Type

native [_ range: Range] -> Tuple<***Es>::SliceEnvelope
```

I would prefer the directly expressed signature if Telos's current type-expression grammar supports it.

A public `SliceEnvelope` member is not inherently necessary. It adds a named type operation primarily for an operation that can already be composed from existing type members.

## **15.3. Further precision beyond lane bounds**

Even the independent-lane envelope loses label-specific information.

For:

```
type T = (name: String, ready: Bool)
```

a runtime slice can produce:

```
()
| (name: String)
| (ready: Bool)
| (name: String, ready: Bool)
```

That is its exact contiguous-slice shape family.

If the checker retains this union, then:

```
t[r].get(#name)
```

can still return:

```
Option<String>
```

rather than:

```
Option<String | Bool>
```

This is potentially valuable, but generating all distinct contiguous slices of a large closed Tuple can require a quadratic number of candidate shapes.

I would not make that enumeration part of the mandatory general dynamic-range typing rule initially.

The independent-lane envelope provides a strong, compact baseline.

# **16. Union types and Tuple projection**

The proposal does not sufficiently address receivers whose static type is a union of Tuple shapes.

Telos's type system makes this especially important.

## **16.1. Lookup should distribute over union receivers**

Consider:

```
type T = (Int, String) | (Bool, Float)
```

Then:

```
T::At<0> = Int | Bool
T::At<1> = String | Float
T::At<2> = Never
```

For integer lookup, the natural rule is:

\\[ \operatorname{At}(A\mid B,I) = \operatorname{At}(A,I) \mid \operatorname{At}(B,I) \\]

Similarly, the labeled lookup result is the join of the successful results across the union alternatives.

Consider:

```
type T = (name: String) | (name: Symbol)
```

Then:

```
t[#name]
// String | Symbol

t.get(#name)
// Option<String | Symbol>
```

The presence facts are combined independently.

| Presence in A | Presence in B | Combined presence |
| ------------- | ------------- | ----------------- |
| Guaranteed    | Guaranteed    | Guaranteed        |
| Impossible    | Impossible    | Impossible        |
| Guaranteed    | Impossible    | Conditional       |
| Guaranteed    | Conditional   | Conditional       |
| Conditional   | Impossible    | Conditional       |
| Conditional   | Conditional   | Conditional       |

Uninhabited alternatives should be handled consistently with the general union and bottom-type normalization rules.

## **16.2. Union receivers can still authorize direct projection**

Consider:

```
type T = (
    name: String,
    ready: Bool,
) | (
    name: Symbol,
    ready: Int,
)
```

Both alternatives establish:

```
#name = Labeled(0)
```

Therefore:

```
t.name
```

can produce:

```
String | Symbol
```

and still lower directly to:

```
GetTupleSlot {
    lane: Labeled,
    index: 0,
}
```

There is no need to inspect which union alternative the receiver inhabits merely to establish the structural coordinate.

This is a very useful property for optimization.

### **Contrasting example**

```
type T = (
    name: String,
    ready: Bool,
) | (
    ready: Bool,
    name: String,
)
```

Now the result type of label lookup is still exactly `String`.

The label is guaranteed to exist.

But its lane-relative coordinate varies:

```
Alternative A: Labeled(0)
Alternative B: Labeled(1)
```

Consequently:

```
t[#name]
// String — guaranteed, runtime coordinate resolution required
```

For `t.name`, the initial Stable Tuple model should reject the structural projection unless the compiler can prove a common fixed coordinate.

A future extension could support union-dispatched structural projection, but that would require expanding the current definition of structural projection beyond a single canonical lane-relative slot.

## **16.3. Distinguish component proof from runtime selection proof**

The two union examples reveal that the original three-way separation can be refined further:

```
Payload type
Presence
Fixed lane coordinate
```

The important optimization property is not necessarily that the receiver has one exact Tuple type. It is that every admissible alternative authorizes the same operation at the same stable coordinate.

This is precisely the type of structural inference that Telos should maximize.

# **17. A further optimization opportunity: known runtime access plans**

The proposed evidence model uses:

```
projection: Option<TupleSlotCoordinate>
```

This captures a single fixed slot.

However, it leaves an interesting middle ground unexplored.

Consider:

```
type T = (Int, *: String, ready: Bool)
```

For:

```
t[1]
```

we know:

```
Payload   = String | Bool
Presence  = Guaranteed
Fixed slot = None
```

But the compiler knows more than merely that an arbitrary runtime lookup is required.

It knows the precise access alternatives:

```
If positionalSize > 1:
    Positional(1)
Else:
    Labeled(0)
```

This can be lowered efficiently without generic bounds handling.

The lookup has a runtime-dependent coordinate, but both branches are statically known to succeed.

However, I would distinguish this access plan from the mandatory checked semantic product.

The checked product needs to retain reliable payload, presence, and fixed-slot facts. A later optimization stage can derive more elaborate access plans from the authenticated shape evidence.

Conceptually:

```
enum TupleAccessPlan {
    FixedSlot(TupleSlotCoordinate),

    GuaranteedLinearIndex {
        index: IntegerIndex,
    },

    CheckedLinearIndex {
        index: IntegerIndex,
    },

    FixedLabel(TupleSlotCoordinate),

    DynamicLabelSearch,

    AlwaysAbsent,
}
```

A materialized Tuple with dense logical storage may already support efficient unchecked total-order access without explicitly branching over the two lanes.

A virtual Tuple, view, or metadata-backed representation may benefit from a more specialized plan.

The semantic proof should not require one physical implementation over another.

# **18. Compiler specialization and lowering architecture**

The current Stable Tuple plan already has a strong foundation in specifications `08`, `09`, `12`, `14`, `15`, and `16`.

The proposed typing improvements should extend that architecture rather than create a parallel compiler pipeline.

## **18.1. Recommended lowering hierarchy**

| Semantic knowledge                          | Preferred lowering opportunity                      |
| ------------------------------------------- | --------------------------------------------------- |
| Fixed component, virtual receiver           | Direct SSA/local/scalar slot                        |
| Fixed component, materialized receiver      | Dedicated `GetTupleSlot`                            |
| Fixed component, view receiver              | Direct translated backing-slot load                 |
| Fixed component, metadata receiver          | Reify requested component only                      |
| Guaranteed total index, variable coordinate | Bounds-free total-order lookup                      |
| Conditional total index                     | Typed checked integer lookup                        |
| Guaranteed fixed Symbol                     | Direct labeled slot load                            |
| Conditional Symbol                          | Shape-level label lookup                            |
| Constant slice, virtual receiver            | Virtual structural subshape                         |
| Constant slice, materialized receiver       | Shared-backing Tuple view                           |
| Runtime slice                               | O(1) range-normalized view                          |
| Impossible safe lookup                      | Produce canonical `None` after required evaluations |

These are lowering opportunities, not changes to the source operation's behavior.

## **18.2. Specialization should preserve evaluation order**

Consider:

```
let result = makeTuple().at(0)
```

Suppose the checker proves that `makeTuple()` returns a nullary Tuple.

Then:

```
result type = Option<Never>
presence    = Impossible
```

The optimizer may replace the lookup result with `None`.

It may not automatically remove the evaluation of `makeTuple()`.

Likewise:

```
let result = (
    expensiveA(),
    expensiveB(),
)[0]
```

The compiler must preserve the source construction's evaluation obligations even if it ultimately reads only the first component.

Scalar replacement does not authorize the removal of side effects, errors, or other observable behavior from unused components.

The same applies to the key expression. If it is statically established to evaluate to a particular integer while still carrying runtime evaluation obligations, those obligations must be preserved.

## **18.3. Raising and non-raising operations need distinct intrinsic authority**

The existing `12-runtime-intrinsic-tuple-members.md` already states that `TupleAt` denotes the non-raising Option-returning operation.

That distinction must survive the new specialization system.

I would maintain separate semantic operations:

```
enum TupleSemanticOperation {
    Size,
    PositionalSize,
    LabeledSize,

    IntegerAt,
    IntegerSubscript,

    SymbolGet,
    SymbolSubscript,

    LabelAt,

    RangeSlice,

    Positionals,
    Labeled,
}
```

The implementations may share kernels:

```
fn normalize_tuple_index(...);
fn read_tuple_slot(...);
fn find_tuple_label(...);
fn slice_tuple_view(...);
```

But the public contracts remain different.

For example:

```
IntegerAt:
    missing → None

IntegerSubscript:
    missing → IndexError

SymbolGet:
    missing → None

SymbolSubscript:
    missing → KeyError
```

One semantic operation must not be substituted for another solely because both access the same physical storage.

## **18.4. Specialization is not necessarily allocation**

The Stable Tuple program is particularly well positioned to combine the new shape algebra with immutable aggregate scalar replacement.

Consider:

```
let product = (
    calculateId(),
    calculateName(),
    ready: calculateState(),
)

let name = product[1]
```

The checker establishes:

```
payload type = String
presence     = Guaranteed
fixed slot   = Positional(1)
```

An optimized body may ultimately contain:

```
%id    = call calculateId
%name  = call calculateName
%ready = call calculateState

use %name
```

There need not be a Tuple allocation, selector dispatch, runtime index normalization, or bounds check.

Likewise:

```
let subset = product[1..]

use(subset.0)
```

may remain a virtual product subshape with no materialized slice object.

This aligns directly with Stable Tuples' representation-independent value model: the semantic Tuple exists, while the compiler is free to avoid representing it as a physical aggregate when it is unobservable.

## **18.5. Type specialization does not automatically authorize physical representation specialization**

Suppose:

```
t[0] // Int
```

The semantic result type is `Int`.

That does not necessarily prove that the value is already stored in a particular unboxed machine-integer representation.

The physical storage representation may differ between:

- A compact materialized root.
- A generic boxed product.
- An argument-window capture.
- A metadata-backed Tuple.
- A view into another representation.
- An optimized virtual product.

The semantic `TypeId` and physical slot representation are separate authorities.

The compiler may eliminate source-level type assertions on the basis of the proven semantic result, while still performing any necessary representation-level decoding or conversion.

# **19. Type members, runtime reflection, and canonical normalization**

## **19.1.&#x20;**`At<I>`**&#x20;must normalize consistently wherever a type can appear**

Specification `05` currently permits symbolic `TypeMemberProjection` nodes, while specification `24` establishes the runtime Tuple type representation and template-instantiation machinery.

The new `At<I>` semantics must be integrated into every applicable type-normalization boundary.

For example:

```
type T = (Int, *: String, ready: Bool)

type X = T::At<1>
```

must normalize to:

```
String | Bool
```

Whether `X` originates from:

- Direct source type checking.
- Generic substitution.
- Associated-type normalization.
- Static evaluation.
- Imported semantic metadata.
- Runtime type-recipe instantiation, where supported.
- Reflection of a reified type.

The compiler should not have one `At<I>` implementation for expression specialization and another with subtly different semantics for public type-member projection.

Both should delegate to the same shape calculus.

## **19.2. Result normalization laws**

I recommend explicitly recording algebraic laws in specification `05`.

| Law                                            | Meaning                                      |
| ---------------------------------------------- | -------------------------------------------- |
| `T::At<I> <: T::Element`                       | Indexed result is bounded by all elements    |
| `T::Lookup<K> <: T::Labeled::Element`          | Symbol lookup never returns positional state |
| `T::Positionals::Positionals = T::Positionals` | Idempotent positional projection             |
| `T::Labeled::Labeled = T::Labeled`             | Idempotent labeled projection                |
| `T::Positionals::Labeled = ()`                 | Positional projection has no labeled entries |
| `T::Labeled::Positionals = ()`                 | Labeled projection has no positional entries |
| `()::Element = Never`                          | Empty element domain                         |
| `()::At<I> = Never`                            | Empty integer lookup domain                  |
| `()::Lookup<K> = Never`                        | Empty label lookup domain                    |
| `T[whole_range]` has type `T`                  | Identity slice                               |

I would also consider explicitly specifying distributivity over unions for operations where the language's type algebra supports it.

These laws provide useful regression tests for generic normalization and semantic artifact parity.

## **19.3. Avoid overpromising globally optimal types**

The proposal repeatedly uses the term *narrowest sound type*.

This is desirable as a design objective, but should be interpreted relative to Telos's representable type algebra and canonical join operations.

There may be types whose inhabitance, correlations, or exact semantic intersections cannot be resolved completely by the compiler.

Examples include:

- Symbolic generic constraints.
- Uninhabited nontrivial type combinations.
- Correlated alternatives in a union.
- Arbitrary higher-order type transformations.
- Complex symbolic variadic concatenations.

For ordinary normalized Tuple shapes, the candidate-based `At<I>` algorithm can be exact with respect to the declared component types.

For general symbolic subjects, it should preserve symbolic projections or use a specified sound approximation where appropriate.

The compiler should not be required to solve arbitrary semantic type equivalence to type-check a Tuple lookup.

# **20. Additional precision opportunity: static cardinality facts**

The proposal improves component lookup but leaves size-related getters unchanged:

```
native size -> Int
native positionalSize -> Int
native labeledSize -> Int
```

Those signatures are correct. Nevertheless, the same shape calculus can derive valuable static cardinality evidence.

For:

```
type T = (Int, *: String, ready: Bool)
```

we know:

```
positionalSize ∈ [1, ∞)
labeledSize    = 1
size           ∈ [2, ∞)
```

For a closed Tuple:

```
type T = (Int, String, ready: Bool)
```

we know:

```
positionalSize = 2
labeledSize    = 1
size           = 3
```

## **20.1. Internal cardinality analysis**

```
struct TupleCardinality {
    positional: ArityInterval,
    labeled: ArityInterval,
    total: ArityInterval,
}

struct ArityInterval {
    min: u64,
    max: Option<u64>,
}
```

This should be shared infrastructure for:

- Presence analysis.
- Bounds-check elimination.
- `first` and `last` simplification.
- Statically known `.size`.
- Lane extraction.
- Slicing.
- Variadic argument compatibility.
- Loop-bound optimization.
- Virtual Tuple materialization.

I would introduce cardinality as an internal semantic query before exposing new public cardinality-related type members.

## **20.2. Useful downstream optimization**

Consider:

```
let t: (Int, String, ready: Bool) = ...

if t.size == 3 {
    use(t[1])
}
```

A closed shape already proves the condition true.

Or:

```
let t: (Int, *: String) = ...

if t.size == 0 {
    ...
}
```

The shape proves that branch unreachable under ordinary valid execution.

These opportunities are independent of whether the receiver is a statically known value. The static type alone provides the relevant cardinality proof.

This is an example of how structural type precision can lead directly to better runtime code.

# **21. Interactive illustration of the proposed lookup algebra**

The following model demonstrates how the same static Tuple type admits multiple concrete runtime shapes, while preserving the lookup's independently inferred payload, presence, and structural-coordinate facts.

The modeled type is:

```
type T = (
    Int,
    *: String,
    name: Symbol,
    ready: Bool,
    **: Float,
)
```

### **Tuple shape and lookup analyzer**

Runtime positional tail length

2

Runtime labeled tail length

1

Static integer key

Concrete runtime shape · 6 components

0 · P(0)

Int

1 · P(1)

String

2 · P(2)

String

3 · L(0)

name:

Symbol

4 · L(1)

ready:

Bool

5 · L(2)

extra1:

Float

Static facts — independent of the runtime tail lengths

T::At<1>

String | Symbol

t.at(1)

Option\<String | Symbol>

Presence

Guaranteed

Fixed structural slot

None

Lookup in this concrete value

String

**Permitted lowering**

Runtime total-order lookup with no user-visible bounds failure path.

Try index `2` with different positional tail lengths. The static type remains `String | Symbol | Bool`, even though the concrete component changes.

Try index `-1` with different labeled tail lengths. The static result remains `Bool | Float`.

This is precisely the separation between static semantic knowledge and concrete runtime shape that the Tuple model should maintain.

# **22. Proposed final Universe source**

Taking all of the analysis into account, this is the Universe-facing surface I would target.

The following is proposed source, not a claim that every declaration already compiles against the current checker.

```
export intrinsic data Tuple<***Es>(***Es)

impl<***Es> Tuple<***Es> {
  /// The exact positional lane type of this Tuple.
  intrinsic type Positionals: Type

  /// The exact labeled lane type of this Tuple.
  intrinsic type Labeled: Type

  /// The common type of all possible component values.
  intrinsic type Element: Type

  /// The type of a successful total-order lookup at I.
  ///
  /// Negative indexes are end-relative.
  /// Never denotes the absence of any successful result.
  intrinsic type At<I: Int>: Type

  /// Transforms component types while preserving topology.
  intrinsic type Map<F: Type -> Type>: Type


  /// Number of visible components across both lanes.
  native size -> Int

  /// Number of visible positional components.
  native positionalSize -> Int

  /// Number of visible labeled components.
  native labeledSize -> Int


  /// Returns the positional lane as an immutable Tuple.
  native positionals -> Tuple<***Es>::Positionals

  /// Returns the labeled lane as an immutable Tuple.
  native labeled -> Tuple<***Es>::Labeled


  /// Reads a label by its non-negative labeled-lane index.
  ///
  /// Raises IndexError when the index is invalid.
  native labelAt(_ index: Int) -> Symbol


  /// Non-raising total-order integer lookup.
  ///
  /// A statically known index specializes the payload type.
  native at(
    _ index: Int
  ) -> Option<Tuple<***Es>::Element>


  /// Non-raising lookup by canonical Symbol identity.
  ///
  /// Only the labeled lane participates.
  native get(
    _ label: Symbol
  ) -> Option<Tuple<***Es>::Labeled::Element>


  /// Raising total-order integer lookup.
  ///
  /// Raises IndexError when the index is invalid.
  native [
    _ index: Int
  ] -> Tuple<***Es>::Element


  /// Raising lookup by canonical Symbol identity.
  ///
  /// Raises KeyError when the label is absent.
  native [
    _ label: Symbol
  ] -> Tuple<***Es>::Labeled::Element


  /// Immutable, topology-preserving Tuple slice.
  native [
    _ range: Range
  ] -> (
    *: Tuple<***Es>::Positionals::Element,
    **: Tuple<***Es>::Labeled::Element,
  )


  /// The first component, or None for an empty Tuple.
  first -> Option<Tuple<***Es>::At<0>>
    = self.at(0)


  /// The last component, or None for an empty Tuple.
  last -> Option<Tuple<***Es>::At<-1>>
    = self.at(-1)
}
```

A later extension can expose:

```
intrinsic type Lookup<K: Symbol>: Type
```

and, if static Range values can be expressed conveniently in the type-member system:

```
intrinsic type Slice<R: Range>: Type
```

I would defer the public `Slice<R>` member until the slice algebra and static Range domain have been fully specified.

The important point is that the Universe source remains concise, while the compiler has explicit authority to derive stronger results than the broad runtime signatures.

# **23. Recommended semantic-query architecture**

I would introduce a shared Tuple reasoning subsystem rather than distributing the new logic among property checking, subscript checking, type-member normalization, static evaluation, and lowering.

Conceptually:

```
pub trait TupleShapeQueries {
    fn canonical_shape(
        &self,
        subject: TypeId,
    ) -> TupleShapeAnalysis;

    fn cardinality(
        &self,
        subject: TypeId,
    ) -> TupleCardinalityAnalysis;

    fn lookup_integer(
        &self,
        subject: TypeId,
        index: StaticInt,
    ) -> TupleLookupAnalysis;

    fn lookup_label(
        &self,
        subject: TypeId,
        label: CanonicalSymbol,
    ) -> TupleLookupAnalysis;

    fn slice_type(
        &self,
        subject: TypeId,
        range: StaticRange,
    ) -> TupleSliceAnalysis;

    fn dynamic_slice_envelope(
        &self,
        subject: TypeId,
    ) -> TypeId;
}
```

The exact trait organization should follow the existing Telos semantic-query architecture. This interface expresses the separation of responsibilities.

## **23.1. Consumers of the shared algebra**

| Semantic consumer                 | Shared query                                              |
| --------------------------------- | --------------------------------------------------------- |
| Intrinsic `At<I>` normalization   | Integer lookup                                            |
| Dot ordinal checker               | Integer lookup plus fixed-slot requirement                |
| Integer subscript checker         | Integer lookup                                            |
| `at(Int)` checker                 | Integer lookup plus Option wrapping                       |
| Named structural property checker | Label lookup after behavioral miss                        |
| Symbol subscript checker          | Label lookup                                              |
| `get(Symbol)` checker             | Label lookup plus Option wrapping                         |
| Range subscript checker           | Slice type or dynamic envelope                            |
| Size-related optimization         | Cardinality                                               |
| Artifact validation               | Relevant canonical shape/proof validation                 |
| Static evaluator                  | Checked expression authority and shared runtime semantics |

This avoids semantic duplication.

In particular, I would prohibit independently implemented versions of `At<I>` reasoning in:

```
types/projection.rs
expression checker
subscript resolution
static evaluator
runtime specialization
```

Those subsystems should consume one authoritative definition.

## **23.2. Performance constraints for semantic queries**

The algorithm should be designed with semantic-query cost in mind.

| Operation                      | Desirable complexity                                                     |
| ------------------------------ | ------------------------------------------------------------------------ |
| Closed Tuple index analysis    | O(1), after canonical shape access                                       |
| Fixed-label lookup             | O(1) expected with suitable shared indexing, or compact small-shape scan |
| Cardinality                    | O(1), once shape metadata is available                                   |
| Open Tuple integer analysis    | O(n) in relevant fixed components and join work                          |
| Constant closed slice typing   | O(k) in selected type entries unless interned shape views are available  |
| General dynamic slice envelope | O(n), or reusable lane-element projections                               |
| Small union receiver lookup    | Proportional to distinct alternatives                                    |
| Physical runtime slicing       | O(1)                                                                     |

Note the distinction between constant-time runtime slice creation and semantic construction of an exact slice type.

A runtime view containing one thousand components may be created in constant time. Building a canonical proper type containing one thousand independently typed entries may still require linear work unless the type store also supports appropriate sharing.

The specification must not conflate these two cost models.

## **23.3. Caching and invalidation**

Lookup facts should be keyed by canonical semantic inputs:

```
canonical receiver type
+
canonical static key
+
relevant semantic contract/version
```

Do not key the reusable shape calculus by AST node identity alone.

Multiple source expressions can request the same algebraic fact:

```
t.0
t[0]
t.at(0)
```

The expressions have distinct checked semantics, but may reuse the same underlying lookup analysis.

This becomes particularly important for heavily generic packages, reflection APIs, and code that performs repeated Tuple transformations.

At the same time, source-resolution dependencies remain necessary. A cached bare-property resolution must be invalidated appropriately if a behavioral member is added and changes the collision outcome.

# **24. Semantic artifacts and executable validation**

The new specialization system increases the importance of authenticated semantic evidence.

Existing specifications `08`, `09`, and `24` already establish owner-form validation, lane-relative coordinates, and malformed-artifact rejection.

The new checked products need to preserve that discipline.

## **24.1. Evidence that must survive semantic export/import**

For a specialized Tuple access, the portable semantic representation should preserve or reliably reconstruct:

```
struct PortableTupleAccessProof {
    receiver_authority: PortableTypeRef,
    operation_authority: PortableOperationRef,

    static_key: PortableTupleKey,

    payload_type: PortableTypeRef,
    presence: LookupPresence,

    fixed_slot: Option<PortableTupleSlot>,

    expression_type: PortableTypeRef,
}
```

The portable product must contain enough information to validate the claimed relationship.

For example, an artifact must not be allowed to assert:

```
Receiver:
    (Int, *: String, ready: Bool)

Static key:
    1

Claimed result:
    Int

Claimed presence:
    Guaranteed

Claimed projection:
    Positional(0)
```

The shape calculus proves that index one may select a `String` or `Bool`, not the first positional `Int`.

A malformed proof must fail validation before it authorizes executable lowering.

## **24.2. Preserve operation identity in fingerprints**

These expressions may select the same underlying slot:

```
t.0
t[0]
t.at(0)
```

But their complete semantic products are not necessarily identical.

The distinction is:

```
Structural projection fact:
    Positional(0) : Int
```

versus:

```
Checked expression operation:
    StructuralDot
    IntegerSubscript
    IntegerAt
```

The shared projection fact may have the same canonical identity.

The complete checked operation must retain the semantics of the particular access form, including its Option wrapper or error contract.

Otherwise, aggressive canonicalization could accidentally erase meaningful semantic differences.

## **24.3. Runtime coordinate width**

The existing `09` specification documents that the current generic product-slot lowering narrows a semantic `u32` slot index to a `u16` bytecode operand.

That issue remains relevant.

The new Tuple-specific projection and specialization paths must either:

- Use a sufficiently wide executable operand.
- Introduce a documented structural arity limit.
- Select a wide-coordinate instruction when necessary.

They must not inherit unchecked narrowing.

The stronger the static projection authority, the more consequential a forged or truncated coordinate becomes.

# **25. Normative conformance matrix**

The following is the minimum useful test suite I would require before considering this proposal implemented.

## **25.1. Core integer lookup**

| Receiver                         | Key  | Payload           | Presence    | Fixed slot |
| -------------------------------- | ---- | ----------------- | ----------- | ---------- |
| `()`                             | `0`  | `Never`           | Impossible  | None       |
| `(Int, String)`                  | `0`  | `Int`             | Guaranteed  | `P(0)`     |
| `(Int, String)`                  | `-1` | `String`          | Guaranteed  | `P(1)`     |
| `(Int, String)`                  | `2`  | `Never`           | Impossible  | None       |
| `(*: String)`                    | `0`  | `String`          | Conditional | None       |
| `(Int, *: String)`               | `0`  | `Int`             | Guaranteed  | `P(0)`     |
| `(Int, *: String)`               | `1`  | `String`          | Conditional | None       |
| `(Int, *: String)`               | `-1` | `Int \\| String`  | Guaranteed  | None       |
| `(Int, *: String, ready: Bool)`  | `1`  | `String \\| Bool` | Guaranteed  | None       |
| `(Int, *: String, ready: Bool)`  | `2`  | `String \\| Bool` | Conditional | None       |
| `(Int, *: String, ready: Bool)`  | `-1` | `Bool`            | Guaranteed  | `L(0)`     |
| `(Int, *: String, name: String)` | `1`  | `String`          | Guaranteed  | None       |
| `(name: String, **: Bool)`       | `0`  | `String`          | Guaranteed  | `L(0)`     |
| `(name: String, **: Bool)`       | `-1` | `String \\| Bool` | Guaranteed  | None       |

## **25.2. Symbol lookup and collisions**

| Receiver                   | Expression    | Expected result              |
| -------------------------- | ------------- | ---------------------------- |
| `(first: String)`          | `.first`      | `Option<String>`; behavioral |
| `(Int, first: String)`     | `.first`      | `Option<Int>`; behavioral    |
| `(Int, first: String)`     | `[#first]`    | `String`                     |
| `(size: String)`           | `.size`       | `Int`; behavioral            |
| `(size: String)`           | `[#size]`     | `String`                     |
| `(name: String, **: Bool)` | `[#name]`     | `String`, guaranteed         |
| `(name: String, **: Bool)` | `[#other]`    | `Bool`, conditional          |
| `(name: String)`           | `.other`      | Structural diagnostic        |
| `(**: String)`             | `.other`      | Structural diagnostic        |
| `(**: String)`             | `get(#other)` | `Option<String>`             |
| `(Int, String)`            | `get(#other)` | `Option<Never>`              |

## **25.3. Construction and subtype regression cases**

These tests are especially important because they protect direct projection authority.

```
Unknown computed label before fixed label:
    must not synthesize an invalid fixed labeled prefix.

Unknown positional expansion before fixed positional value:
    must not move the fixed value into the prefix.

Unknown labeled expansion before fixed label:
    must not move the fixed label into the prefix.

Reordered labeled subtype:
    must not authorize the supertype's fixed coordinate.

Duplicate selector-shaped labels:
    must use complete canonical Symbol identity.

Selector labels sharing a base name:
    must remain distinct when their canonical Symbols differ.
```

## **25.4. Cross-layer verification requirements**

| Layer                       | Required evidence                                         |
| --------------------------- | --------------------------------------------------------- |
| Parser/AST                  | Correct ordinal syntax and property-key distinction       |
| Checker                     | Exact expression types and correct diagnostics            |
| Generic normalization       | Symbolic `At<I>` resolves after substitution              |
| Subtyping                   | Required coordinates preserved                            |
| Semantic products           | Accurate payload/presence/slot evidence                   |
| Static evaluator            | Same bounds, labels, and Option/error behavior            |
| Semantic artifacts          | Round-trip equivalent lookup evidence                     |
| Executable validator        | Reject malformed slot and authority claims                |
| VM                          | Root/view/Unit/metadata parity                            |
| Optimizer                   | No unnecessary dispatch, materialization, or bounds paths |
| Source tooling              | Structural components distinguished from behavior         |
| Performance instrumentation | Evidence that selected fast paths actually execute        |

For particularly important cases, test the checked semantic products and generated executable instructions directly rather than relying exclusively on successful execution.

# **26. Required amendments to the existing Stable Tuple specifications**

The attached proposal identifies four primary amendments. I would expand that to the following set.

| Specification                                         | Required amendment                                                                              |
| ----------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| `00-ratification-and-end-state.md`                    | Clarify structural projection versus semantic lookup refinement invariants                      |
| `01-canonical-tuple-value-semantics.md`               | Clarify fixed labels as ordered prefix components and behavioral collision policy               |
| `02-tuple-type-shape-and-open-lanes.md`               | Fix computed-label and expansion inference; formalize prefix-preserving subtyping               |
| `03-variadic-binders-as-tuple-values.md`              | Preserve symbolic lane concatenation and generic lookup relationships                           |
| `05-tuple-type-member-algebra.md`                     | Redefine `At<I>`, totality, symbolic normalization, bottom and union behavior                   |
| `06-structural-ordinal-access.md`                     | Require fixed-slot proof independently of `At<I>` result precision                              |
| `07-structural-labeled-access.md`                     | Reverse precedence; specify definitive behavioral miss                                          |
| `08-structural-accessor-semantic-identity.md`         | Reverse collision rules; introduce distinct lookup evidence and authority                       |
| `09-structural-accessor-lowering.md`                  | Consume finalized semantic resolution; distinguish structural and specialized callable lowering |
| `10-typed-tuple-public-api.md`                        | Narrow Symbol results; revise `first`, `last`, and dynamic range envelope                       |
| `12-runtime-intrinsic-tuple-members.md`               | Integrate mandatory semantic result contracts with optional physical specialization             |
| `13-dynamic-tuple-access.md`                          | Replace optional type refinement with normative static-key semantics                            |
| `15-o1-tuple-views-and-slicing.md`                    | Connect slice representations to exact and approximate slice typing                             |
| `20-static-tuple-evaluation-and-slicing.md`           | Preserve checked lookup authority and static/runtime parity                                     |
| `24-runtime-tuple-type-representation-and-recipes.md` | Address substituted type-member normalization and proof validation where applicable             |

I would introduce one additional focused specification:

```
25-tuple-lookup-and-slice-shape-calculus.md
```

Its responsibility should be to define the shared mathematical and algorithmic model underlying:

```
Tuple cardinality
Integer lookup
Symbol lookup
Successful-result type
Presence
Fixed-slot proof
Union receiver combination
Static slice transformation
Dynamic slice envelope
Symbolic normalization
```

Then specifications `05`, `06`, `07`, `10`, `13`, and `20` can reference this single authority rather than restating subtly different lookup rules.

This would reduce the risk of future inconsistencies.

# **27. Recommended implementation sequence**

1. **Establish shape invariants**

   Correct ordered-prefix inference, computed-label classification, canonical Symbol identity, and structural subtyping. Do this before publishing unchecked projection proofs.
2. **Implement the shared shape calculus**

   Introduce cardinality, integer candidate analysis, label analysis, presence, fixed-slot facts, and symbolic normalization.
3. **Retarget&#x20;**`At<I>`**&#x20;normalization**

   Make it a successful-result type operation. Integrate negative indices, impossible results, open tails, and generic substitution.
4. **Implement semantic callable refinement**

   Associate the canonical Tuple lookup routes with result-refinement contracts. Make static integer and Symbol typing mandatory.
5. **Complete structural resolution**

   Implement behavioral-first precedence and lane-relative structural projection, including generic and applicable union-receiver evidence.
6. **Migrate the Universe surface**

   Introduce the precise Symbol return types, compositional `first` and `last`, and lane-preserving dynamic range signature.
7. **Implement static range transformations**

   Begin with exact closed shapes and determinate open slices. Add bounded union-based precision after establishing the canonical normalization policy.
8. **Complete physical specialization**

   Integrate structural reads, checked and unchecked lookup paths, virtual products, immutable views, metadata-backed access, and Option construction.
9. **Qualify artifacts and performance**

   Validate portable evidence, generic substitution parity, static/runtime equivalence, semantic-query costs, and generated executable fast paths.

The order matters. A fast unchecked projection implemented before construction typing and subtype invariants are corrected would amplify existing soundness defects.

# **28. Final assessment**

I believe this proposal takes Telos in the correct direction. Its central innovation is not simply adding more precise return types to Tuple methods. It establishes a coherent relationship between **structural typing, static computation, and executable specialization**.

The resulting language would support several powerful guarantees:

| Knowledge available to the compiler        | Telos behavior                                        |
| ------------------------------------------ | ----------------------------------------------------- |
| Exact fixed component                      | Exact type and direct structural projection           |
| Exact key but variable component           | Precise successful-result union                       |
| Guaranteed presence but variable component | Lookup without a user-visible bounds failure path     |
| Conditional presence                       | Precise payload with explicit absence/error semantics |
| Dynamic integer key                        | Union of all possible component types                 |
| Dynamic Symbol key                         | Union of labeled component types only                 |
| Exact constant slice                       | Exact structural result where representable           |
| Dynamic slice                              | Lane-preserving structural envelope                   |
| Unresolved generic shape                   | Symbolic type relationship preserved                  |
| Virtual immutable product                  | Potentially allocation-free structural operations     |

This is a convincing realization of a **pay-for-what-you-use type and execution model**.

A program operating on precisely known immutable structures should not pay for dynamic member dispatch, runtime label resolution, unnecessary boxing, or avoidable bounds handling.

A program that deliberately introduces runtime variability should pay only for that remaining variability, not lose every other property the type system already knows.

## **28.1. What I would ratify immediately**

The following decisions are sufficiently well-founded to become the revised Stable Tuple direction:

- Behavioral-first bare-property resolution, with fixed structural labels as fallback.
- Structural projections as semantic evidence, never synthesized ordinary getters.
- `At<I>` as a total successful-result type operation.
- Independent payload, presence, and fixed-slot facts.
- Mandatory static-key result specialization authorized by canonical callable identity.
- Precise labeled-lane return types for Symbol lookup.
- `first` and `last` implemented as ordinary typed Telos composition.
- Label-preserving exact slicing for closed Tuple shapes.
- Independent-lane bounds for dynamic slicing.

## **28.2. What must be corrected before implementation**

The most important blockers are:

| Priority | Issue                                                                                     |
| -------- | ----------------------------------------------------------------------------------------- |
| P0       | Computed-label and unknown-length expansion inference violating ordered-prefix guarantees |
| P0       | Ensuring subtype relations preserve fixed lane-relative coordinates                       |
| P0       | Separating semantic result refinement from optional runtime intrinsic optimization        |
| P0       | Preserving generic symbolic `At<I>` relationships                                         |
| P0       | Defining impossible-access diagnostics consistently with generic checking                 |
| P1       | Formalizing open Tuple slicing and representable result approximations                    |
| P1       | Defining union-receiver structural projection                                             |
| P1       | Handling `Never` remainders and uninhabited shapes                                        |
| P1       | Authenticating specialized lookup proofs across artifacts                                 |
| P1       | Preserving complete Symbol identity throughout the compiler                               |

## **28.3. Scope and verification limitations**

This was a specification and architectural review of the attached proposal, grounded in the relevant Stable Tuple files read directly from your `const-data` worktree, along with the current Universe Tuple and Option declarations.

I did not modify the specifications, implement compiler changes, run compiler fixtures, or exhaustively audit every current Rust implementation path. The proposed Rust interfaces and new Telos declarations are architectural targets rather than verified compilable implementations. The precise public syntax for nested type-member projections and future Symbol/Range-valued type projections still requires implementation verification.

The principal design decisions I introduced beyond your proposal are prefix-safe widening for computed labels and expansions, lane-preserving dynamic slice envelopes, explicit generic and union-receiver rules, separation of symbolic normalization from presence, and a dedicated shared shape-calculus specification.

**Overall verdict:** retain the proposal's architecture, correct the identified soundness gaps, and make the shared Tuple shape calculus the central semantic authority. That would give Telos substantially stronger structural inference without unnecessarily complicating its public Tuple API or compromising the compiler's ability to generate efficient code.