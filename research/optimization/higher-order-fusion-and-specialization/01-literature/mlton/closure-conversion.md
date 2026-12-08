# MLton closure conversion

Pinned source: `4906345074e3d1c494c6772ca60a0acbcb31493e`.

## Free-variable preparation

`LambdaFree.lambdaFree` records free variables for each lambda. For a mutually recursive `Fun` group, every lambda receives the same external free-variable vector; recursive references belonging to the same group are recorded separately as `recs`.

`Globalize.globalize` then marks values that can be made global. Closure conversion removes such values from lambda free-variable and recursive vectors before constructing runtime environments.

## Environment type

`lambdaInfoType` defines an environment as a tuple of the converted types of the lambda's remaining free variables.

For each distinct possible-lambda set, `lambdasInfo` creates a fresh datatype. Every constructor corresponds to one concrete lambda and contains exactly one field: that lambda's environment-tuple type.

Conceptually:

```text
datatype CallableSet =
    LambdaAEnv of EnvA
  | LambdaBEnv of EnvB
  | ...
```

This is generated compiler IR, not an SML source-level declaration.

## Lambda materialization

A lambda expression is converted to the appropriate generated constructor carrying `lambdaInfoTuple info`, i.e. the current values of its free variables.

A mutually recursive function group constructs one environment tuple and recreates the recursive function values by injecting that same environment through their constructors.

## Converted function ABI

`convertLambda` emits a first-order SSA function with two parameters:

```text
(env, argument)
```

At entry it detuples `env` into the renamed free variables and recreates the recursive function values that refer back to the environment.

This separation is directly relevant to Telos:

- callable target identity;
- environment payload;
- recursive self/group reconstruction;

are separate compiler concepts.

Telos must additionally preserve block home-frame identity, mutable shared upvalue cells, lexical class/super state, intrinsic context, and generic/conformance environments when those are semantically required.
