# Attribute staging, construction, and composition

Status: **candidate normative amendment for Telos NEXT**, revised 2026-11-20.

This subtree defines the staging, construction, constant-value, composition, and
materialization rules for Telos attributes. It is intentionally placed at the
requested singular path `docs/spec/next/attribute/`.

The broader attribute model remains in [../attributes/](../attributes/). Where
this subtree conflicts with the older text in that candidate subtree, **this
subtree takes precedence** for:

- outer attribute call syntax and argument Packs;
- static versus runtime attribute-value requirements;
- the relationship between ordinary `const` evaluation and compiler-staged
  attribute hooks;
- compiler-issued elaboration capabilities;
- static construction and materialization of attribute configuration;
- composition of attribute effects and runtime behavior.

No separate macro language, AST API, quasiquotation system, or attribute-only
constant language is introduced.

## Core model

```text
@attribute(arguments...)
        |
        v
ordinary typed Telos construction
        |
        +-- passive only -----------------> retained/reflected value
        |
        '-- privileged consumer
                |
                v
        closed static reduction
                |
                v
 compiler-staged privileged hook
        |
        v
 bounded attribute transaction
        |
        +-- layout
        +-- implementation
        +-- registration
        '-- runtime mediation
                |
                v
        validate + freeze + publish
```

The central distinction is:

> **Attribute configuration may be static while the behavior installed by the
> attribute is fully dynamic at runtime.**

For example, `@retry(every: s(3), maximum: 5)` freezes the duration and retry
count during declaration elaboration. The retry loop, delays, failure
observation, and repeated `proceed()` calls remain ordinary runtime Telos.

## Documents

| Document | Ownership |
|---|---|
| [staging-and-const.md](staging-and-const.md) | static configuration, compiler staging, `const` boundaries, diagnostics |
| [construction-and-constants.md](construction-and-constants.md) | ordinary call grammar, usable values/constructors/constants, `s(3)` |
| [developer-api-amendments.md](developer-api-amendments.md) | corrected privileged-hook/context API and effect boundary |
| [composition-and-materialization.md](composition-and-materialization.md) | stacking, phase precedence, frozen runtime payloads, artifacts, reflection |

## Normative invariants

| ID | Rule |
|---|---|
| ATTR-CALL-GRAMMAR | `@name(args...)` uses the ordinary Telos call-argument Pack grammar, including labels and normal line breaking |
| ATTR-ORDINARY-CONSTRUCTION | attribute application constructs an ordinary Telos value whose type conforms to `Attribute` |
| ATTR-PRIVILEGED-STATIC | an application selected by any privileged/static consumer must reduce to a closed static value |
| ATTR-PASSIVE-RUNTIME | passive metadata with no privileged/static consumer may retain the existing runtime materialization lane |
| ATTR-NO-STATIC-FALLBACK | failure to statically reduce privileged configuration is an error; it never degrades to passive metadata |
| ATTR-HOOK-STAGED | privileged hooks are ordinary methods invoked by the compiler's declaration-elaboration stage, not source-level `const` requirements |
| ATTR-HOOK-SUBSET | hook bodies use the ordinary static-expression subset plus exact compiler-issued attribute capability operations |
| ATTR-CAPABILITY-NOT-CONST-NATIVE | `reserve`, `transform`, `publish`, `intercept`, `provide`, and `reject` are compiler elaboration effects, not ordinary `const native` functions |
| ATTR-RUNTIME-DYNAMIC | installed code may observe clocks, services, failures, mutable state, and other runtime information without changing frozen topology |
| ATTR-MATERIALIZE-ONCE | a reduced configuration is materialized from its static semantic value; its source initializer is not rerun to configure the declaration at runtime |
| ATTR-CONFIG-DETERMINISTIC | static attribute evaluation obeys ordinary static budgets, dependency tracking, cold/incremental agreement, and cross-package `const` rules |
| ATTR-NO-ATTRIBUTE-DSL | there is no separate annotation-expression, macro, token, or metaprogramming language |
