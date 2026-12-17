package aegis;

import aegis.Domain.BuildService;
import aegis.Domain.Key;
import aegis.Domain.Pair;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;
import java.util.function.Consumer;

/**
 * Reflective mediation baselines using the standard Java dynamic-proxy API.
 *
 * <p>A generated proxy implements a statically typed interface, but its handler
 * receives reflective method metadata, an object array, and an erased result
 * contract. This is not a claim that Java cannot express typed mediation:
 * {@link Typed} implements two stronger alternatives without reflection.
 */
public final class Reflective {

    private Reflective() {
    }

    /**
     * Reusable, erased around-advice contract.
     *
     * <p>The method object describes the selected Java signature at runtime;
     * it does not constrain the Java return type of the handler. Arguments and
     * results are consequently represented as ordinary objects.
     */
    @FunctionalInterface
    public interface Around {

        /**
         * Intercepts an invocation, optionally calling the supplied continuation.
         *
         * @param method Java method selected by the caller
         * @param args arguments in Java parameter order
         * @param next continuation for the captured invocation
         * @return the replacement or forwarded result
         * @throws Throwable if mediation or the target throws
         */
        Object invoke(Method method, Object[] args, Next next) throws Throwable;
    }

    /**
     * Repeatable, erased continuation bound to the current invocation.
     *
     * <p>Unlike an arm-indexed Telos continuation, its result type is always
     * {@code Object}. It captures a Java method and target, not a Telos route
     * family with live argument-dependent arm reselection.
     */
    @FunctionalInterface
    public interface Next {

        /**
         * Calls the captured target method.
         *
         * @return the erased result
         * @throws Throwable if the target throws
         */
        Object proceed() throws Throwable;
    }

    /**
     * Creates a proxy implementing exactly the supplied Java interface.
     *
     * <p>The public result is typed as {@code S}, while the internal handler
     * remains erased. Calls to the three proxied {@code Object} methods are
     * handled locally, rather than forwarded to the hidden target. This is a
     * comparison convention, not a security sandbox.
     *
     * @param <S> exposed service interface
     * @param surface runtime interface token
     * @param target compatible receiver
     * @param around advice to invoke for service methods
     * @return generated proxy implementing the interface
     */
    public static <S> S proxy(Class<S> surface, S target, Around around) {
        Object proxy = Proxy.newProxyInstance(
                surface.getClassLoader(),
                new Class<?>[]{surface},
                (self, method, args) -> {
                    if (method.getDeclaringClass() == Object.class) {
                        return root(self, method, args);
                    }

                    Object[] arguments = args == null ? new Object[0] : args;
                    return around.invoke(
                            method,
                            arguments,
                            () -> call(method, target, args)
                    );
                }
        );

        return surface.cast(proxy);
    }

    /**
     * Creates logging advice that preserves the target's result.
     *
     * <p>A finally block records exit even when a nested interceptor or target
     * throws. Stacking these handlers demonstrates the expected outer-to-inner
     * entry order and inner-to-outer unwind order.
     *
     * @param log destination for entry and exit messages
     * @return reusable around advice
     */
    public static Around audit(Consumer<String> log) {
        return (method, args, next) -> {
            log.accept("enter:" + method.getName());

            try {
                return next.proceed();
            } finally {
                log.accept("exit:" + method.getName());
            }
        };
    }

    /**
     * Creates a result-transforming proxy backed by two independent services.
     *
     * <p>All exposed methods are bound to source methods once at construction,
     * using exact Java signatures. This avoids repeatedly scanning methods on
     * every call and gives the reflective baseline a reasonable implementation.
     * Each invocation runs the corresponding method once on each receiver and
     * constructs a pair of the erased results.
     *
     * <p>With validation disabled, the generated proxy checks the erased
     * {@code Pair} return class, not its generic component arguments. With
     * validation enabled, this fixture explicitly checks the pair against the
     * source method's result contract before returning it.
     *
     * @param first primary receiver
     * @param second secondary receiver
     * @param validate whether to enable explicit branch validation
     * @return proxy exposing the manually declared replicated interface
     * @throws IllegalArgumentException if an exposed method has no source match
     */
    public static ReplicatedService replicate(
            BuildService first,
            BuildService second,
            boolean validate
    ) {
        Map<Method, Method> bindings = new HashMap<>();

        for (Method exposed : ReplicatedService.class.getMethods()) {
            try {
                Method source = BuildService.class.getMethod(
                        exposed.getName(),
                        exposed.getParameterTypes()
                );
                bindings.put(exposed, source);
            } catch (NoSuchMethodException exception) {
                throw new IllegalArgumentException(exception);
            }
        }

        Object proxy = Proxy.newProxyInstance(
                ReplicatedService.class.getClassLoader(),
                new Class<?>[]{ReplicatedService.class},
                (self, exposed, args) -> {
                    if (exposed.getDeclaringClass() == Object.class) {
                        return root(self, exposed, args);
                    }

                    Method source = bindings.get(exposed);
                    Object primary = call(source, first, args);
                    Object secondary = call(source, second, args);
                    Pair<Object> pair = new Pair<>(primary, secondary);

                    if (validate) {
                        validatePair(source, args, pair);
                    }

                    return pair;
                }
        );

        return ReplicatedService.class.cast(proxy);
    }

    /**
     * Validates both replica results against the selected source signature.
     *
     * <p>For ordinary build overloads the concrete return class is sufficient.
     * The generic load method is different: reflection reports its erased bound
     * ({@code Artifact}), not the caller's actual type argument. The synthetic
     * key carries the value itself, so this particular workload can recover a
     * concrete runtime witness from it. This is not a general validator for
     * arbitrary Java generics and may be stricter than a wider static type
     * argument would require.
     *
     * @param source selected source method
     * @param args invocation arguments
     * @param pair candidate replicated result
     * @throws ClassCastException if either component violates the recovered type
     */
    public static void validatePair(Method source, Object[] args, Pair<?> pair) {
        Class<?> result = source.getReturnType();

        if (source.getName().equals("load") && args[0] instanceof Key<?> key) {
            result = key.value().getClass();
        }

        if (!result.isInstance(pair.first()) || !result.isInstance(pair.second())) {
            throw new ClassCastException(
                    "pair does not satisfy " + source + " / " + result.getName()
            );
        }
    }

    /**
     * Invokes a Java method and unwraps reflection's target-exception wrapper.
     *
     * <p>Preserving the original exception keeps reflective and ordinary typed
     * forwarding behavior comparable.
     *
     * @param method method to invoke
     * @param target receiver
     * @param args invocation arguments
     * @return erased target result
     * @throws Throwable if reflection fails or the target throws
     */
    public static Object call(Method method, Object target, Object[] args)
            throws Throwable {
        try {
            return method.invoke(target, args);
        } catch (InvocationTargetException exception) {
            throw exception.getCause();
        }
    }

    /**
     * Gives each generated proxy local identity and a descriptive string.
     */
    private static Object root(Object self, Method method, Object[] args) {
        return switch (method.getName()) {
            case "equals" -> self == args[0];
            case "hashCode" -> System.identityHashCode(self);
            case "toString" -> "Mediated" + Arrays.toString(self.getClass().getInterfaces());
            default -> throw new AssertionError(method);
        };
    }
}
