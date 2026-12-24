import { SolarError, STATUS } from "../../wasm/js/solar.js";
import type { SolarModule } from "../../wasm/js/solar.js";

export const ExcelErrorCode = Object.freeze({ NUM: "#NUM!", NA: "#N/A", VALUE: "#VALUE!" });
export type ExcelErrorCode = (typeof ExcelErrorCode)[keyof typeof ExcelErrorCode];
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: SolarModule | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  Object.assign(new Error(message), { code });

export function setEngine(module: SolarModule): void {
  current = module;
}

export function engine(): SolarModule {
  if (!current) throw new Error("Solar engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function excelError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof SolarError)) throw error;
    const kind = error.status & 255;
    const code =
      kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE
        ? ExcelErrorCode.NUM
        : ExcelErrorCode.VALUE;
    throw errorFactory(code, error.message);
  }
}
