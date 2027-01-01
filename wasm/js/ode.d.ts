import type { NumberForms } from './number-forms.js';
/** Numeric arrays are copied to Wasm; returned vectors are frozen JavaScript arrays. */
export type Vector = readonly number[];
export type InputVector = ArrayLike<number> & Iterable<number>;
/** Borrowed IO view: write outputs in the ABI layout; do not retain or grow memory. */
export type Callback = (x: number, io: Float64Array) => number | void;
export type Argument = number | InputVector | Callback;
export type Stats = Readonly<{ steps: number; accepted: number; rejected: number; evaluations: number; jacobians: number }>;
export type Event = Readonly<{ found: boolean; t: number; stats: Stats }>;
export type SolveResult = Readonly<{ y: Vector; stats: Stats }>;
/** The result of the DAE functions: the state `y`, its derivative `yp` and the counters. */
export type DaeResult = Readonly<{ y: Vector; yp: Vector; stats: Stats }>;
export type StepResult = Readonly<{ y_new: Vector; err: Vector }>;
export type Dop853StepResult = Readonly<{ y_new: Vector; err5: Vector; err3: Vector; k: Vector }>;
export type DenseResult = Readonly<{ y_out: Vector; y: Vector; stats: Stats }>;
export type IntegralResult = Readonly<{ y: Vector; integral: Vector; stats: Stats }>;
export type EventResult = Readonly<{ y: Vector; event: Event }>;
export type RichardsonResult = Readonly<{ y: Vector; err: Vector; stats: Stats }>;
export type FactorResult = Readonly<{ a: Vector; p: Vector }>;
export type BandFactorResult = Readonly<{ ab: Vector; p: Vector }>;
export type JacobianResult = Readonly<{ jy: Vector; jt: Vector }>;
export type ErrorDetail = Readonly<{ code: number; set: number; expected: bigint; found: bigint; index: bigint;
  expected_value: number; found_value: number; field: string; reason: string }>;
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; STEP_SIZE_TOO_SMALL: 2; TOO_MANY_STEPS: 3;
  NON_FINITE_VALUE: 4; SINGULAR_MATRIX: 5; NULL_POINTER: 6; PANIC: 7; UNKNOWN_ERROR: 8; BAD_CALL: 100 }>;
export class OdeError extends Error {
  constructor(status: number, code: string, input: string, reason: string, detail?: ErrorDetail);
  status: number;
  code: string;
  input: string;
  reason: string;
  detail: ErrorDetail | undefined;
}
/** All positional arguments are required, including the five option values; m uses the ABI method codes. */
export interface Functions extends NumberForms {
  call(name: string, args: readonly Argument[]): Vector;
  errorNorm(atol: number, rtol: number, n: number, err: InputVector, y0: InputVector, y1: InputVector): number;
  initialStep(f: Callback, t0: number, t1: number, q: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y0: InputVector, f0: InputVector): number;
  hermite(t: number, t0: number, t1: number, n: number, y0: InputVector, y1: InputVector, f0: InputVector, f1: InputVector): Vector;
  step(m: number, f: Callback, t: number, h: number, n: number, y: InputVector, k: InputVector): StepResult;
  workLen(stages: number, n: number): number;
  solve(m: number, f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  solveWith(m: number, f: Callback, observe: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  solveDense(m: number, f: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, count: number, y: InputVector, tOut: InputVector): DenseResult;
  solveIntegral(m: number, f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector, integral: InputVector): IntegralResult;
  solveEvent(m: number, f: Callback, g: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): EventResult;
  solveEventDir(m: number, f: Callback, g: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, direction: number, n: number, y: InputVector): EventResult;
  solveFixed(m: number, f: Callback, t0: number, t1: number, steps: number, n: number, y: InputVector): SolveResult;
  richardsonWorkLen(stages: number, n: number): number;
  solveFixedRichardson(m: number, f: Callback, t0: number, t1: number, steps: number, n: number, y: InputVector): RichardsonResult;
  luFactor(n: number, a: InputVector): FactorResult;
  luSolve(n: number, a: InputVector, p: InputVector, b: InputVector): Vector;
  bandLen(n: number, kl: number, ku: number): number;
  bandLuFactor(n: number, kl: number, ku: number, ab: InputVector): BandFactorResult;
  bandLuSolve(n: number, kl: number, ku: number, ab: InputVector, p: InputVector, b: InputVector): Vector;
  luDet(n: number, a: InputVector, p: InputVector): number;
  luSolveTranspose(n: number, a: InputVector, p: InputVector, b: InputVector): Vector;
  bandLuDet(n: number, kl: number, ku: number, ab: InputVector, p: InputVector): number;
  matrixNorm1(n: number, a: InputVector): number;
  luRcond1(n: number, anorm: number, a: InputVector, p: InputVector): number;
  rosenbrock23WorkLen(n: number): number;
  fdJacobian(f: Callback, t: number, n: number, y: InputVector, f0: InputVector): JacobianResult;
  rosenbrock23Step(f: Callback, j: Callback, t: number, h: number, n: number, y: InputVector): StepResult;
  rosenbrock23(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  rosenbrock23FdWorkLen(n: number): number;
  rosenbrock23Fd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  dop853WorkLen(n: number): number;
  dop853Step(f: Callback, t: number, h: number, n: number, y: InputVector, k: InputVector): Dop853StepResult;
  dop853ErrorNorm(atol: number, rtol: number, n: number, err5: InputVector, err3: InputVector, y0: InputVector, y1: InputVector): number;
  dop853DensePrepare(f: Callback, t: number, h: number, n: number, y: InputVector, yNew: InputVector, k: InputVector): Vector;
  dop853DenseEval(t0: number, h: number, t: number, n: number, y0: InputVector, rc: InputVector): Vector;
  dop853Solve(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  dop853SolveDense(f: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, count: number, y: InputVector, tOut: InputVector): DenseResult;
  dop853SolveEvent(f: Callback, g: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): EventResult;
  radau5WorkLen(n: number): number;
  radau5FdWorkLen(n: number): number;
  bdfWorkLen(n: number): number;
  bdfFdWorkLen(n: number): number;
  bdfBandWorkLen(n: number, kl: number, ku: number): number;
  radau5Interp(theta: number, n: number, y0: InputVector, z: InputVector): Vector;
  bdfInterp(s: number, order: number, n: number, d: InputVector): Vector;
  radau5(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  radau5Fd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  radau5Mass(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, mass: InputVector, y: InputVector): SolveResult;
  radau5MassFd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, mass: InputVector, y: InputVector): SolveResult;
  bdf(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  bdfFd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult;
  bdfBand(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, kl: number, ku: number, n: number, y: InputVector): SolveResult;
  bdfFixed(f: Callback, j: Callback, order: number, steps: number, t0: number, h: number, n: number, hist: InputVector, y: InputVector): Vector;
  daeWorkLen(n: number): number;
  daeFdWorkLen(n: number): number;
  daeBandWorkLen(n: number, kl: number, ku: number): number;
  daeConsistentStartWorkLen(n: number): number;
  daeConsistentStartFdWorkLen(n: number): number;
  dae(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector, yp: InputVector): DaeResult;
  daeFd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector, yp: InputVector): DaeResult;
  daeBand(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, kl: number, ku: number, n: number, y: InputVector, yp: InputVector): DaeResult;
  daeDifferential(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, differential: InputVector, y: InputVector, yp: InputVector): DaeResult;
  daeConsistentStart(f: Callback, j: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, differential: InputVector, y: InputVector, yp: InputVector): DaeResult;
  daeConsistentStartFd(f: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, differential: InputVector, y: InputVector, yp: InputVector): DaeResult;
}
export interface OdeModule {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** With no argument, loads ode.wasm packaged next to ode.js (node:fs in Node, fetch in a browser). */
export function load(source?:ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<OdeModule>;
