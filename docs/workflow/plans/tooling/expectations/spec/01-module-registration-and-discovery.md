# Module registration and discovery

**Depends on:** 00, 02. **Owns:** source topology and header registration.

## Module attributes

A module-level attribute is written with the prefix `@!`; it attaches to the module, not to the next declaration. Ordinary `@` remains declaration-level. Module attributes reside in the module header, after optional module docs and before imports or executable declarations. Multiple attributes are independent contributions. They are not comments, executable statements, or a new package manifest.

~~~telos
//! Arithmetic tests.
@!suite
@!mode.release

from testkit import test

/// Addition.
@test
fn addition() -> Unit {
  /// @expect 42
  40 + 2
}
~~~

An implicit suite is a module in the configured test discovery world with no explicit primary module registration. `@!suite` explicitly selects the same suite role and permits policies. An empty implicit suite/support module contributes no cases. An explicitly empty suite is visible in discovery diagnostics but contributes no passing test.

~~~telos
//! A complete independent test.
@!test

/// @expect 42
40 + 2
~~~

A module test registers one case; its source is independently compiled and, when required, executed as a module program. No testkit import is necessary for recognized bootstrap module policies. Declarations and helper calls within it remain ordinary language constructs. Multiple expectations are observations of one test case, not independent registered cases.

Exactly one explicit primary module registration is allowed. A module test cannot also register callable tests/properties/examples/benchmarks in its own module. An independently registered module test is not a helper in another test's compilation graph. Helpers without registrations remain ordinary modules.

Existing callable registration shapes and canonical library authority are unchanged: nullary non-generic Unit test/example, property generated parameters, benchmark as specified. Existing class/owner names remain useful subdivisions within a module suite; no artificial class is required.

## Topology and package ownership

Discovery uses the configured test world (default tests/) and normal package/target selection. Each admitted test module is classified by its header. Existing grouped targets (directory .telos roots) and explicit manifest targets retain canonical graph authority. A suite is a logical reporting/selection scope, not necessarily a separate executable; several suites can share a compatible compilation target. A module test is an independent test compilation root even when nested in a directory. Never compile a negative module test as part of the ordinary suite graph.

Recursive header discovery may inspect candidate .telos sources inside the admitted tests world for explicit module-test roots, but does not make every nested file an integration target. Preserve package boundaries, configured exclusions, directory-module semantics and canonical path resolution. Reject duplicate canonical paths, conflicting explicit registrations, graph overlap involving independent test roots, and ambiguous root membership. Ordinary production unit-test variants and explicit test targets remain supported. Outside the configured discovery world, existing registered callable tests in test-enabled production targets retain their behavior; module test registration requires an admitted test target, not arbitrary filesystem scanning.

Supporting modules are selected by ordinary module resolution from the test root in the same intended test world. No blanket inclusion of sibling files. No second manifest language or arbitrary path-list option in the initial surface. Existing source-fixture grouped layouts must map to a resolvable module graph; real package graph tests use ordinary Archon.toml and package configuration. A library-only check is a module test whose target is a canonical library root and whose phase does not require execution. The implementation must establish how the existing root resolver represents this before claiming library-only migration parity.

## Recoverable header and early authority

A header scan uses Telos lexical trivia and the module-header grammar, not regex over arbitrary text. It recognizes registration, module policy expressions and module TelosDoc before parsing the body. Body syntax errors cannot erase a valid header. Text inside strings, nested comments or ordinary expressions does not register a test. A malformed header or ambiguous registration is a configuration failure, not an expected body diagnostic.

Some module policies affect compilation itself. They must resolve before the subject module is checked. The bootstrap contract in 02 authenticates the canonical built-in test policy authority and evaluates only admitted header-safe forms; ordinary attribute resolution later must agree with the preflight result when the body can be checked. No arbitrary user code executes during catalog discovery. Unknown header policy must not silently use a default. Deliberately invalid test bodies cannot be required to pass semantic checking to establish their header policy.

A static catalog can report a source-discovered module test even if its body fails to parse. Callable suite registrations remain compiler-issued; selection cannot run arbitrary authored registration code. Module test IDs use canonical package/target/module identity, not header text, filename repeated as metadata, or current source digest. Source digest binds the execution plan, not persistent identity.

## Required qualification

Check implicit/explicit suites, nested tests and helpers, malformed body versus malformed header, grouped targets, negative test isolation, duplicate paths, source-world exclusions, stable identity on comment edits, and module policy conflicts across a shared compilation target. Split compilation products by incompatible effective policy or reject the unsupported topology explicitly; never apply the first module's mode to all.
