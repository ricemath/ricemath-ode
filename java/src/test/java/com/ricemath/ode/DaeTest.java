package com.ricemath.ode;

import java.nio.file.Files;
import java.nio.file.Path;

/** Checks of the dae functions against tests/data/dae_reference.tab, read in place. */
public final class DaeTest {
    private DaeTest() {}
    private static final Ode.Residual RES = (t, y, yp, r) -> {
        r[0] = yp[0] + 0.04 * y[0] - 1e4 * y[1] * y[2];
        r[1] = yp[1] - 0.04 * y[0] + 1e4 * y[1] * y[2] + 3e7 * y[1] * y[1];
        r[2] = y[0] + y[1] + y[2] - 1.0;
    };
    private static final Ode.DaeJacobian JAC = (t, y, yp, c, m) -> {
        double[] v = {0.04 + c, -1e4 * y[2], -1e4 * y[1], -0.04, 1e4 * y[2] + 6e7 * y[1] + c, 1e4 * y[1], 1, 1, 1};
        System.arraycopy(v, 0, m, 0, 9);
    };

    private static void close(double got, double want, double rel, double abs, String what) {
        BindingTest.check(Math.abs(got - want) <= rel * Math.abs(want) + abs, what + ": " + got + " vs " + want);
    }

    /** Runs the checks from the repository root.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        var opt = new Ode.Options(1e-8, 1e-12, 0, Double.POSITIVE_INFINITY, 100000);
        var work = new double[(int) Ode.daeWorkLen(3)];
        var fdWork = new double[(int) Ode.daeFdWorkLen(3)];
        var piv = new long[3];
        int rows = 0;
        for (var line : Files.readAllLines(Path.of("tests/data/dae_reference.tab"))) {
            var f = line.split("\t");
            if (line.startsWith("#") || f.length < 6 || !f[2].equals("robertson")) continue;
            rows++;
            double t = Double.parseDouble(f[3]), want = Double.parseDouble(f[5]);
            int i = Integer.parseInt(f[4]);
            double[] y = {1, 0, 0}, z = {1, 0, 0};
            Ode.dae(RES, JAC, 0, t, y, new double[]{-0.04, 0.04, 0}, 3, opt, work, piv);
            close(y[i], want, 1e-5, 1e-9, "dae");
            Ode.daeFd(RES, 0, t, z, new double[]{-0.04, 0.04, 0}, 3, opt, fdWork, piv);
            close(z[i], want, 1e-5, 1e-9, "daeFd");
        }
        BindingTest.check(rows > 0, "no reference rows");
        boolean[] flags = {true, true, false};
        double[] y1 = {1, 0, 0}, yp1 = {-0.04, 0.04, 0};
        Ode.daeDifferential(RES, JAC, flags, 0, 0.4, y1, yp1, 3, opt, work, piv);
        // A diagonal problem has the band layout of kl = ku = 0: one value per variable.
        double[] y2 = {1, 2};
        Ode.daeBand((t, y, yp, r) -> { r[0] = yp[0] + y[0]; r[1] = yp[1] + y[1]; },
            (t, y, yp, c, m) -> { m[0] = 1 + c; m[1] = 1 + c; }, 0, 0, 0, 1, y2, new double[]{-1, -2}, 2, opt,
            new double[(int) Ode.daeBandWorkLen(2, 0, 0)], new long[2]);
        close(y2[0], Math.exp(-1), 0, 1e-6, "daeBand");
        close(y2[1], 2 * Math.exp(-1), 0, 1e-6, "daeBand");
        double[] ys = {1, 0, 0}, yps = {0, 0, 0};
        Ode.daeConsistentStart(RES, JAC, flags, 0, ys, yps, 3, opt, new double[(int) Ode.daeConsistentStartWorkLen(3)], piv);
        close(yps[0], -0.04, 1e-6, 1e-9, "daeConsistentStart");
        yps = new double[]{0, 0, 0};
        Ode.daeConsistentStartFd(RES, flags, 0, ys, yps, 3, opt, new double[(int) Ode.daeConsistentStartFdWorkLen(3)], piv);
        close(yps[0], -0.04, 1e-6, 1e-9, "daeConsistentStartFd");

        try {
            Ode.dae(RES, JAC, 0, 1, new double[]{1, 0, 0}, new double[]{-0.04, 0.04, 0}, 3, new Ode.Options(-1, 1e-12, 0, Double.POSITIVE_INFINITY, 1000), work, piv);
            BindingTest.check(false, "negative rtol must be rejected");
        } catch (OdeException e) {
            BindingTest.check(e.getMessage() != null, "error message");
        }
        try {
            Ode.dae((t, y, yp, r) -> { throw new IllegalStateException("res"); }, JAC, 0, 1, new double[]{1, 0, 0}, new double[]{-0.04, 0.04, 0}, 3, opt, work, piv);
            BindingTest.check(false, "residual exception must be thrown again");
        } catch (IllegalStateException e) {
            BindingTest.check("res".equals(e.getMessage()), "residual exception does not cross the C call");
        }
        float[] f = {1f, 0f};
        Ode.dae((float t, float[] y, float[] yp, float[] r) -> { r[0] = yp[0] + y[0]; r[1] = y[1]; },
            (float t, float[] y, float[] yp, float c, float[] m) -> { m[0] = 1f + c; m[1] = 0f; m[2] = 0f; m[3] = 1f; },
            0f, 1f, f, new float[]{-1f, 0f}, 2, new Ode.OptionsFloat(1e-5f, 1e-8f, 0f, Float.POSITIVE_INFINITY, 10000),
            new float[(int) Ode.daeWorkLenFloat(2)], new long[2]);
        close(f[0], Math.exp(-1), 0, 1e-3, "dae float");
        System.out.println("DaeTest ok");
    }
}
