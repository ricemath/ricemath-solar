import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
export function numbers(hex: string): number[] {
  if (hex === "-") return [];
  return hex.split(",").map((bits): number => {
    assert.match(bits, /^[\da-f]{16}$/i);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${bits}`));
    return view.getFloat64(0);
  });
}
export function bits(value: number): bigint {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}
export function results(path: string): string[][] {
  const lines = readFileSync(path, "utf8").trim().split(/\r?\n/);
  const end = lines.pop();
  const rows = lines.map((line): string[] => line.split("\t"));
  assert.equal(end, `END ${String(rows.length)}`);
  for (const row of rows) {
    assert.equal(row.length, 8);
    assert.equal(row[0], "R");
    assert.ok(row[1] === "f64" || row[1] === "f32");
  }
  return rows.filter((row): boolean => row[1] === "f64");
}
const files = new Map<string, string[][]>();
export function fixture(id: string): string[] {
  const [path = "", line = ""] = id.split(":");
  assert.match(path, /^(fixtures|data)\/[\w]+\.tsv$/);
  let rows = files.get(path);
  if (!rows) {
    rows = readFileSync(new URL(`../../../tests/${path}`, import.meta.url), "utf8")
      .split(/\r?\n/)
      .map((text): string[] => (text.startsWith("#") ? [] : text.split("\t")));
    files.set(path, rows);
  }
  const row = rows[Number(line)];
  assert.ok(row?.length && row[0] !== "function", id);
  return row;
}
