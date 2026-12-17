# Aegis — Java comparison for arm-indexed interception research

Standalone Java 17 baseline for the Aegis heterogeneous replicated execution example.
No external dependencies. This is a deterministic synthetic workload, not an actual compiler
or a performance benchmark.

## Run

Open this directory as a Maven project in IntelliJ IDEA, set Project SDK and language
level to 17, then run aegis.Main (src/main/java/aegis/Main.java). Build > Build Project
compiles the positive source. Keep negative/ outside the source roots.

For full verification, including negative fixtures:

```bash
JAVA_HOME=$(/usr/libexec/java_home -v 17) bash verify.sh
```

On non-macOS systems use a JDK 17 JAVA_HOME or javac/java on PATH.
The script uses temporary class output, strict compiler warnings, and diagnostic-specific
negative checks. It does not require Maven. Maven import may download build plugins.

## Reading the source and generating Javadoc

Start with `Domain.java` and `ReplicatedService.java`, then compare
`Reflective.java` with `Typed.java`. Read `Capabilities.java` for the
authority and revocation examples. Each runtime witness is a separate named
method in `Main.java`, making it easy to set a breakpoint in IntelliJ IDEA.
The negative fixtures explain their intended rejection directly in their
class Javadocs.

Generate and validate API documentation with JDK 17:

```bash
export JAVA_HOME=$(/usr/libexec/java_home -v 17)
"$JAVA_HOME/bin/javadoc" -Xdoclint:all -Werror \
    -d target/javadoc -sourcepath src/main/java aegis
open target/javadoc/index.html
```

In IDEA, use **View > Quick Documentation** on a declaration (or invoke
the Quick Documentation action via Find Action). The project includes an
EditorConfig file for consistent indentation and line endings.

## Baselines

| Baseline | Implementation | Contract |
|---|---|---|
| Reflective | Reflective.replicate(..., false) | Explicit mapped interface; runtime method binding; erased result |
| Validated reflective | Reflective.replicate(..., true) | Same workload with explicit per-component validation |
| Typed decorator | Typed.Decorator | Static method-by-method forwarding; shared generic combinator |
| Typed operations | Typed.Operation<R>, Typed.replicate | Static generic mediation; explicit reified operation algebra and wildcard capture |

All four execute expression, statement and module compilation and generic artifact retrieval
against two workers. Main checks returned values/types and worker invocation counts.
The operation baseline additionally demonstrates runtime dispatch using explicit job
classification and wildcard capture before replication.

## Key observations

- Java overload resolution is based on static argument types; explicit dispatch is a viable alternative.
- InvocationHandler can return an incompatible raw result; generated proxy conversion rejects it.
- A Pair<Artifact> containing different artifact kinds can pass a proxy's erased Pair return
  boundary and fail later when its component is consumed as ExpressionArtifact.
- Explicit branch validation detects the mixed pair before delivery. The generic load
  validator uses the fixture's Key value as a runtime type witness; it is not a general
  reified Java generic validator.
- Typed decorators and Operation<R> both reject incompatible results statically.
- Pair<? extends Artifact> captures an unknown type, but Java may still instantiate the
  type parameter with the common Artifact supertype; it is not an exact disjoint union
  of homogeneous pairs. The supplied typed dispatcher captures the operation result before
  mapping it.
- A narrowed interface reference is not a restricted wrapper. The wrapper demonstrates
  omission of admin methods in normal Java code, not confinement against unrestricted
  reflection or a hostile JVM environment.
- A deferred operation retaining a gate observes revocation; one retaining the underlying
  service after admission does not. Repeatable invocation does not guarantee idempotency.

## Research scope

This baseline does not establish Telos superiority, security isolation, or performance.
Java's typed alternatives are intentionally included. The engineering comparison should
measure duplicated signatures, explicitly modeled operation objects, dynamic checks,
and modifications needed to extend the operation family. Java records are invariant
generic types; the paper's covariant mapped result calculus should not be conflated
with Java's wildcard encoding.

The fixtures are deterministic, in-process and single-threaded. Backend is a tag;
no actual distributed execution, scheduler or network service is provided. Budget policy
is an illustrative single-threaded state machine. Source generation, bytecode generation,
full generic reflection validation and matched performance measurement remain separate
future comparison baselines.

## Verification

Local JDK 17 execution: 12 runtime scenarios passed, four expected compile-time
rejections matched their diagnostic categories, zero warnings under -Xlint:all -Werror.
