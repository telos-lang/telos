# IMPLEMENTATION INCIDENT

## 1. Identity

- Program/checkpoint/plan: ATTR001 / C1 / P5, T2
- Repository: `feat-attributes` worktree
- Branch: `feat-attributes`
- Starting and current revision: `cb94f44f52de3fef3bb0888d096a1e4c7b1fee73`
- Task changes are uncommitted. Preserve other work in the checkout.

## 2. Escalation trigger

Canonical generic identity and generic reification are uncertain across staged
semantic evidence and compiler projection. The expected test oracle may also
depend on the interpretation of exact conformance evidence.

## 3. Required invariant

The physical template for a generic field must retain the field owner's
parameter identity, with a checked `StorageRepresentation<T>` proof. Do not
replace canonical identity with parameter names or infer types from runtime
values. Preserve the existing representation guard and P3 G0 dependency.

## 4. Expected architecture

The hook's compiler-issued storage target and checked conformance determine
the physical type. Semantic staging substitutes the caller environment into
retained call evidence; compiler projection consumes that evidence and roots the
resulting generic template for later specialization.

## 5. Observed behavior

The generic fixture defines `Vault<T>._value: T` and a representation with
`Physical = List<T>`. The hook completes and projection obtains a `List`, but
its argument is the `T` owned by the `LayoutDerive` impl, not the `T` owned by
`Vault`. The preserved identity assertion fails. The test does not reach its
subsequent runtime-root and template-recipe assertions.

## 6. Minimal reproduction

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' \
TELOS_UNIVERSE_ARTIFACT=/tmp/telos-attr-invoice-universe.telosc \
TELOS_UNIVERSE_STATE=/tmp/telos-attr-invoice-state \
cargo test -p telos-core --lib represented_generic_physical_type_template_root_survives_projection -- --nocapture
```

Observed: 0 passed, 1 failed; the associated type argument and the logical
field type have different canonical parameter identities. Expected: the
physical argument is the field's canonical `T`, and its runtime recipe is a
template.

## 7. Relevant code path

`static_eval/machine.rs::staged_context_call_evidence` calls
`substitute_staged_conformance_evidence`; `attribute_context.rs::HookRecorder`
records `StagedHookEffect::Represent`; `semantic_lowering.rs::attribute_storage_physical_type`
reads the checked `Physical` binding and `initialize` result from that proof.
The fixture and assertion are in
`telos-core/src/modules/semantic_lowering/attribute_physical_type_tests.rs`.

## 8. Scoped implementation diff

The three class-field fixtures bind the result of `context.represent`, so a
`Unit` return expectation is not imposed on the `PhysicalStorage` call. The
generic assertion now reports parameter owners and retained proof details.
The unrelated invoice example adds dynamic interception. No production
generic inference or evidence code was changed.

## 9. Evidence

The failure reports `List` argument `TypeParameterId(749)`, owned by the
`LayoutDerive` impl, and field type `TypeParameterId(561)`, owned by `Vault`.
These numeric IDs identify this run only. The staged conformance key and exact
trait reference use the field type. The exact conformance environment maps
the representation impl's parameters to that field type, while the associated
binding and its checked initializer result retain the hook-owned parameter.

In the exact-evidence branch of `substitute_staged_conformance_evidence`, the
implementation substitutes the environment, target and trait arguments; it
does not explicitly substitute associated bindings or requirement views.
The corresponding projection branch reads those products directly.

The two `Physical = String` class-field projection tests pass after the fixture
correction. They do not exercise a parameterized physical type.

## 10. Implementer's causal hypothesis

The exact proof was formed under the hook's generic environment, but its
associated binding and requirement view were not closed over the active hook
substitution before staging. Applying only the representation impl environment
may not remove a parameter owned by the hook impl.

## 11. Alternative hypotheses

The evidence product may intentionally retain the hook parameter and require a
separate certified substitution at projection, or the test may need to compare
the types under an established semantic equivalence environment. Verify the
proof's intended contract before changing either layer or the assertion.

## 12. Attempts already made

No production correction has been attempted for this identity failure. The
fixture correction removed an unrelated `PhysicalStorage <: Unit` conflict;
an explicit `()` return was rejected by static-call preflight, so the hook now
uses an implicit `Unit` return.

## 13. Why local authority is insufficient

The choice affects the meaning and closure of canonical conformance evidence,
generic identities, and downstream runtime type recipes. A projection-only
rewrite could hide a semantic ownership defect; weakening the assertion could
publish the wrong specialization.

## 14. Decision requested

Should exact conformance associated bindings and requirement views be closed
over the hook environment when staged, or is another existing certified
substitution authority responsible? Specify the owning correction and focused
tests before resuming this generic path.
