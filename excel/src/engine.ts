import { OdeError, STATUS } from "../../wasm/js/ode.js";
import type { OdeModule } from "../../wasm/js/ode.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: OdeModule | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: OdeModule): void {
  current = value;
}
export function engine(): OdeModule {
  if (!current) throw new Error("ODE engine has not been initialized");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof OdeError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT ||
      error.status === STATUS.NON_FINITE_VALUE ||
      error.code === "no_value"
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason}`);
  }
}
