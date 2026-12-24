import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  if (type === "Cell[][]") return { type: "any", dimensionality: "matrix" };
  if (!/^(number|boolean|string|boolean\s*\|\s*number)(\[\]\[\])?$/.test(type))
    fail(`Unsupported type ${type}`);
  return {
    type: type.includes("|") ? "any" : type.replaceAll("[]", ""),
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((name) => name.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export (?:function\s+(\w+)\s*|const\s+(\w+)\s*=\s*)\(([^)]*)\)\s*:\s*([\w[\]]+)/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const params = [...doc.matchAll(/@param\s+(\w+)([^\n]*)/g)];
      const rest = /Parameters<Functions\["(\w+)"\]>/.exec(match[4]);
      const signature = rest
        ? new RegExp(`\\b${rest[1]}\\(([^)]*)\\)`).exec(read("wasm/js/solar.d.ts"))?.[1]
        : match[4];
      if (!signature) fail(`${id}: missing parameter signature`);
      const parameters = signature
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean)
        .map((parameter, index) => {
          const [name, type] = parameter.split(":").map((s) => s.trim());
          const text = params[index];
          if (!text || text[1] !== name || !text[2].trim())
            fail(`${id}: missing @param text for ${name}`);
          return { name, description: text[2].trim(), ...shape(type) };
        });
      if (params.length !== parameters.length) fail(`${id}: unexpected @param`);
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[5]) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(join(root, "excel/generated"), { recursive: true });
    writeFileSync(join(root, path), expected);
    return;
  }
  const actual = read(path).split("\n");
  const lines = expected.split("\n");
  const line = lines.findIndex((value, index) => value !== actual[index]);
  if (line !== -1 || lines.length !== actual.length) {
    const index = line === -1 ? lines.length : line;
    const prefix = lines.slice(0, index + 1).join("\n");
    const id = [...prefix.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1] ?? "metadata";
    fail(`${id}: ${path} differs at line ${index + 1}`);
  }
}
const assets = new Map([
  ["excel/src/functions.html", "excel/src/functions.html"],
  ["excel/src/register.js", null],
  ["excel/generated/functions.json", "excel/generated/functions.json"],
]);
function checkManifest() {
  const xml = read("excel/manifest.xml");
  const stack = [];
  let roots = 0;
  const stripped = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  const tags = stripped.match(/<[^>]*>/g) ?? [];
  for (const tag of tags) {
    const name = /^<\/?([\w:.-]+)/.exec(tag)?.[1];
    if (
      !name ||
      !/^<(?:\/[\w:.-]+\s*|[\w:.-]+(?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*\/?)>$/.test(tag)
    )
      fail("Malformed XML tag");
    const attributes = [...tag.matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
    if (new Set(attributes).size !== attributes.length) fail("Duplicate XML attribute");
    if (tag.startsWith("</")) {
      if (stack.pop() !== name) fail(`Malformed XML: ${name}`);
    } else {
      if (!stack.length) roots++;
      if (!tag.endsWith("/>")) stack.push(name);
    }
  }
  if (
    stack.length ||
    roots !== 1 ||
    /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/i.test(stripped) ||
    stripped.replace(/<[^>]*>/g, "").includes("<")
  )
    fail("Malformed XML");
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid GUID Id");
  if (!xml.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Version mismatch");
  if (!/<bt:String\b[^>]*id="Functions.Namespace"[^>]*DefaultValue="SOLAR"\s*\/>/.test(xml))
    fail("Namespace must be SOLAR");
  const resources = new Map(
    [...xml.matchAll(/<bt:Url\s+id="([^"]+)"\s+DefaultValue="([^"]+)"\s*\/>/g)].map((m) => [
      m[1],
      m[2],
    ]),
  );
  for (const ref of xml.matchAll(/\bresid="([^"]+)"/g)) {
    if (ref[1] !== "Functions.Namespace" && !resources.has(ref[1]))
      fail(`Missing resource ${ref[1]}`);
  }
  for (const value of xml.matchAll(/(?:DefaultValue|href)="(https?:[^\"]+)"/g)) {
    const url = new URL(value[1]);
    const path = url.pathname.slice(1);
    if (url.origin !== "https://localhost:3000" || !assets.has(path))
      fail(`Missing build resource ${value[1]}`);
    const source = assets.get(path);
    if (source && !existsSync(join(root, source))) fail(`Missing resource ${source}`);
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  functionsJson(true);
  checkManifest();
  const destination = resolve(root, out);
  const compiled = spawnSync(
    "tsc",
    ["-p", "excel/tsconfig.json", "--rootDir", ".", "--outDir", destination],
    { cwd: root, stdio: "inherit" },
  );
  if (compiled.status !== 0) fail("TypeScript compilation failed");
  const copy = (source, target = source) => {
    const path = join(destination, target);
    mkdirSync(dirname(path), { recursive: true });
    copyFileSync(join(root, source), path);
  };
  for (const source of [
    "wasm/js/solar.js",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(source);
  if (existsSync(join(root, "target/wasm/solar.wasm")))
    copy("target/wasm/solar.wasm", "excel/src/solar.wasm");
  else console.log("SKIPPED: solar.wasm is not built");
  for (const path of assets.keys())
    if (!existsSync(join(destination, path))) fail(`Missing built manifest resource ${path}`);
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
