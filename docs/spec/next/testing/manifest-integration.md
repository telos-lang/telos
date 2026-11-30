# Package manifest and test-world integration

Status: **candidate normative testing contract for Telos NEXT**, revised 2026-11-21.

This document states the testing requirements that the package/toolchain
manifest owner must realize. It does not claim ownership of the complete
Archon.toml grammar.

The currently older package-model specification still requires explicit
[[test]] targets, authored [tests], and integration-only testing. The required
owner-level reconciliation is recorded in
[cross-spec-reconciliation.md](../../../implementation-spec/architecture-history/testing/candidate-cross-spec-reconciliation.md).

## 1. Effective tests world

Runtime integration tests belong to one package development world. When the
author does not declare [tests], the NEXT testing model derives an effective
default:

~~~text
namespace = <production namespace>_tests
path      = tests
~~~

The effective runtime tests world is materialized only when integration runtime
targets are explicit or inferred. Source/toolchain fixtures do not require this
runtime world merely to be discovered.

**TEST-DEFAULT-TEST-WORLD.** Ordinary convention-based integration testing does
not require authors to write a [tests] table solely to restate the default
namespace/path.

An explicit [tests] table replaces either default with the authored valid
namespace/path.

## 2. Validation of derived defaults

Derived values are validated exactly like authored development-world values.

If the derived namespace collides with the production namespace, a dependency
alias, another development-world namespace, or a reserved root, inferred
runtime testing fails with a diagnostic instructing the author to provide an
explicit non-conflicting [tests] namespace.

The default tests path participates in the same relative-path and development
world overlap checks as an authored path.

## 3. Automatic integration discovery control

Automatic integration-root discovery is enabled by default.

The package manifest must provide an opt-out equivalent to:

~~~toml
[package]
autotests = false
~~~

The exact final spelling is owned by the package/toolchain specification.

**TEST-AUTOTESTS-SCOPE.** Disabling automatic integration discovery suppresses
only inferred integration targets. It does not disable:

- library or binary unit-test variants;
- explicit [[test]] targets;
- package-relative source/toolchain fixtures;
- direct selection of an explicit target.

## 4. Explicit [[test]] targets

Explicit [[test]] declarations remain supported for non-conventional roots,
custom target names, staged migration, or specialized target-level behavior.

When [tests] is absent, explicit targets use the effective default runtime tests
world. Authors are not forced to add [tests] merely because one explicit target
exists.

Explicit target entries must resolve inside the effective tests-world namespace.

## 5. Inferred target names

For a conventional runtime integration root:

~~~text
<tests path>/foo.telos
<tests path>/foo/.telos
~~~

the logical target name is the normalized physical identity of foo, using the
package/module physical-name normalization rules.

The written spelling may be retained for display, but equality/collision checks
use normalized identity.

**TEST-INFERRED-TARGET-NORMALIZATION.** Two physical roots that normalize to the
same target identity are a collision.

## 6. File and directory roots

The baseline conventions are:

~~~text
<tests path>/foo.telos
    -> integration target foo

<tests path>/foo/.telos
    -> integration target foo
~~~

The directory form reuses the source-provider rule that a directory becomes a
package/module root only when its .telos root source exists.

Files beneath a directory target are ordinary modules of that target graph.

## 7. Helpers are not implicit roots

A top-level file satisfying the root convention is a target. Therefore a
top-level helper under the runtime integration path such as:

~~~text
<tests path>/support.telos
~~~

is an integration target named support.

Shared helpers that are not targets should live beneath an integration target
module tree or in a non-root directory without a .telos root descriptor.

## 8. Source fixtures are a separate convention

Source/toolchain fixtures remain package-relative:

~~~text
<package>/tests/source/**/fixture.toml
~~~

They are independent from [tests].path.

When the effective runtime integration path is the default tests directory, the
tests/source directory is reserved from directory integration-root inference.
When [tests].path points elsewhere, source fixtures remain at package
tests/source and require no reservation in the custom runtime path.

## 9. Collision rules

The effective integration target set is the union of inferred roots and
explicit [[test]] declarations.

Errors include:

- two inferred roots normalize to one name;
- duplicate explicit target names;
- inferred and explicit target produce the same logical identity;
- inferred root resolves outside the effective runtime tests world;
- explicit target entry belongs to another development world.

No declaration-order shadowing occurs.

## 10. Production unit targets

Unit-test variants are derived from production [lib] and [[bin]] targets and do
not require [[test]] entries or a [tests] development world.

A future manifest-level per-production-target test enable/disable switch may
control whether a unit variant participates in the default set; such a switch
must not change production target semantic identity.

## 11. Required package-spec amendment

The package/toolchain specification must ultimately own and ratify:

- optional/default [tests] world semantics;
- automatic integration-discovery opt-out spelling;
- inferred target-root conventions;
- collision diagnostics;
- explicit-target interaction with defaults;
- production unit-test variant semantics;
- any per-production-target enablement setting.

Until that owner amendment lands, this document is the testing-side contract
and is cross-spec pending rather than a silent override.
