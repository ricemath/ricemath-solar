import type { Measure, MeasuredOutput } from "../../wasm/js/solar.js";
import { call, excelError, ExcelErrorCode } from "./engine.ts";

/** One cell of a `_U` result: a number, the note text, or an Excel error. */
export type Cell = number | string | Error;

/** An empty or missing standard deviation counts as 0. */
export function measure(value: number, std_dev: number | null | undefined): Measure {
  return { value, stdDev: typeof std_dev === "number" ? std_dev : 0 };
}

function row(output: MeasuredOutput): Cell[] {
  if (output.unavailable !== undefined) {
    const na = excelError(ExcelErrorCode.NA, output.unavailable);
    return [na, na, output.unavailable];
  }
  const note = output.warnings.map((w) => `near_limit: ${w.input}`).join("; ");
  return [output.value ?? Number.NaN, output.stdDev ?? Number.NaN, note];
}

/** Run a measured call and lay the outputs out as rows of value, std_dev, note. */
export function uncertain(
  run: () => MeasuredOutput | readonly MeasuredOutput[] | object,
): Cell[][] {
  const result = call(run);
  if (Array.isArray(result)) return (result as MeasuredOutput[]).map(row);
  if ("stdDev" in result) return [row(result as MeasuredOutput)];
  return Object.values(result as Record<string, MeasuredOutput>).map(row);
}
