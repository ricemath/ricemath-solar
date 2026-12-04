import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import * as functions from "../src/functions.ts";
import { SolarError, STATUS } from "../../wasm/js/solar.js";
import { call } from "../src/engine.ts";

function sandbox(): string {
  const root = mkdtempSync(join(tmpdir(), "solar-addin-"));
  cpSync("excel", join(root, "excel"), { recursive: true });
  cpSync("wasm/js", join(root, "wasm/js"), { recursive: true });
  return root;
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    cwd: root,
    encoding: "utf8",
  });
}
await test("Given JSDoc, when checked, then all 54 scalar and matrix functions match", (): void => {
  const result = run(process.cwd(), "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string; result: { dimensionality: string } }[];
  };
  assert.equal(metadata.functions.length, 54);
  assert.ok(metadata.functions.some((fn) => fn.result.dimensionality === "matrix"));
});
await test("Given changed param text, when checked, then the function and first line differ", (): void => {
  const root = sandbox();
  const file = join(root, "excel/src/functions.ts");
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "@param poa_global Plane",
      "@param poa_global Changed plane",
    ),
  );
  const result = run(root, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /SANDIA_MODULE_TEMPERATURE.*line \d+/);
});
await test("Given missing descriptions, when generated, then the function is named", (): void => {
  for (const text of [
    "Estimate module temperature with caller-supplied Sandia coefficients.",
    "Plane-of-array irradiance in W/m², finite and >= 0.",
  ]) {
    const root = sandbox();
    const file = join(root, "excel/src/functions.ts");
    writeFileSync(file, readFileSync(file, "utf8").replace(text, ""));
    const result = run(root, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /SANDIA_MODULE_TEMPERATURE/);
  }
});
await test("Given a manifest, when validated, then wrong namespace, missing resources and malformed XML fail", (): void => {
  assert.equal(run(process.cwd(), "check-manifest").status, 0);
  for (const [from, to] of [
    ['DefaultValue="SOLAR"', 'DefaultValue="OTHER"'],
    ["functions.html", "missing.html"],
    ["</Hosts>", "</Wrong>"],
  ]) {
    assert.ok(from && to);
    const root = sandbox();
    const file = join(root, "excel/manifest.xml");
    writeFileSync(file, readFileSync(file, "utf8").replace(from, to));
    assert.notEqual(run(root, "check-manifest").status, 0);
  }
});
await test("Given Office ready, when runtime loads, then exactly the metadata ids are associated", async (context): Promise<void> => {
  const ids: string[] = [];
  let ready: (() => Promise<void>) | undefined;
  const globals = globalThis as unknown as Record<string, unknown>;
  globals.Office = {
    onReady: (callback: () => Promise<void>): void => {
      ready = callback;
    },
  };
  globals.CustomFunctions = {
    associate: (id: string): void => {
      ids.push(id);
    },
    ErrorCode: { invalidNumber: "NUM", notAvailable: "NA", invalidValue: "VALUE" },
    Error: class extends Error {
      code: string;
      constructor(code: string, message: string) {
        super(message);
        this.code = code;
      }
    },
  };
  context.mock.method(globalThis, "fetch", (): Promise<Response> =>
    Promise.resolve(new Response(new ArrayBuffer(0))),
  );
  context.mock.method(WebAssembly, "instantiate", (): Promise<unknown> =>
    Promise.resolve({
      instance: {
        exports: {
          memory: new WebAssembly.Memory({ initial: 1 }),
          rm_solar_wasm_function_count: (): number => 0,
          rm_solar_wasm_version: (): number => 0,
        },
      },
    }),
  );
  const { associations } = await import("../src/register.ts");
  assert.ok(ready);
  assert.equal(ids.length, 0);
  await ready();
  assert.deepEqual(ids.sort(), Object.keys(associations).sort());
  for (const [status, code] of [
    [STATUS.INVALID_INPUT, "NUM"],
    [STATUS.BAD_CALL, "VALUE"],
  ] as const) {
    assert.throws(
      () =>
        call(() => {
          throw new SolarError(status, "test");
        }),
      { code },
    );
  }
  assert.deepEqual(
    Object.keys(associations).sort(),
    Object.keys(functions)
      .map((name) => name.toUpperCase())
      .sort(),
  );
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  assert.deepEqual(
    metadata.functions.map((fn) => fn.id).sort(),
    Object.keys(functions)
      .map((name) => name.toUpperCase())
      .sort(),
  );
});
