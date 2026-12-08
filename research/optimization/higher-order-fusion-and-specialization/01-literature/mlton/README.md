# HOF-R002 — MLton higher-order flow and defunctionalization

State: source checkpoint. Pinned upstream revision `4906345074e3d1c494c6772ca60a0acbcb31493e` (master, 2026-11-23), accessed 2026-12-08. MLton is released under the repository HPND-style license; the cached LICENSE and SHA256SUMS are under `.artifacts/upstream-source/mlton/`.

The local source corpus contains 16 files (license plus 15 compiler files), approximately 280 KB. No MLton compiler is installed locally and no compiler build or runtime benchmark has been performed. The evidence below is source-level unless explicitly marked derived.

## Compiler position

`mlton/main/compile.fun:462–510,639–646` establishes:

```text
XML
  -> Monomorphise
SXML
  -> SXML simplify
  -> ClosureConvert
SSA
  -> SSA simplify
  -> SSA2 -> RSSA -> Machine
```

SXML is already monomorphic. Closure conversion therefore does not demonstrate that Telos can avoid generic specialization; it demonstrates a distinct mechanism for discovering and representing higher-order callable flow after generic elimination.

## Source map

| Source | Role |
|---|---|
| `closure-convert/abstract-value.fun` | abstract higher-order values and lambda-set propagation |
| `closure-convert/closure-convert.fun` | flow analysis, generated closure datatypes, apply lowering, function conversion |
| `closure-convert/lambda-free.fun` | free-variable and mutually-recursive-function analysis |
| `closure-convert/globalize.fun` | marks values available globally and removes them from environments |
| `xml/sxml-tree.sig` | SXML higher-order source IR |
| `xml/sxml-simplify.fun` | pre-closure-conversion simplification |
| `ssa/ssa-tree.sig`, `ssa-tree.fun` | first-order target IR |
| `ssa/simplify.fun`, `ssa/shrink.fun` | downstream cleanup |
| `main/compile.fun` | pass ordering |

## Principal mechanism

The closure converter first associates higher-order variables with abstract values. Function-valued abstract values contain a set of possible lambdas. Coercion and unification propagate newly discovered lambdas monotonically through the program, including through tuples and mutable containers modeled by the abstract domain.

For each distinct reachable lambda set, `lambdasInfo` creates a fresh datatype. Each constructor identifies one lambda and carries that lambda's environment tuple. A function application is then translated to a `case` over the function value; every constructor arm extracts the environment and makes a direct SSA call to the corresponding first-order function.

Each converted function receives two explicit parameters:

```text
(environment_tuple, ordinary_argument)
```

and begins by detupling the environment into the free variables required by its body.

## Important qualifications

- MLton is a whole-program compiler and the analyzed stage is already monomorphic.
- Closure conversion itself creates explicit environment tuples and dispatch datatypes; subsequent SSA optimization is expected to eliminate redundant representation where possible.
- A singleton target set produces a one-constructor application case structurally, but this checkpoint has not yet experimentally verified which downstream pass removes that case or environment.
- No compile-time or runtime cost has been measured.
- No claim is made that this representation should be copied into Telos.

See the focused dossiers in this directory and the Telos correspondence under `02-current-state/`.
