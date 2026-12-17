import { test } from 'node:test'
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, mkdirSync, readFileSync, copyFileSync, writeFileSync, rmSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'

test('versión del tag y contrato del manifiesto nativo', t => {
  const cwd = mkdtempSync(join(tmpdir(), 'dbdrawer-release-'))
  t.after(() => rmSync(cwd, { recursive: true, force: true }))
  const run = (script, tag) => spawnSync(process.execPath, [resolve('tools', script)], {
    cwd, env: { ...process.env, GITHUB_ENV: join(cwd, 'env'), GITHUB_REF_NAME: tag, VERSION: '2.1.0' }
  }).status
  mkdirSync(join(cwd, 'native'))
  const paths = ['native/Cargo.toml', 'Cargo.lock']
  for (const file of paths) copyFileSync(file, join(cwd, file))
  const tag = 'release/v2.1.0'
  assert.notEqual(run('native-release-version.mjs', 'latest'), 0)
  assert.equal(run('native-release-version.mjs', tag), 0)
  for (const file of paths) assert.match(readFileSync(join(cwd, file), 'utf8'), /name = "dbdrawer-native"\r?\nversion = "2\.1\.0"/)
  mkdirSync(join(cwd, 'installers'))
  writeFileSync(join(cwd, 'release-notes.md'), 'Notas de prueba')
  assert.notEqual(run('native-update-manifest.mjs', tag), 0)
  for (const name of ['windows-x64.exe', 'linux-amd64.deb', 'macos-universal.pkg']) {
    writeFileSync(join(cwd, 'installers', 'DBDrawer-' + name), 'abc')
  }
  assert.equal(run('native-update-manifest.mjs', tag), 0)
  const data = JSON.parse(readFileSync(join(cwd, 'manifest.json'), 'utf8'))
  assert.equal(data.tag, tag)
  assert.equal(data.notes, 'Notas de prueba')
  assert.equal(Object.keys(data.files).length, 3)
  assert.deepEqual(data.files['DBDrawer-windows-x64.exe'], {
    size: 3, sha256: 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad'
  })
})
