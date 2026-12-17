package aegis;

import aegis.Domain.AdminService;
import aegis.Domain.Artifact;
import aegis.Domain.Backend;
import aegis.Domain.BuildService;
import aegis.Domain.Expression;
import aegis.Domain.ExpressionArtifact;
import aegis.Domain.Job;
import aegis.Domain.Key;
import aegis.Domain.ModuleArtifact;
import aegis.Domain.ModuleJob;
import aegis.Domain.Pair;
import aegis.Domain.Statement;
import aegis.Domain.StatementArtifact;
import aegis.Domain.StaticOverloads;
import aegis.Domain.Worker;

import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.function.Supplier;

/**
 * Executable research witnesses for the Java comparison.
 *
 * <p>Each named scenario checks a specific property of the same synthetic
 * application. Positive baselines share identical inputs and invocation-count
 * assertions. Negative controls deliberately distinguish failures at compile
 * time, at the reflective return boundary, and at later typed consumption.
 *
 * <p>The harness uses explicit assertions rather than Java's optional
 * {@code assert} keyword, so running it in an IDE does not require
 * {@code -ea}. The separate negative source files are checked by
 * {@code verify.sh}, not compiled as part of this application.
 */
public final class Main {

    private static final Expression EXPRESSION = new Expression("1+2");
    private static final Statement STATEMENT = new Statement("return 1");
    private static final ModuleJob MODULE = new ModuleJob("export main");
    private static final Backend BACKEND = Backend.LOCAL;

    private static int passed;

    private Main() {
    }

    /**
     * Executes all runtime witnesses in a fixed order.
     *
     * <p>Any unexpected outcome aborts the run with an assertion failure.
     * A successful run prints one confirmation per scenario and a final count.
     *
     * @param args unused command-line arguments
     */
    public static void main(String[] args) {
        test("ordinary static overload resolution", Main::staticOverloadResolution);

        for (boolean validated : new boolean[]{false, true}) {
            test(
                    "reflective replication (validation=" + validated + ")",
                    () -> reflectiveReplication(validated)
            );
        }

        test("strongly typed decorator", Main::typedDecorator);
        test("typed operation algebra and wildcard capture", Main::typedOperations);
        test("reflective audit stack", Main::reflectiveAuditStack);
        test("wrong raw result fails at proxy boundary", Main::wrongRawResult);
        test(
                "mixed generic result passes proxy boundary, fails on typed component use",
                Main::mixedGenericResult
        );
        test(
                "explicit branch validator rejects mixed result before delivery",
                Main::explicitBranchValidation
        );
        test("narrow reference versus wrapper capability", Main::restrictedCapability);
        test("typed and reflective revocation gates", Main::revocationGates);
        test(
                "typed deferred operation and placement of revocation",
                Main::deferredRevocation
        );

        System.out.println("PASS: " + passed + " scenarios");
    }

    /**
     * Distinguishes compile-time Java overload resolution from an explicit
     * runtime dispatcher. The underlying object is identical in both calls;
     * only the static argument type differs.
     */
    private static void staticOverloadResolution() {
        Job broad = EXPRESSION;
        StaticOverloads overloads = new StaticOverloads();

        eq("Job", overloads.select(broad));
        eq("Expression", overloads.select(EXPRESSION));

        Artifact dispatched = Domain.dispatch(new Worker("A"), broad, BACKEND);
        System.out.println(
                "  Java selects Job for Job-typed expression; explicit dispatcher: "
                        + dispatched.getClass().getSimpleName()
        );
    }

    /**
     * Qualifies both reflective baselines against the common workload.
     *
     * @param validated whether component-level runtime validation is enabled
     */
    private static void reflectiveReplication(boolean validated) {
        Worker primary = new Worker("A");
        Worker secondary = new Worker("B");

        ReplicatedService service = Reflective.replicate(primary, secondary, validated);
        exercise(service, primary, secondary);
    }

    /**
     * Applies the same workload to a statically typed forwarding decorator.
     * Neither the input requests nor the expected results differ from the
     * reflective cases.
     */
    private static void typedDecorator() {
        Worker primary = new Worker("A");
        Worker secondary = new Worker("B");

        exercise(new Typed.Decorator(primary, secondary), primary, secondary);
    }

    /**
     * Demonstrates generic mediation using an explicit operation algebra.
     *
     * <p>First, known operations retain their exact result types. Then a broad
     * job is classified at runtime and its existentially hidden result index
     * is captured before replication. No reflective lookup or unchecked cast
     * is required for either path.
     */
    private static void typedOperations() {
        Worker primary = new Worker("A");
        Worker secondary = new Worker("B");

        Pair<ExpressionArtifact> expressions = Typed.replicate(
                new Typed.CompileExpression(EXPRESSION, BACKEND),
                primary,
                secondary
        );
        eq("A", expressions.first().worker());
        eq("B", expressions.second().worker());

        Pair<StatementArtifact> statements = Typed.replicate(
                new Typed.CompileStatement(STATEMENT, BACKEND),
                primary,
                secondary
        );
        eq("A", statements.first().worker());
        eq("B", statements.second().worker());

        Pair<ModuleArtifact> modules = Typed.replicate(
                new Typed.CompileModule(MODULE, BACKEND),
                primary,
                secondary
        );
        eq("A", modules.first().worker());
        eq("B", modules.second().worker());

        Key<ExpressionArtifact> key = new Key<>(expressions.first());
        eq(
                new Pair<>(expressions.first(), expressions.first()),
                Typed.replicate(new Typed.Load<>(key), primary, secondary)
        );
        eq(4, primary.calls());
        eq(4, secondary.calls());

        // The selected operation, rather than a widened result value, is
        // passed to the generic replication combinator.
        for (Job job : List.of(EXPRESSION, STATEMENT, MODULE)) {
            Pair<? extends Artifact> pair = Typed.dispatchReplicated(
                    job, BACKEND, primary, secondary
            );
            eq(pair.first().getClass(), pair.second().getClass());
        }

        eq(7, primary.calls());
        eq(7, secondary.calls());
    }

    /**
     * Verifies composition order for two nested reflective advice layers.
     * Entry proceeds outside-in; normal return unwinds inside-out.
     */
    private static void reflectiveAuditStack() {
        List<String> log = new ArrayList<>();
        Worker target = new Worker("A");

        BuildService inner = Reflective.proxy(
                BuildService.class,
                target,
                Reflective.audit(message -> log.add("inner:" + message))
        );
        BuildService outer = Reflective.proxy(
                BuildService.class,
                inner,
                Reflective.audit(message -> log.add("outer:" + message))
        );

        eq("A", outer.build(EXPRESSION, BACKEND).worker());
        eq(
                List.of(
                        "outer:enter:build",
                        "inner:enter:build",
                        "inner:exit:build",
                        "outer:exit:build"
                ),
                log
        );
    }

    /**
     * Demonstrates that erased advice can compile with an incompatible result,
     * while the generated proxy rejects that result at its concrete return
     * conversion boundary.
     */
    private static void wrongRawResult() {
        BuildService invalid = Reflective.proxy(
                BuildService.class,
                new Worker("A"),
                (method, arguments, next) -> "wrong"
        );

        expect(ClassCastException.class, () -> invalid.build(EXPRESSION, BACKEND));
    }

    /**
     * Demonstrates delayed detection of an incompatible generic result.
     *
     * <p>The handler legally constructs a heterogeneous {@code Pair<Artifact>}.
     * The exposed method promises {@code Pair<ExpressionArtifact>}, but the
     * generated proxy checks only the erased {@code Pair} class. The invalid
     * component is detected when the caller consumes it as an expression
     * artifact, rather than when the pair crosses the proxy boundary.
     *
     * <p>This is a witness about reflective mediation and erasure, not a claim
     * that Java's ordinary generic type checking accepts the same assignment.
     */
    private static void mixedGenericResult() {
        Pair<Artifact> mixed = mixedPair();

        Object proxy = Proxy.newProxyInstance(
                ReplicatedService.class.getClassLoader(),
                new Class<?>[]{ReplicatedService.class},
                (self, method, arguments) -> mixed
        );
        ReplicatedService invalid = ReplicatedService.class.cast(proxy);

        // This assignment succeeds: the generated stub casts to Pair, not
        // to a reified Pair<ExpressionArtifact>.
        Pair<ExpressionArtifact> accepted = invalid.build(EXPRESSION, BACKEND);
        Pair<?> observed = accepted;

        System.out.println(
                "  Proxy returned a Pair; erased component types: "
                        + observed.first().getClass().getSimpleName() + ", "
                        + observed.second().getClass().getSimpleName()
        );

        expect(ClassCastException.class, () -> {
            // Assigning the component to its promised concrete type forces
            // the compiler-generated cast that detects the invalid value.
            ExpressionArtifact result = accepted.second();
            System.out.println(result);
        });
    }

    /**
     * Shows that explicit runtime validation is a legitimate alternative.
     * The same mixed pair is rejected by the branch-aware validator before a
     * reflective handler would return it to its caller.
     */
    private static void explicitBranchValidation() {
        try {
            Method source = BuildService.class.getMethod(
                    "build", Expression.class, Backend.class
            );

            expect(
                    ClassCastException.class,
                    () -> Reflective.validatePair(
                            source,
                            new Object[]{EXPRESSION, BACKEND},
                            mixedPair()
                    )
            );
        } catch (NoSuchMethodException exception) {
            throw new AssertionError(exception);
        }
    }

    /**
     * Distinguishes a narrowed static reference from an object implementing
     * only the restricted interface. Both a typed wrapper and a reflective
     * proxy omit the administrative interface.
     *
     * <p>The test deliberately does not claim opacity against unrestricted
     * reflection or privileged JVM facilities.
     */
    private static void restrictedCapability() {
        Worker worker = new Worker("A");

        BuildService narrow = worker;
        check(narrow instanceof AdminService, "ordinary upcast retains admin type");

        BuildService closed = Capabilities.restrict(worker);
        check(!(closed instanceof AdminService), "wrapper omits admin type");
        check(!worker.stopped(), "worker remains active");
        eq("A", closed.build(EXPRESSION, BACKEND).worker());

        BuildService proxy = Reflective.proxy(
                BuildService.class,
                worker,
                (method, arguments, next) -> next.proceed()
        );
        check(!(proxy instanceof AdminService), "proxy omits admin interface");
    }

    /**
     * Verifies that both gate implementations deny operations after
     * revocation without invoking the hidden worker again.
     */
    private static void revocationGates() {
        for (boolean reflective : new boolean[]{false, true}) {
            Worker worker = new Worker("A");
            Capabilities.Budget budget = new Capabilities.Budget(1);

            BuildService gate = reflective
                    ? Capabilities.reflectiveGate(worker, budget)
                    : Capabilities.gate(worker, budget);

            eq("A", gate.build(EXPRESSION, BACKEND).worker());
            budget.revoke();

            expect(IllegalStateException.class, () -> gate.build(EXPRESSION, BACKEND));
            eq(1, worker.calls());
        }
    }

    /**
     * Demonstrates that revocation depends on which receiver a deferred
     * computation captures.
     *
     * <p>A supplier retaining the gate is checked every time it runs. A
     * supplier created after admission but retaining the underlying worker
     * instead no longer traverses that gate. This is an explicit composition
     * choice, not automatic revocation of previously issued authority.
     */
    private static void deferredRevocation() {
        Worker worker = new Worker("A");
        Capabilities.Budget budget = new Capabilities.Budget(2);
        Typed.CompileExpression operation = new Typed.CompileExpression(
                EXPRESSION, BACKEND
        );

        Supplier<ExpressionArtifact> protectedWork = Typed.defer(
                operation,
                Capabilities.gate(worker, budget)
        );

        // This admission applies at creation only. The deferred computation
        // retains the inner worker rather than the revocable wrapper.
        budget.consume();
        Supplier<ExpressionArtifact> admittedWork = Typed.defer(operation, worker);

        budget.revoke();
        expect(IllegalStateException.class, protectedWork::get);

        eq("A", admittedWork.get().worker());
        eq("A", admittedWork.get().worker());
        eq(2, worker.calls());
    }

    /**
     * Constructs a legal broad Java pair that is invalid under the narrower
     * expression-specific result contract.
     *
     * @return pair with two intentionally different artifact kinds
     */
    private static Pair<Artifact> mixedPair() {
        return new Pair<>(
                new ExpressionArtifact("A", "expr"),
                new StatementArtifact("B", "stmt")
        );
    }

    /**
     * Runs the shared ordinary-interface workload against both reflective
     * implementations and the typed decorator.
     *
     * <p>Three heterogeneous build calls and one generic load must produce the
     * expected results and exactly four calls on each receiver.
     *
     * @param service mediated service under test
     * @param primary primary worker whose invocations are counted
     * @param secondary secondary worker whose invocations are counted
     */
    private static void exercise(
            ReplicatedService service,
            Worker primary,
            Worker secondary
    ) {
        Pair<ExpressionArtifact> expressions = service.build(EXPRESSION, BACKEND);
        eq("A", expressions.first().worker());
        eq("B", expressions.second().worker());

        Pair<StatementArtifact> statements = service.build(STATEMENT, BACKEND);
        eq("A", statements.first().worker());
        eq("B", statements.second().worker());

        Pair<ModuleArtifact> modules = service.build(MODULE, BACKEND);
        eq("A", modules.first().worker());
        eq("B", modules.second().worker());

        eq("LOCAL:1+2", expressions.first().source());
        eq("LOCAL:return 1", statements.second().source());
        eq("LOCAL:export main", modules.first().source());

        eq(
                new Pair<>(expressions.first(), expressions.first()),
                service.load(new Key<>(expressions.first()))
        );
        eq(4, primary.calls());
        eq(4, secondary.calls());
    }

    /**
     * Executes a scenario and reports success only after every assertion passes.
     */
    private static void test(String name, Runnable body) {
        body.run();
        passed++;
        System.out.println("OK: " + name);
    }

    /** Checks an invariant independently of the JVM assertion flag. */
    private static void check(boolean value, String message) {
        if (!value) {
            throw new AssertionError(message);
        }
    }

    /** Checks equality and includes both values in a failure message. */
    private static void eq(Object expected, Object actual) {
        check(
                Objects.equals(expected, actual),
                "expected " + expected + ", got " + actual
        );
    }

    /**
     * Requires a specific exception type. An unrelated exception is a test
     * failure, not a successful negative control.
     */
    private static void expect(Class<? extends Throwable> type, Runnable body) {
        try {
            body.run();
        } catch (Throwable exception) {
            if (type.isInstance(exception)) {
                return;
            }

            throw new AssertionError("expected " + type + ", got " + exception, exception);
        }

        throw new AssertionError("expected " + type + ", no exception");
    }
}
