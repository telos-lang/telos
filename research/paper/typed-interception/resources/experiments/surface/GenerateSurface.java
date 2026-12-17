package aegis.experiment;

import aegis.Domain.BuildService;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Comparator;
import java.util.stream.Collectors;
import java.util.stream.IntStream;

/**
 * Build-time source generator for the Aegis mapped interface and decorator.
 *
 * <p>Reflection is used at generation time only; the output invokes ordinary
 * statically checked methods. The generator handles the reference-result,
 * non-varargs, non-throwing instance methods in BuildService, including method
 * type parameters and their bounds. Unsupported signatures are rejected
 * instead of being silently approximated.
 */
public final class GenerateSurface {

    private GenerateSurface() {}

    public static void main(String[] args) throws Exception {
        Path output = Path.of(args[0]);
        Files.createDirectories(output);

        Method[] methods = BuildService.class.getMethods();
        Arrays.sort(methods, Comparator.comparing(Method::toGenericString));

        StringBuilder surface = new StringBuilder("""
                package aegis.generated;

                /** Generated mapped service; do not edit by hand. */
                public interface MappedService {
                """);
        StringBuilder decorator = new StringBuilder("""
                package aegis.generated;

                import aegis.Domain.BuildService;
                import aegis.Typed;

                /** Generated statically checked forwarding implementation. */
                public record MappedDecorator(BuildService first, BuildService second)
                        implements MappedService {
                """);

        for (Method method : methods) {
            requireSupported(method);
            String signature = signature(method);
            String arguments = IntStream.range(0, method.getParameterCount())
                    .mapToObj(i -> "arg" + i).collect(Collectors.joining(", "));

            surface.append("    ").append(signature).append(";\n\n");
            decorator.append("    @Override\n    public ").append(signature).append(" {\n")
                    .append("        return Typed.twice(\n")
                    .append("                () -> first.").append(method.getName())
                    .append("(").append(arguments).append("),\n")
                    .append("                () -> second.").append(method.getName())
                    .append("(").append(arguments).append(")\n")
                    .append("        );\n    }\n\n");
        }

        Files.writeString(output.resolve("MappedService.java"), surface.append("}\n"));
        Files.writeString(output.resolve("MappedDecorator.java"), decorator.append("}\n"));
        System.out.println("Generated " + methods.length + " mapped signatures and forwarding methods");
    }

    private static void requireSupported(Method method) {
        if (Modifier.isStatic(method.getModifiers()) || method.isDefault()
                || method.isVarArgs() || method.getReturnType().isPrimitive()
                || method.getExceptionTypes().length != 0) {
            throw new IllegalArgumentException("unsupported signature: " + method);
        }
    }

    private static String sourceName(Type type) {
        return type.getTypeName().replace('$', '.');
    }

    private static String typeParameter(TypeVariable<Method> variable) {
        String bounds = Arrays.stream(variable.getBounds())
                .filter(bound -> bound != Object.class)
                .map(GenerateSurface::sourceName).collect(Collectors.joining(" & "));
        return variable.getName() + (bounds.isEmpty() ? "" : " extends " + bounds);
    }

    private static String signature(Method method) {
        String generics = Arrays.stream(method.getTypeParameters())
                .map(GenerateSurface::typeParameter).collect(Collectors.joining(", "));
        Type[] types = method.getGenericParameterTypes();
        String parameters = IntStream.range(0, types.length)
                .mapToObj(i -> sourceName(types[i]) + " arg" + i)
                .collect(Collectors.joining(", "));
        return (generics.isEmpty() ? "" : "<" + generics + "> ")
                + "aegis.Domain.Pair<" + sourceName(method.getGenericReturnType()) + "> "
                + method.getName() + "(" + parameters + ")";
    }
}
