// Given the wrapper and declarations, their value exports and members must agree.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import * as js from "../js/solar.js";

const source = await readFile(new URL("../js/solar.js", import.meta.url), "utf8");
const declarations = await readFile(new URL("../js/solar.d.ts", import.meta.url), "utf8");
assert(!/export\s*(?:\{|default\b)/u.test(source), "use explicit named value exports");
const names = (text) => Array.from(text.matchAll(/^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gmu), (m) => m[1]).sort();
assert.deepEqual(names(source), Object.keys(js).sort(), "JavaScript value exports");
assert.deepEqual(names(declarations), Object.keys(js).sort(), "declared value exports");
const module = await js.load(await readFile(process.argv[2] ?? "target/wasm/solar.wasm"));
const functions = declarations.match(/export interface Functions extends NumberForms \{([^}]+)\}/u);
assert(functions, "Functions interface exists");
const formDeclarations = await readFile(new URL("../js/number-forms.d.ts", import.meta.url), "utf8");
const members = Array.from(new Set(Array.from((functions[1] + formDeclarations).matchAll(/^\s+(\w+)\(/gmu), (m) => m[1]))).sort();
assert.deepEqual(members, Object.keys(module.f64).sort(), "Functions members");
assert.deepEqual(members, Object.keys(module.f32).sort(), "f32 members");
const pkg = JSON.parse(await readFile(new URL("../js/package.json", import.meta.url), "utf8"));
assert.equal("private" in pkg, false, "the npm package is publishable");
assert.equal(pkg.name, "@ricemath/solar");
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"])
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
console.log(`types check: ${names(source).length} value exports, ${members.length} Functions members`);
