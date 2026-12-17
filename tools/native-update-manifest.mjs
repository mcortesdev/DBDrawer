import { readFileSync, writeFileSync, readdirSync } from 'node:fs'
import { createHash } from 'node:crypto'

const { GITHUB_REF_NAME: tag, VERSION: version } = process.env
if (!version || version !== tag.split('/').at(-1).replace(/^v/i, '')) throw new Error('Versión incoherente')
const notes = readFileSync('release-notes.md', 'utf8').trim()
const files = {}
const names = ['DBDrawer-windows-x64.exe', 'DBDrawer-linux-amd64.deb', 'DBDrawer-macos-universal.pkg']
if (readdirSync('installers').length !== names.length) throw new Error('Se requieren tres instaladores')
for (const name of names) {
  const bytes = readFileSync('installers/' + name)
  if (!bytes.length || bytes.length > 256 * 1024 * 1024) throw new Error('Tamaño inválido de ' + name)
  files[name] = { size: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') }
}
writeFileSync('manifest.json', JSON.stringify({ version, tag, notes, files }))
