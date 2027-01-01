package com.ricemath.ode;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;

/** Executable checks for header coverage and the Java binding. */
public final class BindingTest {
    private BindingTest() {}
    private static final java.util.Set<String> DISTINCT_NAMES = java.util.Set.of("defaultOptions", "bandLen", "rosenbrock23WorkLen", "rosenbrock23FdWorkLen", "radau5WorkLen", "radau5FdWorkLen", "bdfWorkLen", "bdfFdWorkLen", "bdfBandWorkLen", "daeWorkLen", "daeFdWorkLen", "daeBandWorkLen", "daeConsistentStartWorkLen", "daeConsistentStartFdWorkLen");
    /** Functions that Java does not offer, each with its reason. */
    private static final java.util.Map<String, String> NOT_OFFERED = java.util.Map.of(
        "rm_ode_radau5_tableau", "constants of the method", "rm_ode_radau5_observe", "per-step callback with native arrays",
        "rm_ode_bdf_observe", "per-step callback with native arrays",
        "rm_ode_dae_observe", "per-step callback with native arrays");
    /** Runs the checks from the repository root.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        var header = Files.readString(Path.of("capi/include/ricemath_ode.h"));
        var page = Files.readString(Path.of("java/README.md"));
        var coverage = Files.readString(Path.of("docs/language-coverage.md"));
        for (var entry : NOT_OFFERED.entrySet()) {
            var function = entry.getKey().substring(7);
            check(coverage.contains("| java | " + function + " | " + entry.getValue() + " |"),
                "shared coverage reason missing for " + function);
        }
        var methods = Arrays.stream(Ode.class.getDeclaredMethods()).map(m -> m.getName()).toList();
        var matches = Pattern.compile("(?:int32_t|char \\*)\\s*(rm_ode_\\w+)\\(").matcher(header);
        int count = 0;
        while (matches.find()) {
            var symbol = matches.group(1);
            var base = symbol.substring(7).replace("_f32", "");
            var name = Pattern.compile("_([a-z])").matcher(base)
                .replaceAll(m -> m.group(1).toUpperCase(java.util.Locale.ROOT));
            String actualName = symbol.endsWith("_f32") && DISTINCT_NAMES.contains(name) ? name + "Float" : name;
            boolean excused = NOT_OFFERED.containsKey(symbol.replace("_f32", ""));
            check(methods.contains(actualName) || excused, "no Java function for " + symbol);
            if (excused) { check(page.contains("`" + symbol + "`:"), "exception not on the page " + symbol); count++; continue; }
            check(page.contains("`" + symbol + "`"), "page missing " + symbol);
            if (symbol.endsWith("_f32") && !actualName.endsWith("Float")) {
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
