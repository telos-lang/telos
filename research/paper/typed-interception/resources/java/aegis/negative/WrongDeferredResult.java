import aegis.Domain.Backend;
import aegis.Domain.BuildService;
import aegis.Domain.Expression;
import aegis.Domain.StatementArtifact;
import aegis.Typed;

import java.util.function.Supplier;

/**
 * Negative control: binding an expression operation to a receiver retains
 * the expression result index rather than allowing a caller to choose an
 * unrelated deferred result type.
 *
 * <p>Expected: incompatible generic equality bounds.
 */
class WrongDeferredResult {

    static Supplier<StatementArtifact> invalid(BuildService service) {
        return Typed.defer(
                new Typed.CompileExpression(new Expression("x"), Backend.LOCAL),
                service
        );
    }
}
