# Source audit — <mechanism> in <implementation>

## Identity and provenance
Repository, pinned revision/tag, paths/symbols, configuration, license, primary sources and relevant tests.

## Semantic contract and scope
Observable behavior, assumptions, unsupported cases and prerequisites.

## Architecture and pipeline
Entry points, pass registration/order, producers and consumers, call graph, IR input/output, invalidation and fallback.

## Data model and interfaces
Relevant exact definitions, types, layout, representation, ABI, ownership/lifetime and invariants. Annotate each excerpt with immutable permalink, path, symbol, lines, license and verbatim/adapted status.

## Algorithm and implementation walkthrough
Transfer functions, use-def/control flow, worklists, rewrite rules, pseudocode and annotated upstream source excerpts; termination, complexity, budgets, costs and error paths.

## Worked examples
Source → initial IR → optimized IR → lowerings/assembly/runtime; concrete eliminated and remaining operations, including adversarial cases.

## Correctness and performance
Invariants, proof obligations, side effects, failures, aliases, memory management, concurrency, tests and benchmark evidence; compile-time/runtime cost model, limitations and regressions.

## Telos correspondence
Live source references, owner layer, semantic/representation mismatches, reusable infrastructure, candidate interfaces and transformations, integration dependencies, incremental impact and implementation slices.

## Parity and verification
Equivalent workloads/configurations, metrics, unavoidable differences, remaining overhead, correctness tests and performance acceptance evidence needed.

## Findings and open questions
Evidence classification, confidence, unresolved issues and links.
