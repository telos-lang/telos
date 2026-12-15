package aegis.experiment;

import aegis.Domain.*;
import aegis.experiment.ArgumentMapping.*;

/** Runtime controls for argument lowering and result mapping. */
public final class ArgumentWitness {
    private ArgumentWitness() {}

    public static void main(String[] args) {
        for (int mode = 0; mode < 3; mode++) {
            Worker a = new Worker("A");
            Worker b = new Worker("B");
            Gateway gateway = mode == 0 ? new TypedGateway(a, b)
                    : ArgumentMapping.dynamic(a, b, ArgumentMapping::lower, Pair::new, mode == 2);
            Pair<ExpressionArtifact> e = gateway.build(new ExpressionText("  x  "), "edge");
            check(e.equals(new Pair<>(new ExpressionArtifact("A", "LOCAL:x"),
                    new ExpressionArtifact("B", "LOCAL:x"))));
            Pair<StatementArtifact> s = gateway.build(new StatementText("  return x "), "cloud");
            check(s.equals(new Pair<>(new StatementArtifact("A", "REMOTE:return x"),
                    new StatementArtifact("B", "REMOTE:return x"))));
            Pair<ModuleArtifact> m = gateway.build(new ModuleManifest(" app ", " main "), "edge");
            check(m.equals(new Pair<>(new ModuleArtifact("A", "LOCAL:app:main"),
                    new ModuleArtifact("B", "LOCAL:app:main"))));
            check(gateway.load(new Ticket<>("read", new Key<>(e.first())))
                    .equals(new Pair<>(e.first(), e.first())));
            check(gateway.load(new Ticket<>("read", new Key<>(s.first())))
                    .equals(new Pair<>(s.first(), s.first())));
            expect(IllegalArgumentException.class,
                    () -> gateway.build(new ExpressionText(" "), "edge"));
            expect(IllegalArgumentException.class,
                    () -> gateway.build(new ExpressionText("x"), "unknown"));
            expect(IllegalArgumentException.class,
                    () -> gateway.load(new Ticket<>("write", new Key<>(e.first()))));
            check(a.calls() == 5 && b.calls() == 5);
        }

        Worker a = new Worker("A");
        Worker b = new Worker("B");
        int[] lowering = {0};
        Route<ExpressionText, Expression, ExpressionArtifact> counted = new Route<>(
                request -> { lowering[0]++; return ArgumentMapping.EXPRESSION.lower().apply(request); },
                BuildService::build);
        check(ArgumentMapping.transform(counted, new ExpressionText("x"), "edge", a, b)
                .first().source().equals("LOCAL:x"));
        check(lowering[0] == 1 && a.calls() == 1 && b.calls() == 1);

        Lower wrong = exposed -> new Statement("wrong");
        Gateway unchecked = ArgumentMapping.dynamic(a, b, wrong, Pair::new, false);
        Pair<ExpressionArtifact> accepted = unchecked.build(new ExpressionText("x"), "edge");
        check(((Pair<?>) accepted).first() instanceof StatementArtifact);
        expect(ClassCastException.class, () -> {
            ExpressionArtifact invalid = accepted.first();
            System.out.println(invalid);
        });
        check(a.calls() == 2 && b.calls() == 2);

        Gateway checked = ArgumentMapping.dynamic(a, b, wrong, Pair::new, true);
        expect(IllegalArgumentException.class,
                () -> checked.build(new ExpressionText("x"), "edge"));
        check(a.calls() == 2 && b.calls() == 2);

        Combine mixed = (first, second) -> new Pair<>(first, new StatementArtifact("B", "wrong"));
        Gateway badResult = ArgumentMapping.dynamic(a, b, ArgumentMapping::lower, mixed, true);
        expect(ClassCastException.class,
                () -> badResult.build(new ExpressionText("x"), "edge"));
        check(a.calls() == 3 && b.calls() == 3);
        expect(ClassCastException.class, () -> badResult.load(
                new Ticket<>("read", new Key<>(new ExpressionArtifact("A", "x")))));
        check(a.calls() == 4 && b.calls() == 4);
        System.out.println("PASS: Java argument transformation, lower-once, cross-arm controls");
    }

    private static void expect(Class<? extends Throwable> expected, Runnable body) {
        try {
            body.run();
        } catch (Throwable error) {
            if (expected.isInstance(error)) {
                return;
            }
            throw new AssertionError(error);
        }
        throw new AssertionError("expected " + expected);
    }

    private static void check(boolean condition) {
        if (!condition) {
            throw new AssertionError("argument transformation witness failed");
        }
    }
}
