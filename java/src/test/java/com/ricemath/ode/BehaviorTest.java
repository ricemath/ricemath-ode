package com.ricemath.ode;

import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

/** Error, callback, lifetime, and independent four-thread regression checks. */
public final class BehaviorTest {
    private BehaviorTest() {}
    private static final Ode.Rhs DECAY = (t,y,d)->d[0]=-y[0];
    private static final Ode.RhsFloat DECAY_FLOAT = (t,y,d)->d[0]=-y[0];
    private static double decay() {
        double[] y={1};var work=new double[(int)Ode.workLen(Ode.methodStages(Ode.DOPRI5),1)];
        var stats=Ode.solve(Ode.DOPRI5,DECAY,0.,1.,y,1,new Ode.Options(1e-9,1e-12,0,Double.POSITIVE_INFINITY,100000),work);
        BindingTest.check(Math.abs(y[0]-Math.exp(-1))<1e-8,"decay");
        BindingTest.check(stats.steps()==stats.accepted()+stats.rejected(),"stats");return y[0];
    }
    private static void rejects(Runnable call,RuntimeException sentinel) {
        try{call.run();throw new AssertionError("callback exception lost");}
        catch(RuntimeException e){BindingTest.check(e==sentinel,"callback identity: "+e);}
    }
    private static void callbacks() {
        var failure=new IllegalStateException("callback sentinel");
        var options=Ode.defaultOptions();var optionsFloat=Ode.defaultOptionsFloat();
        double[] y={1},work=new double[64];float[] yf={1},wf=new float[64];
        rejects(()->Ode.solve(Ode.BS23,(t,s,d)->{throw failure;},0.,1.,y,1,options,work),failure);
        rejects(()->Ode.solve(Ode.BS23,(t,s,d)->{throw failure;},0f,1f,yf,1,optionsFloat,wf),failure);
        rejects(()->Ode.solveWith(Ode.BS23,DECAY,s->{throw failure;},0.,1.,y,1,options,work),failure);
        rejects(()->Ode.solveWith(Ode.BS23,DECAY_FLOAT,s->{throw failure;},0f,1f,yf,1,optionsFloat,wf),failure);
        rejects(()->Ode.solveEvent(Ode.BS23,DECAY,(t,s)->{throw failure;},0.,1.,y,1,options,work),failure);
        rejects(()->Ode.solveEvent(Ode.BS23,DECAY_FLOAT,(t,s)->{throw failure;},0f,1f,yf,1,optionsFloat,wf),failure);
        rejects(()->Ode.rosenbrock23(DECAY,(t,s,j,dt)->{throw failure;},0.,1.,y,1,options,work,new long[1]),failure);
        rejects(()->Ode.rosenbrock23(DECAY_FLOAT,(t,s,j,dt)->{throw failure;},0f,1f,yf,1,optionsFloat,wf,new long[1]),failure);
        var fatal=new AssertionError("callback Error");
        try{Ode.solve(Ode.BS23,(t,s,d)->{throw fatal;},0.,1.,y,1,options,work);throw new AssertionError("Error lost");}
        catch(AssertionError e){BindingTest.check(e==fatal,"callback Error identity");}
        BindingTest.check(y[0]==1 && yf[0]==1,"failed calls do not copy outputs");
        // A reentrant call must use its own arena and detail.
        Ode.solve(Ode.BS23,(t,s,d)->{Ode.validateOptions(options);d[0]=-s[0];},0.,1.,y,1,options,work);
        BindingTest.check(y[0]<.4,"reentrant callbacks");
        y[0]=1;
        var stats=Ode.solveWith(Ode.BS23,DECAY,s->true,0.,1.,y,1,options,work);
        BindingTest.check(stats.accepted()==1 && y[0]>.4,"observer early stop");
    }
    private static void errors() {
        try{Ode.validateOptions(new Ode.Options(-1,1e-6,0,Double.POSITIVE_INFINITY,100000));throw new AssertionError("invalid options accepted");}
        catch(OdeException e){
            BindingTest.check(e.kind()==OdeException.Kind.INVALID_INPUT,"kind");
            BindingTest.check(e.detail().field().equals("rtol")&&!e.detail().reason().isEmpty(),"detail strings");
            BindingTest.check(e.getMessage().contains("INVALID_INPUT")&&e.getMessage().contains("rtol"),"message");
            BindingTest.check(Ode.errorKind(e.detail().code())==e.kind(),"kind utility");
            BindingTest.check(!Ode.errorKindName(e.detail().code()).isEmpty(),"kind name");
        }
        try{Ode.luFactor(new double[]{0},1,new long[1]);throw new AssertionError("singular accepted");}
        catch(OdeException e){BindingTest.check(e.kind()==OdeException.Kind.SINGULAR_MATRIX&&(e.detail().set()&4)!=0&&e.detail().index()==0,"singular detail");}
        try{Ode.luSolve(new double[4],2,new long[2],new double[1]);throw new AssertionError("short accepted");}
        catch(OdeException e){BindingTest.check(e.kind()==OdeException.Kind.INVALID_INPUT&&e.detail().set()==0&&e.detail().field().equals("b")&&!e.detail().reason().isEmpty(),"length detail: "+e);}
        try{Ode.errorNorm(new double[0],new double[1],new double[1],1,1.,1.);throw new AssertionError("unsafe length accepted");}
        catch(IllegalArgumentException expected){BindingTest.check(expected.getMessage().contains("Array length"),"length guard");}
        Ode.validateOptions(Ode.defaultOptions());BindingTest.check(!Ode.version().isEmpty(),"recovery");
    }
    private static void threads() throws Exception {
        double expected=decay();var barrier=new CyclicBarrier(4);
        Callable<Boolean> task=()->{barrier.await(5,TimeUnit.SECONDS);for(int i=0;i<12;i++)BindingTest.check(Double.doubleToRawLongBits(decay())==Double.doubleToRawLongBits(expected),"thread bits");return true;};
        try(var pool=Executors.newFixedThreadPool(4)) {
            var results=pool.invokeAll(List.of(task,task,task,task),15,TimeUnit.SECONDS);
            for(var result:results)BindingTest.check(result.get(),"thread result");
        }
    }
    /** Runs callback, error, and concurrent checks.
     * @param args unused
     * @throws Exception if a concurrent check fails
     */
    public static void main(String[] args) throws Exception {
        long start=System.nanoTime();errors();callbacks();threads();
        BindingTest.check(System.nanoTime()-start<TimeUnit.SECONDS.toNanos(30),"test duration");
        System.out.println("Java behavior: error details, 8 callback exception paths, reentrancy, early stop, and 4 threads passed");
    }
}
