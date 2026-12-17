package aegis;

import aegis.Domain.Backend;
import aegis.Domain.Expression;
import aegis.Domain.ExpressionArtifact;
import aegis.Domain.Pair;
import aegis.Domain.Worker;

/** Matched two-worker replication pilot; no timing of setup or validation. */
public final class Mediated {
    private Mediated() {}

    private static long run(String mode, int n, boolean report) {
        Worker a = new Worker("A");
        Worker b = new Worker("B");
        Typed.Decorator replica = new Typed.Decorator(a, b);
        ReplicatedService checked = Reflective.replicate(a, b, true);
        Expression x = new Expression("x");
        Expression yy = new Expression("yy");
        long checksum = 0;
        long start = System.nanoTime();
        for (int i = 0; i < n; ++i) {
            Expression job = (i & 1) == 0 ? x : yy;
            Pair<ExpressionArtifact> result = switch (mode) {
                case "direct-pair" -> new Pair<>(a.build(job, Backend.LOCAL), b.build(job, Backend.LOCAL));
                case "typed-replication" -> replica.build(job, Backend.LOCAL);
                case "checked-reflective" -> checked.build(job, Backend.LOCAL);
                default -> throw new IllegalArgumentException(mode);
            };
            checksum += result.first().source().length() + result.second().source().length()
                    + result.first().worker().length() + result.second().worker().length();
        }
        long ns = System.nanoTime() - start;
        if (a.calls() != n || b.calls() != n || checksum != 16L * n + 2L * (n / 2)) {
            throw new AssertionError("mismatched work");
        }
        if (report) {
            System.out.printf("RESULT %s %d %d %d %d %d%n", mode, n, ns, checksum, a.calls(), b.calls());
        }
        return checksum;
    }

    public static void main(String[] args) {
        int n = Integer.parseInt(args[0]);
        int warmup = Integer.parseInt(args[1]);
        int rounds = Integer.parseInt(args[2]);
        String[] modes = {"direct-pair", "typed-replication", "checked-reflective"};
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < modes.length; j++) {
                run(modes[(i + j) % modes.length], warmup, false);
            }
        }
        for (int i = 0; i < rounds; i++) {
            for (int j = 0; j < modes.length; j++) {
                run(modes[(i + j) % modes.length], n, true);
            }
        }
    }
}
