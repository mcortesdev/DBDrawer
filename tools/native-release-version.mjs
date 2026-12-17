import { readFileSync, writeFileSync, appendFileSync } from 'node:fs'

const tag = process.env.GITHUB_REF_NAME || ''
const version = tag.split('/').at(-1).replace(/^v/i, '')
if (tag.split('/').some(s => !/^[a-zA-Z0-9._-]+$/.test(s) || s === '.' || s === '..') ||
    !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version) ||
    version.split('.').some(v => Number(v) > 65535)) {
  throw new Error('Se requiere un tag de versión estable como v2.0.0')
}

function update(path, pattern) {
  const source = readFileSync(path, 'utf8')
  if ([...source.matchAll(pattern)].length !== 1) throw new Error('No se encontró dbdrawer-native en ' + path)
  return source.replace(pattern, (_, prefix) => prefix + version + '"')
}
const manifest = update('native/Cargo.toml', /^(\[package\]\r?\nname = "dbdrawer-native"\r?\nversion = ")[^"]+"/gm)
const lock = update('Cargo.lock', /^(\[\[package\]\]\r?\nname = "dbdrawer-native"\r?\nversion = ")[^"]+"/gm)
writeFileSync('native/Cargo.toml', manifest)
writeFileSync('Cargo.lock', lock)
if (process.env.GITHUB_ENV) appendFileSync(process.env.GITHUB_ENV, 'VERSION=' + version + '\n')
console.log('DBDrawer ' + version)
