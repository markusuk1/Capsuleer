// trace: BRN-0025 REQ-0024 ARC-0009 IMP-0007 BRN-0007 BRN-0010 BRN-0011 BRN-0012 BRN-0013 BRN-0015 BRN-0016 BRN-0019 BRN-0021 BRN-0027 BRN-0030 BRN-0038 REQ-0007 REQ-0010 REQ-0011 REQ-0012 REQ-0014 TST-0007 BRN-0022 BRN-0024 BRN-0028
// Reference execution belongs in this test, never in the Rust checker.
import assert from 'node:assert/strict'
import { readdirSync } from 'node:fs'
import { resolve, join, basename } from 'node:path'
import { pathToFileURL } from 'node:url'
import { spawnSync } from 'node:child_process'

const [binary, schemaDirectory] = process.argv.slice(2)
assert(binary && schemaDirectory, 'usage: differential.mjs CAPC SCHEMA_DIRECTORY')
const root = resolve(schemaDirectory)
const { BASE, VALID, newWorld, load, checkWorld } = await import(pathToFileURL(join(root, 'validate.mjs')))
const schemaCommit = '6fb1701435ec7f34b8a65631bfacb1e0b7eb3e4e'
console.log(`Schema baseline commit: ${schemaCommit}`)

function reference(files) {
  const world = newWorld(), errors = []
  load(files, world, errors)
  errors.push(...checkWorld(world))
  return { accepted: errors.length === 0, errors }
}
function native(args) {
  const result = spawnSync(binary, ['check', '--schemas', root, ...args], { encoding: 'utf8', windowsHide: true })
  assert.ifError(result.error)
  assert.equal(result.signal, null, `capc terminated: ${result.signal}`)
  assert([0, 1].includes(result.status), `capc failed to run: ${result.stderr}`)
  const errors = result.status === 1 ? result.stdout.trim().split('\n').map(line => JSON.parse(line)) : []
  if (result.status === 1) {
    assert(errors.length > 0, 'capc refusal must include a diagnostic')
    for (const error of errors) for (const field of ['phase', 'code', 'capsule', 'path', 'message']) {
      assert.equal(typeof error[field], 'string', `missing diagnostic ${field}`)
    }
  }
  return { accepted: result.status === 0, errors }
}
let checked = 0
function compare(label, expected, actual) {
  checked++
  assert.equal(actual.accepted, expected.accepted,
    `${label}: verdict disagreement after ${checked} checks (stopping at first failure)\n` +
    `validate.mjs: ${JSON.stringify(expected)}\ncapc: ${JSON.stringify(actual)}`)
}

// The valid examples form one shared world. Replace the selected entry in that world rather than duplicating it.
for (const file of VALID) {
  compare(`valid/${basename(file)}`, reference([...BASE, ...VALID.filter(p => p !== file), file]),
    native(['--corpus-entry', file]))
}
for (const file of readdirSync(join(root, 'examples/invalid')).filter(f => f.endsWith('.json') && f !== 'expect.json').sort()) {
  const path = join(root, 'examples/invalid', file)
  compare(`invalid/${file}`, reference([...BASE, ...VALID, path]), native([path]))
}
console.log(`PASS ${checked} corpus verdicts; disagreements: 0; schema baseline: ${schemaCommit}`)
