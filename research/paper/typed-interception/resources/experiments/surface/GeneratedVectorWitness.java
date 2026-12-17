package aegis.experiment;

import aegis.Domain.Backend;
import aegis.Domain.Key;
import aegis.Domain.Pair;
import aegis.Domain.VectorKernelArtifact;
import aegis.Domain.VectorKernelJob;
import aegis.Domain.Worker;
import aegis.generated.MappedDecorator;
import aegis.generated.MappedService;

/** Verifies the regenerated fourth overload without changing the generator. */
public final class GeneratedVectorWitness {
    private GeneratedVectorWitness() {}

    public static void main(String[] args) {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        MappedService service = new MappedDecorator(a, b);
        Pair<VectorKernelArtifact> pair = service.build(new VectorKernelJob("v"), Backend.REMOTE);
        if (!pair.equals(new Pair<>(new VectorKernelArtifact("A", "REMOTE:v"),
                new VectorKernelArtifact("B", "REMOTE:v")))) {
            throw new AssertionError(pair);
        }
        Pair<VectorKernelArtifact> loaded = service.load(new Key<>(pair.first()));
        if (!loaded.equals(new Pair<>(pair.first(), pair.first())) || a.calls() != 2 || b.calls() != 2) {
            throw new AssertionError(loaded);
        }
        System.out.println("PASS: regenerated fourth-arm surface and generic load");
    }
}
