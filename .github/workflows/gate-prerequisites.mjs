import assert from "node:assert/strict";
import {
  existsSync,
  readdirSync,
  mkdtempSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
  chmodSync,
  rmSync,
  symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync(
  resolve(import.meta.dirname, "../../tools/gate.sh"),
  "utf8",
);
const tools = gate
  .match(/^require_tools ([\s\S]*?)\n\n/m)[1]
  .replace(/\\\n/g, " ")
  .replace(/"\$\{proof_tools\[@\]\}"/, "")
  .trim()
  .split(/\s+/);
const targets = [
  "aarch64-unknown-linux-gnu",
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];

function sandbox(t) {
  const root = mkdtempSync(join(tmpdir(), "solar-gate-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  return root;
}

function runGate(
  t,
  {
    missingTool,
    missingTarget,
    missingPackage,
    rustupFails,
    failure,
    spark = false,
    wrapper = false,
  } = {},
) {
  const root = sandbox(t);
  const bin = join(root, "bin");
  mkdirSync(bin);
  mkdirSync(join(root, "tools"));
  writeFileSync(join(root, "tools/gate.sh"), gate);
  mkdirSync(join(root, "ada/src"), { recursive: true });
  writeFileSync(
    join(root, "ada/src/probe.ads"),
    spark ? "with SPARK_Mode => On\n" : "-- no SPARK units\n",
  );
  mkdirSync(join(root, "tools/ci"));
  writeFileSync(
    join(root, "tools/ci/package_test.sh"),
    readFileSync(
      resolve(import.meta.dirname, "../../tools/ci/package_test.sh"),
    ),
  );
  const packages = join(root, ".local/share/ricemath-js-tools/node_modules");
  for (const name of ["@types/node", "typescript-eslint"]) {
    if (name !== missingPackage)
      mkdirSync(join(packages, name), { recursive: true });
  }
  for (const name of [...tools, ...(spark ? ["gnatprove"] : [])]) {
    if ([missingTool].flat().includes(name)) continue;
    if (name === "grep") {
      symlinkSync("/usr/bin/grep", join(bin, name));
      continue;
    }
    let body = "exit 0";
    if (name === "cargo") {
      body = `case "$*" in
  'fmt --version'|'clippy --version') exit 0 ;;
esac
echo 'unexpected cargo invocation' >&2
exit 73`;
    }
    if (name === "rustup") {
      body = rustupFails
        ? "exit 9"
        : `printf '%s\\n' ${targets.filter((x) => x !== missingTarget).join(" ")}`;
    }
    if (name === failure?.tool) {
      body = `if [ "$*" = '${failure.args}' ]; then exit 9; fi\n${body}`;
    }
    const location =
      wrapper && name === "gnatcheck"
        ? join(root, ".local/opt/gnatcheck/gate-bin", name)
        : join(bin, name);
    if (wrapper && name === "gnatcheck")
      mkdirSync(join(location, ".."), { recursive: true });
    writeFileSync(location, `#!/bin/sh\n${body}\n`);
    chmodSync(location, 0o755);
  }
  return spawnSync("/bin/bash", ["tools/gate.sh"], {
    cwd: root,
    env: { HOME: root, PATH: bin },
    encoding: "utf8",
    timeout: 5000,
  });
}

function assertFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

test("all missing tools are reported before the first gate step", (t) => {
  const result = runGate(t, { missingTool: ["gcc", "node", "perl"] });
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  for (const name of ["gcc", "node", "perl"])
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
  assert.doesNotMatch(result.stdout, /== /);
});

for (const name of tools) {
  test(`missing tool ${name} fails before cargo`, (t) => {
    assertFailure(runGate(t, { missingTool: name }), name);
  });
}
for (const name of targets) {
  test(`missing target ${name} fails before cargo`, (t) => {
    assertFailure(runGate(t, { missingTarget: name }), `Rust target ${name}`);
  });
}
test("missing gprbuild fails the Ada gate prerequisite", (t) => {
  const start = gate.indexOf(
    'step "Ada: build with warnings as errors (ada/)"',
  );
  const end = gate.indexOf('step "Fortran:', start);
  assert.ok(start >= 0 && end > start, "Ada gate section must be present");
  const root = sandbox(t);
  const bin = join(root, "bin");
  mkdirSync(bin);
  const script = `set -euo pipefail\nstep() { :; }\n${gate.slice(gate.indexOf("missing_tool()"), gate.indexOf("list_installed_targets()"))}\n${gate.slice(start, end)}`;
  const result = spawnSync("/bin/bash", ["-c", script], {
    cwd: resolve(import.meta.dirname, "../.."),
    env: { HOME: root, PATH: bin },
    encoding: "utf8",
    timeout: 5000,
  });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout + result.stderr, /gprbuild/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
});
test("rustup failure is diagnosed", (t) => {
  assertFailure(
    runGate(t, { rustupFails: true }),
    "rustup target list --installed",
  );
});
for (const [tool, args, message] of [
  ["perl", "-MFFI::Platypus -e1", "Perl module FFI::Platypus"],
  ["perl", "-MTest2::V0 -e1", "Perl module Test2::V0"],
  ["python3", "-c import pytest", "Python module pytest"],
  ["Rscript", "-e library(testthat)", "R package testthat"],
  ["cargo", "fmt --version", "Rust component rustfmt"],
  ["cargo", "clippy --version", "Rust component clippy"],
  ["python3", "-c import venv", "Python module venv"],
  ["python3", "-c import pip", "Python module pip"],
  ["Rscript", "-e library(codetools)", "R package codetools"],
  ["php", '-r exit(extension_loaded("ffi") ? 0 : 1);', "PHP extension ffi"],
  ["gprls", "-P aunit", "Ada project aunit"],
]) {
  test(message, (t) =>
    assertFailure(runGate(t, { failure: { tool, args } }), message),
  );
}
for (const name of ["@types/node", "typescript-eslint"]) {
  test(`missing JavaScript package ${name} fails`, (t) => {
    assertFailure(
      runGate(t, { missingPackage: name }),
      `JavaScript package ${name}`,
    );
  });
}

test("gate has valid Bash syntax", () => {
  const result = spawnSync("/bin/bash", ["-n", "-c", gate], {
    encoding: "utf8",
    timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

test("complete prerequisites reach the normal gate", (t) => {
  const result = runGate(t);
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

test("gnatcheck in its wrapper folder satisfies the preflight", (t) => {
  const result = runGate(t, { wrapper: true });
  assert.equal(result.status, 73, result.stdout + result.stderr);
});

test("SPARK units require gnatprove", (t) => {
  assertFailure(
    runGate(t, { spark: true, missingTool: "gnatprove" }),
    "gnatprove",
  );
});

test("Python modules maturin and build are not prerequisites", (t) => {
  for (const module of ["maturin", "build"]) {
    const result = runGate(t, {
      failure: { tool: "python3", args: `-c import ${module}` },
    });
    assert.equal(result.status, 73, result.stdout + result.stderr);
  }
});

for (const [path, name] of [
  ["kotlin/gate.sh", "kotlinc"],
  ["php/gate.sh", "php"],
  ["swift/gate.sh", "swift"],
  ["vb/gate.sh", "dotnet"],
  ["csharp/pack.sh", "dotnet"],
  ["tools/python/wheel_step.sh", "maturin"],
]) {
  test(`${path} fails when ${name} is absent`, (t) => {
    const root = sandbox(t);
    symlinkSync("/usr/bin/dirname", join(root, "dirname"));
    const result = spawnSync("/bin/bash", [join(repository, path)], {
      env: { HOME: root, PATH: root },
      encoding: "utf8",
      timeout: 5000,
    });
    assertFailure(result, name);
  });
}

test("called gate scripts contain no missing-tool skips and have valid Bash syntax", () => {
  const paths = ["tools", "kotlin", "php", "swift", "vb", "csharp", "cobol"];
  for (const folder of paths) {
    for (const entry of readdirSync(join(repository, folder), {
      recursive: true,
    })) {
      if (!entry.endsWith(".sh")) continue;
      const path = join(repository, folder, entry);
      const text = readFileSync(path, "utf8");
      assert.doesNotMatch(text, /SKIPPED/, path);
      const result = spawnSync("/bin/bash", ["-n", path], {
        encoding: "utf8",
        timeout: 5000,
      });
      assert.equal(result.status, 0, result.stderr);
    }
  }
});

test("lint checker reports a missing ruff instead of passing", (t) => {
  const root = sandbox(t);
  const python = spawnSync(
    "python3",
    ["-c", "import sys; print(sys.executable)"],
    { encoding: "utf8" },
  );
  assert.equal(python.status, 0, python.stderr);
  const result = spawnSync(
    python.stdout.trim(),
    ["-I", "tools/lint/check_lints.py"],
    {
      cwd: repository,
      env: { HOME: root, PATH: root },
      encoding: "utf8",
      timeout: 5000,
    },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stdout + result.stderr, /MISSING TOOL: ruff/);
});

function checkWorkflow(t, contents) {
  const root = sandbox(t);
  if (contents !== undefined) {
    mkdirSync(join(root, ".github/workflows"), { recursive: true });
    writeFileSync(join(root, ".github/workflows/ci.yml"), contents);
  }
  const match = gate.match(/<<'WORKFLOW_PINS'\n([\s\S]*?)\nWORKFLOW_PINS/);
  assert.ok(match, "gate must contain the workflow pin check");
  return spawnSync(process.execPath, ["--input-type=module", "-e", match[1]], {
    cwd: root,
    encoding: "utf8",
    timeout: 5000,
  });
}
for (const [name, contents, status] of [
  ["no workflow directory", undefined, 0],
  ["no workflow files", "", 0],
  ["unpinned action", "    - uses: actions/checkout@v4\n", 1],
  ["pinned action", `    - uses: actions/checkout@${"a".repeat(40)} # v4\n`, 0],
  [
    "pinned nested action",
    `      uses: owner/repo/path@${"B".repeat(40)} # v1\n`,
    0,
  ],
  [
    "missing tag comment",
    `    - uses: actions/checkout@${"a".repeat(40)}\n`,
    1,
  ],
  ["long hash", `    - uses: actions/checkout@${"a".repeat(41)} # v4\n`, 1],
  ["short hash", "    - uses: actions/checkout@abc123 # v4\n", 1],
]) {
  test(`workflow pins: ${name}`, (t) => {
    const result = checkWorkflow(t, contents);
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status !== 0)
      assert.match(
        result.stderr,
        /action must use a full commit hash and tag comment/,
      );
  });
}

test("tool and target skips are absent from the gate body", () => {
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b|perl_tests_ready/);
  assert.doesNotMatch(gate, /SKIPPED/);
  assert.equal(
    (gate.match(/^  rustup target list --installed/gm) ?? []).length,
    1,
  );
});

function checkRelease(t, mutate = () => {}) {
  const match = gate.match(/<<'RELEASE_FILES'\n([\s\S]*?)\nRELEASE_FILES/);
  assert.ok(match, "gate must contain the release file check");
  const root = sandbox(t);
  const source = resolve(import.meta.dirname, "../..");
  const files = {
    "CITATION.cff": readFileSync(join(source, "CITATION.cff"), "utf8"),
    ".zenodo.json": readFileSync(join(source, ".zenodo.json"), "utf8"),
  };
  mutate(files);
  for (const [name, content] of Object.entries(files))
    writeFileSync(join(root, name), content);
  return spawnSync("python3", ["-I", "-c", match[1]], {
    cwd: root,
    encoding: "utf8",
    timeout: 5000,
  });
}

test("release files: real metadata passes with empty owner fields", (t) => {
  const result = checkRelease(t);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const [name, mutate] of [
  ["CITATION.cff doi", (files) => (files["CITATION.cff"] += 'doi: "filled"\n')],
  [
    "CITATION.cff orcid",
    (files) => (files["CITATION.cff"] += '  orcid: "filled"\n'),
  ],
  [
    "CITATION.cff date-released",
    (files) => (files["CITATION.cff"] += 'date-released: "filled"\n'),
  ],
  ...["doi", "publication_date", "orcid", "title", "license"].map((field) => [
    `.zenodo.json ${field}`,
    (files) => {
      const data = JSON.parse(files[".zenodo.json"]);
      if (field === "orcid") data.creators[0].orcid = "filled";
      else data[field] = "filled";
      files[".zenodo.json"] = JSON.stringify(data);
    },
  ]),
  ["invalid JSON", (files) => (files[".zenodo.json"] = "{")],
  [
    "CITATION.cff version",
    (files) =>
      (files["CITATION.cff"] = files["CITATION.cff"].replace("1.2.0", "1.1.0")),
  ],
]) {
  test(`release files reject ${name}`, (t) => {
    const result = checkRelease(t, mutate);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test("gate rejects retired macOS runners in workflow files", () => {
  // The gate must scan .github/workflows for macos-13 and macos-14 and fail on them.
  const gate = readFileSync(
    join(import.meta.dirname, "..", "..", "tools", "gate.sh"),
    "utf8",
  );
  assert.match(gate, /RETIRED_RUNNERS/);
  assert.match(gate, /\\bmacos-1\[34\]\\b/);
  for (const name of ["wheels.yml", "ci.yml"]) {
    const workflow = readFileSync(join(import.meta.dirname, name), "utf8");
    assert.doesNotMatch(workflow, /\bmacos-1[34]\b/, name);
  }
});

test("release workflow runs setup, prerequisite tests and the gate", (t) => {
  const workflow = readFileSync(join(import.meta.dirname, "ci.yml"), "utf8");
  const pins = checkWorkflow(t, workflow);
  assert.ifError(pins.error);
  assert.equal(pins.status, 0, pins.stderr);
  assert.match(workflow, /^name: gate$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m,
  );
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n/m);
  assert.doesNotMatch(workflow, /rustup|setup-node|setup-go|apt-get/);
  const commands = [...workflow.matchAll(/^      - run: (.+)$/gm)].map(
    (m) => m[1],
  );
  assert.deepEqual(commands, [
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ]);
});

const repository = resolve(import.meta.dirname, "../..");
let repositoryList;
function packageList() {
  if (repositoryList === undefined) {
    const result = spawnSync(
      "cargo",
      ["package", "--list", "--allow-dirty", "--offline"],
      { cwd: repository, encoding: "utf8", timeout: 50000 },
    );
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    repositoryList = result.stdout.split("\n").filter((line) => line !== "");
  }
  return repositoryList;
}

function checkPackage(t, lines, status = 0) {
  const match = gate.match(/<<'CRATE_PACKAGE'\n([\s\S]*?)\nCRATE_PACKAGE/);
  assert.ok(match, "gate must contain the crates.io package check");
  const root = sandbox(t);
  const bin = join(root, "bin");
  mkdirSync(bin);
  writeFileSync(join(root, "list.txt"), lines.map((l) => `${l}\n`).join(""));
  writeFileSync(
    join(bin, "cargo"),
    `#!/bin/sh\ncat "${join(root, "list.txt")}"\nexit ${status}\n`,
  );
  chmodSync(join(bin, "cargo"), 0o755);
  return spawnSync("python3", ["-I", "-c", match[1]], {
    cwd: root,
    encoding: "utf8",
    env: { HOME: root, PATH: `${bin}:${process.env.PATH}` },
    timeout: 5000,
  });
}

test("crates.io package: the list of this repository passes", (t) => {
  const result = checkPackage(t, packageList());
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(
    result.stdout,
    /^crates\.io package: \d+ files, archive \d+ bytes$/m,
  );
});

test("crates.io package: an extra path fails and is named", (t) => {
  const result = checkPackage(t, [...packageList(), "tools/gate.sh"]);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: path tools\/gate\.sh/);
});

test("crates.io package: a list without LICENSE-MIT fails", (t) => {
  const lines = packageList().filter((line) => line !== "LICENSE-MIT");
  const result = checkPackage(t, lines);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required file LICENSE-MIT/);
});

test("crates.io package: a failing cargo fails", (t) => {
  const result = checkPackage(t, packageList(), 1);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseTokenForm(workflow) {
  // Trusted publishing: no stored secret anywhere in the file.
  assert.doesNotMatch(workflow, /secrets\./);
  const at = workflow.indexOf("\n  publish-crate:\n");
  assert.ok(at > 0, "job publish-crate is missing");
  const check = workflow.slice(0, at);
  const publish = workflow.slice(at);
  assert.doesNotMatch(check, /id-token/);
  assert.match(publish, /^      id-token: write$/m);
  // The token comes only from the auth step, in the one step that publishes.
  assert.equal(
    (workflow.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length,
    1,
    "CARGO_REGISTRY_TOKEN must occur once",
  );
  assert.match(
    publish,
    /^      - run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m,
  );
}

test("release.yml publishes from a v tag by trusted publishing only", (t) => {
  const workflow = readFileSync(
    join(import.meta.dirname, "release.yml"),
    "utf8",
  );
  const pins = checkWorkflow(t, workflow);
  assert.ifError(pins.error);
  assert.equal(pins.status, 0, pins.stderr);
  assert.match(workflow, /^name: release$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n\nenv:/m,
  );
  assert.equal((workflow.match(/^on:/gm) ?? []).length, 1);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  checkReleaseTokenForm(workflow);
  const at = workflow.indexOf("\n  publish-crate:\n");
  const check = workflow.slice(workflow.indexOf("\n  check:\n"), at);
  const publish = workflow.slice(at);
  assert.match(publish, /^    needs: check$/m);
  assert.match(
    publish,
    /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m,
  );
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /id: exists/);
  assert.equal(
    (publish.match(/if: steps\.exists\.outputs\.found == 'false'/g) ?? [])
      .length,
    3,
  );
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-prerequisites/);
});

test("release.yml stored secret, id-token in check, or no environment fails the check", () => {
  const workflow = readFileSync(
    join(import.meta.dirname, "release.yml"),
    "utf8",
  );
  const secretToken = workflow.replace(
    "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}",
    "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
  );
  assert.notEqual(secretToken, workflow);
  assert.throws(() => checkReleaseTokenForm(secretToken));
  const idInCheck = workflow.replace(
    "    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout",
    "    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n      - uses: actions/checkout",
  );
  assert.notEqual(idInCheck, workflow);
  assert.throws(() => checkReleaseTokenForm(idInCheck));
  const noEnvironment = workflow.replace("    environment: crates-io\n", "");
  assert.notEqual(noEnvironment, workflow);
  assert.throws(() => {
    const at = noEnvironment.indexOf("\n  publish-crate:\n");
    assert.match(noEnvironment.slice(at), /^    environment: crates-io$/m);
  });
});

test("runner setup has valid Bash syntax", () => {
  const result = spawnSync(
    "/bin/bash",
    ["-n", join(import.meta.dirname, "gate-setup.sh")],
    {
      encoding: "utf8",
      timeout: 5000,
    },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

const setup = readFileSync(join(import.meta.dirname, "gate-setup.sh"), "utf8");
const ci = readFileSync(join(import.meta.dirname, "ci.yml"), "utf8");
const installers = [
  /\bapt(?:-get)?\s+(?:-\S+\s+)*install\b/,
  /\bnpm\s+install\b/,
  /\bpip3?\s+install\b/,
  /\bgo\s+install\b/,
  /\brustup\b/,
  /\bcurl\b/,
  /\bwget\b/,
  /\bsudo\b/,
];
test("gate-setup.sh installs no tool", () => {
  for (const pattern of installers)
    assert.doesNotMatch(setup, pattern, `gate-setup.sh matches ${pattern}`);
});
test("gate job uses the shared gate image by its sha256 digest", () => {
  assert.match(
    ci,
    /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$/m,
  );
});
test("gate job checkout has fetch-depth 0", () => {
  assert.match(
    ci,
    /^      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0$/m,
  );
});
test("gate job marks the workspace as a safe directory", () => {
  assert.match(
    ci,
    /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m,
  );
});
test("setup fetches every tracked Cargo.lock", () => {
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(
    setup,
    /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/,
  );
});

test("release files allow explicitly empty CFF owner fields", (t) => {
  const result = checkRelease(t, (files) => {
    files["CITATION.cff"] += 'orcid: ""\ndoi: ""\ndate-released: ""\n';
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("wheel workflow builds and publishes only on a py-v tag", () => {
  // Preserve the deleted Python workflow test with the platform template build command.
  const text = readFileSync(join(import.meta.dirname, "wheels.yml"), "utf8");
  assert.match(text, /maturin build --release --locked/);
  assert.doesNotMatch(text, /cibuildwheel|secrets\./);
  assert.deepEqual(
    new Set([...text.matchAll(/name: ([a-z0-9_-]+), os:/g)].map((m) => m[1])),
    new Set([
      "linux-x86_64",
      "linux-aarch64",
      "linux-i686",
      "musllinux-x86_64",
      "musllinux-aarch64",
      "macos-x86_64",
      "macos-arm64",
      "windows-x64",
      "windows-arm64",
    ]),
  );
  assert.ok(text.includes('tags: ["py-v*"]'));
  assert.ok(text.includes("startsWith(github.ref, 'refs/tags/py-v')"));
  assert.ok(text.includes("https://pypi.org/p/pyrmathsolar"));
  assert.equal(text.match(/id-token: write/g)?.length, 1);
  assert.ok(text.indexOf("id-token: write") > text.indexOf("  publish:"));
  assert.equal(text.match(/\.\.\/python\/tests\/test_replay\.py/g)?.length, 3);
  // The extra jobs are named extra-* and are not in the publish job (it takes wheels-* only).
  assert.ok(text.includes("name: extra-sdist"));
  assert.ok(text.includes("name: extra-freethreaded-"));
  assert.ok(text.includes("--no-default-features --features free-threaded"));
  assert.doesNotMatch(text, /catalog|ricemath.roots|pyrmathroots/);
});

test("Python package uses maturin and documents the compiled module", () => {
  // Preserve the deleted wheel test's package and documentation checks.
  const project = readFileSync(
    join(repository, "python/pyproject.toml"),
    "utf8",
  );
  for (const setting of [
    'build-backend = "maturin"',
    'bindings = "pyo3"',
    'module-name = "pyrmathsolar._native_pyo3"',
    'manifest-path = "pyo3/Cargo.toml"',
    '"pyo3/extension-module"',
  ])
    assert.ok(project.includes(setting), setting);
  assert.match(project, /requires\s*=\s*\["maturin/);
  assert.doesNotMatch(project, /\[tool\.setuptools/);
  assert.ok(!existsSync(join(repository, "python/setup.py")));
  const docs = readFileSync(join(repository, "docs/python.md"), "utf8").replace(
    /\s+/g,
    " ",
  );
  for (const text of [
    "The wheel uses the compiled module",
    "`pyrmathsolar._native_pyo3`",
    "Call overhead:",
    "ctypes",
    "pyo3",
  ])
    assert.ok(docs.includes(text), text);
});

test("platform workflows remain local and portable", () => {
  for (const name of readdirSync(import.meta.dirname).filter((n) =>
    /\.ya?ml$/.test(n),
  )) {
    const text = readFileSync(join(import.meta.dirname, name), "utf8");
    assert.doesNotMatch(text, /uses:\s*[^\s]+\/\.github\/workflows\//, name);
    assert.doesNotMatch(
      text,
      /\bmacos-1[34]\b|-march=native|target-cpu=native/,
      name,
    );
  }
});

test("wheel feature retains every scenario and its replacement test", () => {
  // Keep the scenario coverage check after moving the deleted test module's checks.
  const feature = readFileSync(
    join(repository, "python/tests/features/pyo3_wheel.feature"),
    "utf8",
  );
  const replay = readFileSync(
    join(repository, "python/tests/test_replay.py"),
    "utf8",
  );
  const scenarios = [
    ["wheel uses the pyo3 module", "test_wheel_uses_the_pyo3_module"],
    [
      "replay through pyo3 has equal bits",
      "test_replay_through_pyo3_has_equal_bits",
    ],
    ["wheel holds both layers", "test_wheel_holds_both_layers"],
    [
      "installed layers have the same public names",
      "test_installed_layers_have_the_same_public_names",
    ],
  ];
  for (const [, name] of scenarios)
    assert.ok(replay.includes(`def ${name}()`), name);
  assert.deepEqual(
    [...feature.matchAll(/^\s*Scenario: (.+?)\s*$/gm)].map((m) => m[1]).sort(),
    [
      ...scenarios.map(([name]) => name),
      "pyproject uses maturin",
      "workflow builds and publishes only on a py-v tag",
      "docs describe the compiled module",
    ].sort(),
  );
});
