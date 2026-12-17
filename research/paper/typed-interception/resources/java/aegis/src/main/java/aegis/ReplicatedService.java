package aegis;

import aegis.Domain.Artifact;
import aegis.Domain.Backend;
import aegis.Domain.Expression;
import aegis.Domain.ExpressionArtifact;
import aegis.Domain.Key;
import aegis.Domain.ModuleArtifact;
import aegis.Domain.ModuleJob;
import aegis.Domain.Pair;
import aegis.Domain.Statement;
import aegis.Domain.StatementArtifact;

/**
 * Explicit result-transformed counterpart of {@link Domain.BuildService}.
 *
 * <p>Each source signature is repeated with its result wrapped in a
 * {@link Pair}. Both reflective and typed decorator implementations expose this
 * same interface, ensuring that their caller-facing contracts are identical.
 *
 * <p>Java does not provide a general type-level operator that maps all method
 * results of an arbitrary interface. This interface is written by hand for the
 * experiment, but a source generator could produce equivalent declarations.
 */
public interface ReplicatedService {

    /**
     * Builds the same expression on two workers.
     *
     * @param job expression request
     * @param backend simulated backend
     * @return two expression artifacts
     */
    Pair<ExpressionArtifact> build(Expression job, Backend backend);

    /**
     * Builds the same statement on two workers.
     *
     * @param job statement request
     * @param backend simulated backend
     * @return two statement artifacts
     */
    Pair<StatementArtifact> build(Statement job, Backend backend);

    /**
     * Builds the same module on two workers.
     *
     * @param job module request
     * @param backend simulated backend
     * @return two module artifacts
     */
    Pair<ModuleArtifact> build(ModuleJob job, Backend backend);

    /**
     * Retrieves the artifact associated with the same typed key on two workers.
     *
     * @param <T> artifact type carried by the key
     * @param key typed retrieval request
     * @return two results satisfying the key's artifact type
     */
    <T extends Artifact> Pair<T> load(Key<T> key);
}
