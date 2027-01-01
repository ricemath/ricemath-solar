// Given the output of wasm/build-npm.sh, when wasm/js is packed with npm pack and the tarball is
// installed offline into a temporary folder, then @ricemath/solar loads its own .wasm with load(),
// load(bytes) still works, and one result has the bits of the recorded fixture results.
// Run: node --test wasm/tests/package.mjs (from any folder; Node 22 or later, npm on PATH).
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {existsSync} from "node:fs";
import {mkdir, mkdtemp, readFile, rm, writeFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {after, before, test} from "node:test";
import {fileURLToPath, pathToFileURL} from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const packageDir = join(root, "wasm", "js");
const manifest = JSON.parse(await readFile(join(packageDir, "package.json"), "utf8"));
const run = (command, args, cwd) => execFileSync(command, args, {cwd, encoding: "utf8", maxBuffer: 1 << 30, stdio: ["ignore", "pipe", "inherit"]});

/** @type {string} */ let work;
/** @type {{files: {path: string}[], filename: string}} */ let packed;
/** @type {string} */ let installed;

before(async () => {
  if (!existsSync(join(packageDir, "solar.wasm"))) {
    run("bash", [join(root, "wasm", "build-npm.sh")], root);
  }
  work = await mkdtemp(join(tmpdir(), "ricemath-solar-npm-"));
  [packed] = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], packageDir));
  const app = join(work, "app");
  await mkdir(app);
  await writeFile(join(app, "package.json"), JSON.stringify({name: "package-test", private: true, type: "module"}));
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, packed.filename)], app);
  installed = createRequire(join(app, "index.js")).resolve("@ricemath/solar");
});

after(async () => { if (work) await rm(work, {recursive: true, force: true}); });

test("build-npm.sh output is in wasm/js", () => {
  for (const file of ["solar.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert(existsSync(join(packageDir, file)), `wasm/js/${file} exists`);
  }
});

test("npm package licence files and NOTICE match the root files", async () => {
  const extract = join(work, "licence-extract");
  await mkdir(extract);
  run("tar", ["-xzf", join(work, packed.filename), "-C", extract], work);
  for (const file of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.deepEqual(
      await readFile(join(extract, "package", file)),
      await readFile(join(root, file)),
      `${file} in npm package matches the root file`,
    );
  }
});

test("package.json is publishable and matches the root crate version", async () => {
  assert.equal("private" in manifest, false);
  const cargo = await readFile(join(root, "Cargo.toml"), "utf8");
  assert.equal(manifest.version, /^version = "([^"]+)"$/mu.exec(cargo)?.[1]);
  assert.deepEqual([...manifest.files].sort(),
    ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "README.md", "number-form-exclusions.md", "number-forms.d.ts", "number-forms.js", "solar.d.ts", "solar.js", "solar.wasm"]);
});

// Given the root Cargo.toml, when package.json is read, then repository, homepage, bugs and keywords name the
// repository of the root Cargo.toml, and the version equals the root Cargo.toml version.
test("package.json names the repository of the root Cargo.toml", async () => {
  const cargo = await readFile(join(root, "Cargo.toml"), "utf8");
  const repository = /^repository = "([^"]+)"$/mu.exec(cargo)?.[1];
  assert(repository, "root Cargo.toml has a repository field");
  assert.equal(manifest.repository?.url, `git+${repository}.git`, "repository.url must be git+ root Cargo.toml repository + .git");
  assert.equal(manifest.repository?.directory, "wasm/js", "repository.directory must be wasm/js");
  assert(manifest.homepage?.startsWith(repository), "homepage must start with the root Cargo.toml repository");
  assert(manifest.bugs?.url?.startsWith(repository), "bugs.url must start with the root Cargo.toml repository");
  assert(Array.isArray(manifest.keywords) && manifest.keywords.length > 0, "keywords must be a non-empty list");
  assert.equal(manifest.version, /^version = "([^"]+)"$/mu.exec(cargo)?.[1], "version must equal the root Cargo.toml version");
});

// Given the packed tarball, when its files are read, then no file contains the text ricemath-solar-rust.
test("no packed file contains the text ricemath-solar-rust", async () => {
  const extract = join(work, "extract");
  await mkdir(extract);
  run("tar", ["-xzf", join(work, packed.filename), "-C", extract], work);
  for (const file of packed.files) {
    const text = await readFile(join(extract, "package", file.path), "utf8").catch(() => "");
    assert(!text.includes("ricemath-solar-rust"), `${file.path} must not name ricemath-solar-rust`);
  }
});

test("the tarball lists the .wasm file and nothing outside the files list", () => {
  const paths = packed.files.map((file) => file.path).sort();
  assert(paths.includes("solar.wasm"), "tarball has solar.wasm");
  assert.deepEqual(paths, [...manifest.files, "package.json"].sort());
});

test("load() with no argument and load(bytes) give the recorded result", async () => {
  const {load} = await import(pathToFileURL(installed).href);
  const results = process.env.RICEMATH_SOLAR_RESULTS ?? join(root, "target", "wasm", "fixture_results.tsv");
  const text = existsSync(results) ? await readFile(results, "utf8")
    : run("cargo", ["run", "--offline", "--quiet", "-p", "ricemath-solar-wasm", "--example", "fixture_results"], root);
  const record = text.split("\n").map((line) => line.split("\t"))
    .find((c) => c[0] === "R" && c[1] === "f64" && c[6] === "0" && c[5] !== "-" && !c[5].includes(","));
  assert(record, "a scalar f64 record with status 0");
  const view = new DataView(new ArrayBuffer(8));
  const fromHex = (hex) => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
  const toHex = (value) => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, "0"); };
  const args = record[4] === "-" ? [] : record[4].split(",").map(fromHex);

  const packaged = await load();
  const name = packaged.functionNames[Number(record[2])];
  assert.equal(toHex(packaged.f64.call(name, args)), record[5], `${name} ${record[3]} through load()`);

  const fromBytes = await load(await readFile(join(installed, "..", "solar.wasm")));
  assert.equal(toHex(fromBytes.f64.call(name, args)), record[5], `${name} ${record[3]} through load(bytes)`);
  assert.equal(fromBytes.version, packaged.version);
});
