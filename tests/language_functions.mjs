// Exercise the checker through its CLI with isolated source and header trees.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, statSync, unlinkSync, writeFileSync } from 'node:fs';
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
// Given two languages lack beta, when writing, then each has its own file.
const gapPath = language => join(root, 'tools/language_gaps', `${language}.txt`);
const header = '# Functions of the C header that this language does not have yet. Write them; add no line.\n';
assert.equal(readFileSync(gapPath('go'), 'utf8'), header + 'beta\n');
assert.equal(readFileSync(gapPath('java'), 'utf8'), header + 'beta\n');
// Given an unchanged language, when writing, then its bytes and metadata stay the same.
const javaBytes = readFileSync(gapPath('java'));
const javaTime = statSync(gapPath('java'), { bigint: true }).mtimeNs;

put('go/api.go', 'func Alpha() {}\nfunc Beta() {}\n');
assert.match(bad(), /go: beta is there: run --write/);
good('--write');
assert.equal(existsSync(gapPath('go')), false);
assert.deepEqual(readFileSync(gapPath('java')), javaBytes);
assert.equal(statSync(gapPath('java'), { bigint: true }).mtimeNs, javaTime);
// Given a completed function, when it regresses, then --write does not restore its gap.
assert.equal(existsSync(gapPath('go')), false);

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
// Given an invalid registry filename, when checking or writing, then an error names it.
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

// Given shared gaps, when each language finishes beta, then their commits merge cleanly.
const gitVersion = spawnSync('git', ['--version'], { encoding: 'utf8' });
if (gitVersion.error?.code === 'ENOENT') {
  console.log('language functions: git merge test skipped (git absent)');
} else {
  assert.equal(gitVersion.status, 0, gitVersion.stderr);
  const gitRoot = mkdtempSync(join(tmpdir(), 'solar-gap-merge-'));
  const git = (...args) => {
    const result = spawnSync('git', [
      '-c', 'user.name=Gap Test', '-c', 'user.email=gap@example.invalid',
      '-c', 'commit.gpgsign=false', '-c', 'core.hooksPath=/dev/null', ...args,
    ], {
      cwd: gitRoot, encoding: 'utf8',
      env: { ...process.env, GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_NOSYSTEM: '1' },
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return result.stdout.trim();
  };
  for (const dir of ['tools', 'capi/include', 'go', 'java']) {
    mkdirSync(join(gitRoot, dir), { recursive: true });
  }
  copyFileSync(resolve('tools/check_language_functions.py'), join(gitRoot, 'tools/check_language_functions.py'));
  const mergePut = (path, text) => writeFileSync(join(gitRoot, path), text);
  const mergeWrite = () => {
    const result = spawnSync('python3', ['-I', join(gitRoot, 'tools/check_language_functions.py'), '--write'], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
  };
  mergePut('capi/include/ricemath_solar.h', 'int rm_solar_gamma(void);\nint rm_solar_beta(void);\nint rm_solar_alpha(void);\n');
  mergePut('go/api.go', 'func Alpha() {}\n');
  mergePut('java/Api.java', 'void alpha() {}\n');
  mergeWrite();
  assert.equal(readFileSync(join(gitRoot, 'tools/language_gaps/go.txt'), 'utf8'), header + 'beta\ngamma\n');
  git('init', '-q');
  git('add', '.');
  git('commit', '-qm', 'Initial test tree');
  const initial = git('rev-parse', 'HEAD');
  git('checkout', '-qb', 'one');
  mergePut('go/api.go', 'func Alpha() {}\nfunc Beta() {}\n');
  mergeWrite();
  assert.equal(readFileSync(join(gitRoot, 'tools/language_gaps/go.txt'), 'utf8'), header + 'gamma\n');
  assert.equal(readFileSync(join(gitRoot, 'tools/language_gaps/java.txt'), 'utf8'), header + 'beta\ngamma\n');
  git('add', '.');
  git('commit', '-qm', 'Complete first language');
  git('checkout', '-qb', 'two', initial);
  mergePut('java/Api.java', 'void alpha() {}\nvoid beta() {}\n');
  mergeWrite();
  git('add', '.');
  git('commit', '-qm', 'Complete second language');
  git('merge', '--no-edit', 'one');
  for (const language of ['go', 'java']) {
    assert.equal(readFileSync(join(gitRoot, 'tools/language_gaps', `${language}.txt`), 'utf8'), header + 'gamma\n');
  }
  // Given a new header function, when writing an existing registry, then no gap is added.
  mergePut('capi/include/ricemath_solar.h', readFileSync(join(gitRoot, 'capi/include/ricemath_solar.h'), 'utf8') + 'int rm_solar_delta(void);\n');
  const result = spawnSync('python3', ['-I', join(gitRoot, 'tools/check_language_functions.py'), '--write'], { encoding: 'utf8' });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /go: delta is absent/);
  assert.match(result.stderr, /java: delta is absent/);
  for (const language of ['go', 'java']) {
    assert.equal(readFileSync(join(gitRoot, 'tools/language_gaps', `${language}.txt`), 'utf8'), header + 'gamma\n');
  }
  console.log('language functions: independent language commits merged without conflict');
}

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
