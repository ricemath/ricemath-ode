package com.ricemath.ode;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;

/** Executable checks for header coverage and the Java binding. */
public final class BindingTest {
    private BindingTest() {}
    private static final java.util.Set<String> DISTINCT_NAMES = java.util.Set.of("defaultOptions", "bandLen", "rosenbrock23WorkLen", "rosenbrock23FdWorkLen");
    /** Runs the checks from the repository root.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        var header = Files.readString(Path.of("capi/include/ricemath_ode.h"));
        var page = Files.readString(Path.of("java/README.md"));
        var methods = Arrays.stream(Ode.class.getDeclaredMethods()).map(m -> m.getName()).toList();
        var matches = Pattern.compile("(?:int32_t|char \\*)\\s*(rm_ode_\\w+)\\(").matcher(header);
        int count = 0;
        while (matches.find()) {
            var symbol = matches.group(1);
            var base = symbol.substring(7).replace("_f32", "");
            var name = Pattern.compile("_([a-z])").matcher(base)
                .replaceAll(m -> m.group(1).toUpperCase(java.util.Locale.ROOT));
            String actualName = symbol.endsWith("_f32") && DISTINCT_NAMES.contains(name) ? name + "Float" : name;
            check(methods.contains(actualName) || page.contains("`" + symbol + "`:"), symbol);
            check(page.contains("`" + symbol + "`"), "page missing " + symbol);
            if (symbol.endsWith("_f32") && !actualName.endsWith("Float") && !page.contains("`" + symbol + "`:")) {
                check(Arrays.stream(Ode.class.getDeclaredMethods()).filter(m -> m.getName().equals(actualName))
                    .anyMatch(m -> Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class || t == float[].class || t.getSimpleName().endsWith("Float"))), "missing float overload " + symbol);
            }
            count++;
        }
        check(count > 60, "header parsed");
        System.out.println("Java header coverage: " + count);
    }
    static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
}
