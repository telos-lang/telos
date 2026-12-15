package aegis.experiment;

import aegis.Domain.Artifact;
import aegis.Domain.Backend;
import aegis.Domain.BuildService;
import aegis.Domain.Expression;
import aegis.Domain.ExpressionArtifact;
import aegis.Domain.Job;
import aegis.Domain.Key;
import aegis.Domain.ModuleArtifact;
import aegis.Domain.ModuleJob;
import aegis.Domain.Pair;
import aegis.Domain.Statement;
import aegis.Domain.StatementArtifact;

import java.lang.reflect.Proxy;
import java.util.Map;
import java.util.function.Function;

/**
 * Nonidentity argument and result transformation over the original build service.
 *
 * <p>The exposed request types are disjoint from source jobs; endpoint names
 * become backend values. A typed route correlates the exposed argument, lowered
 * argument and source result. Replication lowers once and invokes both receivers
 * using the same lowered argument. Neither worker sees an exposed request.
 */
public final class ArgumentMapping {
    private ArgumentMapping() {}

    public record ExpressionText(String text) {}
    public record StatementText(String text) {}
    public record ModuleManifest(String name, String entry) {}
    public record Ticket<T extends Artifact>(String scope, Key<T> key) {}

    /** Explicitly mapped API; Java has no native whole-surface type mapper. */
    public interface Gateway {
        Pair<ExpressionArtifact> build(ExpressionText request, String endpoint);
        Pair<StatementArtifact> build(StatementText request, String endpoint);
        Pair<ModuleArtifact> build(ModuleManifest request, String endpoint);
        <T extends Artifact> Pair<T> load(Ticket<T> ticket);
    }

    /** Typed source method, including its receiver and lowered argument pack. */
    @FunctionalInterface
    public interface Source<J extends Job, R extends Artifact> {
        R invoke(BuildService service, J job, Backend backend);
    }

    /** A reified exposed/source/result relationship; all three indices matter. */
    public record Route<E, J extends Job, R extends Artifact>(
            Function<E, J> lower, Source<J, R> source) {}

    public static final Route<ExpressionText, Expression, ExpressionArtifact> EXPRESSION =
            new Route<>(request -> new Expression(normalize(request.text())), BuildService::build);
    public static final Route<StatementText, Statement, StatementArtifact> STATEMENT =
            new Route<>(request -> new Statement(normalize(request.text())), BuildService::build);
    public static final Route<ModuleManifest, ModuleJob, ModuleArtifact> MODULE =
            new Route<>(request -> new ModuleJob(normalize(request.name()) + ":" +
                    normalize(request.entry())), BuildService::build);

    /** Shared normalization; empty source and unknown endpoint fail before invocation. */
    public static String normalize(String text) {
        String normalized = text.strip();
        if (normalized.isEmpty()) {
            throw new IllegalArgumentException("empty source");
        }
        return normalized;
    }

    public static Backend backend(String endpoint) {
        return switch (endpoint) {
            case "edge" -> Backend.LOCAL;
            case "cloud" -> Backend.REMOTE;
            default -> throw new IllegalArgumentException("unknown endpoint");
        };
    }

    private static void authorize(Ticket<?> ticket) {
        if (!ticket.scope().equals("read")) {
            throw new IllegalArgumentException("invalid ticket scope");
        }
    }

    /** Generic typed argument lowering followed by result mapping. */
    public static <E, J extends Job, R extends Artifact> Pair<R> transform(
            Route<E, J, R> route, E request, String endpoint,
            BuildService first, BuildService second) {
        Backend target = backend(endpoint);
        J job = route.lower().apply(request);
        return new Pair<>(route.source().invoke(first, job, target),
                route.source().invoke(second, job, target));
    }

    /** Ordinary typed implementation; mapping each exposed overload is explicit. */
    public record TypedGateway(BuildService first, BuildService second) implements Gateway {
        @Override
        public Pair<ExpressionArtifact> build(ExpressionText request, String endpoint) {
            return transform(EXPRESSION, request, endpoint, first, second);
        }

        @Override
        public Pair<StatementArtifact> build(StatementText request, String endpoint) {
            return transform(STATEMENT, request, endpoint, first, second);
        }

        @Override
        public Pair<ModuleArtifact> build(ModuleManifest request, String endpoint) {
            return transform(MODULE, request, endpoint, first, second);
        }

        @Override
        public <T extends Artifact> Pair<T> load(Ticket<T> ticket) {
            authorize(ticket);
            return new Pair<>(first.load(ticket.key()), second.load(ticket.key()));
        }
    }

    /** Erased lowering hook deliberately permits a cross-arm substitution. */
    @FunctionalInterface
    public interface Lower {
        Job apply(Object exposed);
    }

    /** Erased result transformer can legally construct a heterogeneous pair. */
    @FunctionalInterface
    public interface Combine {
        Pair<?> apply(Artifact first, Artifact second);
    }

    private record Contract(Class<? extends Job> argument, Class<? extends Artifact> result) {}

    private static final Map<Class<?>, Contract> CONTRACTS = Map.of(
            ExpressionText.class, new Contract(Expression.class, ExpressionArtifact.class),
            StatementText.class, new Contract(Statement.class, StatementArtifact.class),
            ModuleManifest.class, new Contract(ModuleJob.class, ModuleArtifact.class));

    public static Job lower(Object request) {
        if (request instanceof ExpressionText expression) {
            return EXPRESSION.lower().apply(expression);
        }
        if (request instanceof StatementText statement) {
            return STATEMENT.lower().apply(statement);
        }
        if (request instanceof ModuleManifest module) {
            return MODULE.lower().apply(module);
        }
        throw new IllegalArgumentException("unsupported exposed arm");
    }

    private static void validate(Pair<?> result, Class<?> expected) {
        if (!expected.isInstance(result.first()) || !expected.isInstance(result.second())) {
            throw new ClassCastException("wrong mapped result");
        }
    }

    /**
     * Dynamic mapped proxy. Source argument validation uses the selected
     * exposed signature, not merely the lowered argument's runtime class.
     *
     * <p>The unvalidated variant demonstrates that a valid source job can be
     * incorrect for the selected exposed arm. The checked variant rejects
     * that mismatch before either receiver is called.
     */
    public static Gateway dynamic(BuildService first, BuildService second,
                                  Lower lower, Combine combine, boolean checked) {
        return Gateway.class.cast(Proxy.newProxyInstance(
                Gateway.class.getClassLoader(), new Class<?>[]{Gateway.class},
                (self, method, arguments) -> {
                    if (method.getDeclaringClass() == Object.class) {
                        return switch (method.getName()) {
                            case "equals" -> self == arguments[0];
                            case "hashCode" -> System.identityHashCode(self);
                            case "toString" -> "ArgumentMappedGateway";
                            default -> throw new AssertionError(method);
                        };
                    }
                    if (method.getName().equals("load")) {
                        Ticket<?> ticket = (Ticket<?>) arguments[0];
                        authorize(ticket);
                        Pair<?> pair = combine.apply(first.load(ticket.key()), second.load(ticket.key()));
                        if (checked) {
                            validate(pair, ticket.key().value().getClass());
                        }
                        return pair;
                    }
                    Contract contract = CONTRACTS.get(method.getParameterTypes()[0]);
                    if (contract == null) {
                        throw new IllegalArgumentException("unsupported exposed arm");
                    }
                    Backend target = backend((String) arguments[1]);
                    Job job = lower.apply(arguments[0]);
                    if (checked && !contract.argument().isInstance(job)) {
                        throw new IllegalArgumentException("wrong lowered argument");
                    }
                    Pair<?> pair = combine.apply(
                            aegis.Domain.dispatch(first, job, target),
                            aegis.Domain.dispatch(second, job, target));
                    if (checked) {
                        validate(pair, contract.result());
                    }
                    return pair;
                }));
    }
}
