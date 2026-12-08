# MLton defunctionalization

Pinned source: `4906345074e3d1c494c6772ca60a0acbcb31493e`.

## Application lowering

`closure-convert.fun:676–710` lowers a higher-order application by inspecting the finite lambda set of the function abstract value and generating a constructor case.

For each possible lambda:

1. pattern-match its generated constructor;
2. extract the environment tuple;
3. coerce the ordinary argument into the lambda's expected abstract representation;
4. call the lambda's generated SSA `Func` directly with `(env, arg)`;
5. coerce the result into the application's result representation.

Conceptually:

```text
case callable of
  LambdaAEnv env => direct_call A(env, arg)
| LambdaBEnv env => direct_call B(env, arg)
```

The target SSA IR is first-order.

## Representation coercion

When a higher-order value flows from one finite lambda-set representation into another, `coerce` emits a case over the source representation and reconstructs the corresponding constructor in the destination representation.

This allows different program points to have different precise finite callable sets while maintaining first-order representation compatibility.

## Telos implications

MLton provides strong evidence for treating these as independent optimizations:

- discover finite callable targets;
- lower finite dynamic dispatch to explicit first-order alternatives;
- independently optimize environment representation;
- let ordinary downstream simplification remove redundant cases/tuples.

For Telos, exact-target selected invocation should normally reuse existing target authority rather than always constructing a new defunctionalized tag. Finite target dispatch may become useful where semantic analysis proves a small closed set but not a singleton.

No recommendation to use generated sum types in Telos is ratified by this checkpoint.
