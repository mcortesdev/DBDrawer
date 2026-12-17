import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'

test('El tag actualiza Tauri y Cargo sin cambiar dependencias', t => {
  const cwd = mkdtempSync(join(tmpdir(), 'dbdrawer-version-'))
  t.after(() => rmSync(cwd, { recursive: true, force: true }))
  const dir = join(cwd, 'src-tauri')
  mkdirSync(dir)
  const files = ['tauri.conf.json', 'Cargo.toml', 'Cargo.lock']
  for (const file of files) copyFileSync(join('src-tauri', file), join(dir, file))
  const snapshot = () => files.map(file => readFileSync(join(dir, file), 'utf8'))
  const run = tag => spawnSync(process.execPath, [join(import.meta.dirname, 'release-version.mjs')], {
    cwd, env: { ...process.env, GITHUB_REF_NAME: tag }, encoding: 'utf8'
  })
  const original = snapshot()
  for (const tag of ['latest', 'v1.2', 'v1.02.3', 'v1.2.3-rc.1', '256.1.2', '1.2.65536']) {
    assert.notEqual(run(tag).status, 0)
    assert.deepEqual(snapshot(), original)
  }
  for (const [tag, version] of [['v1.2.3', '1.2.3'], ['2.0.0', '2.0.0'], ['release/v2.1.4', '2.1.4']]) {
    const result = run(tag)
    assert.equal(result.status, 0, result.stderr)
    const [config, ...cargo] = snapshot()
    assert.deepEqual(JSON.parse(config), { ...JSON.parse(original[0]), version })
    for (const [i, file] of cargo.entries()) {
      const expected = original[i + 1].replace(/(name = "dbdrawer"\s+version = )"[^"]+"/, `$1"${version}"`)
      assert.equal(file, expected)
    }
  }
})
