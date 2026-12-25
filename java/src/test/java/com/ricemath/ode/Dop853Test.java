package com.ricemath.ode;

import java.nio.file.Files;
import java.nio.file.Path;

/** Checks of the DOP853 functions against tests/data/dop853.tsv, read in place. */
public final class Dop853Test {
    private Dop853Test() {}
    private static final Ode.Rhs DECAY = (t, y, d) -> d[0] = -y[0];
    private static final Ode.Rhs OSCILLATOR = (t, y, d) -> { d[0] = y[1]; d[1] = -y[0]; };
    private static final Ode.Options TIGHT = new Ode.Options(1e-13, 1e-14, 0, Double.POSITIVE_INFINITY, 100000);

    /** Runs the checks from the repository root.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (var line : Files.readAllLines(Path.of("tests/data/dop853.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            var f = line.split("\t");
            double t = Double.parseDouble(f[3]), want = Double.parseDouble(f[5]);
            int index = Integer.parseInt(f[4]);
            boolean decay = f[2].equals("decay");
            double[] y = decay ? new double[]{1} : new double[]{1, 0};
            Ode.dop853Solve(decay ? DECAY : OSCILLATOR, 0., t, y, y.length, TIGHT, new double[(int) Ode.dop853WorkLen(y.length)]);
            BindingTest.check(Math.abs(y[index] - want) < 1e-11, "solve row " + line);
            rows++;
        }
        BindingTest.check(rows == 18, "rows " + rows);
        // Step, dense output and error norm.
        double[] y = {1, 0}, k = new double[26], yNew = new double[2], e5 = new double[2], e3 = new double[2], rc = new double[14];
        k[1] = -1;
        Ode.dop853Step(OSCILLATOR, 0., .3, y, 2, k, yNew, e5, e3);
        double[] k16 = new double[32];
        System.arraycopy(k, 0, k16, 0, 26);
        Ode.dop853DensePrepare(OSCILLATOR, 0., .3, y, 2, yNew, k16, rc);
        double[] a = new double[2], b = new double[2];
        Ode.dop853DenseEval(0., .3, y, 2, rc, 0., a);
        Ode.dop853DenseEval(0., .3, y, 2, rc, .3, b);
        BindingTest.check(a[0] == 1 && a[1] == 0, "dense start");
        BindingTest.check(Math.abs(b[0] - yNew[0]) < 1e-14 && Math.abs(b[1] - yNew[1]) < 1e-14, "dense end");
        double q5 = Math.pow(3e-9 / 2e-6, 2), q3 = Math.pow(4e-9 / 2e-6, 2);
        double norm = Ode.dop853ErrorNorm(new double[]{3e-9}, new double[]{4e-9}, new double[]{1}, new double[]{.5}, 1, 1e-6, 1e-6);
        BindingTest.check(Math.abs(norm - q5 / Math.sqrt(q5 + .01 * q3)) < 1e-13, "error norm");
        BindingTest.check(Ode.dop853WorkLen(2) == 52, "work length");
        // Dense table and event.
        double[] tOut = {.5, 1, 2}, yOut = new double[6], y2 = {1, 0};
        Ode.dop853SolveDense(OSCILLATOR, 0., y2, 2, tOut, yOut, TIGHT, new double[52]);
        for (int i = 0; i < 3; i++) BindingTest.check(Math.abs(yOut[2 * i] - Math.cos(tOut[i])) < 1e-10, "dense row " + i);
        double[] y3 = {1, 0};
        var event = Ode.dop853SolveEvent(OSCILLATOR, (t, s) -> s[0], 0., 3., y3, 2, TIGHT, new double[78]);
        BindingTest.check(event.found() != 0 && Math.abs(event.t() - Math.PI / 2) < 1e-9, "event");
        // Single precision.
        float[] yf = {1};
        Ode.dop853Solve((t, s, d) -> d[0] = -s[0], 0f, 1f, yf, 1, Ode.defaultOptionsFloat(), new float[26]);
        BindingTest.check(Math.abs(yf[0] - Math.exp(-1)) < 1e-3, "float solve");
        // One invalid input and a failing callback.
        try {
            Ode.dop853Solve(DECAY, 0., 1., new double[]{1}, 1, new Ode.Options(-1, 1e-6, 0, Double.POSITIVE_INFINITY, 100000), new double[26]);
            throw new AssertionError("invalid options accepted");
        } catch (OdeException e) {
            BindingTest.check(e.detail().field().equals("rtol"), "field " + e.detail().field());
        }
        var failure = new IllegalStateException("sentinel");
        try {
            Ode.dop853Solve((t, s, d) -> { throw failure; }, 0., 1., new double[]{1}, 1, TIGHT, new double[26]);
            throw new AssertionError("callback exception lost");
        } catch (IllegalStateException e) {
            BindingTest.check(e == failure, "callback identity");
        }
        System.out.println("Dop853Test ok");
    }
}
