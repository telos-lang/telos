# Product pattern decomposition — provisional design

Status: SOURCE-GROUNDED / DERIVED. This is a distinct use-classification extension, not an authorized ticket.

## Current gap

Product planning only creates root candidates for name bindings whose initializer itself is a recognized product construction.

A destructuring declaration:

    let (a, b) = tuple

has no virtual root binding in ProductPlanner.

Current compiler behavior requires a whole subject Value first.

For anonymous Tuple destructuring it then:
- stores the subject in scratch;
- tests runtime class Tuple;
- checks size;
- invokes at(_) / labeled lookup;
- binds the extracted values.

Record destructuring similarly uses runtime Record checks and lookup operations.

Nominal Data declaration destructuring is better semantically: the checker can certify a complete nominal product pattern as statically irrefutable and projects exact Data component identities into ExecutablePattern::Product. Even there, codegen currently starts from a materialized subject Value and emits membership/component reads.

## Two optimization classes

### A. Producer-to-destructuring destination

Source:

    let (a, b) = (exprA, exprB)

or after exact inlining:

    let (a, b) = exactCallReturningTuple()

If the producer's exact product shape is known and the declaration pattern is proven irrefutable, bind produced leaves directly to the destination bindings.

No intermediate aggregate needs to exist.

This is destination-driven product lowering:

    producer leaves
      -> declaration bindings

rather than:

    producer leaves
      -> BuildTuple
      -> scratch Value
      -> class/size/at
      -> bindings

### B. Destructuring an existing virtual value

Source:

    let p = Pair(...)
    let Pair(x, y) = p

or equivalent certified nominal pattern.

The pattern is a virtual-safe decomposition use:
- root exact product membership can be proven from the virtual value's semantic identity;
- component bindings can read leaf/subshape values directly;
- nested child patterns continue recursively.

This must aggregate as projection/decomposition demand rather than a whole-value use.

## Irrefutable versus refutable patterns

Do not bypass runtime failure behavior merely because a pattern looks structural.

### Statically irrefutable declaration pattern

Safe direct leaf decomposition requires semantic authority that:
- subject exact product type/shape matches;
- required fields/coordinates exist;
- no dynamic row/expansion uncertainty remains;
- declaration pattern is accepted as irrefutable.

The nominal Data checker already has this concept through `resolve_declaration_product`.

Anonymous Tuple/Record declarations need equivalent exact-shape certification before eliminating class/arity/key checks.

### Refutable match / if-let / while-let

A virtual subject can still avoid backing allocation, but the pattern operation must preserve:
- membership tests that are not statically known;
- failure edge behavior;
- child literal/type tests;
- exact case/generic evidence;
- Record key existence semantics.

When exact virtual product identity proves the root membership true, only the root check can disappear. Child tests/failure edges remain.

This is analogous to current virtual variant pattern matching, but must honor E013 case-environment rules for variants.

## Nominal Data declaration path

The semantic layer already projects `ExecutablePattern::Product { owner, membership, fields }` with exact component indices.

For a virtual Data whose retained exact type proves the same pattern:
- skip whole-value scratch;
- skip root membership test when statically true;
- route each requested field to its virtual leaf/subshape;
- stage bindings and publish only after the full declaration pattern succeeds.

For an irrefutable certified declaration, failure should be statically impossible. Preserve the compiler's staged-binding publication discipline anyway.

Represented Data remains excluded: canonical component observation may execute read adapters.

## Tuple declaration path

Current legacy Tuple destructuring performs class + exact arity + public element reads.

A future semantic certificate for an exact closed Tuple subject can retain:
- exact tuple type;
- positional/labeled topology;
- component indices;
- child patterns.

Then:
- class is statically Tuple;
- arity is statically known;
- positional coordinates map directly to virtual leaves;
- labeled coordinates use exact canonical tuple metadata.

Do not remove these checks for a dynamic/opaque Tuple-typed protocol value without exact product authority.

## Record declaration path

Closed exact Record shape can similarly map pattern labels through canonical FieldKey/logical-index authority.

Record rest destructuring is a different case:
- it constructs a remainder Record value;
- direct leaf binding of selected fields is easy;
- keeping the remainder virtual requires a subrecord/view representation or canonical remainder materialization.

First slice should support rest-less exact Record destructuring only.

## Interaction with aliases

A name child pattern can create a VirtualProductRef rather than a runtime Value when it binds an entire nested transparent subproduct.

Example:

    let Outer(money: m, id: id) = outer

can bind `m` as a subshape alias if the nested component remains virtual.

Scalar children bind ordinary Values or later typed scalar locals.

## Interaction with T0026

Product-result inlining and destructuring should share a destination abstraction.

The caller can provide:

    ProductPatternDestination {
        requested leaves/subshapes
        binding publication plan
    }

An inlined result constructor writes directly to those destinations.

This is stronger than first materializing an inlined Tuple/Data result and then running pattern code.

## Ecom relevance

`examples/ecom/src/query.telos` contains several exact Tuple destructuring sites, including:
- projected OrderSelection Triple result;
- projected Pair result;
- rows read as exact `List<(OrderId, Money, OrderTime)>`.

The first two are especially relevant if `project(...)` becomes an exact-inline product-result producer.

This is not the primary `priceBatch`/Money accumulator path, but it is a real Ecom product-boundary workload.

## Planning model

Extend use classification with:

    ProductDecomposition(pattern_site)

A decomposition contributes demand for the selected leaves/subshapes, not an unconditional whole-value use.

Planner must distinguish:
- producer direct-to-pattern;
- existing virtual root decomposition;
- canonical subject fallback.

## First slice

1. nominal irrefutable Data declaration pattern over virtual root;
2. exact static Tuple literal -> Tuple destructuring declaration;
3. exact inlined Tuple result -> destructuring declaration;
4. rest-less exact closed Record;
5. refutable virtual product match only after attribution shows value.

Do not start with arbitrary dynamic destructuring or Record rest.

## Measurement

T0019 should attribute materialization caused solely by declaration-pattern subject formation.

Useful counters:
- product_pattern.candidates;
- product_pattern.direct_leaf_bindings;
- product_pattern.intermediate_materializations_avoided;
- product_pattern.runtime_checks_elided_by_exact_shape;
- product_pattern.fallback.<reason>.
