// Given the measured calls of the wrapper, check the reference, the plain path and the error cases.
// Run: node wasm/tests/uncertain.mjs [path to solar.wasm]
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import * as js from "../js/solar.js";

const bytes = await readFile(process.argv[2] ?? "target/wasm/solar.wasm");
const m = await js.load(bytes);
const declarations = await readFile(new URL("../js/solar.d.ts", import.meta.url), "utf8");
const camel = (s) => s.replace(/_(\w)/gu, (_, c) => c.toUpperCase());
/** @type {Map<string, string[]>} */
const params = new Map();
for (const row of declarations.matchAll(/^ {2}(\w+)\(([^)]*)\): /gmu))
  if (!params.has(row[1])) params.set(row[1], row[2].split(", ").map((p) => p.split(": ")[1]));
const close = (a, b, tol = 1e-9) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b));

// Scenario: JavaScript matches the uncertainty reference.
const rows = (await readFile(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")).trim().split("\n");
const head = rows[0].split("\t");
const col = (cells, prefix) => head.flatMap((h, i) => (/^[vud]\d$/u.test(h) && h[0] === prefix ? [cells[i]] : []));
const missingInWasm = new Set(["airmass_kasten1966"]);
let checked = 0;
const warn = console.warn;
console.warn = () => {};
for (const line of rows.slice(1)) {
  const cells = line.split("\t");
  const [fn, field] = cells[0].split(".");
  const member = camel(fn);
  // The wasm module has no plain airmass_kasten1966 yet, so it has no measured form either.
  if (missingInWasm.has(fn)) continue;
  const types = params.get(member);
  assert(types, `declared member ${member}`);
  const v = col(cells, "v"), u = col(cells, "u"), d = col(cells, "d");
  const plain = types.map((t, i) => (t.startsWith("boolean") ? Number(v[i]) !== 0 : Number(v[i])));
  const args = types.map((t, i) => (t.startsWith("boolean") || Number(u[i]) === 0 && i % 2 ? plain[i] : {value: Number(v[i]), stdDev: Number(u[i])}));
  const nominal = m.f64[member](...plain);
  const got = m.f64[member](...args);
  let out = got, base = nominal;
  if (field) {
    const key = Array.isArray(got) ? (member === "trackerSurface" ? (field === "tilt" ? 0 : 1) : (field === "zenith" ? 0 : 1)) : field;
    out = got[key]; base = nominal[key];
  }
  assert.equal(Object.is(out.value, base) || out.value === base, true, `${cells[0]} nominal bits`);
  const std = Number(cells[cells.length - 1]);
  assert(close(out.stdDev, std), `${cells[0]} stdDev ${out.stdDev} vs ${std}`);
  const n = types.filter((t) => !t.startsWith("boolean")).length;
  assert.equal(out.gradient.length, n);
  let g = 0;
  types.forEach((t, i) => { if (!t.startsWith("boolean")) assert(close(out.gradient[g++], Number(d[i])), `${cells[0]} gradient ${i}`); });
  checked++;
}
console.warn = warn;
assert(checked > 50, "reference rows replayed");

// Scenario: all-exact inputs give zero deviation.
const exact = m.f64.sandiaModuleTemperature({value: 800, stdDev: 0}, 25, 2, -3.56, -0.075);
assert.equal(exact.stdDev, 0);

// Scenario: Plain JavaScript calls remain unchanged.
assert.equal(m.f64.sandiaModuleTemperature(800, 25, 2, -3.56, -0.075), 44.582018617322134);
assert.throws(() => m.f64.deltaT("x"), /expected numeric year/u);
assert.throws(() => m.f64.deltaT(1, 2), /wrong argument count/u);

// Scenario: JavaScript rejects invalid inputs.
for (const bad of [-1, Infinity, NaN])
  assert.throws(() => m.f64.relativeAirMass({value: 30, stdDev: bad}), /std_dev/u);
assert.throws(() => m.f64.relativeAirMass({nominal_value: 30, std_dev: 1}), /correlation/u);
assert.throws(() => m.f64.relativeAirMass({value: 300, stdDev: 1}), js.SolarError);
assert.throws(() => m.f64.julianDay({value: 2000, stdDev: 1}, 1, 1), /no measured form/u);

// Scenario: JavaScript reports limits and corners.
const seen = [];
const original = console.warn;
console.warn = (text) => seen.push(String(text));
try {
  const r = m.f64.relativeAirMass({value: 89, stdDev: 1});
  assert(r.warnings.some((w) => w.kind === "near_limit" && w.input === "zenith"), "warning in the result");
  assert(seen.some((s) => s.includes("near_limit") && s.includes("zenith")), "console.warn");
} finally { console.warn = original; }

// Scenario: JavaScript propagates complete gradients across seams: a jump gives an error when
// no output remains, and a covariance from the gradient matches the independent result.
assert.throws(() => m.f64.erbsDiffuseFraction({value: 0.22, stdDev: 0.05}), /jump/u);
const r = m.f64.faimanTemperature({value: 800, stdDev: 8}, {value: 25, stdDev: 0.5}, 2, 25, 6);
const variance = r.gradient.reduce((s, g, i) => s + (g * [8, 0.5, 0, 0, 0][i]) ** 2, 0);
assert(close(Math.sqrt(variance), r.stdDev));
console.log(`uncertain check: ${checked} reference rows`);
