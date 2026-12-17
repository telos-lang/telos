package aegis.experiment;

import aegis.Domain.*;

/** Mapping two distinct input types to String collapses their Java signatures. */
interface CollapsedSurface {
    Pair<ExpressionArtifact> build(String text, String endpoint);
    Pair<StatementArtifact> build(String text, String endpoint);
}
