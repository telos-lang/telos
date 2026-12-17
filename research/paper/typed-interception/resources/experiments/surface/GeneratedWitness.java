package aegis.experiment;

import aegis.Domain.*;
import aegis.Domain.ModuleJob;
import aegis.generated.MappedDecorator;
import aegis.generated.MappedService;

/** Three-arm client of the generated surface; the fourth-arm case is separate. */
public final class GeneratedWitness {
    private GeneratedWitness() {}

    public static void main(String[] args) {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        MappedService mapped = new MappedDecorator(a, b);
        Pair<ExpressionArtifact> expression = mapped.build(new Expression("x"), Backend.LOCAL);
        Pair<StatementArtifact> statement = mapped.build(new Statement("s"), Backend.LOCAL);
        Pair<ModuleArtifact> module = mapped.build(new ModuleJob("m"), Backend.REMOTE);
        check(expression.first().equals(new ExpressionArtifact("A", "LOCAL:x")));
        check(statement.second().equals(new StatementArtifact("B", "LOCAL:s")));
        check(module.second().equals(new ModuleArtifact("B", "REMOTE:m")));
        Pair<ExpressionArtifact> loaded = mapped.load(new Key<>(expression.first()));
        check(loaded.equals(new Pair<>(expression.first(), expression.first())));
        check(a.calls() == 4 && b.calls() == 4);
        System.out.println("PASS: generated three-arm surface and generic load");
    }

    private static void check(boolean condition) {
        if (!condition) {
            throw new AssertionError("generated surface contract failed");
        }
    }
}
