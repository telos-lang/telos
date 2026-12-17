import aegis.Domain.ExpressionArtifact;
import aegis.Domain.StatementArtifact;
import aegis.Typed.Operation;

/**
 * Negative control: a typed operation cannot return a statement artifact
 * when its declared result index is ExpressionArtifact.
 *
 * <p>Expected: incompatible lambda return type. This demonstrates the
 * static safety of Java's explicit operation-algebra baseline.
 */
class WrongOperationResult {

    static Operation<ExpressionArtifact> invalid() {
        return service -> new StatementArtifact("B", "x");
    }
}
