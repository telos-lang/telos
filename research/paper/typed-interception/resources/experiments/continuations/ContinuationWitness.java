package aegis.experiment;

import aegis.Capabilities;
import aegis.Domain.*;
import aegis.experiment.ArgumentMapping.ExpressionText;
import aegis.experiment.ArgumentMapping.Ticket;
import aegis.experiment.Continuations.*;

import java.util.ArrayList;
import java.util.List;

/** Matched continuation witnesses; counts distinguish admission from execution. */
public final class ContinuationWitness {
    private ContinuationWitness() {}

    public static void main(String[] args) {
        retainedAndForwarded();
        deferredLowering();
        authority();
        failureEffects();
        worlds();
        replacementAndReselection();
        System.out.println("PASS: Java continuation capture, replacement, forwarding, nesting, revocation, failure, reselection");
    }

    private static void retainedAndForwarded() {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        Worker c = new Worker("C");
        int[] lowerings = {0};
        var route = new ArgumentMapping.Route<ExpressionText, Expression, ExpressionArtifact>(
                request -> {
                    lowerings[0]++;
                    return ArgumentMapping.EXPRESSION.lower().apply(request);
                }, BuildService::build);
        var retained = Continuations.capture(route, new ExpressionText(" x "), "edge", a);
        check(lowerings[0] == 1 && a.calls() == 0);
        check(retained.proceed().equals(new ExpressionArtifact("A", "LOCAL:x")));
        check(retained.proceed().equals(new ExpressionArtifact("A", "LOCAL:x")));
        check(retained.forward(b).equals(new ExpressionArtifact("B", "LOCAL:x")));

        var replacement = retained.withArguments(new BuildArgs<>(new Expression("y"), Backend.REMOTE));
        check(replacement.proceed().equals(new ExpressionArtifact("A", "REMOTE:y")));
        var nested = replacement.replicate(b).map(Envelope::new);
        Envelope<Pair<ExpressionArtifact>> result = nested.forward(c);
        check(result.value().equals(new Pair<>(new ExpressionArtifact("C", "REMOTE:y"),
                new ExpressionArtifact("B", "REMOTE:y"))));
        check(nested.proceed().value().first().worker().equals("A"));
        check(retained.proceed().source().equals("LOCAL:x"));
        check(lowerings[0] == 1 && a.calls() == 5 && b.calls() == 3 && c.calls() == 1);

        var key = new Key<>(new ExpressionArtifact("A", "stored"));
        var load = Continuations.captureLoad(new Ticket<>("read", key), a);
        check(load.replicate(b).proceed().equals(new Pair<>(key.value(), key.value())));
        var newKey = new Key<>(new ExpressionArtifact("C", "new"));
        check(load.withArguments(newKey).forward(c).equals(newKey.value()));
        expect(IllegalArgumentException.class, () -> Continuations.captureLoad(
                new Ticket<>("write", key), a));
        check(a.calls() == 6 && b.calls() == 4 && c.calls() == 2);
    }

    private static void deferredLowering() {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        int[] lowerings = {0};
        var base = Continuations.capture(ArgumentMapping.EXPRESSION, new ExpressionText("x"), "edge", a);
        var nested = base.replicate(b).adaptArguments(new ExpressionText(" z "), request -> {
            lowerings[0]++;
            return new BuildArgs<>(ArgumentMapping.EXPRESSION.lower().apply(request), Backend.REMOTE);
        }).map(Envelope::new);
        check(lowerings[0] == 0 && a.calls() == 0 && b.calls() == 0);
        Envelope<Pair<ExpressionArtifact>> output = nested.withArguments(new ExpressionText(" y ")).proceed();
        check(output.value().equals(new Pair<>(new ExpressionArtifact("A", "REMOTE:y"),
                new ExpressionArtifact("B", "REMOTE:y"))));
        check(lowerings[0] == 1 && a.calls() == 1 && b.calls() == 1);
        expect(IllegalArgumentException.class, () -> nested.withArguments(new ExpressionText(" ")).proceed());
        check(lowerings[0] == 2 && a.calls() == 1 && b.calls() == 1);
    }

    private static void authority() {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        var budget = new Capabilities.Budget(2);
        BuildService gate = Capabilities.gate(a, budget);
        var retained = Continuations.capture(ArgumentMapping.EXPRESSION, new ExpressionText("x"), "edge", gate);
        check(retained.proceed().worker().equals("A"));
        // Deliberately issue a continuation below the gate after one admission.
        budget.consume();
        var admitted = Continuations.capture(ArgumentMapping.EXPRESSION, new ExpressionText("x"), "edge", a);
        budget.revoke();
        expect(IllegalStateException.class, retained::proceed);
        expect(IllegalStateException.class, () -> retained.withArguments(
                new BuildArgs<>(new Expression("y"), Backend.LOCAL)).proceed());
        expect(IllegalStateException.class, () -> retained.forward(gate));
        check(retained.forward(b).worker().equals("B"));
        check(admitted.proceed().worker().equals("A"));
        check(admitted.proceed().worker().equals("A"));
        check(a.calls() == 3 && b.calls() == 1);
    }

    private static void failureEffects() {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        List<String> trace = new ArrayList<>();
        var retained = Continuations.capture(ArgumentMapping.EXPRESSION, new ExpressionText("x"), "edge", a);
        b.shutdown();
        var nested = retained.replicate(b).map(pair -> {
            trace.add("mapped");
            return new Envelope<>(pair);
        });
        expect(IllegalStateException.class, nested::proceed);
        check(a.calls() == 1 && b.calls() == 0 && trace.isEmpty());
        var failedMap = retained.map(value -> {
            trace.add("failed map");
            throw new IllegalArgumentException("mapping failed");
        });
        expect(IllegalArgumentException.class, failedMap::proceed);
        check(a.calls() == 2 && trace.equals(List.of("failed map")));
        a.shutdown();
        expect(IllegalStateException.class, nested::proceed);
        check(a.calls() == 2 && b.calls() == 0);
    }

    private static void worlds() {
        var a = new Scheduling.Worker("A");
        var b = new Scheduling.Worker("B");
        Scheduling.Job job = new Scheduling.VectorJob();
        Scheduling.Target target = new Scheduling.Accelerator();
        var initial = new World(1, List.of(Scheduling.GENERAL));
        var current = new World(2, Scheduling.COMPLETE);
        check(Scheduling.select(initial.arms(), job, target) == Scheduling.GENERAL);
        var broad = new ScheduleCapture<>(Scheduling.GENERAL, a, new ScheduleArgs<>(job, target));
        check(broad.replay() instanceof Scheduling.GeneralResult);
        check(broad.live(current, b) instanceof Scheduling.IntersectionResult);
        check(broad.replay() instanceof Scheduling.GeneralResult);
        check(a.calls() == 2 && b.calls() == 1);

        var exact = new ScheduleCapture<>(Scheduling.INTERSECTION, a,
                new ScheduleArgs<>(new Scheduling.VectorJob(), new Scheduling.Accelerator()));
        check(exact.live(current, b) instanceof Scheduling.IntersectionResult);
        expect(IllegalArgumentException.class, () -> exact.live(initial, b));
        expect(IllegalArgumentException.class, () -> exact.live(
                new World(3, Scheduling.WITHOUT_INTERSECTION), b));
        check(a.calls() == 2 && b.calls() == 2);
        check(exact.replay() instanceof Scheduling.IntersectionResult);

        // Same input and result contract, replacement body in a new publication.
        var revised = new Scheduling.Arm<Scheduling.VectorJob, Scheduling.Accelerator, Scheduling.IntersectionPlan>(
                "intersection-v2", Scheduling.VectorJob.class, Scheduling.Accelerator.class,
                Scheduling.IntersectionPlan.class,
                (service, j, t) -> {
                    var value = service.schedule(j, t);
                    return new Scheduling.IntersectionResult(value.worker() + "-v2");
                });
        var updated = new World(4, List.of(Scheduling.GENERAL, Scheduling.VECTOR,
                Scheduling.ACCELERATED, revised));
        check(exact.live(updated, b).worker().equals("B-v2"));
        check(exact.replay().worker().equals("A"));
        check(a.calls() == 4 && b.calls() == 3);

        var runtimeCapture = Continuations.captureSelected(updated, a, job, target);
        check(runtimeCapture.replay().worker().equals("A-v2"));
        check(runtimeCapture.live(current, b).worker().equals("B"));
        check(runtimeCapture.replay().worker().equals("A-v2"));

        // A Java reference-returning method can still return null. Validate
        // actual delivery in addition to checking the published class token.
        var invalid = new Scheduling.Arm<Scheduling.VectorJob, Scheduling.Accelerator, Scheduling.IntersectionPlan>(
                "invalid", Scheduling.VectorJob.class, Scheduling.Accelerator.class,
                Scheduling.IntersectionPlan.class, (service, j, t) -> {
                    service.schedule(j, t);
                    return null;
                });
        expect(ClassCastException.class, () -> exact.live(new World(5, List.of(invalid)), b));
        check(a.calls() == 6 && b.calls() == 5);
    }

    private static void replacementAndReselection() {
        var worker = new Scheduling.Worker("A");
        var other = new Scheduling.Worker("B");
        var world = new World(1, Scheduling.COMPLETE);
        var captured = new ScheduleCapture<>(Scheduling.GENERAL, worker,
                new ScheduleArgs<Scheduling.Job, Scheduling.Target>(
                        new Scheduling.VectorJob(), new Scheduling.Accelerator()));
        check(captured.live(world, other) instanceof Scheduling.IntersectionResult);
        var replaced = captured.withArguments(new ScheduleArgs<>(
                new Scheduling.Job(), new Scheduling.Accelerator()));
        check(replaced.replay() instanceof Scheduling.GeneralResult);
        check(replaced.live(world, other) instanceof Scheduling.AcceleratedResult);
        check(captured.live(world, other) instanceof Scheduling.IntersectionResult);
        check(worker.calls() == 1 && other.calls() == 3);
    }

    private static void expect(Class<? extends Throwable> type, Runnable body) {
        try {
            body.run();
        } catch (Throwable error) {
            if (type.isInstance(error)) {
                return;
            }
            throw new AssertionError(error);
        }
        throw new AssertionError("expected " + type);
    }

    private static void check(boolean value) {
        if (!value) {
            throw new AssertionError("continuation witness failed");
        }
    }
}
