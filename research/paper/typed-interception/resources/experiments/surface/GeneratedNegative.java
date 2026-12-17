package aegis.experiment;

import aegis.Domain.Backend;
import aegis.Domain.Expression;
import aegis.Domain.Pair;
import aegis.Domain.StatementArtifact;
import aegis.generated.MappedService;

/** Expected rejection: generated interface preserves the expression result type. */
final class GeneratedNegative {
    static Pair<StatementArtifact> invalid(MappedService service) {
        return service.build(new Expression("x"), Backend.LOCAL);
    }
}
