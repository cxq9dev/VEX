import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const css = readFileSync(new URL('../src/redesign.css', import.meta.url), 'utf8')
const responsiveFooter = css.slice(css.indexOf('/* Keep every footer control'))

function declarations(selector, area = responsiveFooter) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = area.match(new RegExp(`${escaped}\\s*\\{([^}]*)\\}`))
  assert.ok(match, `Missing ${selector}`)
  return match[1]
}

test('actionbar grows and wraps instead of clipping its controls', () => {
  const rules = declarations('.actionbar')
  assert.match(rules, /height:\s*auto;/)
  assert.match(rules, /min-height:\s*var\(--footer-height\);/)
  assert.match(rules, /align-items:\s*center;/)
  assert.match(rules, /flex-wrap:\s*wrap;/)
  assert.match(rules, /padding-block:\s*12px;/)
  assert.match(declarations('.actionbar .foot-status'), /min-width:\s*120px;/)
  assert.match(declarations('.actionbar .shader-progress'), /min-width:\s*160px;/)
})

test('narrow preparation keeps the progress and launch action reachable', () => {
  const narrow = responsiveFooter.slice(responsiveFooter.indexOf('@media (max-width: 660px)'))
  assert.match(narrow, /\.actionbar:has\(#shader-progress:not\(\[hidden\]\)\) \.shader-progress\s*\{[^}]*flex-basis:\s*100%;/)
  const launch = declarations('#play-after-label:not([hidden]) + .launch-group')
  assert.match(launch, /margin-inline-start:\s*auto;/)
})
