// Compare generated register examples with the unchanged precision APIs.
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {load} from "../js/solar.js";
const solar = await load(readFileSync(process.argv[2] ?? "target/wasm/solar.wasm"));
const rounded = value => typeof value === "number" ? Math.fround(value)
  : Array.isArray(value) ? value.map(rounded)
  : typeof value === "boolean" ? value
  : Object.fromEntries(Object.entries(value).map(([key, part]) => [key, rounded(part)]));
export function checkF32(member, args) {
  const expected = rounded(solar.f32[member](...args.map(rounded)));
  for (const api of [solar.f64, solar.f32]) assert.deepEqual(api[member + "F32"](...args), expected, member);
}
export function checkRatio(member, args, plain, exact) {
  const actual = solar.f64[member + "Ratio"](...args);
  assert.deepEqual(actual, exact, member + " exact ratio");
  const mixed = args.map(value => value.den === 1n ? value.num : value);
  assert.deepEqual(solar.f64[member + "Ratio"](...mixed), exact, member + " mixed integers");
  assert.equal(typeof actual.num, "bigint", member);
  assert.equal(typeof actual.den, "bigint", member);
  assert(actual.den > 0n, member);
  const numeric = Number(actual.num) / Number(actual.den);
  const expected = solar.f64[member](...plain);
  assert(Math.abs(numeric - expected) <= 4 * Number.EPSILON * Math.max(1, Math.abs(expected)), member);
  assert.deepEqual(solar.f32[member + "Ratio"](...args), actual, member);
}
