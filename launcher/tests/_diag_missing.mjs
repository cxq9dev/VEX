import { readFileSync } from 'node:fs'
const read = file => readFileSync(new URL(file, import.meta.url), 'utf8')
const vi = (await import('../src/locales/vi.ts')).default
const settings = read('../src-tauri/src/title.rs')

// Decoupe title.rs en blocs de Setting { ... } et en entrees untested(...).
const blocks = settings.split(/\bSetting \{/).slice(1)
const engine = new Set(['beer_rr', 'exposure', 'nr_intensity', 'nr_structure', 'nr_skin', 'nr_tone', 'panel_opacity', 'rr_mode', 'rr_preset', 'yellow_filter'])

const missingByEngine = new Map() // engine key -> [descriptions]
const missingOther = []           // descriptions manquantes hors moteur
let totalDescriptions = 0

for (const block of blocks) {
  const key = block.match(/key: "([^"]+)"/)?.[1]
  const about = block.match(/about: ("(?:[^"\\]|\\.)*")/)?.[1]
  if (!about) continue
  const desc = JSON.parse(about)
  totalDescriptions++
  if (vi[desc]?.trim()) continue
  if (key && engine.has(key)) {
    if (!missingByEngine.has(key)) missingByEngine.set(key, [])
    missingByEngine.get(key).push(desc)
  } else {
    missingOther.push({ key, desc })
  }
}
// entrees untested(...)
for (const [, keyLit, descLit] of settings.matchAll(/untested\("([^"]+)", "[^"]+", ("(?:[^"\\]|\\.)*")\)/g)) {
  const desc = JSON.parse(descLit)
  totalDescriptions++
  if (vi[desc]?.trim()) continue
  const key = JSON.parse(keyLit)
  if (engine.has(key)) {
    if (!missingByEngine.has(key)) missingByEngine.set(key, [])
    missingByEngine.get(key).push(desc)
  } else {
    missingOther.push({ key, desc })
  }
}

console.log('TOTAL descriptions analysees:', totalDescriptions)
console.log('--- MANQUANTES par cle MOTEUR (10 attendues) ---')
for (const [k, list] of missingByEngine) console.log(k + ' (' + list.length + '): ' + list[0].slice(0, 70))
console.log('NB cles moteur manquantes:', missingByEngine.size)
console.log('--- MANQUANTES HORS MOTEUR (doit etre VIDE si exclusion correcte) ---')
console.log('NB:', missingOther.length)
for (const m of missingOther.slice(0, 20)) console.log('  [' + m.key + '] ' + m.desc.slice(0, 80))
