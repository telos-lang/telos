# Duration suffix expressions and timeout normalization

**Implements:** ../spec/02-attribute-expressions-and-policies.md. **Owns:** suffix binding and deadline value.

## Existing implementation — do not invent a duration lexer

telos-ast/src/token.rs Token::NumericSuffix { coefficient, suffix }; lexer.rs recognizes contiguous numeric suffixes. parser.rs near 12010 emits Expr::UnqualifiedCall with name=suffix, literal coefficient as one positional PackItem and separate coefficient/name source spans. telos-ast/tests/attribute_syntax.rs tests 13s as s(13). docs/spec/next/attributes/construction-and-constants.md §3 explicitly defines ordinary binding-backed suffix semantics: no global suffix registry, no unit-specific coercion, normal lexical alias/shadow, 1.5s -> s(1.5) (type error if only Int accepted). Native i/j/k imaginary suffixes separate.

packages/universe/src/time/duration.telos is const data Duration private(_ nanoseconds: Int), with class-side nanoseconds/microseconds/milliseconds/seconds/minutes/hours factories taking Int. Exact signed integer nanos already represent the value. No ordinary s/ms factory binding was located in the inspected Universe source; do not claim 900s resolves today without qualifying it. Existing testkit timeout uses Duration.seconds(900).

## Implementation

Provide canonical ordinary, statically admissible suffix functions in the Universe time surface, initially s and ms (additional ns/us/m/h only as separately documented bindings, not language tokens). Their Int overloads return Duration via existing factories. Verify actual module export/import/prelude rules and static admission; avoid broad global injection of ambiguous m. Ordinary source must import/bind the suffix function through usual scope; inside declaration attributes 900s has exactly the same meaning as s(900). Preserve existing shadow/alias semantics and ordinary type checking. Do not add special float handling; fractional support, if desired, is an explicitly designed overload with exact rounding contract.

Header metadata parsing currently accepts inert literals, not suffix calls; extend header syntax per 01 to retain the literal coefficient and suffix with spans, then admit only canonical timeout suffix functions in the preflight environment. This environment is intentionally distinct from arbitrary body lexical bindings; s maps to authenticated Universe time factory, not to a body-local function. It can normalize integer coefficient * canonical unit factor in an exact bounded static evaluation or verified equivalent closed conversion. Both preflight and ordinary policy result must agree on Duration nanos. Avoid treating suffix names in general source as inherently duration units. Header-safe explicit Duration.seconds(n) may be admitted with authenticated getter/call path, not arbitrary calls.

## Boundary and validation

Duration remains signed arbitrary-precision Int; test timeout policy is finite positive representable u64 nanoseconds (catalog V2 timeout_nanoseconds). Check exact mathematical multiplication before narrowing. Reject negative, zero (CLI zero-disable is host policy, not a typed positive timeout), overflow, non-Duration, fractional input without supported overload, invalid header binding and resource exhaustion. 900s -> 900_000_000_000 ns. Do not conflate per-case runtime deadline with compile/setup budget. testkit timeout_from_metadata in testing_attribute.rs is existing conversion seam: inspect/extend its current numeric extraction so full supported u64 range is handled without lossy i64/float conversion. Keep transport nanoseconds exact; supervisor conversion and platform max deadline require validation.

Qualify suffix adjacency, radix and numeric type rules according to existing grammar, aliases, shadows, s(900) parity, ordinary compile/static evaluation, header conversion parity, 500ms, huge integer, negative/zero and boundary u64 values, valid duration plus invalid body, unrelated suffix returning non-Duration. Reuse existing lexer/parser tests; no replacement literal subsystem.
