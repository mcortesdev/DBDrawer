import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { runInNewContext } from 'node:vm'

test('El manifiesto distingue formatos y exige las firmas de la versión publicada', t => {
  const cwd = mkdtempSync(join(tmpdir(), 'dbdrawer-manifest-'))
  t.after(() => rmSync(cwd, { recursive: true, force: true }))
  const config = 'src-tauri/tauri.conf.json'
  const notes = '## Cambios\n\n* Mejora de exportación\n* Corrección de atajos'
  writeFileSync(join(cwd,'release-notes.md'),notes+'\n')
  mkdirSync(join(cwd, 'src-tauri'))
  copyFileSync(config, join(cwd, config))
  const dir = join(cwd, 'installers', 'DBDrawer-test', 'bundle')
  const mac = join(cwd, 'installers', 'DBDrawer-macOS-universal')
  const archive = join(mac, 'macos', 'dbdrawer.app.tar.gz')
  mkdirSync(join(mac, 'dmg'), { recursive: true })
  mkdirSync(join(mac, 'macos'))
  writeFileSync(join(mac, 'dmg', 'dbdrawer.dmg'), 'test')
  mkdirSync(dir, { recursive: true })
  const key = JSON.parse(readFileSync(config)).plugins.updater.pubkey
  // Simula el encabezado de minisign. La verificación criptográfica corresponde a Tauri.
  const signature = Buffer.from(Buffer.from(key,'base64').toString().trim() + '\ntrusted comment:\tversion:1.2.3\n').toString('base64')
  for(const ext of ['exe','msi','AppImage','deb']){
    writeFileSync(join(dir, 'DBDrawer.'+ext), 'test')
    writeFileSync(join(dir, 'DBDrawer.'+ext+'.sig'), signature)
  }
  const run = tag => spawnSync(process.execPath,[join(import.meta.dirname,'update-manifest.mjs')],{
    cwd,env:{...process.env,GITHUB_REF_NAME:tag,GITHUB_REPOSITORY:'test/DBDrawer'},encoding:'utf8'
  })
  const onlyDmg = run('release/v1.2.3')
  assert.notEqual(onlyDmg.status,0)
  assert.match(onlyDmg.stderr,/\.app\.tar\.gz\. Encontrados: 0/)
  writeFileSync(archive, 'test')
  writeFileSync(archive+'.sig', signature)
  const result = run('release/v1.2.3')
  assert.equal(result.status,0,result.stderr)
  const manifest = JSON.parse(readFileSync(join(cwd,'latest.json')))
  const {version,platforms} = manifest
  assert.equal(manifest.notes,notes)
  assert.equal(version,'1.2.3')
  assert.equal(platforms['windows-x86_64-msi'].url,'https://github.com/test/DBDrawer/releases/download/release%2Fv1.2.3/DBDrawer.msi')
  assert.ok(platforms['windows-x86_64-nsis'].url.endsWith('.exe'))
  assert.ok(platforms['linux-x86_64-deb'].url.endsWith('.deb'))
  assert.ok(platforms['linux-x86_64-appimage'].url.endsWith('.AppImage'))
  assert.deepEqual(platforms['darwin-aarch64'],platforms['darwin-x86_64'])
  assert.ok(platforms['darwin-aarch64'].url.endsWith('/dbdrawer.app.tar.gz'))
  assert.equal(platforms['darwin-aarch64'].signature,signature)
  writeFileSync(join(mac, 'macos', 'extra.app.tar.gz'), 'test')
  assert.match(run('release/v1.2.3').stderr,/\.app\.tar\.gz\. Encontrados: 2/)
  rmSync(join(mac, 'macos', 'extra.app.tar.gz'))
  assert.notEqual(run('v1.2.4').status,0)
  writeFileSync(join(dir,'DBDrawer.exe.sig'),'')
  assert.notEqual(run('v1.2.3').status,0)
})

async function home(version,notes=null){
  const nodes = {}, calls = []
  const context = {
    $: id => nodes[id] ??= {},
    window: {__TAURI__: {app:{getVersion:async()=>'1.0.0'},core:{Channel:class {}}}},
    esc: String, pending: Promise.resolve(), writeError:'',opened:false,
    modal: (title,body,action,submit)=>{context.body=body;context.submit=submit},
    invoke: async (command,args)=>{
      calls.push(command)
      if(command==='install_update'){
        assert.equal(args.version,version)
        args.progress.onmessage(45)
        throw Error('Firma inválida')
      }
      if(version instanceof Error)throw version
      return version?{version,notes}:null
    }
  }
  await runInNewContext(readFileSync('src/updates.js','utf8')+'\ninitUpdates()',context)
  return {nodes,calls,context}
}

test('Inicio y Ajustes muestran las notas antes de descargar, incluso al confirmar',async()=>{
  const {nodes,calls,context}=await home('1.2.3','## Novedades\n* Mejoras en el editor')
  const content=nodes['#homeNotes .notes-body'].innerHTML
  assert.match(content,/Novedades/)
  assert.match(content,/Mejoras en el editor/)
  assert.equal(nodes['#homeNotes'].hidden,false)
  assert.equal(nodes['#settingsNotes .notes-body'].innerHTML,content)
  nodes['#applyUpdate'].onclick()
  assert.ok(context.body.includes(content))
  assert.deepEqual(calls,['check_update'])
  context.invoke=async()=>null
  await nodes['#checkUpdate'].onclick()
  assert.equal(nodes['#homeNotes'].hidden,true)
  assert.equal(nodes['#settingsNotes .notes-body'].innerHTML,'')
})

test('Las versiones anteriores sin notas siguen ofreciendo la instalación',async()=>{
  const {nodes}=await home('1.2.3')
  assert.match(nodes['#homeNotes .notes-body'].innerHTML,/No se publicaron notas/)
  assert.equal(nodes['#applyUpdate'].hidden,false)
})

test('La descarga exige confirmación y respeta el guardado pendiente',async()=>{
  const {nodes,calls,context}=await home('1.2.3')
  assert.equal(nodes['#updateNotice'].hidden,false)
  nodes['#laterUpdate'].onclick()
  assert.equal(nodes['#updateNotice'].hidden,true)
  await nodes['#checkUpdate'].onclick()
  nodes['#applyUpdate'].onclick()
  context.writeError='Conflicto'
  assert.match(await context.submit(),/Guarda/)
  assert.deepEqual(calls,['check_update','check_update'])
  context.writeError=''
  await context.submit()
  assert.equal(calls.at(-1),'install_update')
  assert.equal(nodes['#updateProgress'].value,45)
  assert.match(nodes['#updateTitle'].textContent,/No se pudo/)
})

test('El inicio sin conexión o sin novedades es silencioso y permite reintentar',async()=>{
  for(const result of [null,Error('Sin red')]){
    const {nodes}=await home(result)
    assert.equal(nodes['#updateNotice'].hidden,true)
    await nodes['#checkUpdate'].onclick()
    assert.equal(nodes['#applyUpdate'].hidden,true)
    assert.match(nodes['#updateTitle'].textContent,result?/GitHub/:/al día/)
  }
})

test('Configuración permite buscar y posponer sin guardar ni sustituir el diálogo',async()=>{
  const {nodes,calls,context}=await home('1.2.3')
  const form={inert:false}
  context.dialog={querySelector:()=>form}
  let saves=0
  context.bindUpdateSettings(()=>{saves++;return 'Conflicto de atajos'})
  assert.match(nodes['#settingsVersion'].textContent,/1\.0\.0/)
  assert.equal(nodes['#settingsApply'].hidden,false)
  await nodes['#settingsCheck'].onclick()
  nodes['#settingsApply'].onclick()
  assert.equal(nodes['#settingsConfirm'].hidden,false)
  nodes['#settingsLater'].onclick()
  assert.equal(nodes['#settingsConfirm'].hidden,true)
  assert.equal(saves,0)
  assert.equal(context.submit,undefined)
  nodes['#settingsApply'].onclick()
  await nodes['#settingsInstall'].onclick()
  assert.equal(saves,1)
  assert.match(nodes['#error'].textContent,/Conflicto/)
  assert.equal(form.inert,false)
  assert.deepEqual(calls,['check_update','check_update'])
})

test('Una consulta de Ajustes comparte la búsqueda y conserva el resultado en el panel',async()=>{
  const {nodes,calls,context}=await home(null)
  context.bindUpdateSettings(()=>{})
  await Promise.all([nodes['#settingsCheck'].onclick(),nodes['#checkUpdate'].onclick()])
  assert.deepEqual(calls,['check_update','check_update'])
  assert.match(nodes['#settingsUpdateTitle'].textContent,/al día/)
  assert.equal(nodes['#updateNotice'].hidden,true)
  assert.equal(nodes['#settingsCheck'].disabled,false)
})
