import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

// Plain-node check (no browser): the Spanish dictionary mirrors the English one, which is keyed by the Chinese source text.
async function load(name, global) {
  const source = await readFile(new URL(`../web/js/${name}`, import.meta.url), 'utf8');
  const prefix = `window.${global} = `;
  const start = source.indexOf(prefix);
  assert.ok(start >= 0, `${name} must assign window.${global}`);
  return JSON.parse(source.slice(start + prefix.length).trim().replace(/;$/, ''));
}

const placeholders = text => (text.match(/\{\d+\}/g) || []).sort();
const cjk = /[\u3400-\u9fff\uf900-\ufaff]/;
const emoji = /[\u{1F300}-\u{1FAFF}\u2328\u23F3\u2600-\u26FF\u2702\u2705\u270F\u2728\u2744\u274C\u2753\u27A1]/u;
const en = await load('i18n_en.js', '__OURANIX_I18N_EN__');
const es = await load('i18n_es.js', '__OURANIX_I18N_ES__');

test('ES exact dictionary has exactly the EN keys, and no CJK or emoji in values', () => {
  assert.deepEqual(Object.keys(es.exact), Object.keys(en.exact));
  for (const [key, value] of Object.entries(es.exact)) {
    assert.equal(typeof value, 'string', key);
    assert.ok(value.trim(), `empty ES value for ${key}`);
    assert.ok(!cjk.test(value) && !emoji.test(value), `CJK/emoji in ES value for ${key}`);
  }
});

test('ES patterns keep the EN regex sources and {N} placeholders', () => {
  assert.equal(es.patterns.length, en.patterns.length);
  es.patterns.forEach(([source, replacement], i) => {
    assert.equal(source, en.patterns[i][0], `pattern #${i} regex`);
    assert.doesNotThrow(() => new RegExp(source), `pattern #${i} compiles`);
    assert.deepEqual(placeholders(replacement), placeholders(en.patterns[i][1]), `pattern #${i} placeholders`);
    assert.ok(!cjk.test(replacement) && !emoji.test(replacement), `pattern #${i} CJK/emoji`);
  });
});

test('ES is actually translated, not a copy of EN', () => {
  const same = Object.keys(en.exact).filter(k => es.exact[k] === en.exact[k]).length;
  assert.ok(same < Object.keys(en.exact).length * 0.05, `${same} entries are identical to EN`);
  assert.equal(es.exact['使用手册'], 'Manual de usuario');
  assert.ok(es.exact['天空预设'] && es.exact['天空预设'] !== en.exact['天空预设']);
});
