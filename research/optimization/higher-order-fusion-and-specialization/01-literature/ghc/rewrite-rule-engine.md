# GHC rewrite-rule engine

GHC RULES are typed compiler-time rewrites over Core. Matching is primarily syntactic; rules may be phase-controlled and are exported to importing modules. GHC typechecks rules but does not prove semantic equivalence, confluence or termination.

The transferable Telos principle is therefore not "add unchecked user rewrite rules". It is:

```text
canonical semantic contract
 -> compiler-known fusible projection
 -> typed internal lowering/rewrite
 -> ordinary optimizer
 -> canonical fallback
```

For Telos, canonical collection/Iter identity and semantic authority must admit fusion. Selector spelling cannot.
