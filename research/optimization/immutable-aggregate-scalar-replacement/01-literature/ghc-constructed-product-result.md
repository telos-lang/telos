# IASR-R002 — GHC Constructed Product Result analysis

**State:** source-audit checkpoint; core algorithm and consumer relationship traced.  
**Reference:** GHC 9.12.2 release, peeled commit [383be28ffdddf65b57b7b111bfc89808b4229ebc](https://github.com/ghc/ghc/tree/383be28ffdddf65b57b7b111bfc89808b4229ebc), accessed 2026-12-08.  
**License:** [Glasgow Haskell Compiler License](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/LICENSE); attributed implementation descriptions and original pseudocode below.  
**Independent probe:** locally installed GHC 9.14.1, not the pinned source version; see [probe evidence](../05-experiments/ghc-cpr-core-probe.md).  
**Telos baseline:** feat/const-data, HEAD 89fa9338f45d5be29527602568db8453853e3abb; live tree, not assumed clean.

## 1. Executive finding

CPR answers a more specific question than type analysis: when a sufficiently applied function returns normally, can its result be described as a known constructed data constructor such that returning its components instead of a boxed object is useful and semantically permissible? It is not equivalent to proving the result's nominal type, non-escape, uniqueness, eager evaluation, or the absence of all allocation in the function.

The answer is encoded as an arity-sensitive, recursively structured abstract result, published as an Id CPR signature. The worker/wrapper pass consumes the result and constructs an internal calling convention. Subsequent simplification removes constructor/destructor pairs when possible. A result that is known to be a product type need not qualify: returning a pre-existing shared object can make unpack-and-repack worse.

The key Telos lesson is a **positive producer-side result representation contract**, complemented by consumer demand and an explicit specialized ABI. Exact inline scalarization (T0026) is one route, but it cannot solve arbitrary recursive, large, or deliberately non-inlined calls. CPR is a reference for extending product virtualization across these boundaries without always copying the function body.

## 2. Source map and provenance

| File | Role |
|---|---|
| [GHC.Types.Cpr](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Types/Cpr.hs) | Abstract lattice, joins, arity operations, serialization |
| [GHC.Core.Opt.CprAnal](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs) | Core analysis, environment, transfer functions, recursive groups |
| [GHC.Core.Opt.WorkWrap](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs) | Binding selection and worker/wrapper orchestration |
| [GHC.Core.Opt.WorkWrap.Utils](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs) | Representation eligibility, transit variables and split construction |
| [GHC.Core.Opt.Pipeline](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/Pipeline.hs) | Demand → CPR → worker/wrapper → simplification |

Pinned source cached under `.artifacts/ghc-source/` with upstream LICENSE. CprAnal.hs: 1252 lines, SHA-256 `c619c938efedb2b9a3affa71bb99fb059e13afaa17fc65c92c5a38448f7d6c44`; Types/Cpr.hs: 247 lines, SHA-256 `788dd0f1ffa0e3ebd953b1017ef9eab0a4a013102b5056ef751465e363059431`.

Primary paper: Constructed Product Result Analysis for Haskell, DOI [10.1017/S0956796803004751](https://doi.org/10.1017/S0956796803004751), referenced by the implementation itself. This checkpoint audits the release source, not the full paper or all historical implementations.

## 3. Semantic and physical distinction

Illustrative Haskell:

```haskell
data P = P !Int !Int
make x = P (x + 1) (x + 2)
use x = case make x of P a b -> a + b
```

A normal boxed implementation constructs P and passes its reference back. When the result constructor and permissible field representation are proven, a specialized worker can instead transfer fields. The ordinary wrapper reconstructs P when callers need it. For a projection-only caller, simplification cancels reconstruction against the pattern match.

Contrast:

```haskell
identityP p = p
lazyPair x = (error "unused", x)
```

The first function does not automatically justify returning constituent values: it may simply forward shared storage. Demand analysis may establish additional argument-unboxing facts, so the actual result is context-sensitive. The second can have outer CPR but must not force the erroneous field merely to achieve deep unboxing. GHC's lazy evaluation means even a pure expression may diverge when forced. Telos must substitute its own evaluation/effect/failure rules; do not import Haskell strictness semantics.

## 4. Abstract domain

The actual GHC representation is defined in [Types/Cpr.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Types/Cpr.hs#L29-L194). Compact reconstruction of the definitions (not verbatim source):

```haskell
-- Explanatory pseudocode, not a replacement implementation
Cpr = Bottom
    | Constructor(tag, nested_field_facts)
    | FlatConstructor(tag)
    | Top
CprType = (value_argument_arity, Cpr)
CprSig = wrapper(CprType)
```

| Actual symbol | Meaning |
|---|---|
| BotCpr | Bottom approximation; result does not return at the relevant saturation |
| ConCpr_ | Known constructor tag with facts for representation fields |
| FlatConCpr | Same known constructor with no useful nested facts; compact encoding |
| TopCpr | Unknown/unusable constructed result fact |
| CprType.ct_arty | Number of value arguments before result fact can be unleashed |
| CprType.ct_cpr | Result fact at that arity |
| CprSig | Stored signature, validated at the callable's arity |

The exported pattern synonym ConCpr canonicalizes an all-top field list to FlatConCpr. The compact representation avoids storing redundant lists for the common shallow case. The tag identifies a constructor in the context of its type; it is not a globally unique semantic type identity. For Telos, key facts by canonical construction and instantiated type/shape where needed.

### 4.1 Join operation

The actual lubCpr implements:

| Left | Right | Join |
|---|---|---|
| Bottom | X | X |
| C(tag, fields) | C(same tag, fields') | C(tag, pairwise joins) |
| Flat(tag) | C(same tag, any) | Flat(tag) |
| C(tag A) | C(tag B), A != B | Top |
| Top | Any nonbottom | Top |

If field-list lengths disagree, lubFieldCprs returns an empty list, canonicalized to a flat fact. Incompatible nonbottom arities in lubCprType yield top; bottom can be extended in arity under the implemented conditions. Equality of top types ignores arity. The join deliberately loses precision where incompatible alternatives would require a richer representation domain.

This is an abstract interpretation domain, not a collection of heuristic predictions. In Telos, an incompatible shape must never justify reinterpreting unrelated leaf slots as one product. Conservative shape joins can support exact same-constructor branch results without needing general union representation specialization.

### 4.2 Saturation

applyCprTy reduces outstanding arity by the supplied value argument count if it is not oversaturated; oversaturation loses nonbottom result knowledge. abstractCprTy adds a value argument to non-top facts. mkCprSigForArity returns top on mismatch.

Type arguments are not counted as value arguments in the expression application traversal. For Telos a representation contract must likewise be valid for the actual callable activation, instantiated types, receiver/arguments and selection proof; a partial or unknown callable cannot automatically inherit a saturated direct-call contract.

### 4.3 Serialization and compactness

Types/Cpr.hs defines Binary instances for Cpr and CprType, with tags for top, bottom, flat and recursive constructed facts. CprSig derives Binary. The consumer in CprAnal uses idCprSig for imported functions. The exact interface export/import path and recompilation fingerprints remain to be audited; binary support alone does not establish every cross-module guarantee.

The SigEnv implementation ([CprAnal](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L624-L702)) splits known-top IDs into a compact UnVarSet and stores non-top signatures in VarEnv CprSig. Lookup first checks known top. This distinguishes a locally known lack of information from missing information that might be supplied by another transformer or imported signature. A comparable Telos summary store should avoid expensive per-node objects for the common unknown state.

## 5. Analysis driver and transfer functions

[cprAnalProgram](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L177-L204) folds over top-level bindings with an environment. Nonrecursive bindings analyze once; recursive groups use cprFix. The transformed Core retains CPR annotations and is forced via seqBinds to avoid retained analysis thunks. Optional diagnostic output prints CPR signatures.

The analysis is a recursive interpreter over Core, returning a pair of the abstract result and updated expression, rather than generating a separate executable representation:

```text
analyse(env, e) -> (result_fact, annotated_e)
  literal/type/coercion  -> unknown
  cast/tick              -> propagate child fact and retain node
  lambda value argument  -> derive arg fact from demand;
                            analyse body; abstract one value arg
  type lambda            -> analyse body without adding value arity
  case scrutinee         -> analyse scrutinee;
                            bind scrutinee and compatible constructor fields;
                            analyse all alternatives; join result facts
  let nonrecursive       -> analyse binding; extend environment; analyse body
  let recursive          -> solve recursive group; analyse body
  application/variable   -> gather value argument facts;
                            resolve transformer or stored signature
```

Source: [cprAnal/cprAnalAlt](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L206-L290). In a DataAlt, field facts propagate only with a zero-arity scrutinee fact and compatible constructor/field representation; unknown shape gives top, bottom gives bottom. This prevents mismatched constructor or arity assumptions.

### 5.1 Application resolution order

[cprAnalApp and cprTransform](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L303-L350) peel applications, retain rebuilt arguments and collect facts for non-type arguments. The transformer order is significant:

1. Local signature lookup; apply actual argument count.
2. Eligible data-structure unfolding; analyze known RHS.
3. Bespoke known-key transformer (runRW# is the inspected example).
4. Remaining local data-structure bindings: top.
5. Constructor wrapper: analyze unfolding.
6. Constructor worker: derive constructor and permitted nested facts.
7. Imported function: use its stored CPR signature at the supplied arity.

This is not unlimited interprocedural body exploration. Ordinary function calls use a summary; a restricted unfolding path is reserved for selected structures/wrappers.

### 5.2 Constructor transformer

[cprTransformDataConWork](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L364-L389) requires:

- no existential type/coercion variables;
- representation arity no greater than mAX_CPR_SIZE (10 at this revision);
- exact saturation by representation arguments;
- constructor not classified definitely recursive by memoized analysis.

Each nested field fact is retained only if its own result arity is zero and either the representation field is marked strict or the argument satisfies exprTerminates. The latter is a deliberately simple test using exprIsHNF. Otherwise nested fact is top while outer constructor knowledge remains.

Important: the ten-field cutoff is applied to the constructor's immediate representation arity here; it is not proof of a global ten-leaf cap for arbitrary nested result shapes. Source note [size rationale](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L602-L622) warns about stack return traffic, reboxing and compile allocation. The reported 15% compiler-allocation regression for T15164 in an unregisterised validate build is a historical source-note observation, not independently reproduced here.

### 5.3 Function binders and thunk barriers

[cprAnalBind](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L496-L528) gives dictionary functions a top signature, skips analysis of selected data-structure bindings, analyzes other RHSs, trims CPR for a thunk that remains non-strict, validates arity and strips CPR under OPAQUE. A non-HNF RHS that is not a join and is not strictly used can stay a thunk. Trimming preserves bottom but discards constructor CPR.

The reason is not that its type ceased to be a product: the optimization could destroy sharing or force evaluation at an inappropriate point. Read [data structure and sharing notes](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L866-L984). The detailed unfolding eligibility and thunk-splitting invariants are a remaining audit slice.

### 5.4 Demand-analysis relationship

[extendSigEnvForArg/argCprType](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L712-L735) anticipates argument unboxing that worker/wrapper will perform. An absent argument yields top; unboxed product demand can yield nested constructed facts, and unboxed polymorphic demand a flat constructor fact. This helps propagate a result shape through a function whose input will already be decomposed.

The implementation deliberately combines demand and result transformations into one worker/wrapper pass rather than performing separate argument and result split passes ([phase-ordering note](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L152-L174)). For Telos, this supports a single representation ABI planner consuming independently established input and output facts.

## 6. Recursive fixed point

[cprFix](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L392-L432) operates on a recursive binding group. On a virgin analysis, ordinary functions initialize to bottom, data structures and dictionary functions to top. The environment is seeded with signatures. Each round uses mapAccumL to update bindings and environment in group order, then compares all binder CPR signatures against the previous round; it stops when equal. Later rounds clear the virgin flag, restored on exit.

Original explanatory reconstruction:

```text
facts = bottom for ordinary recursive functions, top for excluded binders
repeat:
    previous = facts
    for binding in group order:
        fact, annotated_rhs = analyse_binding(binding, facts)
        facts[binding] = fact
until facts == previous
```

For a recursive producer returning a constructed product on its base case and recursively returning the result on the other branch, bottom initialization allows the first join to discover the constructor rather than immediately lose information to top. The constructor/tag fact is then propagated through recursive calls until stable.

No iteration-count bailout is visible in this pinned loop. Do not claim a fixed number of passes or linear worst-case time. Recursive constructor detection is memoized with fuel 3 ([environment initializer](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L656-L673)); the implementation's detailed recursion/sharing rationale is in [notes](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs#L985-L1147). A Telos implementation should explicitly bound summary depth, leaves, SCC reprocessing and overall compile-time expenditure, falling back conservatively when a budget is exceeded.

### Complexity (derived)

For a binding group with B total traversed Core nodes, I fixed-point rounds, and nested abstract facts of bounded size D, a rough traversal component is O(I × B × D), excluding lookup, type normalization, unfolding expansion, recursion checks and annotations. This is a reasoning model, not an upstream guarantee or measured bound. The important cost drivers are recursive reanalysis, nested joins and type/constructor inspection, not just function count. Compact top/flat representations and memoized recursion checks directly target these costs.

## 7. From proof to optimized result

The analysis writes Id CPR facts, not a virtual heap object. [WorkWrap.splitFun](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs#L759-L810) retrieves the signature, checks arity and calls mkWwBodies with result CPR and input demand. [mkWWcpr_entry](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L1484-L1523) constructs result-unpacking and rebuilding contexts. See the companion [worker/wrapper dossier](ghc-worker-wrapper.md).

Illustrative flow:

```text
original function: f(args) -> Product
CPR summary: result at arity n is C(fields)
worker: f.worker(representation_args) -> transit leaves
wrapper: original f(args) -> reconstruct C(worker(...))
consumer: project(f(...))
simplifier: expose wrapper, cancel constructor/projection
final consumer: direct f.worker(...), consume leaves
```

The critical savings depend on simplification exposing the wrapper and consumer. Merely adding a multi-result worker while all callers immediately rebox can add overhead. For Telos, a worker return layout must be usable directly by the call lowering/product domain, not require a generic temporary tuple Value.

## 8. Independent executable Core probe

Using local GHC 9.14.1, compiled an original fixture at -O2 with Core Lint, then with -fno-cpr-anal. Source audit version remains 9.12.2.

| Case | CPR on | CPR off / barrier |
|---|---|---|
| NOINLINE strict pair producer | Worker returns two Int# transit values | Worker returns P |
| Recursive producer | Recursive worker returns two Int#; direct worker self-call | Base case constructs P; worker returns P |
| Projection consumer | Direct worker call and scalar addition | Case on returned P |
| Lazy pair with error field | Unboxed outer tuple of lifted Int values; error not forced by worker | Nested field forcing not justified |
| OPAQUE producer | Top/blank result signature, boxed P boundary | No specialized result assumed |

Observed Core, not a runtime timing or exact allocation count. The fixture and commands are in [probe evidence](../05-experiments/ghc-cpr-core-probe.md).

## 9. Telos correspondence and transfer requirements

Existing Telos source from R001: VirtualShapePlan describes exact product/nested shape and scalar leaf offsets; ActiveVirtualProduct denotes actual compiler frame slots. ProductFunctionPlan is body-local. These are not automatically a callable result proof.

Candidate fact model (conceptual, unratified; not existing Rust interfaces):

```text
ResultRepresentationSummary =
    Unknown
  | NoNormalReturn
  | ConstructedProduct {
        canonical_identity,
        exact_instantiated_shape,
        fields: [result facts / leaf representation facts],
        saturation_contract,
        ownership_and_effect_obligations
    }
  | ForwardedProduct { parameter_or_receiver, shape }  // separate proof if useful
```

Do not conflate constructed and forwarded products. Forwarded arguments may preserve sharing without materialization if already virtual, but forcing a physical product through an unpack/repack interface could regress. Distinguish a semantic shape proof, actual availability of a leaf representation, and profitability of selecting that representation at a call site. A positive fact alone does not authorize a new ABI.

Required consumers:

- exact call planner: resolve selected callable and compatible internal entry;
- inline planner: import virtual shape/leaf values directly through T0026;
- return lowering: produce canonical ordered leaves on every normal path or retain fallback;
- join handling: merge only compatible result identities and actual representations;
- artifact/interface admission: validate summary revision, representation ABI and dependency identity;
- runtime verifier: check slot count, layout, ownership, and exceptional exit behavior.

Research does not yet establish the owning Telos summary type, dependency fingerprint, physical scalar ABI, or full call/return architecture. Inspect live code before designing them. Existing T0026 is explicitly an inline-region target, not evidence that an out-of-line multi-result ABI exists.

## 10. Verification and remaining work

1. Audit pinned upstream CPR regression corpus (T18174, T18109 and relevant opaque/recursive/arity cases), source-note examples and interface serialization.
2. Inspect recursion detection, sharing exceptions, and exact fixed-point convergence risks in further depth.
3. Trace current Telos return construction, selected invocation, frame/stack and exceptional exits; reconcile T0026, T0025, T0145 and CFG/alias/typed-local tickets.
4. Establish producer/consumer eligibility matrix and physical result ABI before proposing a worker architecture.
5. Qualify against actual Telos instrumentation: dynamically executed materialization, leaf traffic, callable activations, dispatch, reference-management costs, compile time and code size.

**Confidence:** source-confirmed upstream mechanisms; independently observed Core from a different installed release; Telos mappings derived and provisional. No performance parity, production design selection or new ticket authorized.
