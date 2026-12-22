package com.ricemath.ode;

import java.lang.reflect.Array;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;

/** Replays the independent native stream for all fixture-backed functions. */
public final class ReplayTest {
    private ReplayTest() {}
    private static final String[] NAMES = {
        "errorNorm", "initialStep", "hermite", "step", "workLen", "solve", "solveWith",
        "solveDense", "solveIntegral", "solveEvent", "solveEventDir", "solveFixed",
        "richardsonWorkLen", "solveFixedRichardson", "luFactor", "luSolve", "bandLen",
        "bandLuFactor", "bandLuSolve", "luDet", "luSolveTranspose", "bandLuDet",
        "matrixNorm1", "luRcond1", "rosenbrock23WorkLen", "fdJacobian", "rosenbrock23Step",
        "rosenbrock23", "rosenbrock23FdWorkLen", "rosenbrock23Fd"
    };
    private static final Map<Long, double[]> TRIG = new HashMap<>();
    static double[] trig(double t) {
        var v = TRIG.get(Double.doubleToRawLongBits(t));
        if (v == null) throw new AssertionError("Missing native trig value: " + t);
        return v;
    }
    private static double[] decode(String s) {
        if (s.equals("-")) return new double[0];
        return Arrays.stream(s.split(",")).mapToDouble(x -> Double.longBitsToDouble(Long.parseUnsignedLong(x,16))).toArray();
    }
    private static final class Call {
        final boolean single;
        final String name;
        final double[] data;
        final Map<String, Object> v = new HashMap<>();
        int pos;
        Call(String[] row) { single = row[1].equals("f32"); name = NAMES[Integer.parseInt(row[2])]; data = decode(row[4]); }
        double take() { return data[pos++]; }
        int count() { return (int)take(); }
        Object vector(int n) {
            var a = zero(n);
            for (int i=0;i<n;i++) Array.set(a,i,number(take()));
            return a;
        }
        Object number(double n) {
            if (single) return Float.valueOf((float)n);
            return Double.valueOf(n);
        }
        Object zero(int n) { return single ? new float[n] : new double[n]; }
        long[] indices(int n) { var a = new long[n]; for(int i=0;i<n;i++) a[i]=(long)take(); return a; }
        void put(String key, Object value) { v.put(key,value); }
        void options() {
            double r=take(),a=take(),f=take(),m=take();int steps=count();
            put("options",single ? new Ode.OptionsFloat((float)r,(float)a,(float)f,(float)m,steps) : new Ode.Options(r,a,f,m,steps));
        }
        void rhs(int p) { put("f",single ? Problems.rhsFloat(p) : Problems.rhs(p)); }
        void jac(int p) { put("jac",single ? Problems.jacFloat(p) : Problems.jac(p)); }
        void event(int p) {
            if (single) put("g",(Ode.EventFnFloat)(t,y)->p==0 ? y[0]-.5f : y[p==4?1:0]);
            else put("g",(Ode.EventFn)(t,y)->p==0 ? y[0]-.5 : y[p==4?1:0]);
        }
        Object invoke() throws Exception {
            String wanted=name;
            if(single && Set.of("bandLen","rosenbrock23WorkLen","rosenbrock23FdWorkLen").contains(name)) wanted += "Float";
            for(Method m:Ode.class.getDeclaredMethods()) {
                if (!m.getName().equals(wanted)) continue;
                boolean floatMethod=Arrays.stream(m.getParameterTypes()).anyMatch(t->t==float.class||t==float[].class||t.getSimpleName().endsWith("Float"));
                boolean hasPrecision=Arrays.stream(m.getParameterTypes()).anyMatch(t->t==double.class||t==double[].class||t.getSimpleName().equals("Options")||t.getSimpleName().equals("Accepted")||t.getSimpleName().equals("Rhs"));
                if ((floatMethod||hasPrecision) && floatMethod!=single) continue;
                var params=m.getParameters();Object[] args=new Object[params.length];
                for(int i=0;i<args.length;i++) {
                    Object x=v.get(params[i].getName());
                    if(x==null) throw new AssertionError(name+" missing "+params[i].getName());
                    Class<?> t=params[i].getType();
                    if(x instanceof Number num) {
                        if(t==long.class) x=num.longValue(); else if(t==int.class) x=num.intValue();
                        else if(t==float.class) x=num.floatValue(); else if(t==double.class) x=num.doubleValue();
                    }
                    args[i]=x;
                }
                try { return m.invoke(null,args); }
                catch(InvocationTargetException e) {
                    if(e.getCause() instanceof RuntimeException r) throw r;
                    if(e.getCause() instanceof Error r) throw r;
                    throw e;
                }
            }
            throw new AssertionError("No overload: "+name+" single="+single);
        }
        List<Double> run() throws Exception {
            var out=new ArrayList<Double>();
            if(Set.of("workLen","richardsonWorkLen","bandLen","rosenbrock23WorkLen","rosenbrock23FdWorkLen").contains(name)) {
                if(name.equals("workLen")||name.equals("richardsonWorkLen"))put("stages",count());
                put("n",count());if(name.equals("bandLen")){put("kl",count());put("ku",count());}
                append(out,invoke());return out;
            }
            if(name.startsWith("lu")||name.startsWith("bandLu")||name.equals("matrixNorm1")) {
                int n=count();put("n",n);boolean band=name.startsWith("band");int kl=band?count():0,ku=band?count():0;
                put("kl",kl);put("ku",ku);if(name.equals("luRcond1"))put("anorm",take());
                String key=band?"ab":"a";put(key,vector(band?n*(2*kl+ku+1):n*n));
                boolean factor=name.contains("Factor"),solve=name.contains("Solve");
                if(!name.equals("matrixNorm1"))put("pivots",factor?new long[n]:indices(n));
                if(solve)put("b",vector(n));put("work",zero(2*n));Object result=invoke();
                if(factor){append(out,v.get(key));append(out,v.get("pivots"));}else append(out,solve?v.get("b"):result);
                return out;
            }
            if(name.equals("errorNorm")) {
                put("atol",take());put("rtol",take());int n=count();put("n",n);
                put("err",vector(n));put("y0",vector(n));put("y1",vector(n));append(out,invoke());return out;
            }
            if(name.equals("hermite")) {
                double t=take(),t0=take(),t1=take();int n=count();Object y0=vector(n),y1=vector(n),f0=vector(n),f1=vector(n);
                put("step",single?new Ode.AcceptedFloat((float)t0,(float)t1,(float[])y0,(float[])y1,(float[])f0,(float[])f1,n):new Ode.Accepted(t0,t1,(double[])y0,(double[])y1,(double[])f0,(double[])f1,n));
                put("t",t);put("out",zero(n));invoke();append(out,v.get("out"));return out;
            }
            if(name.equals("step")) {
                put("method",count());rhs(count());put("t",take());put("h",take());int n=count();put("n",n);put("y",vector(n));put("k",vector(data.length-pos));put("yNew",zero(n));put("err",zero(n));
                invoke();append(out,v.get("yNew"));append(out,v.get("err"));return out;
            }
            boolean initial=name.equals("initialStep"),observer=name.equals("solveWith"),event=name.startsWith("solveEvent"),analytic=name.equals("rosenbrock23")||name.equals("rosenbrock23Step");
            if(name.startsWith("solve"))put("method",count());
            rhs(count());if(observer){count();put("observe",single?(Ode.ObserverFloat)s->false:(Ode.Observer)s->false);}
            if(analytic)jac(count());if(event)event(count());
            if(name.equals("fdJacobian"))put("t",take());
            else if(name.equals("rosenbrock23Step")){put("t",take());put("h",take());}
            else {
                put("t0",take());if(!name.equals("solveDense"))put("t1",take());
                if(initial)put("q",count());
                if(name.equals("solveFixed")||name.equals("solveFixedRichardson"))put("steps",count());else options();
                if(name.equals("solveEventDir"))put("direction",count());
            }
            int n=count(),times=name.equals("solveDense")?count():0;put("n",n);put("y",vector(n));
            if(initial){put("f0",vector(n));put("work",zero(2*n));append(out,invoke());return out;}
            if(name.equals("solveDense")){put("tOut",vector(times));put("yOut",zero(n*times));}
            if(name.equals("fdJacobian")){put("f0",vector(n));put("jy",zero(n*n));put("jt",zero(n));}
            if(name.equals("solveIntegral"))put("integral",vector(n));
            if(name.equals("solveFixedRichardson"))put("err",zero(n));
            put("pivots",new long[n]);put("work",zero(name.startsWith("rosenbrock")?n*n+12*n:name.equals("fdJacobian")?2*n:16*n));
            if(name.equals("rosenbrock23Step"))put("out",zero(2*n));
            Object result=invoke();
            if(name.equals("fdJacobian")){append(out,v.get("jy"));append(out,v.get("jt"));return out;}
            if(name.equals("rosenbrock23Step")){append(out,v.get("out"));return out;}
            if(name.equals("solveDense"))append(out,v.get("yOut"));append(out,v.get("y"));
            if(v.containsKey("integral"))append(out,v.get("integral"));if(v.containsKey("err"))append(out,v.get("err"));
            append(out,result);return out;
        }
    }
    static void append(List<Double> a,Object v) {
        if(v==null)return;
        if(v instanceof Number n){a.add(n.doubleValue());return;}
        if(v instanceof Ode.Event e){a.add((double)e.found());a.add(e.t());append(a,e.stats());return;}
        if(v instanceof Ode.EventFloat e){a.add((double)e.found());a.add((double)e.t());append(a,e.stats());return;}
        if(v instanceof Ode.Stats s){a.add((double)s.steps());a.add((double)s.accepted());a.add((double)s.rejected());a.add((double)s.evaluations());a.add((double)s.jacobians());return;}
        for(int i=0;i<Array.getLength(v);i++)a.add(((Number)Array.get(v,i)).doubleValue());
    }
    /** Runs all stream rows, comparing IEEE bits and structured failures.
     * @param args the native results path
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        var lines=Files.readAllLines(Path.of(args[0]));
        for(var line:lines)if(line.startsWith("T\t")){var f=line.split("\t");TRIG.put(Long.parseUnsignedLong(f[1],16),new double[]{Double.longBitsToDouble(Long.parseUnsignedLong(f[2],16)),Double.longBitsToDouble(Long.parseUnsignedLong(f[3],16))});}
        int count=0,errors=0,end=-1;var covered=new HashSet<String>();
        for(var line:lines){
            if(line.startsWith("END "))end=Integer.parseInt(line.substring(4));
            if(!line.startsWith("R\t"))continue;
            var row=line.split("\t");var c=new Call(row);int status=Integer.parseInt(row[6]);count++;covered.add(c.name+row[1]);
            try {
                var result=c.run();BindingTest.check(status==0,"expected error "+line);
                var expected=decode(row[5]);BindingTest.check(result.size()==expected.length,"result length "+line);
                for(int i=0;i<expected.length;i++)BindingTest.check(Double.doubleToRawLongBits(result.get(i))==Double.doubleToRawLongBits(expected[i]),row[3]+" "+c.name+" "+row[1]+" index "+i+" got "+result.get(i)+" expected "+expected[i]);
            } catch(OdeException e) {
                BindingTest.check(status!=0 && (e.detail().code()&255)==status && (row[7].equals("-")||row[7].equals(e.detail().field())),row[3]+" "+e);
                errors++;
            }
        }
        BindingTest.check(count==end && count>1000,"END count "+count+" vs "+end);
        BindingTest.check(covered.size()>=55 && errors>0,"function and error coverage "+covered.size());
        System.out.println("Java replay: "+count+" rows, "+covered.size()+" function/precision pairs, "+errors+" expected errors; exact IEEE bits");
    }
}
