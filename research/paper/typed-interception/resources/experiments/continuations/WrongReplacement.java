package aegis.experiment;

import aegis.Domain.*;
import aegis.experiment.ArgumentMapping.ExpressionText;
import aegis.experiment.Continuations.BuildArgs;

/** An expression continuation does not accept a statement argument pack. */
final class WrongReplacement {
    static void invalid(BuildService service) {
        var retained = Continuations.capture(ArgumentMapping.EXPRESSION,
                new ExpressionText("x"), "edge", service);
        retained.withArguments(new BuildArgs<>(new Statement("x"), Backend.LOCAL));
    }
}
