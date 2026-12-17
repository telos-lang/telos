"""Run a concise demonstration of each replication baseline."""

from aegis.domain import Backend, Expression, ExpressionArtifact, Key, ModuleJob, Statement
from aegis.mediation import dynamic, validated
from aegis.mediation.callable import replicate_callable
from aegis.mediation.correlated import replicated_build
from aegis.mediation.decorator import Decorator
from aegis.mediation.operations import CompileExpression, replicate_operation
from aegis.services import ReplicatedService, Worker


def exercise(label: str, service: ReplicatedService, primary: Worker, secondary: Worker) -> None:
    """Execute the same three builds and generic retrieval on both receivers."""
    expression = service.build(Expression("1+2"), Backend.LOCAL)
    statement = service.build(Statement("return 1"), Backend.LOCAL)
    module = service.build(ModuleJob("export main"), Backend.LOCAL)
    assert expression.first.source == "LOCAL:1+2"
    assert statement.second.source == "LOCAL:return 1"
    assert module.first.source == "LOCAL:export main"
    assert service.load(Key(expression.first)).second == expression.first
    assert primary.calls == secondary.calls == 4
    print(f"OK: {label}")


def main() -> None:
    """Demonstrate all six baselines; pytest supplies the full regression suite."""
    for label, factory in (
        ("dynamic", dynamic.replicate),
        ("validated", validated.replicate),
        ("typed decorator", Decorator),
    ):
        primary, secondary = Worker("A"), Worker("B")
        exercise(label, factory(primary, secondary), primary, secondary)

    primary, secondary = Worker("A"), Worker("B")

    def first(job: Expression, backend: Backend) -> ExpressionArtifact:
        return primary.build(job, backend)

    def second(job: Expression, backend: Backend) -> ExpressionArtifact:
        return secondary.build(job, backend)

    pair = replicate_callable(first, second)(Expression("1+2"), Backend.LOCAL)
    assert pair.first.worker == "A" and pair.second.worker == "B"
    print("OK: ParamSpec callable mapping")
    pair = replicate_operation(
        CompileExpression(Expression("1+2"), Backend.LOCAL), primary, secondary
    )
    assert pair.first.worker == "A" and pair.second.worker == "B"
    print("OK: typed operation algebra")
    result = replicated_build(Statement("return 1"), Backend.LOCAL, primary, secondary)
    assert result.first.worker == "A" and result.second.worker == "B"
    print("OK: explicit correlated union")


if __name__ == "__main__":
    main()
