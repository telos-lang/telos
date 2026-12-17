package aegis.experiment;

import aegis.Domain.BuildService;
import aegis.experiment.ArgumentMapping.ExpressionText;

/** A forwarded receiver must implement the source service. */
final class WrongForward {
    static void invalid(BuildService service) {
        var retained = Continuations.capture(ArgumentMapping.EXPRESSION,
                new ExpressionText("x"), "edge", service);
        retained.forward(new Object());
    }
}
