# MLton higher-order flow analysis

Pinned source: `4906345074e3d1c494c6772ca60a0acbcb31493e`.

## Abstract domain

`abstract-value.fun` distinguishes first-order values from higher-order structure. Function values are represented by `LambdaNode`, whose state contains:

- the current set of possible lambdas;
- propagation edges (`coercedTo`);
- handlers notified when a newly discovered lambda reaches the node.

`LambdaNode.send` computes the newly added lambda-set difference, forwards it to all coercion targets, and invokes registered handlers. `unify` merges nodes and propagates each side's previously unknown lambdas to the other side.

This is a monotone finite-set propagation mechanism over syntactic lambdas, embedded in a structural abstract value domain.

## Flow through the program

During `closureConvert` initial analysis (`closure-convert.fun:215–388`):

- a function declaration creates an abstract lambda value;
- variable aliases reuse the source abstract value;
- tuples preserve higher-order structure field-by-field;
- selection projects the corresponding abstract component;
- refs, arrays, vectors and weak containers propagate compatible higher-order values through the domain;
- an application registers a handler on the abstract function value.

When a possible lambda reaches an application handler, its argument abstract value is coerced to the lambda formal and the lambda result is coerced to the application's result. Newly discovered function values can therefore induce additional propagation transitively.

## Target sets

The application lowering consumes the final lambda set attached to the function expression. The target information is not a single boolean "known" flag; it is an explicit finite set.

This makes three states naturally observable for Telos correspondence:

```text
empty/unreachable
singleton exact lambda
finite multi-target lambda set
```

MLton's whole-program model does not need an open-world `Unknown` top value in the same way Telos likely will. Telos should therefore not copy the domain literally.

## Complexity and transferability

The source uses interned/unique lambda sets plus disjoint-set-backed nodes and delta propagation. Important transferable properties are:

1. propagation only forwards newly discovered targets;
2. equality/unification of higher-order values is explicit;
3. higher-order structure inside products is tracked structurally;
4. applications subscribe to target discovery instead of repeatedly rescanning the whole program.

A Telos analysis must add explicit widening/budget behavior because its compilation model is not MLton's closed whole-program model.
