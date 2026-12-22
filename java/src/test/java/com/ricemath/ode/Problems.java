package com.ricemath.ode;

final class Problems {
    private Problems() {}
    static Ode.Rhs rhs(int p) {
        return (t,y,d) -> {
            switch(p) {
                case 0 -> d[0]=-y[0];
                case 1 -> {d[0]=y[1];d[1]=-y[0];}
                case 2 -> d[0]=y[0]*(1-y[0]);
                case 3 -> d[0]=-(2*t)*y[0];
                case 4 -> { double r2=y[0]*y[0]+y[1]*y[1];double r3=r2*(double)Math.sqrt(r2);d[0]=y[2];d[1]=y[3];d[2]=-y[0]/r3;d[3]=-y[1]/r3; }
                case 5 -> { d[0]=-501*y[0]+500*y[1];d[1]=500*y[0]-501*y[1]; }
                case 6 -> { var trig=ReplayTest.trig(t);d[0]=-10000*(y[0]-(double)trig[0])+(double)trig[1]; }
                default -> throw new AssertionError(p);
            }
        };
    }
    static Ode.Jac jac(int p) {
        return (t,y,j,dt) -> {
            switch(p) {
                case 0 -> j[0]=-1;
                case 1 -> { j[1]=1;j[2]=-1; }
                case 2 -> j[0]=1-2*y[0];
                case 3 -> { j[0]=-2*t;dt[0]=-2*y[0]; }
                case 5 -> { j[0]=-501;j[1]=500;j[2]=500;j[3]=-501; }
                case 6 -> {var trig=ReplayTest.trig(t);j[0]=-10000;dt[0]=10000*(double)trig[1]-(double)trig[0];}
                default -> throw new AssertionError(p);
            }
        };
    }
    static Ode.RhsFloat rhsFloat(int p) {
        return (t,y,d) -> {
            switch(p) {
                case 0 -> d[0]=-y[0];
                case 1 -> {d[0]=y[1];d[1]=-y[0];}
                case 2 -> d[0]=y[0]*(1-y[0]);
                case 3 -> d[0]=-(2*t)*y[0];
                case 4 -> { float r2=y[0]*y[0]+y[1]*y[1];float r3=r2*(float)Math.sqrt(r2);d[0]=y[2];d[1]=y[3];d[2]=-y[0]/r3;d[3]=-y[1]/r3; }
                case 5 -> { d[0]=-501*y[0]+500*y[1];d[1]=500*y[0]-501*y[1]; }
                case 6 -> { var trig=ReplayTest.trig(t);d[0]=-10000*(y[0]-(float)trig[0])+(float)trig[1]; }
                default -> throw new AssertionError(p);
            }
        };
    }
    static Ode.JacFloat jacFloat(int p) {
        return (t,y,j,dt) -> {
            switch(p) {
                case 0 -> j[0]=-1;
                case 1 -> { j[1]=1;j[2]=-1; }
                case 2 -> j[0]=1-2*y[0];
                case 3 -> { j[0]=-2*t;dt[0]=-2*y[0]; }
                case 5 -> { j[0]=-501;j[1]=500;j[2]=500;j[3]=-501; }
                case 6 -> {var trig=ReplayTest.trig(t);j[0]=-10000;dt[0]=10000*(float)trig[1]-(float)trig[0];}
                default -> throw new AssertionError(p);
            }
        };
    }
}
