import aegis.Domain.ExpressionArtifact;
import aegis.Domain.Pair;
import aegis.Domain.StatementArtifact;

/**
 * Negative control: ordinary Java generics reject a mixed artifact pair
 * when the declared result index is ExpressionArtifact.
 *
 * <p>Expected: incompatible type bounds. Contrast with the reflective
 * runtime scenario in which an erased Pair crosses a proxy boundary.
 */
class MixedTypedResult {

    static Pair<ExpressionArtifact> invalid() {
        return new Pair<>(
                new ExpressionArtifact("A", "x"),
                new StatementArtifact("B", "y")
        );
    }
}
