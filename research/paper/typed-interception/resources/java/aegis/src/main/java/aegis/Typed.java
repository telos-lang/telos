package aegis;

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

import java.util.function.Consumer;
import java.util.function.Supplier;

/**
 * Statically typed alternatives to reflective interception.
 *
 * <p>The decorator retains the ordinary overloaded service interface. The
 * operation algebra instead reifies each operation as a value with a result
 * type parameter. Both are valid Java solutions, and neither uses unchecked
 * casts or reflective method invocation.
 */
public final class Typed {

    private Typed() {
    }

    /**
     * Executes two typed computations and combines their results.
     *
     * <p>The common type parameter preserves the result contract supplied by
     * the caller. It does not by itself guarantee equal concrete runtime types
     * if the caller deliberately chooses a broad common supertype.
     *
     * @param <R> common result type
     * @param first primary computation
     * @param second secondary computation
     * @return pair of results, evaluated in primary-then-secondary order
     */
    public static <R> Pair<R> twice(Supplier<R> first, Supplier<R> second) {
        return new Pair<>(first.get(), second.get());
    }

    /**
     * Fully typed, method-by-method implementation of the replicated interface.
     *
     * <p>Each method supplies two correctly typed computations to {@link #twice}.
     * The generic combinator is reused rather than duplicated. The remaining
     * per-overload forwarding declarations are the relevant engineering cost
     * of this baseline; a generator could automate them.
     *
     * @param first primary service
     * @param second secondary service
     */
    public record Decorator(BuildService first, BuildService second)
            implements ReplicatedService {

        @Override
        public Pair<ExpressionArtifact> build(Expression job, Backend backend) {
            return twice(
                    () -> first.build(job, backend),
                    () -> second.build(job, backend)
            );
        }

        @Override
        public Pair<StatementArtifact> build(Statement job, Backend backend) {
            return twice(
                    () -> first.build(job, backend),
                    () -> second.build(job, backend)
            );
        }

        @Override
        public Pair<ModuleArtifact> build(ModuleJob job, Backend backend) {
            return twice(
                    () -> first.build(job, backend),
                    () -> second.build(job, backend)
            );
        }

        @Override
        public <T extends Artifact> Pair<T> load(Key<T> key) {
            return twice(
                    () -> first.load(key),
                    () -> second.load(key)
            );
        }
    }

    /**
     * First-class operation carrying its result type as a generic index.
     *
     * <p>Unlike the erased reflective {@link Reflective.Next} continuation,
     * this operation can be composed generically while preserving {@code R}.
     * A service is provided at execution time, which permits explicit
     * forwarding to different compatible receivers.
     *
     * @param <R> result contract of the operation
     */
    @FunctionalInterface
    public interface Operation<R> {

        /**
         * Executes the represented operation on an explicitly supplied service.
         *
         * @param service compatible receiver
         * @return result satisfying the operation's index
         */
        R run(BuildService service);
    }

    /**
     * Reified expression compilation operation.
     *
     * @param job expression request
     * @param backend simulated backend
     */
    public record CompileExpression(Expression job, Backend backend)
            implements Operation<ExpressionArtifact> {

        @Override
        public ExpressionArtifact run(BuildService service) {
            return service.build(job, backend);
        }
    }

    /**
     * Reified statement compilation operation.
     *
     * @param job statement request
     * @param backend simulated backend
     */
    public record CompileStatement(Statement job, Backend backend)
            implements Operation<StatementArtifact> {

        @Override
        public StatementArtifact run(BuildService service) {
            return service.build(job, backend);
        }
    }

    /**
     * Reified module compilation operation.
     *
     * @param job module request
     * @param backend simulated backend
     */
    public record CompileModule(ModuleJob job, Backend backend)
            implements Operation<ModuleArtifact> {

        @Override
        public ModuleArtifact run(BuildService service) {
            return service.build(job, backend);
        }
    }

    /**
     * Reified generic artifact retrieval operation.
     *
     * @param <T> artifact type carried by the key
     * @param key typed retrieval request
     */
    public record Load<T extends Artifact>(Key<T> key) implements Operation<T> {

        @Override
        public T run(BuildService service) {
            return service.load(key);
        }
    }

    /**
     * Executes one typed operation against two compatible receivers.
     *
     * <p>The same operation index constrains both calls. The replication
     * algorithm has no knowledge of the concrete operation family, making it
     * the strongest generic Java baseline in this comparison.
     *
     * @param <R> result type carried by the operation
     * @param operation operation to replicate
     * @param first primary receiver
     * @param second secondary receiver
     * @return two results of the operation's declared type
     */
    public static <R> Pair<R> replicate(
            Operation<R> operation,
            BuildService first,
            BuildService second
    ) {
        return twice(
                () -> operation.run(first),
                () -> operation.run(second)
        );
    }

    /**
     * Decorates a typed operation with entry and exit logging.
     *
     * <p>The operation's result index is unchanged, including when several
     * decorators are composed. Exit is logged on normal and exceptional paths.
     *
     * @param <R> operation result type
     * @param operation operation to decorate
     * @param log destination for audit messages
     * @return an operation with the same result contract
     */
    public static <R> Operation<R> audit(Operation<R> operation, Consumer<String> log) {
        return service -> {
            log.accept("enter");

            try {
                return operation.run(service);
            } finally {
                log.accept("exit");
            }
        };
    }

    /**
     * Binds a typed operation to a receiver for later execution.
     *
     * <p>The resulting supplier is repeatable, not inherently idempotent.
     * It retains the receiver reference; if that reference is a revocation
     * gate, each execution traverses the gate. It is not a Telos world-aware
     * continuation and does not model dispatch-world publication.
     *
     * @param <R> operation result type
     * @param operation operation to retain
     * @param service receiver to capture
     * @return typed deferred computation
     */
    public static <R> Supplier<R> defer(Operation<R> operation, BuildService service) {
        return () -> operation.run(service);
    }

    /**
     * Selects a typed operation using the runtime job kind.
     *
     * <p>The wildcard hides the concrete result index while retaining an
     * {@code Artifact} upper bound. The dispatcher explicitly enumerates the
     * job family; the generic mediation combinators do not.
     *
     * @param job broadly typed request
     * @param backend simulated backend
     * @return operation indexed by an unknown artifact subtype
     * @throws AssertionError if no case matches
     */
    public static Operation<? extends Artifact> select(Job job, Backend backend) {
        if (job instanceof Expression expression) {
            return new CompileExpression(expression, backend);
        }
        if (job instanceof Statement statement) {
            return new CompileStatement(statement, backend);
        }
        if (job instanceof ModuleJob module) {
            return new CompileModule(module, backend);
        }

        throw new AssertionError(job);
    }

    /**
     * Replicates a runtime-selected operation using Java wildcard capture.
     *
     * <p>Capture occurs before the result is mapped to a pair. Both executions
     * therefore share the same captured type parameter. The exposed wildcard
     * result is still less precise than a disjoint union of concrete pair types:
     * it can also describe a pair instantiated with {@code Artifact} itself.
     *
     * @param job broadly typed request
     * @param backend simulated backend
     * @param first primary receiver
     * @param second secondary receiver
     * @return replicated result with an existentially hidden component type
     */
    public static Pair<? extends Artifact> dispatchReplicated(
            Job job,
            Backend backend,
            BuildService first,
            BuildService second
    ) {
        return replicate(select(job, backend), first, second);
    }
}
