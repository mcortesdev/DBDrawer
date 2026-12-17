const invoke=window.__TAURI__?.core.invoke
const home=document.getElementById('home')
let currentFile=null, activeFolder=null, browsing=null, opened=false
let pending=Promise.resolve(), writeError='', generation=0

function projectJSON(data){
  const {preview,...project}=data
  return JSON.stringify(project,null,2)
}

function savedLabel(){
  $('#saved').innerHTML=icon('check',16,'#64dcb6')+'Guardado en disco'
  $('#saved').title=currentFile.path
}
function saveToDisk(){
  const file=currentFile
  const content=projectJSON(db)
  $('#saved').textContent='Guardando…'
  pending=pending.then(async()=>{
    if(file.content!==content){
      await invoke('save_document',{path:file.path,content,previous:file.content})
      file.content=content
    }
    if(file===currentFile){writeError='';savedLabel()}
  }).catch(error=>{
    if(file!==currentFile)return
    writeError=String(error)
    $('#saved').textContent='Sin guardar · Ver error'
    $('#saved').title=writeError
    notify('No se guardaron los cambios. Pulsa Guardar para crear una copia.')
  })
  return pending
}

async function readyToSwitch(){
  await pending
  if(!writeError)return true
  copyProject(writeError)
  return false
}

function showEditor(){
  generation++
  home.hidden=true
  $('main').inert=false
  document.title=db.name+' · DBDrawer'
  fit()
}
function loadProject(data,file,folder){
  currentFile=file
  activeFolder=folder
  opened=true
  writeError=''
  replaceProject(data)
  $('#saved').title=''
  if(file)savedLabel()
  else $('#saved').textContent='Sin guardar'
  showEditor()
}

async function createProject(data,folder){
  if(!invoke){loadProject(data,null,null);save();return}
  await pending
  const content=projectJSON(data)
  const path=await invoke('create_document',{folder,name:data.name,content})
  if(!path)return 'No se creó el archivo.'
  loadProject(data,{path,content},folder)
}

function copyProject(reason='',data=db,folder=null){
  modal('Guardar una copia',`<p>${esc(reason||'Elige dónde guardar el nuevo archivo .dbdrawer. El original se conservará.')}</p>`+
    nameInput(data.name)+(folder?'<p>'+esc(folder)+'</p>':''),'Guardar',()=>{
      const copy=structuredClone(data)
      delete copy.preview
      copy.name=$('#name').value
      return createProject(copy,folder)
    })
}

function parseProject(content){
  try{
    const data=validate(JSON.parse(content))
    delete data.preview
    return data
  }catch{throw Error('El archivo no contiene un proyecto válido de DBDrawer.')}
}

async function openFile(path=null,folder=null,importCopy=false){
  if(!await readyToSwitch())return
  if(!invoke)return $('#open').click()
  const file=await invoke('open_document',{path})
  if(!file)return
  const data=parseProject(file.content)
  if(importCopy||!file.path.toLowerCase().endsWith('.dbdrawer')){
    copyProject('Se creará un archivo .dbdrawer sin modificar el original.',data,folder)
  }else loadProject(data,file,folder)
}

async function saveCurrent(){
  if(!invoke)return download(projectJSON(db),'json')
  if(!currentFile||writeError)return copyProject(writeError,db,writeError?null:activeFolder)
  await saveToDisk()
  if(writeError)copyProject(writeError)
  else notify('Proyecto guardado')
}

function reportWorkspaceError(error){
  if(!home.hidden)$('#spaceMessage').textContent=String(error)
  else notify(String(error))
}

function homeAction(node,callback){
  node.onclick=async()=>{
    node.disabled=true
    try{await callback()}catch(error){reportWorkspaceError(error)}
    finally{node.disabled=false}
  }
}

async function chooseSpace(name=null){
  const folder=await invoke('pick_workspace',{name})
  if(folder)await showSpaces(folder)
  else if(name)return 'Elige una carpeta de destino para continuar.'
}

function spaceRow(item,i,folder){
  const row=document.createElement('div')
  row.className='space-row'
  const entry=document.createElement('button')
  const tint=['#b6a1ff','#6edac8','#e9b980'][i%3]
  const count=item.count==null?'No disponible':
    item.count+' '+(folder?'tabla':'proyecto')+(item.count===1?'':'s')
  const title=item.name||item.path
  entry.title=item.path
  entry.innerHTML=`<span class="space-tile" style="--tint:${tint}">${icon(folder?'db':'open',24)}</span>
    <span class="space-info"><b>${esc(title)}</b><small>${esc(folder?(item.engine||'Archivo inválido')+' · '+basename(item.path):item.path)}</small></span>
    <small>${count}</small>${icon('right')}`
  homeAction(entry,()=>folder?openFile(item.path,folder):showSpaces(item.path))
  row.append(entry)
  if(!folder){
    const remove=document.createElement('button')
    remove.title='Quitar de recientes'
    remove.setAttribute('aria-label','Quitar '+title+' de recientes')
    remove.innerHTML=icon('close')
    remove.onclick=()=>modal('Quitar de recientes','<p>La carpeta '+esc(title)+' y todos sus archivos se conservarán en disco.</p>','Quitar',async()=>{
      await invoke('forget_workspace',{folder:item.path})
      if(activeFolder===item.path)activeFolder=null
      await showSpaces()
    })
    row.append(remove)
  }
  return row
}

const basename=path=>path.split(/[\\/]/).filter(Boolean).pop()||path
async function showSpaces(folder=null){
  if(!await readyToSwitch())return
  const request=++generation
  browsing=folder
  $('main').inert=true
  menu.hidden=true
  home.hidden=false
  home.scrollTop=0
  document.title='Espacios de trabajo · DBDrawer'
  $('#spaceTitle').textContent=folder?basename(folder):'Espacios de trabajo'
  $('#spaceDesc').textContent=folder||'Elige una carpeta para ver sus proyectos o crea un espacio de trabajo.'
  $('#spaceCaption').textContent=folder?'Proyectos':'Carpetas recientes'
  $('#spaceOpen').innerHTML=icon('open')+(folder?'Importar JSON':'Abrir carpeta')
  $('#spaceNew').innerHTML=icon('plus')+(folder?'Nuevo proyecto':'Nuevo espacio')
  $('#spaceBack').hidden=!folder
  $('#spaceReturn').hidden=!opened
  $('#spaceList').replaceChildren()
  $('#spaceMessage').textContent='Cargando…'
  let previous
  try{
    const raw=localStorage.getItem(storeKey)
    if(raw)previous=parseProject(raw)
  }catch{}
  $('#spaceRecover').hidden=!previous
  if(previous){
    $('#spaceRecover').textContent='Recuperar '+previous.name
    $('#spaceRecover').onclick=()=>copyProject('Guarda el diagrama local anterior como un proyecto. Se conservará la copia local.',previous,folder)
  }
  try{
    const items=await invoke(folder?'workspace_projects':'workspaces',folder?{folder}:{})
    if(request!==generation)return
    $('#spaceList').replaceChildren(...items.map((item,i)=>spaceRow(item,i,folder)))
    $('#spaceMessage').textContent=items.length?'':folder?'Este espacio está vacío. Crea un proyecto o importa un archivo JSON.':'Aquí aparecerán las carpetas que abras. Para empezar, elige Abrir carpeta o Nuevo espacio.'
  }catch(error){if(request===generation)reportWorkspaceError(error)}
}

function initWorkspaces(){
  $('.brand').onclick=()=>showSpaces(activeFolder)
  $('.brand').onkeydown=e=>{
    if(e.key==='Enter'||e.key===' '){e.preventDefault();$('.brand').click()}
  }
  $('#spaceBack').onclick=()=>showSpaces()
  $('#spaceReturn').onclick=showEditor
  $('#spaceQuick').onclick=()=>newProject(null)
  homeAction($('#spaceLoose'),()=>openFile())
  homeAction($('#spaceOpen'),()=>browsing?openFile(null,browsing,true):chooseSpace())
  $('#spaceNew').onclick=()=>{
    if(browsing)return newProject(browsing)
    modal('Nuevo espacio','<label>Nombre de la carpeta<input id="spaceName" placeholder="Nombre de la empresa" required maxlength="100"></label><p>Elige la carpeta donde se creará este espacio de trabajo.</p>','Elegir ubicación',()=>chooseSpace($('#spaceName').value.trim()))
  }
  $('#saved').onclick=()=>{if(writeError)copyProject(writeError)}
  const appWindow=window.__TAURI__.window.getCurrentWindow()
  appWindow.onCloseRequested(async event=>{
    if(installingUpdate){event.preventDefault();return}
    await pending
    if(writeError){
      event.preventDefault()
      if(dialog.open)dialog.close()
      modal('Cambios sin guardar','<p>'+esc(writeError)+'</p><p>Si sales ahora, se perderán los cambios pendientes.</p>',
        'Guardar copia',()=>createProject(structuredClone(db),null),btn('discardExit',null,'Salir sin guardar'))
      const discard=$('[data-action=discardExit]')
      discard.classList.add('danger')
      discard.onclick=()=>appWindow.destroy()
    }
  })
  showSpaces()
  initUpdates()
}
