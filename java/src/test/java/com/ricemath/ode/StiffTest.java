package com.ricemath.ode;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Checks of the Radau IIA and BDF functions against tests/data/radau5.tsv and bdf_reference.tab, read in place. */
public final class StiffTest {
    private StiffTest() {}
    private static final double INF = Double.POSITIVE_INFINITY;
    private static final Ode.Rhs STIFF = (t, y, d) -> { d[0] = -1000 * y[0] + y[1]; d[1] = y[0] - 2 * y[1]; };
    private static final Ode.Jacobian STIFF_J = (t, y, j) -> { j[0] = -1000; j[1] = 1; j[2] = 1; j[3] = -2; };
    private static final Ode.Rhs ROB = (t, y, d) -> {
        double r1 = 0.04 * y[0], r2 = 1e4 * y[1] * y[2], r3 = 3e7 * y[1] * y[1];
        d[0] = -r1 + r2; d[1] = r1 - r2 - r3; d[2] = r3;
    };
    private static final Ode.Jacobian ROB_J = (t, y, j) -> {
        double[] v = {-0.04, 1e4 * y[2], 1e4 * y[1], 0.04, -1e4 * y[2] - 6e7 * y[1], -1e4 * y[1], 0, 6e7 * y[1], 0};
        System.arraycopy(v, 0, j, 0, 9);
    };
    private static final Ode.Rhs LIN = (t, y, d) -> { d[0] = -y[0] + y[1]; d[1] = 0.5 * y[0] - 2 * y[1]; };
    private static final Ode.Jacobian LIN_J = (t, y, j) -> { j[0] = -1; j[1] = 1; j[2] = 0.5; j[3] = -2; };

    /** Rows {t, index, value} of one problem of a reference file. */
    private static List<double[]> rows(String file, String problem) throws Exception {
        var out = new ArrayList<double[]>();
        for (var line : Files.readAllLines(Path.of("tests/data/" + file))) {
            if (line.startsWith("#")) continue;
            var f = line.split("\t");
            if (f.length >= 6 && f[2].equals(problem)) out.add(new double[]{Double.parseDouble(f[3]), Double.parseDouble(f[4]), Double.parseDouble(f[5])});
        }
        BindingTest.check(!out.isEmpty(), "no rows for " + problem);
        return out;
    }
    private static void close(double got, double want, double rel, double abs, String what) {
        BindingTest.check(Math.abs(got - want) <= rel * Math.abs(want) + abs, what + ": " + got + " vs " + want);
    }
    private static Ode.Options options(double rtol, double atol) { return new Ode.Options(rtol, atol, 0, INF, 100000); }
    private static double[] radauWork(int n) { return new double[(int) Ode.radau5FdWorkLen(n)]; }
    private static double[] bdfWork(int n) { return new double[(int) Ode.bdfFdWorkLen(n)]; }

    /** Runs the checks from the repository root.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        BindingTest.check(Ode.radau5WorkLen(2) == 56 && Ode.bdfWorkLen(1) == 25, "work lengths");
        BindingTest.check(Ode.radau5FdWorkLen(2) > Ode.radau5WorkLen(2) && Ode.bdfFdWorkLen(1) > Ode.bdfWorkLen(1), "fd work lengths");
        BindingTest.check(Ode.bdfBandWorkLen(3, 1, 1) > 0 && Ode.radau5WorkLenFloat(2) == 56, "band and float work lengths");
        for (var r : rows("radau5.tsv", "stiff_linear")) {
            double[] y = {1, 1}, z = {1, 1};
            Ode.radau5(STIFF, STIFF_J, 0, r[0], y, 2, options(1e-10, 1e-13), radauWork(2), new long[6]);
            close(y[(int) r[1]], r[2], 1e-7, 1e-9, "radau5");
            Ode.radau5Fd(STIFF, 0, r[0], z, 2, options(1e-10, 1e-13), radauWork(2), new long[6]);
            close(z[(int) r[1]], r[2], 1e-6, 1e-8, "radau5Fd");
        }
        for (var r : rows("radau5.tsv", "robertson")) {
            double[] y = {1, 0, 0};
            Ode.radau5(ROB, ROB_J, 0, r[0], y, 3, options(1e-10, 1e-14), radauWork(3), new long[9]);
            close(y[(int) r[1]], r[2], 1e-6, 1e-12, "robertson");
        }
        Ode.Rhs g = (t, y, d) -> { d[0] = -y[0] + y[1]; d[1] = y[0] + 2 * y[1]; };
        Ode.Jacobian gj = (t, y, j) -> { j[0] = -1; j[1] = 1; j[2] = 1; j[3] = 2; };
        for (var r : rows("radau5.tsv", "index1")) {
            double[] y = {1, -0.5}, z = {1, -0.5}, mass = {1, 0, 0, 0};
            Ode.radau5Mass(g, gj, mass, 0, r[0], y, 2, options(1e-10, 1e-12), radauWork(2), new long[6]);
            close(y[(int) r[1]], r[2], 1e-7, 1e-9, "radau5Mass");
            Ode.radau5MassFd(g, mass, 0, r[0], z, 2, options(1e-10, 1e-12), radauWork(2), new long[6]);
            close(z[(int) r[1]], r[2], 1e-6, 1e-8, "radau5MassFd");
        }
        for (var r : rows("bdf_reference.tab", "robertson")) {
            double[] y = {1, 0, 0};
            Ode.bdf(ROB, ROB_J, 0, r[0], y, 3, options(1e-8, 1e-12), bdfWork(3), new long[3]);
            close(y[(int) r[1]], r[2], 1e-5, 1e-10, "bdf");
        }
        for (var r : rows("bdf_reference.tab", "robertson_x")) {
            double[] y = {1, 0, 0};
            Ode.bdfFd(ROB, 0, r[0], y, 3, options(1e-8, 1e-12), bdfWork(3), new long[3]);
            close(y[(int) r[1]], r[2], 1e-3, 1e-8, "bdfFd");
        }
        double[] dense = {1, 1}, band = {1, 1};
        Ode.bdf(LIN, LIN_J, 0, 1, dense, 2, options(1e-9, 1e-12), bdfWork(2), new long[2]);
        Ode.bdfBand(LIN, LIN_J, 1, 1, 0, 1, band, 2, options(1e-9, 1e-12), new double[(int) Ode.bdfBandWorkLen(2, 1, 1)], new long[2]);
        close(band[0], dense[0], 1e-6, 1e-9, "band 0");
        close(band[1], dense[1], 1e-6, 1e-9, "band 1");
        double[] out = new double[1];
        Ode.radau5Interp(0, new double[]{2}, new double[]{.1, .2, .3}, out);
        BindingTest.check(out[0] == 2, "radau5Interp start");
        Ode.bdfInterp(0, 1, new double[]{5, 4}, out);
        BindingTest.check(out[0] == 5, "bdfInterp start");
        double[] yf = {1};
        Ode.bdfFixed(1, 9, (t, y, d) -> d[0] = -y[0], (t, y, j) -> j[0] = -1, 0, 0.1, new double[]{1, Math.exp(-0.1)}, yf, 1, new double[25], new long[1]);
        BindingTest.check(Math.abs(yf[0] - Math.exp(-1)) < 3e-2, "bdfFixed");
        float[] ff = {1};
        Ode.bdf((t, y, d) -> d[0] = -y[0], (t, y, j) -> j[0] = -1, 0f, 1f, ff, 1, Ode.defaultOptionsFloat(), new float[(int) Ode.bdfFdWorkLenFloat(1)], new long[1]);
        BindingTest.check(Math.abs(ff[0] - Math.exp(-1)) < 1e-2, "float bdf");
        // One invalid input for each kind, and a failing callback.
        for (Runnable bad : new Runnable[]{
            () -> Ode.radau5(STIFF, STIFF_J, 0, 1, new double[]{1, 1}, 2, options(-1, 1e-9), radauWork(2), new long[6]),
            () -> Ode.bdf(STIFF, STIFF_J, 0, 1, new double[]{1, 1}, 2, options(-1, 1e-9), bdfWork(2), new long[2]),
            () -> Ode.bdfFixed(0, 1, STIFF, STIFF_J, 0, 0.1, new double[]{1, 1}, new double[]{1, 1}, 2, new double[100], new long[2])}) {
            try {
                bad.run();
                throw new AssertionError("no error");
            } catch (OdeException e) {
                BindingTest.check(e.kind() == OdeException.Kind.INVALID_INPUT, "kind " + e.kind());
            }
        }
        try {
            Ode.bdf(STIFF, (t, y, j) -> { throw new IllegalStateException("boom"); }, 0, 1, new double[]{1, 1}, 2, options(1e-6, 1e-9), bdfWork(2), new long[2]);
            throw new AssertionError("no error");
        } catch (IllegalStateException e) {
            BindingTest.check(e.getMessage().equals("boom"), "callback error");
        }
        System.out.println("Java stiff functions: reference rows and invalid input pass");
    }
}
