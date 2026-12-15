package aegis.experiment;

import aegis.Domain.Pair;

import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/**
 * A two-dimensional dispatch experiment with a genuine applicability diamond.
 *
 * <p>Java overload selection is static. The explicit registry below instead
 * selects the unique maximal applicable arm using both runtime argument types.
 * The result interfaces form a corresponding diamond, so the intersection
 * result satisfies both of its parent contracts.
 */
public final class Scheduling {
    private Scheduling() {}

    public static class Job {}
    public static final class VectorJob extends Job {}
    public static class Target {}
    public static final class Accelerator extends Target {}

    public interface Plan {
        String worker();
    }

    public interface VectorPlan extends Plan {}
    public interface AcceleratedPlan extends Plan {}
    public interface IntersectionPlan extends VectorPlan, AcceleratedPlan {}

    public record GeneralResult(String worker) implements Plan {}
    public record VectorResult(String worker) implements VectorPlan {}
    public record AcceleratedResult(String worker) implements AcceleratedPlan {}
    public record IntersectionResult(String worker) implements IntersectionPlan {}

    /** Ordinary overloaded surface: the explicit intersection resolves static ambiguity. */
    public interface Service {
        Plan schedule(Job job, Target target);
        VectorPlan schedule(VectorJob job, Target target);
        AcceleratedPlan schedule(Job job, Accelerator target);
        IntersectionPlan schedule(VectorJob job, Accelerator target);
    }

    /** Deterministic receiver; count calls to detect duplicate or premature execution. */
    public static final class Worker implements Service {
        private final String name;
        private int calls;

        public Worker(String name) {
            this.name = name;
        }

        public int calls() {
            return calls;
        }

        @Override
        public Plan schedule(Job job, Target target) {
            calls++;
            return new GeneralResult(name);
        }

        @Override
        public VectorPlan schedule(VectorJob job, Target target) {
            calls++;
            return new VectorResult(name);
        }

        @Override
        public AcceleratedPlan schedule(Job job, Accelerator target) {
            calls++;
            return new AcceleratedResult(name);
        }

        @Override
        public IntersectionPlan schedule(VectorJob job, Accelerator target) {
            calls++;
            return new IntersectionResult(name);
        }
    }

    /** An explicitly result-indexed operation with a receiver and two arguments. */
    @FunctionalInterface
    public interface Body<J extends Job, T extends Target, R extends Plan> {
        R run(Service service, J job, T target);
    }

    /**
     * Reified arm descriptor. The type parameters constrain a registered body,
     * while class tokens establish applicability and runtime validation.
     *
     * <p>These declarations are explicit metadata rather than evidence furnished
     * by Java's native overload resolution.
     */
    public record Arm<J extends Job, T extends Target, R extends Plan>(
            String name, Class<J> jobType, Class<T> targetType,
            Class<R> resultType, Body<J, T, R> body) {

        public boolean applies(Job job, Target target) {
            return jobType.isInstance(job) && targetType.isInstance(target);
        }

        public boolean dominates(Arm<?, ?, ?> other) {
            return other.jobType().isAssignableFrom(jobType)
                    && other.targetType().isAssignableFrom(targetType)
                    && (jobType != other.jobType() || targetType != other.targetType());
        }

        /** Typed invocation after the selected arm's input tokens have been checked. */
        public R invoke(Service service, Job job, Target target) {
            return body.run(service, jobType.cast(job), targetType.cast(target));
        }
    }

    public static final Arm<Job, Target, Plan> GENERAL =
            new Arm<>("general", Job.class, Target.class, Plan.class, Service::schedule);
    public static final Arm<VectorJob, Target, VectorPlan> VECTOR =
            new Arm<>("vector", VectorJob.class, Target.class, VectorPlan.class, Service::schedule);
    public static final Arm<Job, Accelerator, AcceleratedPlan> ACCELERATED =
            new Arm<>("accelerated", Job.class, Accelerator.class, AcceleratedPlan.class,
                    Service::schedule);
    public static final Arm<VectorJob, Accelerator, IntersectionPlan> INTERSECTION =
            new Arm<>("intersection", VectorJob.class, Accelerator.class, IntersectionPlan.class,
                    Service::schedule);

    public static final List<Arm<?, ?, ?>> COMPLETE =
            List.of(GENERAL, VECTOR, ACCELERATED, INTERSECTION);
    public static final List<Arm<?, ?, ?>> WITHOUT_INTERSECTION =
            List.of(GENERAL, VECTOR, ACCELERATED);

    /**
     * Resolve by the product partial order, not declaration order or a
     * scalar specificity score. Fail before any receiver is invoked.
     */
    public static Arm<?, ?, ?> select(List<Arm<?, ?, ?>> arms, Job job, Target target) {
        Set<List<Class<?>>> signatures = new HashSet<>();
        for (Arm<?, ?, ?> arm : arms) {
            if (!signatures.add(List.of(arm.jobType(), arm.targetType()))) {
                throw new IllegalArgumentException("duplicate arm signature");
            }
        }

        for (Arm<?, ?, ?> child : arms) {
            for (Arm<?, ?, ?> parent : arms) {
                if (child.dominates(parent)
                        && !parent.resultType().isAssignableFrom(child.resultType())) {
                    throw new IllegalArgumentException("nonmonotone result: "
                            + child.name() + " / " + parent.name());
                }
            }
        }

        List<Arm<?, ?, ?>> applicable = arms.stream()
                .filter(arm -> arm.applies(job, target)).toList();
        List<Arm<?, ?, ?>> maxima = applicable.stream()
                .filter(arm -> applicable.stream().noneMatch(other -> other.dominates(arm)))
                .sorted(Comparator.comparing(Arm::name)).toList();

        if (maxima.isEmpty()) {
            throw new IllegalArgumentException("no applicable arm");
        }
        if (maxima.size() != 1) {
            throw new IllegalArgumentException("ambiguous arms: "
                    + maxima.stream().map(Arm::name).toList());
        }
        return maxima.get(0);
    }

    /** Replicate a statically known arm while retaining its result type. */
    public static <J extends Job, T extends Target, R extends Plan> Pair<R> replicate(
            Arm<J, T, R> arm, Service first, Service second, J job, T target) {
        return replicateSelected(arm, first, second, job, target);
    }

    private static <R extends Plan> Pair<R> replicateSelected(
            Arm<?, ?, R> arm, Service first, Service second, Job job, Target target) {
        return new Pair<>(arm.invoke(first, job, target), arm.invoke(second, job, target));
    }

    /** Capture the unknown selected arm result before applying replication. */
    public static Pair<? extends Plan> dispatch(
            List<Arm<?, ?, ?>> arms, Service first, Service second, Job job, Target target) {
        Arm<?, ?, ?> arm = select(arms, job, target);
        Pair<? extends Plan> pair = replicateSelected(arm, first, second, job, target);
        validate(arm, pair);
        return pair;
    }

    /**
     * A broad Plan check admits individually valid but arm-incompatible results.
     * The selected result token instead checks both components.
     */
    public static void validate(Arm<?, ?, ?> arm, Pair<?> pair) {
        if (!arm.resultType().isInstance(pair.first())
                || !arm.resultType().isInstance(pair.second())) {
            throw new ClassCastException("violates selected arm: " + arm.name());
        }
    }
}
