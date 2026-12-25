import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const read = file => readFileSync(new URL(file, import.meta.url), 'utf8')
const shell = read('../src/shell.ts')
const actionbar = read('../src/actionbar.ts')

test('main Play prepares shaders first when this session is not ready', () => {
  const launch = shell.match(/case 'hero-play':[\s\S]*?break/)
  assert.ok(launch, 'missing hero/topbar launch handler')
  assert.match(launch[0], /!shadersReady\(\)/)
  assert.match(launch[0], /!state\.runtimeAuto\?\.\active/)
  assert.match(launch[0], /pathsReady\('shaders', state\.pathStates\)/)
  assert.match(launch[0], /launchProcess\('shaders', true\)/)
  assert.match(launch[0], /launchProcess\('play'\)/)
})

test('the menu keeps an explicit immediate-play escape hatch', () => {
  assert.match(actionbar, /Play now \(may stutter\)/)
  assert.match(actionbar, /Prepare & play/)
})
