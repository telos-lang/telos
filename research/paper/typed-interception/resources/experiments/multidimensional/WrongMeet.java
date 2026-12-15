package aegis.experiment;

import aegis.Domain.Pair;
import aegis.experiment.Scheduling.*;

/** Selected intersection result cannot be replaced with either parent result. */
final class WrongMeet {
    static Pair<IntersectionPlan> invalid() {
        return new Pair<>(new VectorResult("A"), new AcceleratedResult("B"));
    }
}
