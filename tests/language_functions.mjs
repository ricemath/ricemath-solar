// Exercise the checker through its CLI with isolated source and header trees.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const root = mkdtempSync(join(tmpdir(), 'solar-language-functions-'));
for (const dir of ['tools', 'capi/include', 'docs', 'go', 'java']) {
  mkdirSync(join(root, dir), { recursive: true });
}
copyFileSync(resolve('tools/check_language_functions.py'), join(root, 'tools/check_language_functions.py'));
const put = (path, text) => writeFileSync(join(root, path), text);
const run = (...args) => spawnSync('python3', ['-I', join(root, 'tools/check_language_functions.py'), ...args], { encoding: 'utf8' });
const good = (...args) => {
  const result = run(...args);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
};
const bad = (...args) => {
  const result = run(...args);
  assert.notEqual(result.status, 0);
  return result.stderr;
};
put('capi/include/ricemath_solar.h', 'int rm_solar_alpha(void);\nint rm_solar_beta(void);\n');
put('java/Api.java', 'void alpha() {}\n');
put('go/api.go', 'func Alpha() {}\n');
mkdirSync(join(root, 'go/tests'));
put('go/tests/helper.go', 'func Beta() {}\n');
put('go/beta_test.go', 'func Beta() {}\n');
assert.match(bad(), /go: beta is absent/);
assert.match(good('--self-test'), /languages: good/);
good('--write');
// Given two languages lack beta, writing creates one sorted file for each language.
const gapPath = language => join(root, 'tools/language_gaps', `${language}.txt`);
const header = '# Functions of the C header that this language does not have yet. Write them; add no line.\n';
assert.equal(readFileSync(gapPath('go'), 'utf8'), header + 'beta\n');
assert.equal(readFileSync(gapPath('java'), 'utf8'), header + 'beta\n');
// Given an unchanged language file, writing preserves its bytes and metadata.
const javaBytes = readFileSync(gapPath('java'));

put('go/api.go', 'func Alpha() {}\nfunc Beta() {}\n');
assert.match(bad(), /go: beta is there: run --write/);
good('--write');
assert.equal(existsSync(gapPath('go')), false);
assert.deepEqual(readFileSync(gapPath('java')), javaBytes);
// Given an empty list after completion, --write never restores a regressed function.

put('go/api.go', 'func Alpha() {}\n');
assert.match(bad('--write'), /go: beta is absent/);
put('docs/language-coverage.md', '| language | function | reason |\n| go | beta | later |\n');
assert.match(bad(), /this is no reason: later/);
put('docs/language-coverage.md', '| language | function | reason |\n| go | beta | the name is Other |\n');
good();
put('go/api.go', 'func Alpha() {}\nfunc Beta() {}\n');
assert.match(bad(), /the exception is not necessary/);
put('java/Api.java', 'void alpha() {}\nvoid beta() {}\n');
assert.match(bad(), /java: beta is there: run --write/);
put('docs/language-coverage.md', '');
good('--write');
// Given an unknown language filename or the obsolete registry, both modes fail.
for (const filename of ['unknown.txt', 'go.md']) {
  put(`tools/language_gaps/${filename}`, header + 'beta\n');
  assert.match(bad(), /unknown language gap file/);
  assert.match(bad('--write'), /unknown language gap file/);
  unlinkSync(join(root, 'tools/language_gaps', filename));
}
put('tools/language_gaps.txt', 'beta: go\n');
for (const mode of [[], ['--write']]) {
  const error = bad(...mode);
  assert.match(error, /git rm tools\/language_gaps.txt/);
  assert.match(error, /python3 -I tools\/check_language_functions.py --write/);
}
unlinkSync(join(root, 'tools/language_gaps.txt'));
put('capi/include/ricemath_solar.h', '/* int rm_solar_comment(void); */\n#define rm_solar_macro(x) (x)\nint rm_solar_alpha(void);\nint rm_solar_beta(void);\n');
good();
// Compile tiny local libraries to test both directions of the ABI comparison.
put('symbols.c', 'int rm_solar_alpha(void) { return 0; }\nint rm_solar_extra(void) { return 0; }\n');
const library = join(root, 'symbols.so');
const compile = () => {
  const result = spawnSync('cc', ['-shared', '-fPIC', join(root, 'symbols.c'), '-o', library], { encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr);
};
compile();
const mismatch = bad('--exports', library);
assert.match(mismatch, /rm_solar_beta is in the header and not in the library/);
assert.match(mismatch, /rm_solar_extra is in the library and not in the header/);
put('symbols.c', 'int rm_solar_alpha(void) { return 0; }\nint rm_solar_beta(void) { return 0; }\n');
compile();
good('--exports', library);

// A broken missing-function diagnostic must make the self-test name the victim.
const selfTest = spawnSync('python3', ['-I', '-c', `
import runpy
import sys
module = runpy.run_path(sys.argv[1])
self_test = module["self_test"]
self_test.__globals__["check"] = lambda lost, rows, gaps: []
assert self_test(["alpha"], {"go": {"alpha"}}) == [
    "self-test: go: the absent function alpha was not found"
]
`, join(root, 'tools/check_language_functions.py')], { encoding: 'utf8' });
assert.equal(selfTest.status, 0, selfTest.stderr);
console.log('language functions: CLI regression tests passed');
