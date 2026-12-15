package aegis.generated;

/** Generated mapped service; do not edit by hand. */
public interface MappedService {
    <T extends aegis.Domain.Artifact> aegis.Domain.Pair<T> load(aegis.Domain.Key<T> arg0);

    aegis.Domain.Pair<aegis.Domain.ExpressionArtifact> build(aegis.Domain.Expression arg0, aegis.Domain.Backend arg1);

    aegis.Domain.Pair<aegis.Domain.ModuleArtifact> build(aegis.Domain.ModuleJob arg0, aegis.Domain.Backend arg1);

    aegis.Domain.Pair<aegis.Domain.StatementArtifact> build(aegis.Domain.Statement arg0, aegis.Domain.Backend arg1);

    aegis.Domain.Pair<aegis.Domain.VectorKernelArtifact> build(aegis.Domain.VectorKernelJob arg0, aegis.Domain.Backend arg1);

}
