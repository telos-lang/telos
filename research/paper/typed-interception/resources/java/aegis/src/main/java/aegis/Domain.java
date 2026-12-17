package aegis;

import java.util.Objects;

/**
 * Shared application model for all Java comparison baselines.
 *
 * <p>The three disjoint job types deliberately produce three distinct artifact
 * types. This prevents a common artifact superclass from hiding the correlation
 * between a selected operation and its result. The workers simulate compilation
 * deterministically; they do not invoke an actual compiler or network service.
 */
public final class Domain {

    private Domain() {}

    /**
     * A closed family of heterogeneous compilation requests.
     *
     * <p>The common interface permits a caller to hold a job without knowing
     * which concrete overload will ultimately be used. Ordinary Java overload
     * resolution does not automatically narrow such an argument at runtime.
     */
    public sealed interface Job permits Expression, Statement, ModuleJob {

        /**
         * Returns the source text carried by this request.
         *
         * @return the synthetic source input
         */
        String source();
    }

    /**
     * A request to compile an expression.
     *
     * @param source the expression text
     */
    public record Expression(String source) implements Job {}

    /**
     * A request to compile a statement.
     *
     * @param source the statement text
     */
    public record Statement(String source) implements Job {}

    /**
     * A request to compile a module.
     *
     * @param source the module text
     */
    public record ModuleJob(String source) implements Job {}

    /**
     * A simulated backend selection. These tags do not perform network I/O.
     */
    public enum Backend {
        /** Execute against the simulated local backend. */
        LOCAL,

        /** Execute against the simulated remote backend. */
        REMOTE
    }

    /**
     * Common observation surface for the three distinct result types.
     *
     * <p>Returning {@code Artifact} is safe but less precise than returning the
     * concrete artifact associated with a particular build overload.
     */
    public sealed interface Artifact
            permits ExpressionArtifact, StatementArtifact, ModuleArtifact {

        /**
         * Identifies the worker that produced this artifact.
         *
         * @return worker identifier
         */
        String worker();

        /**
         * Returns the synthetic compilation output.
         *
         * @return backend-tagged source text
         */
        String source();
    }

    /**
     * Result of compiling an expression.
     *
     * @param worker producer identifier
     * @param source simulated compilation output
     */
    public record ExpressionArtifact(String worker, String source)
            implements Artifact {}

    /**
     * Result of compiling a statement.
     *
     * @param worker producer identifier
     * @param source simulated compilation output
     */
    public record StatementArtifact(String worker, String source)
            implements Artifact {}

    /**
     * Result of compiling a module.
     *
     * @param worker producer identifier
     * @param source simulated compilation output
     */
    public record ModuleArtifact(String worker, String source)
            implements Artifact {}

    /**
     * Two non-null results indexed by one common Java type parameter.
     *
     * <p>When {@code T} is {@code ExpressionArtifact}, both components must
     * satisfy that type in ordinary checked Java code. Choosing {@code Artifact}
     * for {@code T}, however, legally permits components of different concrete
     * artifact types. Java's invariant generics and type erasure must therefore
     * not be confused with the paper's covariant, armwise union construction.
     *
     * @param <T> common component type
     * @param first result from the primary worker
     * @param second result from the secondary worker
     */
    public record Pair<T>(T first, T second) {

        /**
         * Creates a pair with two non-null components.
         *
         * @param first primary result
         * @param second secondary result
         * @throws NullPointerException if either component is null
         */
        public Pair {
            Objects.requireNonNull(first);
            Objects.requireNonNull(second);
        }
    }

    /**
     * Synthetic typed artifact key.
     *
     * <p>The key carries the artifact itself to avoid unrelated storage
     * infrastructure. Its concrete value also supplies the fixture-specific
     * runtime witness used by the reflective validator.
     *
     * @param <T> artifact type associated with this key
     * @param value artifact returned when the key is loaded
     */
    public record Key<T extends Artifact>(T value) {}

    /**
     * Ordinary typed service interface shared by every baseline.
     *
     * <p>Java selects one overload from the static argument types. In contrast
     * to a Telos route family, the overload selected at a call site is not
     * automatically reselected according to the runtime types of the arguments.
     * The generic load operation separately exercises argument/result correlation
     * through a method type parameter.
     */
    public interface BuildService {

        /**
         * Builds an expression artifact.
         *
         * @param job expression request
         * @param backend simulated backend
         * @return an expression artifact
         */
        ExpressionArtifact build(Expression job, Backend backend);

        /**
         * Builds a statement artifact.
         *
         * @param job statement request
         * @param backend simulated backend
         * @return a statement artifact
         */
        StatementArtifact build(Statement job, Backend backend);

        /**
         * Builds a module artifact.
         *
         * @param job module request
         * @param backend simulated backend
         * @return a module artifact
         */
        ModuleArtifact build(ModuleJob job, Backend backend);

        /**
         * Retrieves the artifact associated with a typed key.
         *
         * @param <T> artifact type carried by the key
         * @param key typed retrieval request
         * @return the corresponding artifact
         */
        <T extends Artifact> T load(Key<T> key);
    }

    /**
     * Wider service interface containing an administrative operation.
     *
     * <p>It is used to distinguish a mere upcast from a wrapper that does not
     * implement the wider interface at all.
     */
    public interface AdminService extends BuildService {

        /** Stops subsequent build operations on the worker. */
        void shutdown();
    }

    /**
     * Deterministic worker that implements the full administrative interface.
     *
     * <p>Each build and load increments a counter so the comparison can verify
     * that both replicas perform the same number of operations. The worker is
     * single-threaded; shutdown prevents builds but does not disable the
     * synthetic load operation.
     */
    public static final class Worker implements AdminService {

        private final String name;
        private int calls;
        private boolean stopped;

        /**
         * Creates a worker with an independent invocation counter.
         *
         * @param name worker identifier included in build results
         */
        public Worker(String name) {
            this.name = name;
        }

        /**
         * Reports completed synthetic builds and loads.
         *
         * @return total invocation count
         */
        public int calls() {
            return calls;
        }

        /**
         * Reports whether the worker has been shut down.
         *
         * @return true if shutdown was requested
         */
        public boolean stopped() {
            return stopped;
        }

        /**
         * Produces deterministic output shared by all build overloads.
         *
         * @param job input request
         * @param backend backend tag
         * @return backend-prefixed source text
         * @throws IllegalStateException if the worker has been stopped
         */
        private String execute(Job job, Backend backend) {
            if (stopped) {
                throw new IllegalStateException("worker stopped");
            }

            calls++;
            return backend + ":" + job.source();
        }

        @Override
        public ExpressionArtifact build(Expression job, Backend backend) {
            return new ExpressionArtifact(name, execute(job, backend));
        }

        @Override
        public StatementArtifact build(Statement job, Backend backend) {
            return new StatementArtifact(name, execute(job, backend));
        }

        @Override
        public ModuleArtifact build(ModuleJob job, Backend backend) {
            return new ModuleArtifact(name, execute(job, backend));
        }

        @Override
        public <T extends Artifact> T load(Key<T> key) {
            calls++;
            return key.value();
        }

        @Override
        public void shutdown() {
            stopped = true;
        }
    }

    /**
     * Explicitly dispatches a broadly typed request to a concrete overload.
     *
     * <p>Pattern matching narrows the argument before Java selects an overload.
     * This is a fair Java alternative to native runtime arm selection, but the
     * dispatcher explicitly enumerates the job family and exposes a common
     * {@code Artifact} result.
     *
     * @param service receiver of the selected overload
     * @param job broadly typed request
     * @param backend simulated backend
     * @return artifact produced by the matching overload
     * @throws AssertionError if no case matches
     */
    public static Artifact dispatch(BuildService service, Job job, Backend backend) {
        if (job instanceof Expression expression) {
            return service.build(expression, backend);
        }
        if (job instanceof Statement statement) {
            return service.build(statement, backend);
        }
        if (job instanceof ModuleJob module) {
            return service.build(module, backend);
        }

        throw new AssertionError("unhandled job " + job);
    }

    /**
     * Minimal witness of compile-time overload selection, independent of proxies.
     *
     * <p>Even when a {@code Job} reference contains an {@code Expression}, Java
     * chooses {@code select(Job)} unless the static argument type is narrowed.
     */
    public static final class StaticOverloads {

        /** Creates the overload-resolution witness. */
        public StaticOverloads() {}

        /**
         * Identifies the broad overload.
         *
         * @param job broadly typed request
         * @return the literal name of the selected overload
         */
        public String select(Job job) {
            return "Job";
        }

        /**
         * Identifies the expression-specific overload.
         *
         * @param job expression request
         * @return the literal name of the selected overload
         */
        public String select(Expression job) {
            return "Expression";
        }
    }
}
