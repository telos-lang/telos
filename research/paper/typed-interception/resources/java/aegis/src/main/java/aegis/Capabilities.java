package aegis;

import aegis.Domain.Backend;
import aegis.Domain.BuildService;
import aegis.Domain.Expression;
import aegis.Domain.ExpressionArtifact;
import aegis.Domain.Artifact;
import aegis.Domain.Key;
import aegis.Domain.ModuleArtifact;
import aegis.Domain.ModuleJob;
import aegis.Domain.Statement;
import aegis.Domain.StatementArtifact;

import java.util.function.Supplier;

/**
 * Ordinary Java wrapper-based authority restriction and revocation examples.
 *
 * <p>A restricted wrapper implements only the permitted interface instead of
 * returning a wider object through a narrower reference. These examples concern
 * ordinary Java access and delegation; they do not establish confinement against
 * arbitrary reflection, privileged code, or a hostile JVM environment.
 */
public final class Capabilities {

    private Capabilities() {
    }

    /**
     * Single-threaded invocation budget with irreversible revocation.
     *
     * <p>Admission consumes one unit before the target is called. A failed
     * target call is not refunded. The example deliberately avoids concurrency
     * and does not claim atomic authorization across threads.
     */
    public static final class Budget {

        private int remaining;
        private boolean revoked;

        /**
         * Creates a budget for a fixed number of admitted invocations.
         *
         * @param remaining initial invocation allowance
         */
        public Budget(int remaining) {
            this.remaining = remaining;
        }

        /**
         * Denies all subsequent admissions through this budget.
         */
        public void revoke() {
            revoked = true;
        }

        /**
         * Checks revocation and consumes one unit of allowance.
         *
         * @throws IllegalStateException if revoked or exhausted
         */
        public void consume() {
            if (revoked || remaining <= 0) {
                throw new IllegalStateException("permission denied");
            }

            remaining--;
        }
    }

    /**
     * Wraps a service in an object exposing only its build interface.
     *
     * <p>Unlike an ordinary upcast, the returned object does not implement
     * {@link Domain.AdminService}. It exposes no target accessor. Forwarding
     * is statically typed but must be declared for each interface method.
     *
     * @param target service to restrict
     * @return a new wrapper implementing only the build interface
     */
    public static BuildService restrict(BuildService target) {
        return new BuildService() {
            @Override
            public ExpressionArtifact build(Expression job, Backend backend) {
                return target.build(job, backend);
            }

            @Override
            public StatementArtifact build(Statement job, Backend backend) {
                return target.build(job, backend);
            }

            @Override
            public ModuleArtifact build(ModuleJob job, Backend backend) {
                return target.build(job, backend);
            }

            @Override
            public <T extends Artifact> T load(Key<T> key) {
                return target.load(key);
            }
        };
    }

    /**
     * Creates a typed decorator that authorizes every service invocation.
     *
     * <p>The generic checked helper centralizes admission while each method
     * retains its concrete result type. Revocation remains observable to any
     * deferred operation that captures this wrapper as its receiver.
     *
     * @param target service to mediate
     * @param budget shared admission state
     * @return typed, budget-checked service
     */
    public static BuildService gate(BuildService target, Budget budget) {
        return new BuildService() {

            private <R> R checked(Supplier<R> body) {
                budget.consume();
                return body.get();
            }

            @Override
            public ExpressionArtifact build(Expression job, Backend backend) {
                return checked(() -> target.build(job, backend));
            }

            @Override
            public StatementArtifact build(Statement job, Backend backend) {
                return checked(() -> target.build(job, backend));
            }

            @Override
            public ModuleArtifact build(ModuleJob job, Backend backend) {
                return checked(() -> target.build(job, backend));
            }

            @Override
            public <T extends Artifact> T load(Key<T> key) {
                return checked(() -> target.load(key));
            }
        };
    }

    /**
     * Implements the same admission policy using generic reflective advice.
     *
     * <p>The policy needs no per-method forwarding code, but the invocation
     * contract inside the handler is erased. Ordinary target results are
     * forwarded unchanged. Local proxy identity methods do not consume budget.
     *
     * @param target service to mediate
     * @param budget shared admission state
     * @return reflective, budget-checked service
     */
    public static BuildService reflectiveGate(BuildService target, Budget budget) {
        return Reflective.proxy(BuildService.class, target, (method, args, next) -> {
            budget.consume();
            return next.proceed();
        });
    }
}
