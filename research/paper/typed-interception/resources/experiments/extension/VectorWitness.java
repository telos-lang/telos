package aegis;

import aegis.Domain.Artifact;
import aegis.Domain.Backend;
import aegis.Domain.BuildService;
import aegis.Domain.ExpressionArtifact;
import aegis.Domain.Job;
import aegis.Domain.Key;
import aegis.Domain.Pair;
import aegis.Domain.VectorKernelArtifact;
import aegis.Domain.VectorKernelJob;
import aegis.Domain.Worker;

import java.util.List;
import java.util.function.Supplier;

/** Fourth-arm witness, compiled only against the temporary extended project. */
public final class VectorWitness {
    private VectorWitness() {}

    public static void main(String[] args) {
        VectorKernelJob job = new VectorKernelJob("vector add");
        Backend backend = Backend.REMOTE;
        for (int baseline = 0; baseline < 3; baseline++) {
            Worker a = new Worker("A");
            Worker b = new Worker("B");
            ReplicatedService service = switch (baseline) {
                case 0 -> Reflective.replicate(a, b, false);
                case 1 -> Reflective.replicate(a, b, true);
                default -> new Typed.Decorator(a, b);
            };
            Pair<VectorKernelArtifact> pair = service.build(job, backend);
            checkPair(pair);
            check(service.load(new Key<>(pair.first())).equals(
                    new Pair<>(pair.first(), pair.first())));
            check(a.calls() == 2 && b.calls() == 2);
        }

        Worker a = new Worker("A");
        Worker b = new Worker("B");
        Typed.CompileVectorKernel operation = new Typed.CompileVectorKernel(job, backend);
        checkPair(Typed.replicate(operation, a, b));
        Job broad = job;
        Pair<? extends Artifact> selected = Typed.dispatchReplicated(broad, backend, a, b);
        check(selected.first() instanceof VectorKernelArtifact);
        check(selected.second() instanceof VectorKernelArtifact);
        check(Domain.dispatch(a, broad, backend) instanceof VectorKernelArtifact);
        for (BuildService service : List.of(Capabilities.restrict(a),
                Capabilities.gate(a, new Capabilities.Budget(1)),
                Capabilities.reflectiveGate(a, new Capabilities.Budget(1)))) {
            check(service.build(job, backend).source().equals("REMOTE:vector add"));
        }
        Capabilities.Budget budget = new Capabilities.Budget(1);
        Supplier<VectorKernelArtifact> deferred = Typed.defer(operation, Capabilities.gate(a, budget));
        budget.revoke();
        try {
            deferred.get();
            throw new AssertionError("revoked vector continuation admitted");
        } catch (IllegalStateException expected) {
            // Admission must reject before execution.
        }
        try {
            Reflective.validatePair(BuildService.class.getMethod("build",
                    VectorKernelJob.class, Backend.class), new Object[]{job, backend},
                    new Pair<Artifact>(new VectorKernelArtifact("A", "x"), new ExpressionArtifact("B", "x")));
            throw new AssertionError("mixed pair accepted");
        } catch (ClassCastException expected) {
            // Branch-specific result check rejects heterogeneous components.
        } catch (NoSuchMethodException impossible) {
            throw new AssertionError(impossible);
        }
        System.out.println("PASS: fourth-arm Java witness (all four baselines, dispatch, authority, validation)");
    }

    private static void checkPair(Pair<VectorKernelArtifact> pair) {
        check(pair.equals(new Pair<>(new VectorKernelArtifact("A", "REMOTE:vector add"),
                new VectorKernelArtifact("B", "REMOTE:vector add"))));
    }

    private static void check(boolean condition) {
        if (!condition) {
            throw new AssertionError("vector witness failed");
        }
    }
}
