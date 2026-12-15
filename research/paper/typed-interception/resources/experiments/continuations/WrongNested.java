package aegis.experiment;

import aegis.Domain.*;
import aegis.experiment.ArgumentMapping.ExpressionText;
import aegis.experiment.Continuations.Envelope;

/** Mapping and replication retain the expression result index. */
final class WrongNested {
    static Envelope<Pair<StatementArtifact>> invalid(BuildService service) {
        return Continuations.capture(ArgumentMapping.EXPRESSION, new ExpressionText("x"),
                "edge", service).replicate(service).map(Envelope::new).proceed();
    }
}
