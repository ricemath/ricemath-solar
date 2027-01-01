// Given the final named language gaps, when parity is checked, then each has an API or a documented technical reason.
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
const requested = {
  ada: ['call', 'call_stats', 'function_id', 'panel_energy_day', 'stats_merge'],
  cobol: ['call_stats', 'function_id', 'stats_merge'],
  csharp: ['panel_energy_day'],
  excel: ['call_stats', 'function_id', 'stats_merge'],
  'excel-xll': ['call_stats', 'function_id', 'stats_merge', 'version'],
};
const result = spawnSync('python3', ['-I', 'tools/check_language_functions.py'], { encoding: 'utf8' });
assert.equal(result.status, 0, result.stderr);
for (const [language, names] of Object.entries(requested)) {
  const path = `tools/language_gaps/${language}.txt`;
  const gaps = existsSync(path) ? readFileSync(path, 'utf8').split('\n') : [];
  for (const name of names) assert.ok(!gaps.includes(name), `${language}: ${name} remains absent`);
}
console.log('last language functions: all 16 resolved');
