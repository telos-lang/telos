package aegis.experiment;

import aegis.Domain.Artifact;
import aegis.Domain.Backend;
import aegis.Domain.BuildService;
import aegis.Domain.Job;
import aegis.Domain.Key;
import aegis.Domain.Pair;
import aegis.experiment.ArgumentMapping.Route;
import aegis.experiment.ArgumentMapping.Ticket;

import java.util.List;
import java.util.function.BiFunction;
import java.util.function.Function;

/**
 * Explicit typed continuation baseline. The receiver, source argument pack and
 * result index are retained independently of the caller's static send site.
 *
 * <p>This is an application-level model, not a native VM continuation. It is
 * replayable and synchronous; it does not capture a stack or promise idempotency.
 */
public final class Continuations {
    private Continuations() {}

    /** Immutable invocation descriptor with explicit forwarding authority. */
    public static final class Retained<S, A, R> {
        private final S receiver;
        private final A arguments;
        private final BiFunction<S, A, R> body;

        public Retained(S receiver, A arguments, BiFunction<S, A, R> body) {
            this.receiver = receiver;
            this.arguments = arguments;
            this.body = body;
        }

        /** Execute the retained operation on its captured receiver. */
        public R proceed() {
            return body.apply(receiver, arguments);
        }

        /** Replace the argument pack under the retained static contract. */
        public Retained<S, A, R> withArguments(A replacement) {
            return new Retained<>(receiver, replacement, body);
        }

        /** Forward the same operation to a caller-supplied compatible receiver. */
        public R forward(S target) {
            return body.apply(target, arguments);
        }

        /**
         * Adapt a new exposed argument contract. Unlike capture(), lowering
         * here is deferred until execution, including argument replacement.
         * Placement outside replication makes lowering run once per replay.
         */
        public <E> Retained<S, E, R> adaptArguments(E exposed, Function<E, A> lower) {
            return new Retained<>(receiver, exposed,
                    (target, args) -> body.apply(target, lower.apply(args)));
        }

        /** Map each result without changing the receiver or source argument index. */
        public <U> Retained<S, A, U> map(Function<R, U> mapper) {
            return new Retained<>(receiver, arguments,
                    (target, args) -> mapper.apply(body.apply(target, args)));
        }

        /**
         * Replicate with a fixed secondary receiver. Forwarding the outer
         * continuation changes only the primary receiver.
         */
        public Retained<S, A, Pair<R>> replicate(S secondary) {
            return new Retained<>(receiver, arguments,
                    (target, args) -> new Pair<>(body.apply(target, args),
                            body.apply(secondary, args)));
        }
    }

    /** Typed source argument pack after nonidentity lowering. */
    public record BuildArgs<J extends Job>(J job, Backend backend) {}

    /** A second result transformation, retaining the inner result index. */
    public record Envelope<T>(T value) {}

    /** Lower once at capture time; replacement packs are already source arguments. */
    public static <E, J extends Job, R extends Artifact>
    Retained<BuildService, BuildArgs<J>, R> capture(
            Route<E, J, R> route, E request, String endpoint, BuildService receiver) {
        Backend backend = ArgumentMapping.backend(endpoint);
        J job = route.lower().apply(request);
        return new Retained<>(receiver, new BuildArgs<>(job, backend),
                (service, args) -> route.source().invoke(service, args.job(), args.backend()));
    }

    /** Preserve a generic key's result index after scoped ticket lowering. */
    public static <T extends Artifact> Retained<BuildService, Key<T>, T> captureLoad(
            Ticket<T> ticket, BuildService receiver) {
        if (!ticket.scope().equals("read")) {
            throw new IllegalArgumentException("invalid ticket scope");
        }
        return new Retained<>(receiver, ticket.key(), BuildService::load);
    }

    /** Two-dimensional source argument pack. */
    public record ScheduleArgs<J extends Scheduling.Job, T extends Scheduling.Target>(
            J job, T target) {}

    /**
     * Immutable publication snapshot. Version is descriptive, not a proof of
     * compatibility. The prior resolver still checks registry coherence.
     */
    public record World(int version, List<Scheduling.Arm<?, ?, ?>> arms) {
        public World {
            arms = List.copyOf(arms);
        }
    }

    /** Select in the supplied publication, then capture the actual arm and body. */
    public static ScheduleCapture<?, ?, ?> captureSelected(
            World world, Scheduling.Service receiver,
            Scheduling.Job job, Scheduling.Target target) {
        return bindSelected(Scheduling.select(world.arms(), job, target), receiver, job, target);
    }

    private static <J extends Scheduling.Job, T extends Scheduling.Target, R extends Scheduling.Plan>
    ScheduleCapture<J, T, R> bindSelected(
            Scheduling.Arm<J, T, R> arm, Scheduling.Service receiver,
            Scheduling.Job job, Scheduling.Target target) {
        return new ScheduleCapture<>(arm, receiver,
                new ScheduleArgs<>(arm.jobType().cast(job), arm.targetType().cast(target)));
    }

    /**
     * Retained arm and original result contract. Replay uses the old descriptor;
     * live execution explicitly consults a supplied new registry. Neither mode
     * silently changes the result index.
     */
    public record ScheduleCapture<J extends Scheduling.Job, T extends Scheduling.Target,
            R extends Scheduling.Plan>(
            Scheduling.Arm<J, T, R> arm, Scheduling.Service receiver,
            ScheduleArgs<J, T> arguments) {

        public ScheduleCapture<J, T, R> withArguments(ScheduleArgs<J, T> replacement) {
            return new ScheduleCapture<>(arm, receiver, replacement);
        }

        public R replay() {
            return checked(arm.resultType(), arm.invoke(receiver, arguments.job(), arguments.target()));
        }

        /**
         * Resolve before execution and reject a selected result declaration
         * that cannot satisfy the retained contract. Check actual output too.
         */
        public R live(World world, Scheduling.Service target) {
            Scheduling.Arm<?, ?, ?> selected =
                    Scheduling.select(world.arms(), arguments.job(), arguments.target());
            if (!arm.resultType().isAssignableFrom(selected.resultType())) {
                throw new IllegalArgumentException("incompatible live result contract");
            }
            Scheduling.Plan value = selected.invoke(target, arguments.job(), arguments.target());
            checked(selected.resultType(), value);
            return checked(arm.resultType(), value);
        }
    }

    private static <R extends Scheduling.Plan> R checked(Class<R> expected, Scheduling.Plan value) {
        if (!expected.isInstance(value)) {
            throw new ClassCastException("violates published result contract");
        }
        return expected.cast(value);
    }
}
