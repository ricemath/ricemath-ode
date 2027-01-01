import { installNumberForms } from './number-forms.js';

/** Dependency-free wrapper for the numbered ODE ABI. All arithmetic runs in Wasm. */
/** @typedef {import('./ode.d.ts').Argument} Argument */
/** @typedef {import('./ode.d.ts').Callback} Callback */
/** @typedef {import('./ode.d.ts').Functions} Functions */
/** @typedef {import('./ode.d.ts').ErrorDetail} ErrorDetail */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, STEP_SIZE_TOO_SMALL: 2,
  TOO_MANY_STEPS: 3, NON_FINITE_VALUE: 4, SINGULAR_MATRIX: 5, NULL_POINTER: 6,
  PANIC: 7, UNKNOWN_ERROR: 8, BAD_CALL: 100 });

export class OdeError extends Error {
  /** @param {number} status @param {string} code @param {string} input
   * @param {string} reason @param {ErrorDetail | undefined} [detail] */
  constructor(status, code, input, reason, detail) {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'OdeError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.detail = detail;
  }
}
const O = 'rtol atol firstStep maxStep maxSteps';
/** Member, module name, positional argument names, result layout. No function numbers. */
/** @type {readonly (readonly [string, string, string, string])[]} */
const MEMBERS = [
  ['errorNorm', 'error_norm', 'atol rtol n err y0 y1', 'scalar'],
  ['initialStep', 'initial_step', `f t0 t1 q ${O} n y0 f0`, 'scalar'],
  ['hermite', 'hermite', 't t0 t1 n y0 y1 f0 f1', 'vector'],
  ['step', 'step', 'm f t h n y k', 'step'],
  ['workLen', 'work_len', 'stages n', 'scalar'],
  ['solve', 'solve', `m f t0 t1 ${O} n y`, 'solve'],
  ['solveWith', 'solve_with', `m f observe t0 t1 ${O} n y`, 'solve'],
  ['solveDense', 'solve_dense', `m f t0 ${O} n count y tOut`, 'dense'],
  ['solveIntegral', 'solve_integral', `m f t0 t1 ${O} n y integral`, 'integral'],
  ['solveEvent', 'solve_event', `m f g t0 t1 ${O} n y`, 'event'],
  ['solveEventDir', 'solve_event_dir', `m f g t0 t1 ${O} direction n y`, 'event'],
  ['solveFixed', 'solve_fixed', 'm f t0 t1 steps n y', 'solve'],
  ['richardsonWorkLen', 'richardson_work_len', 'stages n', 'scalar'],
  ['solveFixedRichardson', 'solve_fixed_richardson', 'm f t0 t1 steps n y', 'richardson'],
  ['luFactor', 'lu_factor', 'n a', 'factor'],
  ['luSolve', 'lu_solve', 'n a p b', 'vector'],
  ['bandLen', 'band_len', 'n kl ku', 'scalar'],
  ['bandLuFactor', 'band_lu_factor', 'n kl ku ab', 'bandFactor'],
  ['bandLuSolve', 'band_lu_solve', 'n kl ku ab p b', 'vector'],
  ['luDet', 'lu_det', 'n a p', 'scalar'],
  ['luSolveTranspose', 'lu_solve_transpose', 'n a p b', 'vector'],
  ['bandLuDet', 'band_lu_det', 'n kl ku ab p', 'scalar'],
  ['matrixNorm1', 'matrix_norm1', 'n a', 'scalar'],
  ['luRcond1', 'lu_rcond1', 'n anorm a p', 'scalar'],
  ['rosenbrock23WorkLen', 'rosenbrock23_work_len', 'n', 'scalar'],
  ['fdJacobian', 'fd_jacobian', 'f t n y f0', 'jacobian'],
  ['rosenbrock23Step', 'rosenbrock23_step', 'f j t h n y', 'step'],
  ['rosenbrock23', 'rosenbrock23', `f j t0 t1 ${O} n y`, 'solve'],
  ['rosenbrock23FdWorkLen', 'rosenbrock23_fd_work_len', 'n', 'scalar'],
  ['rosenbrock23Fd', 'rosenbrock23_fd', `f t0 t1 ${O} n y`, 'solve'],
  ['dop853WorkLen', 'dop853_work_len', 'n', 'scalar'],
  ['dop853Step', 'dop853_step', 'f t h n y k', 'step3'],
  ['dop853ErrorNorm', 'dop853_error_norm', 'atol rtol n err5 err3 y0 y1', 'scalar'],
  ['dop853DensePrepare', 'dop853_dense_prepare', 'f t h n y yNew k', 'vector'],
  ['dop853DenseEval', 'dop853_dense_eval', 't0 h t n y0 rc', 'vector'],
  ['dop853Solve', 'dop853_solve', `f t0 t1 ${O} n y`, 'solve'],
  ['dop853SolveDense', 'dop853_solve_dense', `f t0 ${O} n count y tOut`, 'dense'],
  ['dop853SolveEvent', 'dop853_solve_event', `f g t0 t1 ${O} n y`, 'event'],
  ['radau5WorkLen', 'radau5_work_len', 'n', 'scalar'],
  ['radau5FdWorkLen', 'radau5_fd_work_len', 'n', 'scalar'],
  ['bdfWorkLen', 'bdf_work_len', 'n', 'scalar'],
  ['bdfFdWorkLen', 'bdf_fd_work_len', 'n', 'scalar'],
  ['bdfBandWorkLen', 'bdf_band_work_len', 'n kl ku', 'scalar'],
  ['radau5Interp', 'radau5_interp', 'theta n y0 z', 'vector'],
  ['bdfInterp', 'bdf_interp', 's order n d', 'vector'],
  ['radau5', 'radau5', `f j t0 t1 ${O} n y`, 'solve'],
  ['radau5Fd', 'radau5_fd', `f t0 t1 ${O} n y`, 'solve'],
  ['radau5Mass', 'radau5_mass', `f j t0 t1 ${O} n mass y`, 'solve'],
  ['radau5MassFd', 'radau5_mass_fd', `f t0 t1 ${O} n mass y`, 'solve'],
  ['bdf', 'bdf', `f j t0 t1 ${O} n y`, 'solve'],
  ['bdfFd', 'bdf_fd', `f t0 t1 ${O} n y`, 'solve'],
  ['bdfBand', 'bdf_band', `f j t0 t1 ${O} kl ku n y`, 'solve'],
  ['bdfFixed', 'bdf_fixed', 'f j order steps t0 h n hist y', 'vector'],
  ['daeWorkLen', 'dae_work_len', 'n', 'scalar'],
  ['daeFdWorkLen', 'dae_fd_work_len', 'n', 'scalar'],
  ['daeBandWorkLen', 'dae_band_work_len', 'n kl ku', 'scalar'],
  ['daeConsistentStartWorkLen', 'dae_consistent_start_work_len', 'n', 'scalar'],
  ['daeConsistentStartFdWorkLen', 'dae_consistent_start_fd_work_len', 'n', 'scalar'],
  ['dae', 'dae', `f j t0 t1 ${O} n y yp`, 'dae'],
  ['daeFd', 'dae_fd', `f t0 t1 ${O} n y yp`, 'dae'],
  ['daeBand', 'dae_band', `f j t0 t1 ${O} kl ku n y yp`, 'dae'],
  ['daeDifferential', 'dae_differential', `f j t0 t1 ${O} n differential y yp`, 'dae'],
  ['daeConsistentStart', 'dae_consistent_start', `f j t0 ${O} n differential y yp`, 'dae'],
  ['daeConsistentStartFd', 'dae_consistent_start_fd', `f t0 ${O} n differential y yp`, 'dae'],
];
/** @param {string} reason */
const bad = (reason) => new OdeError(STATUS.BAD_CALL, 'bad_call', '', reason);
/** @param {readonly number[]} values @param {string} kind @param {number} n */
function unpack(values, kind, n) {
  let offset = 0;
  /** @param {number} count */
  const take = (count) => { const v = Object.freeze(values.slice(offset, offset + count)); offset += count; return v; };
  const stats = () => Object.freeze(Object.fromEntries(
    ['steps', 'accepted', 'rejected', 'evaluations', 'jacobians'].map((key) => [key, values[offset++]])));
  if (kind === 'scalar') return values[0];
  if (kind === 'vector') return values;
  if (kind === 'step') return Object.freeze({ y_new: take(n), err: take(n) });
  if (kind === 'step3') return Object.freeze({ y_new: take(n), err5: take(n), err3: take(n), k: take(values.length - 3 * n) });
  if (kind === 'factor') return Object.freeze({ a: take(values.length - n), p: take(n) });
  if (kind === 'bandFactor') return Object.freeze({ ab: take(values.length - n), p: take(n) });
  if (kind === 'jacobian') return Object.freeze({ jy: take(values.length - n), jt: take(n) });
  if (kind === 'dense') return Object.freeze({ y_out: take(values.length - n - 5), y: take(n), stats: stats() });
  const y = take(n);
  if (kind === 'dae') return Object.freeze({ y, yp: take(n), stats: stats() });
  if (kind === 'event') {
    const found = values[offset++] !== 0;
    const t = values[offset++];
    return Object.freeze({ y, event: Object.freeze({ found, t, stats: stats() }) });
  }
  if (kind === 'integral') return Object.freeze({ y, integral: take(n), stats: stats() });
  if (kind === 'richardson') return Object.freeze({ y, err: take(n), stats: stats() });
  return Object.freeze({ y, stats: stats() });
}

/** File name of the module that the npm package ships next to this file. */
const PACKAGED_WASM = 'ode.wasm';
/** Read the packaged module: node:fs for a file URL (Node), fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>} */
async function packaged() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === 'file:') {
    // Variable specifiers keep browser bundlers and the type check free of Node modules.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw bad(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate bytes (respecting a view's offset/length) or a compiled module; with no argument,
 * the module packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./ode.d.ts').OdeModule>} */
export async function load(source) {
  if (source === undefined) source = await packaged();
  // WebAssembly.compile validates non-shared backing buffers at runtime.
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    /** @type {BufferSource} */ (ArrayBuffer.isView(source) ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source));
  /** @type {WebAssembly.Exports} */
  let exports;
  /** @type {Callback[]} */
  let callbacks = [];
  let busy = false;
  let callbackFailed = false;
  /** @type {unknown} */
  let callbackError;
  /** @param {string} name @param {number[]} args */
  const invoke = (name, ...args) => /** @type {(...args: number[]) => number} */ (exports[`rm_ode_wasm_${name}`])(...args);
  const memory = () => /** @type {WebAssembly.Memory} */ (exports.memory).buffer;
  /** @param {number} ptr */
  const text = (ptr) => {
    const bytes = new Uint8Array(memory(), ptr);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(bytes.subarray(0, end < 0 ? bytes.length : end));
  };
  const instance = await WebAssembly.instantiate(module, { env: {
    /** @param {number} slot @param {number} x */
    rm_ode_host_call(slot, x) {
      const callback = callbacks[slot];
      const ptr = invoke('io_ptr');
      const len = invoke('io_len');
      const io = new Float64Array(memory(), ptr, len);
      try {
        if (!callback) throw bad('unknown callback slot');
        if (!callbackFailed) return callback(x, io) ?? 0;
      } catch (error) { callbackFailed = true; callbackError = error; }
      // Defer exceptions until Rust releases its borrowed buffers.
      io.fill(NaN);
      return NaN;
    },
  } });
  exports = instance.exports;
  const version = text(invoke('version'));
  const functionNames = Object.freeze(Array.from({ length: invoke('function_count') }, (_, i) => text(invoke('function_name', i))));
  const error = (/** @type {number} */ status) => {
    const ptr = invoke('error_ptr');
    const view = new DataView(memory(), ptr, 208);
    const detail = Object.freeze({ code: view.getInt32(0, true), set: view.getUint32(4, true),
      expected: view.getBigUint64(8, true), found: view.getBigUint64(16, true), index: view.getBigUint64(24, true),
      expected_value: view.getFloat64(32, true), found_value: view.getFloat64(40, true),
      field: text(ptr + 48), reason: text(ptr + 80) });
    return new OdeError(status, text(invoke('status_name', status)), detail.field, detail.reason, detail);
  };
  /** @param {boolean} single @returns {Record<string, unknown>} */
  function precision(single) {
    /** @param {string} name @param {readonly Argument[]} args */
    function call(name, args) {
      const index = functionNames.indexOf(name);
      if (index < 0) throw bad(`unknown function: ${name}`);
      if (busy) throw bad('a callback cannot reenter this instance');
      busy = true;
      try {
        /** @type {number[]} */
        const slots = [];
        callbacks = [];
        for (const arg of args) {
          if (typeof arg === 'function') { slots.push(callbacks.length); callbacks.push(arg); }
          else if (typeof arg === 'number') slots.push(arg);
          else for (const value of arg) slots.push(value);
          if (slots.length > 16777216) throw bad('argument list too long');
        }
        const ptr = invoke('args', slots.length);
        if (!ptr) throw bad('argument allocation failed');
        new Float64Array(memory(), ptr, slots.length).set(slots);
        const status = invoke(single ? 'call_f32' : 'call', index);
        if (callbackFailed) throw callbackError;
        if (status !== STATUS.OK) throw error(status);
        const resultPtr = invoke('result_ptr');
        const len = invoke('result_len');
        return Object.freeze(Array.from(new Float64Array(memory(), resultPtr, len)));
      } finally { callbacks = []; callbackFailed = false; callbackError = undefined; busy = false; }
    }
    /** @type {Record<string, unknown>} */
    const api = { call };
    for (const [member, name, names, kind] of MEMBERS) {
      const keys = names.split(' ');
      api[member] = (/** @type {Argument[]} */ ...args) => {
        if (args.length !== keys.length) throw bad(`${member}: expected ${keys.length} arguments (${names})`);
        const values = call(name, args);
        return unpack(values, kind, /** @type {number} */ (args[keys.indexOf('n')]));
      };
    }
    return api;
  }
  const f64 = precision(false);
  const f32 = precision(true);
  installNumberForms(f64, f32);
  installNumberForms(f32, f32);
  return Object.freeze({ version, exports, functionNames,
    f64: /** @type {Functions} */ (/** @type {unknown} */ (Object.freeze(f64))),
    f32: /** @type {Functions} */ (/** @type {unknown} */ (Object.freeze(f32))) });
}
