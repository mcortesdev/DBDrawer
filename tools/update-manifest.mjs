import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { basename, join } from 'node:path'

const { GITHUB_REF_NAME: tag, GITHUB_REPOSITORY: repo } = process.env
const version = tag.split('/').at(-1).replace(/^v/i, '')
const notes = readFileSync('release-notes.md', 'utf8').trim()
const config = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'))
const files = readdirSync('installers', { recursive: true })
const platforms = {}

// El identificador minisign ocupa los ocho bytes posteriores al algoritmo.
function keyId(base64) {
  const lines = Buffer.from(base64, 'base64').toString().split(/\r?\n/)
  const id = Buffer.from(lines[1] || '', 'base64').subarray(2, 10)
  if (id.length !== 8) throw new Error('Clave o firma de actualización inválida')
  return id
}

function include(extension, targets) {
  const matches = files.filter(name => name.endsWith(extension))
  if (matches.length !== 1) {
    throw new Error(`Se esperaba un único paquete ${extension}. Encontrados: ${matches.length}. Archivos: ${files.join(', ') || 'ninguno'}`)
  }
  const file = matches[0]
  const signature = readFileSync(join('installers', file + '.sig'), 'utf8').trim()
  const comment = Buffer.from(signature, 'base64').toString().split(/\r?\n/)[2]
  if (!keyId(signature).equals(keyId(config.plugins.updater.pubkey)) ||
      !comment?.split('\t').includes('version:' + version)) {
    throw new Error(`La clave o versión de la firma no coincide para ${file}`)
  }
  const url = `https://github.com/${repo}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(basename(file))}`
  for (const target of targets) platforms[target] = { url, signature }
}

include('.exe', ['windows-x86_64-nsis', 'windows-x86_64'])
include('.msi', ['windows-x86_64-msi'])
include('.AppImage', ['linux-x86_64-appimage', 'linux-x86_64'])
include('.deb', ['linux-x86_64-deb'])
include('.app.tar.gz', ['darwin-x86_64', 'darwin-aarch64'])

writeFileSync('latest.json', JSON.stringify({ version, notes, platforms }, null, 2) + '\n')
