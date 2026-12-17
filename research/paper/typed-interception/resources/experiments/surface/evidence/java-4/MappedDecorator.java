package aegis.generated;

import aegis.Domain.BuildService;
import aegis.Typed;

/** Generated statically checked forwarding implementation. */
public record MappedDecorator(BuildService first, BuildService second)
        implements MappedService {
    @Override
    public <T extends aegis.Domain.Artifact> aegis.Domain.Pair<T> load(aegis.Domain.Key<T> arg0) {
        return Typed.twice(
                () -> first.load(arg0),
                () -> second.load(arg0)
        );
    }

    @Override
    public aegis.Domain.Pair<aegis.Domain.ExpressionArtifact> build(aegis.Domain.Expression arg0, aegis.Domain.Backend arg1) {
        return Typed.twice(
                () -> first.build(arg0, arg1),
                () -> second.build(arg0, arg1)
        );
    }

    @Override
    public aegis.Domain.Pair<aegis.Domain.ModuleArtifact> build(aegis.Domain.ModuleJob arg0, aegis.Domain.Backend arg1) {
        return Typed.twice(
                () -> first.build(arg0, arg1),
                () -> second.build(arg0, arg1)
        );
    }

    @Override
    public aegis.Domain.Pair<aegis.Domain.StatementArtifact> build(aegis.Domain.Statement arg0, aegis.Domain.Backend arg1) {
        return Typed.twice(
                () -> first.build(arg0, arg1),
                () -> second.build(arg0, arg1)
        );
    }

    @Override
    public aegis.Domain.Pair<aegis.Domain.VectorKernelArtifact> build(aegis.Domain.VectorKernelJob arg0, aegis.Domain.Backend arg1) {
        return Typed.twice(
                () -> first.build(arg0, arg1),
                () -> second.build(arg0, arg1)
        );
    }

}
