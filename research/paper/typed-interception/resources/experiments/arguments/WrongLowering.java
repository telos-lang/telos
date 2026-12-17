package aegis.experiment;

import aegis.Domain.*;
import aegis.experiment.ArgumentMapping.*;

/** A typed expression route cannot lower to a statement. */
final class WrongLowering {
    static Route<ExpressionText, Expression, ExpressionArtifact> invalid() {
        return new Route<>(request -> new Statement(request.text()), BuildService::build);
    }
}
