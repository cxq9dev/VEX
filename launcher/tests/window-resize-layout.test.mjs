import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const read = file => readFileSync(new URL(file, import.meta.url), 'utf8')
const shell = read('../src/shell.ts')
const scale = read('../src/scale.ts')
const main = read('../src/main.ts')
const css = read('../src/redesign.css')

test('resize fitting is deferred until the window size settles', () => {
  assert.match(shell, /function scheduleFitShell\(\)/)
  assert.match(shell, /window\.addEventListener\('resize', scheduleFitShell\)/)
  assert.ok((shell.match(/scheduleFitShell/g) ?? []).length >= 3)
  assert.doesNotMatch(shell, /window\.addEventListener\('resize', fitShell\)/)
  // Zoom must not change on resize: it applies at startup or immediately
  // when the user picks a size, never mid-resize.
  assert.doesNotMatch(scale, /applyUiScaleSoon/)
  assert.doesNotMatch(main, /applyUiScaleSoon/)
  assert.match(main, /window\.addEventListener\('resize', \(\) => \{\s*void syncWindowMaxState\(\)/s)
})

test('compact header modes never resize the brand or the primary tabs', () => {
  assert.doesNotMatch(css, /\.top\.compact-links \.nv/)
  assert.doesNotMatch(css, /\.top\.compact-links \.brand/)
  assert.doesNotMatch(css, /\.top\.icon-links \.nv/)
  assert.doesNotMatch(css, /\.top\.icon-links \.brand b/)
})

test('tab marks do not transition while the window is resizing', () => {
  const rule = css.match(/\.app-frame\.is-resizing[^{]*\{([^}]*)\}/s)
  assert.ok(rule, 'missing is-resizing slab rule')
  assert.match(rule[1], /transition:\s*none;/)
  assert.match(shell, /classList\.add\('is-resizing'\)/)
  assert.match(shell, /classList\.remove\('is-resizing'\)/)
})
