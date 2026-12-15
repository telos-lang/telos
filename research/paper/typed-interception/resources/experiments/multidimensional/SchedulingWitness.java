package aegis.experiment;

import aegis.Domain.Pair;
import aegis.experiment.Scheduling.*;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** Runtime and static witnesses for the product-order dispatch diamond. */
public final class SchedulingWitness {
    private SchedulingWitness() {}

    public static void main(String[] args) {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        Job general = new Job();
        VectorJob vector = new VectorJob();
        Target cpu = new Target();
        Accelerator accelerator = new Accelerator();

        // Ordinary Java overload resolution uses static argument types.
        Job broadJob = vector;
        Target broadTarget = accelerator;
        check(a.schedule(broadJob, broadTarget) instanceof GeneralResult);
        IntersectionPlan direct = a.schedule(vector, accelerator);
        check(direct instanceof IntersectionResult);

        // The explicit registry instead selects by both runtime dimensions.
        for (List<Arm<?, ?, ?>> order : permutations(Scheduling.COMPLETE)) {
            check(Scheduling.select(order, general, cpu) == Scheduling.GENERAL);
            check(Scheduling.select(order, vector, cpu) == Scheduling.VECTOR);
            check(Scheduling.select(order, general, accelerator) == Scheduling.ACCELERATED);
            check(Scheduling.select(order, vector, accelerator) == Scheduling.INTERSECTION);
        }

        int before = a.calls();
        for (List<Arm<?, ?, ?>> order : permutations(Scheduling.WITHOUT_INTERSECTION)) {
            expect("ambiguous arms: [accelerated, vector]",
                    () -> Scheduling.dispatch(order, a, b, broadJob, broadTarget));
        }
        expect("no applicable arm", () -> Scheduling.dispatch(List.of(), a, b, general, cpu));
        expect("duplicate arm signature", () -> Scheduling.dispatch(
                List.of(Scheduling.GENERAL, Scheduling.GENERAL), a, b, general, cpu));
        Arm<VectorJob, Accelerator, VectorPlan> incoherent =
                new Arm<>("bad-meet", VectorJob.class, Accelerator.class,
                        VectorPlan.class, (service, job, target) -> new VectorResult("wrong"));
        expect("nonmonotone result: bad-meet / accelerated",
                () -> Scheduling.dispatch(List.of(Scheduling.GENERAL, Scheduling.VECTOR,
                        Scheduling.ACCELERATED, incoherent), a, b, vector, accelerator));
        check(a.calls() == before && b.calls() == 0);

        Pair<IntersectionPlan> precise = Scheduling.replicate(
                Scheduling.INTERSECTION, a, b, vector, accelerator);
        check(precise.equals(new Pair<>(new IntersectionResult("A"), new IntersectionResult("B"))));
        Pair<? extends Plan> selected = Scheduling.dispatch(
                Scheduling.COMPLETE, a, b, broadJob, broadTarget);
        check(selected.equals(precise));
        check(a.calls() == before + 2 && b.calls() == 2);

        // Each component satisfies one parent branch, but neither satisfies the meet.
        Pair<Plan> mixed = new Pair<>(new VectorResult("A"), new AcceleratedResult("B"));
        Scheduling.validate(Scheduling.GENERAL, mixed);
        try {
            Scheduling.validate(Scheduling.INTERSECTION, mixed);
            throw new AssertionError("mixed intersection accepted");
        } catch (ClassCastException expected) {
            check(expected.getMessage().equals("violates selected arm: intersection"));
        }
        Scheduling.validate(Scheduling.INTERSECTION, precise);

        Pair<? extends Plan> fallback = Scheduling.dispatch(
                List.of(Scheduling.GENERAL), a, b, broadJob, broadTarget);
        check(fallback.first() instanceof GeneralResult);
        check(fallback.second() instanceof GeneralResult);
        System.out.println("PASS: Java diamond (24 permutations, 6 ambiguous orders, "
                + "static versus runtime dispatch, exact meet result)");
    }

    private static List<List<Arm<?, ?, ?>>> permutations(List<Arm<?, ?, ?>> arms) {
        List<List<Arm<?, ?, ?>>> result = new ArrayList<>();
        permute(new ArrayList<>(arms), 0, result);
        return result;
    }

    private static void permute(List<Arm<?, ?, ?>> arms, int i,
                                List<List<Arm<?, ?, ?>>> result) {
        if (i == arms.size()) {
            result.add(List.copyOf(arms));
            return;
        }
        for (int j = i; j < arms.size(); j++) {
            Collections.swap(arms, i, j);
            permute(arms, i + 1, result);
            Collections.swap(arms, i, j);
        }
    }

    private static void expect(String message, Runnable body) {
        try {
            body.run();
            throw new AssertionError("expected rejection: " + message);
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().equals(message));
        }
    }

    private static void check(boolean condition) {
        if (!condition) {
            throw new AssertionError("scheduling witness failed");
        }
    }
}
