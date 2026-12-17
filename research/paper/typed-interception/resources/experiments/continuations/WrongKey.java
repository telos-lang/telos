package aegis.experiment;

import aegis.Domain.*;
import aegis.experiment.ArgumentMapping.Ticket;

/** Generic retrieval continuation retains the original key type. */
final class WrongKey {
    static void invalid(BuildService service) {
        var retained = Continuations.captureLoad(
                new Ticket<>("read", new Key<>(new ExpressionArtifact("A", "x"))), service);
        retained.withArguments(new Key<>(new StatementArtifact("A", "x")));
    }
}
