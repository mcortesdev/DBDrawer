let installingUpdate=false
let updateSearch=null, updateResult=null, installedVersion=''

// Solo se añade formato local después de escapar el texto remoto.
function releaseNotes(notes){
  return esc(notes?.trim()||'No se publicaron notas para esta versión.')
    .replace(/^#{1,6} +(.+)$/gm,'<strong>$1</strong>')
    .replace(/^[-*] +/gm,'• ')
    .replace(/\*\*([^*\n]+)\*\*/g,'<strong>$1</strong>')
}

function updateSettingsPanel(){
  return `<section id="settingsUpdates" hidden>
    <div class="update-app">
      <img src="assets/dbdrawer.svg" alt="" width="42" height="42">
      <div><strong>DBDrawer</strong><small id="settingsVersion"></small></div>
      <button type="button" id="settingsCheck">Buscar actualizaciones</button>
    </div>
    <div role="status">
      <strong id="settingsUpdateTitle"></strong>
      <p id="settingsUpdateDetail"></p>
    </div>
    <details class="release-notes" id="settingsNotes" open hidden>
      <summary>Notas de la versión</summary>
      <div class="notes-body" tabindex="0"></div>
    </details>
    <button type="button" class="primary" id="settingsApply" hidden>Actualizar</button>
    <div id="settingsConfirm" hidden>
      <p>Se guardará la configuración y DBDrawer se reiniciará tras instalar la actualización.</p>
      <div class="update-buttons">
        <button type="button" id="settingsLater">Más tarde</button>
        <button type="button" class="primary" id="settingsInstall">Guardar e instalar</button>
      </div>
    </div>
    <progress id="settingsProgress" max="100" hidden aria-label="Descarga de la actualización"></progress>
  </section>`
}

function renderUpdates(){
  const busy=!!updateSearch
  const {title,detail,version,notes,showHome}=updateResult||{}
  const content=version?releaseNotes(notes):''
  $('#homeNotes').hidden=!version
  $('#homeNotes .notes-body').innerHTML=content
  if(!version)$('#homeNotes').open=false
  const label=busy?'Buscando…':'Buscar actualizaciones'
  $('#checkUpdate').disabled=busy
  $('#checkUpdate').textContent=label
  $('#updateNotice').hidden=!showHome
  $('#updateTitle').textContent=title||''
  $('#updateDetail').textContent=detail||''
  $('#laterUpdate').textContent=version?'Más tarde':'Cerrar'
  $('#applyUpdate').hidden=!version
  if(!$('#settingsUpdates'))return
  $('#settingsVersion').textContent=installedVersion?'Versión instalada · '+installedVersion:'Versión instalada'
  $('#settingsCheck').disabled=busy
  $('#settingsCheck').textContent=label
  $('#settingsUpdateTitle').textContent=busy?'Consultando GitHub…':title||'Actualizaciones de escritorio'
  $('#settingsUpdateDetail').textContent=busy?'':detail??'DBDrawer busca nuevas versiones al iniciar.'
  $('#settingsApply').hidden=!version
  $('#settingsNotes').hidden=!version
  $('#settingsNotes .notes-body').innerHTML=content
  if(!version)$('#settingsNotes').open=true
  $('#settingsConfirm').hidden=true
  $('#settingsProgress').hidden=true
}

// Una sola consulta en curso para inicio y configuración.
async function searchUpdates(origin){
  if(updateSearch||installingUpdate)return
  updateResult=null
  updateSearch=invoke('check_update')
  renderUpdates()
  try{
    const update=await updateSearch
    if(update)updateResult={version:update.version,notes:update.notes,title:'DBDrawer '+update.version+' disponible',detail:'La aplicación se reiniciará al terminar.',showHome:true}
    else if(origin)updateResult={title:'DBDrawer está al día',detail:'',showHome:origin==='home'}
  }catch{
    if(origin)updateResult={title:'No se pudo consultar GitHub',detail:'Comprueba tu conexión o inténtalo más tarde.',showHome:origin==='home'}
  }finally{
    updateSearch=null
    renderUpdates()
  }
}

async function installVersion(status,bar,saveSettings){
  if(installingUpdate||!updateResult?.version)return
  installingUpdate=true
  try{
    await pending
    if(writeError||(opened&&!currentFile))return 'Guarda una copia del proyecto antes de actualizar.'
    const error=saveSettings?.()
    if(error)return error
    bar.hidden=false
    status.textContent='Descargando actualización…'
    const progress=new window.__TAURI__.core.Channel()
    progress.onmessage=percent=>{
      bar.value=percent
      status.textContent=percent===100?'Verificando firma e instalando…':'Descargando actualización · '+percent+' %'
    }
    await invoke('install_update',{version:updateResult.version,progress})
  }catch{
    updateResult={title:'No se pudo completar la actualización',detail:'Busca actualizaciones para volver a intentarlo. Si el problema persiste, descarga el instalador desde GitHub Releases.',showHome:true}
    renderUpdates()
  }finally{installingUpdate=false}
}

function bindUpdateSettings(saveSettings){
  renderUpdates()
  $('#settingsCheck').onclick=()=>searchUpdates('settings')
  $('#settingsApply').onclick=()=>{
    $('#settingsApply').hidden=true
    $('#settingsConfirm').hidden=false
  }
  $('#settingsLater').onclick=renderUpdates
  $('#settingsInstall').onclick=async()=>{
    const form=dialog.querySelector('form')
    form.inert=true
    try{
      $('#error').textContent=await installVersion($('#settingsUpdateDetail'),$('#settingsProgress'),saveSettings)||''
    }finally{form.inert=false}
  }
}

function initUpdates(){
  window.__TAURI__.app.getVersion().then(version=>{
    installedVersion='v'+version
    $('#appVersion').textContent=installedVersion
    if($('#settingsVersion'))$('#settingsVersion').textContent='Versión instalada · '+installedVersion
  }).catch(()=>{})
  $('#laterUpdate').onclick=()=>{
    updateResult.showHome=false
    $('#updateNotice').hidden=true
  }
  $('#applyUpdate').onclick=()=>modal('Actualizar DBDrawer',
    '<p id="updateStatus">¿Descargar e instalar la versión '+esc(updateResult.version)+'? DBDrawer se cerrará y volverá a abrirse.</p>'+
    '<div class="release-notes"><strong>Notas de la versión</strong><div class="notes-body" tabindex="0">'+releaseNotes(updateResult.notes)+'</div></div>'+
    '<progress id="updateProgress" max="100" hidden aria-label="Descarga de la actualización"></progress>',
    'Instalar y reiniciar',()=>installVersion($('#updateStatus'),$('#updateProgress')))
  $('#checkUpdate').onclick=()=>searchUpdates('home')
  return searchUpdates()
}
