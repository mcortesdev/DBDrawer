import { readFileSync, writeFileSync } from 'node:fs'

// Se ejecuta desde la raíz del checkout temporal de cada plataforma.
const tag = process.env.GITHUB_REF_NAME
const version = tag?.split('/').at(-1).replace(/^v/i, '')
if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version)) {
  throw new Error(`El tag "${tag}" debe terminar en una versión como v1.2.3 o 1.2.3`)
}
const [major, minor, patch] = version.split('.').map(Number)
if (major > 255 || minor > 255 || patch > 65535) {
  throw new Error(`La versión ${version} supera los límites de MSI (255.255.65535)`)
}

const configPath = 'src-tauri/tauri.conf.json'
const config = JSON.parse(readFileSync(configPath, 'utf8'))
config.version = version

// Actualiza solo el paquete raíz para que --locked conserve todas las dependencias.
function updatePackage(path, header) {
  const source = readFileSync(path, 'utf8')
  const matches = [...source.matchAll(header)]
  if (matches.length !== 1) throw new Error(`No se pudo identificar el paquete dbdrawer en ${path}`)
  return source.replace(header, (_, prefix) => prefix + version + '"')
}

const manifest = updatePackage('src-tauri/Cargo.toml',
  /^(\[package\]\r?\nname = "dbdrawer"\r?\nversion = ")[^"]+"/gm)
const lock = updatePackage('src-tauri/Cargo.lock',
  /^(\[\[package\]\]\r?\nname = "dbdrawer"\r?\nversion = ")[^"]+"/gm)

writeFileSync(configPath, JSON.stringify(config, null, 2) + '\n')
writeFileSync('src-tauri/Cargo.toml', manifest)
writeFileSync('src-tauri/Cargo.lock', lock)
console.log(`DBDrawer ${version} (tag ${tag})`)
