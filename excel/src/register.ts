import { load } from "../../wasm/js/ode.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
  ERROR_NORM: functions.error_norm,
  HERMITE: functions.hermite,
  WORK_LEN: functions.work_len,
  RICHARDSON_WORK_LEN: functions.richardson_work_len,
  LU_FACTOR: functions.lu_factor,
  LU_SOLVE: functions.lu_solve,
  BAND_LEN: functions.band_len,
  BAND_LU_FACTOR: functions.band_lu_factor,
  BAND_LU_SOLVE: functions.band_lu_solve,
  LU_DET: functions.lu_det,
  LU_SOLVE_TRANSPOSE: functions.lu_solve_transpose,
  BAND_LU_DET: functions.band_lu_det,
  MATRIX_NORM1: functions.matrix_norm1,
  LU_RCOND1: functions.lu_rcond1,
  ROSENBROCK23_WORK_LEN: functions.rosenbrock23_work_len,
  ROSENBROCK23_FD_WORK_LEN: functions.rosenbrock23_fd_work_len,
  DOP853_WORK_LEN: functions.dop853_work_len,
  DOP853_ERROR_NORM: functions.dop853_error_norm,
  DOP853_DENSE_EVAL: functions.dop853_dense_eval,
  RADAU5_WORK_LEN: functions.radau5_work_len,
  RADAU5_FD_WORK_LEN: functions.radau5_fd_work_len,
  BDF_WORK_LEN: functions.bdf_work_len,
  BDF_FD_WORK_LEN: functions.bdf_fd_work_len,
  BDF_BAND_WORK_LEN: functions.bdf_band_work_len,
  DAE_WORK_LEN: functions.dae_work_len,
  DAE_FD_WORK_LEN: functions.dae_fd_work_len,
  DAE_BAND_WORK_LEN: functions.dae_band_work_len,
  DAE_CONSISTENT_START_WORK_LEN: functions.dae_consistent_start_work_len,
  DAE_CONSISTENT_START_FD_WORK_LEN: functions.dae_consistent_start_fd_work_len,
  RADAU5_INTERP: functions.radau5_interp,
  BDF_INTERP: functions.bdf_interp,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ode.wasm", import.meta.url));
  if (!response.ok) throw new Error(`ODE module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
