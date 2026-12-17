package aegis.experiment;

import aegis.Domain.*;
import aegis.experiment.ArgumentMapping.*;

/** A typed source operation must return the selected arm's result. */
final class WrongResult {
    static Route<ExpressionText, Expression, ExpressionArtifact> invalid() {
        return new Route<>(request -> new Expression(request.text()),
                (service, job, backend) -> new StatementArtifact("A", "wrong"));
    }
}
