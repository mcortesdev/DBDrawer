const $ = s => document.querySelector(s)
const esc = s => String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;')
const paths = {
  external:'M14 4h6v6m0-6L10 14M10 5H4v15h15v-6',
  pdf:'M5 3h9l5 5v13H5z M14 3v6h5 M9 13h6 M9 17h4',
  bolt:'M14 2 4 14h7l-1 8 10-12h-7z',
  fn:'M18 4q-6-4-7 4l-2 9q-1 6-6 3M6 10h10M15 15l6 6M21 15l-6 6',
  programs:'M8 3H6q-2 0-2 3v3l-2 3 2 3v3q0 3 2 3h2M16 3h2q2 0 2 3v3l2 3-2 3v3q0 3-2 3h-2M10 15l4-6',
  group:'M3 8V3h5M16 3h5v5M21 16v5h-5M8 21H3v-5M7 7h6v6H7zM13 11h4v6h-6v-4',
  arrange:'M8 3h8v5H8zM12 8v4M5 16v-4h14v4M2 16h6v5H2zM16 16h6v5h-6z',
  gear:'M10 2h4l.6 2.6 2 .9 2.4-1.3 2.8 3-1.4 2.3.8 2.1 1.8.5v3l-2.5.6-1 1.9 1 2.1-3.1 2-2-1.5-2 .5L13 23h-3l-.6-2.7-2-.9-2.3 1.1-2.5-3 1.4-2.1-.8-2L1 13V9.5l2.7-.6 1-1.8-1-2L7 3l1.7 1.7L10 4z M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0',
  table:'M3 4h18v16H3z M3 10h18M10 10v10',
  tablePlus:'M11 19H3V4h17v8M3 9h17M9 9v10M14 18h8M18 14v8',
  db:'M4 6a8 3 0 1 0 16 0a8 3 0 1 0-16 0v12a8 3 0 0 0 16 0V6M4 12a8 3 0 0 0 16 0',
  plus:'M12 5v14M5 12h14',minus:'M5 12h14',down:'M6 9l6 6 6-6',right:'M9 6l6 6-6 6',
  download:'M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5',
  open:'M2 19V5h7l3 3h9v3M2 19l3-8h18l-3 8z',
  refs:'M3 3h7v7H3zM14 14h7v7h-7zM6 10v5q0 3 3 3h5',
  search:'M17 17l5 5M18 10.5a7.5 7.5 0 1 1-15 0a7.5 7.5 0 1 1 15 0',
  key:'M12 12a5.5 5.5 0 1 0-1-1L2 20v2h4l1-3h3v-3z',
  dots:'M5 12h.1M12 12h.1M19 12h.1',
  sql:'M7 6l-6 6 6 6M17 6l6 6-6 6M14 3l-4 18',
  image:'M3 4h18v16H3z M3 17l5-5 4 4 5-6 4 5M10 9a1.5 1.5 0 1 1-3 0 1.5 1.5 0 1 1 3 0',
  export:'M12 16V3M7 8l5-5 5 5M4 14v6h16v-6',
  fit:'M3 9V3h6M15 3h6v6M21 15v6h-6M9 21H3v-6',
  undo:'M9 5l-6 6 6 6M3 11h11q7 0 7 8',redo:'M15 5l6 6-6 6M21 11H10q-7 0-7 8',
  help:'M22 12a10 10 0 1 1-20 0a10 10 0 1 1 20 0M9 9a3 3 0 1 1 5 2l-2 2v1M12 17v.2',
  check:'M3 12l6 6L21 6',close:'M6 6l12 12M18 6L6 18',
  pointer:'M4 3l6 18 3-8 8-3z',hand:'M6 12V6a2 2 0 0 1 4 0v5-7a2 2 0 0 1 4 0v7-5a2 2 0 0 1 4 0v6-3a2 2 0 0 1 4 0v6a8 8 0 0 1-14 5l-6-7q-1-4 4-1z',
  panel:'M2 4h20v16H2zM9 4v16'
}

function icon(name,size=17,color='currentColor'){
  return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="${name==='dots'?3.5:1.7}" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[name]}"/></svg>`
}

function btn(action,symbol,label='',title=label,size=17){
  return `<button type="button" data-action="${action}" title="${title}">${symbol?icon(symbol,size):''}${label}</button>`
}
document.querySelectorAll('i').forEach(i=>i.innerHTML=icon(i.dataset.icon))
const colors=['#5ddbbb','#639eff','#bb8aff','#f6b460','#f27d9b','#57d2f3']
const logos={
  MySQL:'mysql', PostgreSQL:'postgresql', Supabase:'supabase',
  MariaDB:'mariadb', SQLite:'sqlite', 'SQL Server':'microsoftsqlserver'
}
const engines=Object.keys(logos)
const prefsKey='dbdrawer.preferences.v1'
const defaults={engine:'',speed:1,grid:true,snap:false,map:true,types:true}
let prefs={...defaults,keys:readKeys()}
try{
  const saved=JSON.parse(localStorage.getItem(prefsKey))
  if(saved){
    prefs.keys=readKeys(saved.keys)
    if(engines.includes(saved.engine))prefs.engine=saved.engine
    if([.5,1,2].includes(saved.speed))prefs.speed=saved.speed
    for(const key of ['grid','snap','map','types']){
      if(typeof saved[key]==='boolean')prefs[key]=saved[key]
    }
  }
}catch{}
const uid=()=>crypto.randomUUID()
const column=(name='id',type='int',pk=true,required=true)=>({id:uid(),name,type,pk,required})

function example(){
  const tables=[
    ['clientes',0,0,'nombre:varchar(100) correo:varchar(150) telefono:varchar(20) registro:date'],
    ['pedidos',354,0,'cliente_id:int fecha:date estado:varchar(30) total:decimal(10,2)'],
    ['categorias',708,0,'nombre:varchar(80) descripcion:text'],
    ['direcciones',0,270,'cliente_id:int calle:varchar(150) ciudad:varchar(80) codigo_postal:varchar(10)'],
    ['detalle_pedido',354,270,'pedido_id:int producto_id:int cantidad:int precio:decimal(10,2)'],
    ['productos',708,270,'categoria_id:int nombre:varchar(120) precio:decimal(10,2) stock:int activo:boolean']
  ].map(([name,x,y,fields],i)=>({id:uid(),name,x,y,color:colors[i],cols:[column(),...fields.split(' ').map(f=>column(...f.split(':'),false,f.includes('_id:')))]}))
  const refs=[[1,1,0],[3,1,0],[4,1,1],[4,2,5],[5,1,2]].map(([t,c,p])=>({id:uid(),from:tables[t].cols[c].id,to:tables[p].cols[0].id}))
  const programs=[
    {kind:'procedure',name:'sp_cambiar_ciudad',description:'Actualiza la ciudad de una dirección de envío.',
      parameters:'p_direccion int, p_ciudad varchar(80)',code:`BEGIN
  UPDATE direcciones
  SET ciudad = p_ciudad
  WHERE id = p_direccion;
END;`},
    {kind:'function',name:'fn_total_pedido',description:'Suma el importe de las líneas del pedido.',
      parameters:'p_pedido int',returns:'decimal(10,2)',code:`BEGIN
  RETURN (
    SELECT COALESCE(SUM(cantidad * precio), 0)
    FROM detalle_pedido
    WHERE pedido_id = p_pedido
  );
END;`},
    {kind:'trigger',name:'trg_validar_stock',description:'Impide guardar existencias negativas.',
      tableId:tables[5].id,timing:'BEFORE',events:['INSERT','UPDATE'],code:`BEGIN
  IF NEW.stock < 0 THEN
    RAISE EXCEPTION 'El stock no puede ser negativo';
  END IF;
  RETURN NEW;
END;`}
  ].map((p,i)=>({...p,id:uid(),enabled:true,x:i*354,y:570}))
  return {name:'tienda_online',engine:'PostgreSQL',tables,refs,programs}
}
const storeKey='dbdrawer.v1'
let db={name:'mi_base',engine:'PostgreSQL',tables:[],refs:[],preview:true}
const canvas=$('#canvas'),dialog=$('dialog'),menu=$('#menu'),filter=$('#filter')
const table=id=>db.tables.find(t=>t.id===id)
const owner=id=>db.tables.find(t=>t.cols.some(c=>c.id===id))
const field=id=>owner(id)?.cols.find(c=>c.id===id)
let zoom=1,x=0,y=0,selected=new Set(),drag,hand=false,mode='tables',timer
const expanded=new Set(),past=[],future=[]

function notify(msg){
  $('#toast').textContent=msg
  clearTimeout(timer)
  timer=setTimeout(()=>$('#toast').textContent='',2500)
}

function save(){
  if(currentFile)return saveToDisk()
  if(db.preview){
    $('#saved').textContent='Sin guardar'
    return
  }
  try{
    localStorage.setItem(storeKey,JSON.stringify(db))
    $('#saved').innerHTML=icon('check',16,'#64dcb6')+'Guardado local'
  }catch{$('#saved').textContent='Sin guardar'}
}

function commit(change,before=structuredClone(db)){
  past.push(before)
  if(past.length>80)past.shift()
  future.length=0
  delete db.preview
  change()
  render()
  save()
}

function restore(src,dest){
  if(!src.length)return
  dest.push(db)
  db=src.pop()
  save()
  render()
  fit()
}
const sidebar=[
  ['new','plus','Nuevo'],['open','open','Abrir'],['save','download','Guardar'],null,
  ['tables','table','Tablas'],['refs','refs','Relaciones'],['programs','programs','Programación'],['sql','export','Exportar'],
  ['settings','gear','Ajustes','Configuración'],['Ayuda','help','Ayuda']
]
$('aside').insertAdjacentHTML('beforeend',sidebar.map(a=>a?btn(a[0],a[1],a[2],a[3]||a[2],20):'<hr>').join(''))
$('#zoom').innerHTML=[
  btn('panel','panel','','Alternar panel'),
  '<span></span>',
  btn('pointer','pointer','','Seleccionar'),
  btn('hand','hand','','Mover lienzo'),
  '<span></span>',
  btn('add','tablePlus','','Nueva tabla'),
  btn('link','refs','','Crear relación'),
  btn('group','group','','Agrupar tablas'),
  btn('arrange','arrange','','Organizar tablas'),
  '<span></span>',
  btn('minus','minus','','Alejar'),
  '<button id="percent" data-action="reset" title="Zoom al 100 %"></button>',
  btn('plus','plus','','Acercar'),
  btn('fit','fit','','Ajustar al lienzo'),
  '<span></span>',
  btn('undo','undo','','Deshacer'),
  btn('redo','redo','','Rehacer')
].join('')

function fields(t,connectable=false){
  return t.cols.map(c=>{
    const fk=db.refs.some(r=>r.from===c.id)
    const ports=connectable?'<i class="port left"></i><i class="port right"></i>':''
    return `<div class="field" data-col="${c.id}">${ports}<em>${c.pk?icon('key',14,'#ffcc67'):fk?icon('refs',14,'#8ebaff'):''}</em><b title="${esc(c.name)}">${esc(c.name)}</b><span title="${esc(c.type)}">${esc(c.type)}</span></div>`
  }).join('')
}
const endpoint=id=>esc(owner(id).name+'.'+field(id).name)
const kinds={'1:N':'Uno a muchos','1:1':'Uno a uno','N:M':'Muchos a muchos'}
const marks=r=>r.kind==='1:1'?['1','1']:['N','1']

const collapsedGroups=new Set(),collapsedMatches=new Set()
function groupState(){
  return filter.value.trim()?collapsedMatches:collapsedGroups
}

function tableRow(t){
  return `
  <div class="row ${selected.has(t.id)?'selected':''}" data-id="${t.id}">
  ${btn('expand',expanded.has(t.id)?'down':'right','','Columnas',14)}
  ${icon('table',17,t.color)}<b data-action="focus" title="${esc(t.name)}">${esc(t.name)}</b><small>${t.cols.length}</small>
  ${btn('more','dots','','Opciones')}</div>${expanded.has(t.id)?'<div class="sub">'+fields(t)+'</div>':''}`
}

function tableList(match){
  if(!db.groups?.length)return db.tables.filter(t=>match(t.name)).map(tableRow).join('')
  const sections=[...db.groups,{id:'loose',name:'Sin grupo',color:'#a3aba8'}]
  const membership=new Map()
  for(const g of db.groups)for(const id of g.members)membership.set(id,g.id)
  const rows=new Map(sections.map(g=>[g.id,[]]))
  for(const t of db.tables)rows.get(membership.get(t.id)||'loose').push(t)
  return sections.map(g=>{
    const visible=rows.get(g.id).filter(t=>match(g.name)||match(t.name))
    if(!visible.length)return ''
    const open=!groupState().has(g.id)
    return `<section class="table-group" style="--tint:${g.color}">
      <button class="group-toggle" data-action="toggleGroup" data-id="${g.id}" title="${esc(g.name)}"
        aria-expanded="${open}" aria-controls="members-${g.id}">
        ${icon('down',15)}${icon('group',16,g.color)}<b>${esc(g.name)}</b><small>${visible.length}</small>
      </button>
      <div class="group-rows" id="members-${g.id}" ${open?'':'hidden'}>${visible.map(tableRow).join('')}</div>
    </section>`
  }).join('')
}

function list(){
  const query=filter.value.trim().toLowerCase()
  const match=s=>s.toLowerCase().includes(query)
  $('#list').innerHTML=(mode==='programs'?programList(match):mode==='tables'?tableList(match):
  db.refs.filter(r=>match(endpoint(r.from)+' '+endpoint(r.to))).map(r=>`<div class="row" data-id="${r.id}">${icon('refs',17,owner(r.from).color)}<b data-action="editRef">${endpoint(r.from)}<br>→ ${endpoint(r.to)}</b><small>${r.kind||'1:N'}</small>${btn('deleteRef','close','','Eliminar relación')}</div>`).join(''))||'<p>Sin resultados</p>'
}
filter.oninput=()=>{collapsedMatches.clear();list()}

function render(){
  preparePrograms()
  const ids=new Set(db.tables.map(t=>t.id))
  for(const id of selected)if(!ids.has(id))selected.delete(id)
  canvas.classList.toggle('hand',hand)
  $('#project').innerHTML=icon('db',18,'#b39aff')+'<b>'+esc(db.name)+'</b><span>'+db.engine+'</span>'
  $('#project').title='Renombrar '+db.name
  const [title,action,label,placeholder]={
    tables:['Tablas','add','Agregar tabla','Buscar tabla...'],
    refs:['Relaciones','link','Crear relación','Buscar relación...'],
    programs:['Programación','programPicker','Nuevo','Buscar objeto...']
  }[mode]
  $('#heading').innerHTML=title+btn(action,'plus',label)
  filter.placeholder=placeholder
  $('footer').innerHTML=icon('table',15)+db.tables.length+(db.tables.length===1?' tabla · ':' tablas · ')+icon('refs',15)+db.refs.length+(db.refs.length===1?' relación':' relaciones')
  document.querySelectorAll('aside button').forEach(b=>b.classList.toggle('active',b.dataset.action===mode))
  for(const tool of ['pointer','hand']){
    $('#zoom [data-action='+tool+']').setAttribute('aria-pressed',tool===(hand?'hand':'pointer'))
  }
  $('#zoom [data-action=undo]').disabled=!past.length
  $('#zoom [data-action=redo]').disabled=!future.length
  $('#zoom [data-action=arrange]').disabled=drawNodes().length<2
  if(programNodes.length)$('footer').insertAdjacentHTML('beforeend',btn('togglePrograms','programs',String(programNodes.length),showPrograms?'Ocultar programación en el lienzo':'Mostrar programación en el lienzo'))
  $('footer button')?.setAttribute('aria-pressed',showPrograms)
  renderGroups()
  list()
  $('#cards').innerHTML=db.tables.map(t=>`<article data-id="${t.id}" class="${selected.has(t.id)?'selected':''}" style="left:${t.x}px;top:${t.y}px;--color:${t.color}">
  <div class="title">${icon('table',17,t.color)}<b>${esc(t.name)}</b>${btn('more','dots','','Opciones')}</div>${fields(t,true)}</article>`).join('')+programCards()||'<button class="primary" data-action="add">+ Crear primera tabla</button>'
  draw()
}
function arrange(){
  const aspect=canvas.clientWidth/Math.max(1,canvas.clientHeight-150)
  const nodes=drawNodes(),links=[...db.refs,...programLinks()]
  const positions=db.groups?.length?groupedLayout(aspect,nodes,links):layoutTables(nodes,links,aspect)
  if(positions.some((p,i)=>p.x!==nodes[i].x||p.y!==nodes[i].y)){
    commit(()=>positions.forEach((p,i)=>Object.assign(nodes[i].program||nodes[i],p)))
  }
  fit()
}

let manualBounds
function draw(){
  positionGroups()
  manualBounds=null
  $('#edges').innerHTML=diagramEdges(drawNodes(),db.refs,showPrograms?programNodes:[],true)
  view()
}

function diagramEdges(nodes,refs,programs,interactive=false){
  const paths=routes(nodes,diagramLinks(nodes,[...refs,...programs.flatMap(n=>n.cols)]))
  return refs.map((r,i)=>{
    const {ax,ay,bx,by,dir,end}=paths[i]
    const badge=(x,y,n)=>`<circle cx="${x}" cy="${y}" r="9" fill="#252a28" stroke="#80958f"/><text x="${x}" y="${y+3.5}" text-anchor="middle" fill="#e0e7e4" font-size="10">${n}</text>`
    const {path,segments}=edgeGeometry(paths[i],r.offset)
    if(interactive&&r.offset){
      for(const {b:[px,py]} of segments){
        manualBounds??={left:px,right:px,top:py,bottom:py}
        manualBounds.left=Math.min(manualBounds.left,px)
        manualBounds.right=Math.max(manualBounds.right,px)
        manualBounds.top=Math.min(manualBounds.top,py)
        manualBounds.bottom=Math.max(manualBounds.bottom,py)
      }
    }
    const handles=segments.map(({key,a,b})=>
      `<line class="hit" data-segment="${key}" x1="${a[0]}" y1="${a[1]}" x2="${b[0]}" y2="${b[1]}" stroke="transparent"/>`).join('')
    const [first,last]=marks(r)
    return `<g class="edge ${drag?.edge===r?'moving':''}" data-action="editRef" data-id="${r.id}">
      <title>${endpoint(r.from)} → ${endpoint(r.to)} · Arrastra para mover o haz clic para editar</title>
      <path class="line" d="${path}" fill="none" stroke="#889e98" stroke-width="1.5"/>
      ${handles}
      ${badge(ax+dir*14,ay,first)}${badge(bx+end*14,by,last)}
    </g>`
  }).join('')+programEdges(paths,nodes,programs,refs.length)
}

function bounds(){
  const ts=drawNodes()
  if(!ts.length)return {l:-100,t:-20,w:370,h:80}
  let l=Math.min(...ts.map(a=>a.x))-65,t=Math.min(...ts.map(a=>a.y))-(db.groups?.length?62:12)
  let right=Math.max(...ts.map(a=>a.x+W))+65,bottom=Math.max(...ts.map(a=>a.y+height(a)))+(db.groups?.length?38:24)
  if(manualBounds){
    l=Math.min(l,manualBounds.left-16)
    t=Math.min(t,manualBounds.top-16)
    right=Math.max(right,manualBounds.right+16)
    bottom=Math.max(bottom,manualBounds.bottom+16)
  }
  return {l,t,w:right-l,h:bottom-t}
}

function view(){
  $('#edges').style.setProperty('--hit-width',14/zoom)
  $('#world').style.transform=`translate(${x}px,${y}px) scale(${zoom})`
  const spacing=17*zoom*Math.max(1,Math.ceil(9/(17*zoom)))
  canvas.style.backgroundSize=spacing+'px '+spacing+'px'
  canvas.style.backgroundPosition=(x-spacing/2)+'px '+(y-spacing/2)+'px'
  $('#percent').textContent=Math.round(zoom*100)+'%'
  const {l,t,w,h}=bounds()
  $('#map').setAttribute('viewBox',`${l} ${t} ${w} ${h}`)
  $('#map').innerHTML=drawNodes().map(a=>`<rect x="${a.x}" y="${a.y}" width="${W}" height="${height(a)}" rx="12" fill="${a.color}" opacity=".45"/>`).join('')+`<rect x="${-x/zoom}" y="${-y/zoom}" width="${canvas.clientWidth/zoom}" height="${canvas.clientHeight/zoom}" fill="#ffffff08" stroke="#aaaacc" stroke-width="7"/>`
}

function fit(){
  const {l,t,w,h}=bounds()
  const lift=showPrograms&&programNodes.length&&prefs.map?(canvas.clientWidth<=850?62:40):0
  zoom=Math.min(1.35,canvas.clientWidth/w,(canvas.clientHeight-(lift===62?180:150))/h)
  x=(canvas.clientWidth-w*zoom)/2-l*zoom
  y=(canvas.clientHeight-h*zoom)/2-t*zoom-lift
  view()
}

function scale(z,cx=canvas.clientWidth/2,cy=canvas.clientHeight/2){
  z=Math.max(.1,Math.min(2,z))
  x=cx-(cx-x)*z/zoom
  y=cy-(cy-y)*z/zoom
  zoom=z
  view()
}

function modal(title,body,accept,submit,extra=''){
  dialog.innerHTML=`<form><h2>${title}</h2>${body}<div id="error" role="alert"></div>
  <div class="actions">${extra}${btn('cancel',null,'Cancelar')}<button class="primary">${accept}</button></div></form>`
  const form=dialog.querySelector('form')
  dialog.oncancel=e=>{if(form.inert)e.preventDefault()}
  form.onsubmit=async e=>{
    e.preventDefault()
    try{
      const result=submit()
      if(result instanceof Promise)form.inert=true
      const error=await result
      if(error===false)return // A native dialog was cancelled. Keep the form intact.
      if(error)$('#error').textContent=error
      else dialog.close()
    }catch(error){$('#error').textContent=String(error)}
    finally{form.inert=false}
  }
  dialog.showModal()
}
const nameInput=name=>`<label>Nombre<input id="name" required maxlength="64" pattern="[a-zA-Z_][a-zA-Z_0-9]*" title="Usa letras sin acentos, números y guiones bajos. Empieza con letra o guion bajo." value="${esc(name)}"></label>`

function replaceProject(data){
  past.length=0
  future.length=0
  db=data
  showPrograms=true
  // Older diagrams represented N:M as one edge, generated only during SQL export.
  const legacy=db.refs.filter(r=>r.kind==='N:M')
  db.refs=db.refs.filter(r=>r.kind!=='N:M')
  for(const r of legacy)addJunction(r.from,r.to)
  mode='tables';filter.value='';expanded.clear();selected.clear()
  collapsedGroups.clear();collapsedMatches.clear()
  render()
  fit()
}

function applyPreferences(){
  updateKeyHints(prefs.keys)
  canvas.classList.toggle('no-grid',!prefs.grid)
  canvas.classList.toggle('no-types',!prefs.types)
  $('#map').toggleAttribute('hidden',!prefs.map)
}

function savePreferences(next){
  try{localStorage.setItem(prefsKey,JSON.stringify(next))}
  catch{return 'No se pudo guardar la configuración en este dispositivo.'}
  prefs=next
  applyPreferences()
}

function settings(){
  const toggles={grid:'Mostrar cuadrícula de puntos',snap:'Alinear tablas a la cuadrícula al moverlas',
    map:'Mostrar minimapa',types:'Mostrar tipos de datos en las tablas'}
  modal('Configuración',`
  <div class="settings-tabs">
    <button type="button" id="generalTab">General</button>
    <button type="button" id="keysTab">Atajos de teclado</button>
    ${invoke?'<button type="button" id="updatesTab">Actualizaciones</button>':''}
  </div>
  <div id="preferences">
    <h3>Proyectos nuevos</h3>
    <label>Motor predeterminado<select name="engine"><option value="">Usar el del proyecto actual</option>
      ${engines.map(n=>`<option>${n}</option>`).join('')}</select></label>
    <h3>Lienzo</h3>
    <label>Velocidad del zoom con la rueda<select name="speed">
      <option value="0.5">Lenta</option><option value="1">Normal</option><option value="2">Rápida</option></select></label>
    ${Object.entries(toggles).map(([key,label])=>`<label>${label}<input type="checkbox" name="${key}"></label>`).join('')}
    <small>Estas preferencias se aplican a todos los proyectos en este dispositivo.</small>
  </div>
  <div id="shortcuts" hidden>
    <p>Selecciona un campo y pulsa la combinación deseada. Usa Retroceso o Supr para quitar un atajo.</p>
    <div id="keyList">
      <section id="sidebarKeys"><h3>Barra lateral</h3></section>
      <section id="canvasKeys"><h3>Barra inferior</h3></section>
    </div>
    <div role="alert" id="keyWarning"></div>
  </div>
  ${invoke?updateSettingsPanel():''}`,'Guardar',saveSettings,btn('resetPrefs','undo','Restablecer'))
  function saveSettings(){
    const keys=editor.values()
    if(shortcutConflicts(keys).size)return 'Resuelve los conflictos en Atajos de teclado.'
    const next={engine:controls.engine.value,speed:Number(controls.speed.value),keys}
    for(const key of Object.keys(toggles))next[key]=controls[key].checked
    return savePreferences(next)
  }
  const controls=dialog.querySelector('form').elements
  const editor=shortcutEditor()
  function fill(values){
    controls.engine.value=values.engine
    controls.speed.value=values.speed
    for(const key of Object.keys(toggles))controls[key].checked=values[key]
  }
  fill(prefs)
  if(invoke)bindUpdateSettings(saveSettings)
  $('dialog [data-action=resetPrefs]').onclick=()=>$('#shortcuts').hidden?fill(defaults):editor.fill(defaultKeys)
}

function newProject(folder=activeFolder){
  let engine=prefs.engine||db.engine
  let previous
  try{
    const saved=localStorage.getItem(storeKey)
    if(saved&&!invoke)previous=validate(JSON.parse(saved))
  }catch{ notify('No se pudo leer el último diagrama.') }
  const choices=engines.map(n=>`<button type="button" data-engine="${n}" aria-pressed="${n===engine}" title="${n}"><img src="assets/engines/${logos[n]}.svg" alt="${n}"></button>`).join('')
  const resume=previous && db.preview
    ? btn('resume','open','Retomar '+esc(previous.name)) : ''
  const warning=folder?'<p>Espacio · '+esc(folder)+'</p>':previous?'<p>Crear un diagrama nuevo reemplazará el guardado local.</p>':''
  modal('¿Cuál es tu base de datos?',nameInput('mi_base')+
    '<p>Selecciona el motor para tu nuevo diagrama.</p><div class="engines">'+choices+
    '</div><div class="alternatives">'+btn('demo','table','Ver ejemplos')+resume+'</div>'+warning,
    'Continuar',()=>createProject({name:$('#name').value,engine,tables:[],refs:[]},folder))
  $('dialog [data-action=demo]').onclick=e=>{
    e.stopPropagation()
    if(!invoke)return actions.demo()
    copyProject('El ejemplo se guardará como un proyecto independiente.',example(),folder)
  }
  if(resume)$('[data-action=resume]').onclick=()=>{
    dialog.close()
    replaceProject(previous)
  }
  document.querySelectorAll('.engines button').forEach(b=>b.onclick=()=>{
    $('.engines [aria-pressed=true]').setAttribute('aria-pressed','false')
    b.setAttribute('aria-pressed','true')
    engine=b.dataset.engine
  })
}
const validType=/^[a-zA-Z][a-zA-Z0-9_]*(?:\(\d+(?:,\s*\d+)?\))?$/

function editTable(t){
  const sqlite=db.engine==='SQLite'
  const cols=t?t.cols:[column('id',sqlite?'integer':'int')]
  const color=t?.color||colors[db.tables.length%6]
  modal(t?'Editar tabla':'Agregar tabla',nameInput(t?.name||'nueva_tabla')+
  `<label>Color <input type="color" id="color" value="${color}"></label>
  <div class="column"><small>Columna</small><small>Tipo · ${db.engine}</small><small>PK</small><small>NN</small></div>
  <div id="columns"></div>
  <button type="button" id="insert">+ Agregar columna</button><p>PK indica la clave primaria y NN un campo obligatorio. Al quitar una columna se eliminan sus relaciones.</p>`,'Guardar',()=>{
    const name=$('#name').value
    if(db.tables.some(a=>a!==t&&a.name.toLowerCase()===name.toLowerCase()))return 'Ya existe esa tabla.'
    const next=[...document.querySelectorAll('#columns .column')].map(row=>{
      const [n,pk,nn]=row.querySelectorAll(':scope > input')
      return {id:row.dataset.id,name:n.value,type:row.readType(),pk:pk.checked,required:pk.checked||nn.checked}
    })
    if(!next.length||new Set(next.map(c=>c.name.toLowerCase())).size!==next.length)return 'Agrega columnas con nombres únicos.'
    if(next.some(c=>!validType.test(c.type)))return 'Revisa los tipos de datos. Ejemplo válido decimal(10,2).'
    if(next.some(c=>db.refs.some(r=>r.to===c.id)&&(!c.pk||next.filter(v=>v.pk).length!==1)))return 'Elimina primero las relaciones que apuntan a esta clave.'
    const updated=id=>next.find(c=>c.id===id)||(owner(id)!==t?field(id):null)
    for(const r of db.refs){
      const from=updated(r.from),to=updated(r.to)
      if(from&&to&&r.kind!=='1:1'&&owner(r.from)===t&&from.pk&&next.filter(c=>c.pk).length===1&&!simpleKey(field(r.from)))return 'Cambia la relación a uno a uno antes de usar la clave foránea como clave primaria simple.'
      if(from&&to&&!sameType(from,to))return 'Elimina la relación antes de cambiar el tipo de una columna vinculada.'
    }
    const data={name,color:$('#color').value,cols:next}
    commit(()=>{
      if(t)Object.assign(t,data)
      else{
        // Place the next table in the shortest of three lanes.
        const lanes=[0,354,708].map(x=>{
          const above=[...db.tables,...programNodes].filter(a=>Math.abs(a.x-x)<W+60)
          return {x,y:Math.max(0,...above.map(a=>a.y+height(a)+95))}
        })
        const position=lanes.sort((a,b)=>a.y-b.y)[0]
        const added={...data,id:uid(),...position}
        db.tables.push(added)
        selected=new Set([added.id])
      }
      prune()
    })
    if(!t)fit()
  },t?btn('delete','close','Eliminar tabla'):'')

  function append(c){
    const row=document.createElement('div')
    row.className='column'
    row.dataset.id=c.id
    row.innerHTML=`<input required pattern="[a-zA-Z_][a-zA-Z_0-9]*" maxlength="64" placeholder="nombre" value="${esc(c.name)}"><div class="type-picker"></div><input type="checkbox" ${c.pk?'checked':''}><input type="checkbox" ${c.required?'checked':''}>${btn('remove', 'close','','Quitar columna')}`
    row.readType=columnTypes.mount(row.querySelector('.type-picker'),db.engine,c.type)
    row.querySelector('button').onclick=()=>row.remove()
    $('#columns').append(row)
  }
  cols.forEach(append)
  $('#insert').onclick=()=>{append(column('',sqlite?'text':'varchar(255)',false,false));$('#columns .column:last-child input').focus()}
  if(t)$('dialog [data-action=delete]').dataset.id=t.id
}

function prune(){
  db.refs=db.refs.filter(r=>field(r.from)&&field(r.to))
  if(db.groups){
    for(const g of db.groups)g.members=g.members.filter(id=>table(id))
    db.groups=db.groups.filter(g=>g.members.length)
  }
}

function simpleKey(c){
  return c.pk && owner(c.id).cols.filter(v=>v.pk).length===1
}

function keyType(type){
  const aliases=new Map([['serial','integer'],['smallserial','smallint'],['bigserial','bigint']])
  return aliases.get(type.toLowerCase())||type
}
const sameType=(a,b)=>keyType(a.type).toLowerCase()===keyType(b.type).toLowerCase()

function addJunction(from,to){
  const ids=[from,to]
  const [a,b]=ids.map(owner)
  const base=[a,b].map(t=>t.name.slice(0,26)).join('_')
  let name=base,index=2
  while(db.tables.some(t=>t.name.toLowerCase()===name.toLowerCase()))name=base+'_'+index++
  const cols=ids.map((id,i)=>column(owner(id).name.slice(0,40)+'_'+(i+1)+'_id',keyType(field(id).type)))
  const bridge={id:uid(),name,cols,junction:true,color:colors[db.tables.length%colors.length]}
  // Prefer the midpoint, then the nearest free space above, below or beside it.
  const cx=Math.round((a.x+b.x)/2)
  const cy=Math.round((a.y+b.y+height(a)/2+height(b)/2-height(bridge))/2)
  const h=height(bridge)
  const positions=[{x:cx,y:cy}]
  for(const t of db.tables){
    positions.push({x:cx,y:t.y+height(t)+80},{x:cx,y:t.y-h-80},
      {x:t.x+W+100,y:cy},{x:t.x-W-100,y:cy})
  }
  const distance=p=>Math.hypot(p.x-cx,p.y-cy)
  const position=positions.sort((p,q)=>distance(p)-distance(q)).find(p=>db.tables.every(t=>
    Math.abs(t.x-p.x)>=W+80||p.y>=t.y+height(t)+70||p.y+h+70<=t.y))
  db.tables.push(Object.assign(bridge,position))
  ids.forEach((id,i)=>db.refs.push({id:uid(),from:cols[i].id,to:id,kind:'1:N'}))
  return bridge
}

function relationError(from,to,kind,ref){
  if(!from||!to||from===to)return 'Elige dos columnas distintas.'
  if(!simpleKey(field(to)))return 'Conecta la columna a una clave primaria simple.'
  const others=db.refs.filter(r=>r!==ref)
  if(kind==='N:M'){
    if(!simpleKey(field(from)))return 'Selecciona dos claves primarias simples.'
    const linked=others.filter(r=>r.to===from&&r.kind==='1:N').map(r=>owner(r.from)).filter(t=>t.junction)
    if(others.some(r=>r.to===to&&r.kind==='1:N'&&linked.includes(owner(r.from))))return 'Ya existe una tabla intermedia para estas claves.'
    return
  }
  if(others.some(r=>r.from===from))return 'Esta columna ya tiene una clave foránea.'
  if(kind==='1:N'&&simpleKey(field(from)))return 'Una clave primaria simple es única. Elige otra columna para el lado N o usa uno a uno.'
  if(!sameType(field(from),field(to)))return 'Los tipos de ambas columnas deben coincidir.'
}

function relation(ref,initial=ref){
  const all=db.tables.flatMap(t=>t.cols)
  const keys=all.filter(simpleKey)
  if(!keys.length||all.length<2)return notify('Agrega columnas y una clave primaria simple.')
  const options=(items,id)=>items.map(c=>`<option value="${c.id}" ${c.id===id?'selected':''}>${endpoint(c.id)}</option>`).join('')
  const start=initial?.kind||(!initial&&all.every(simpleKey)?'N:M':'1:N')
  const choices=Object.entries(kinds).map(([key,name])=>`<option value="${key}" ${key===start?'selected':''}>${name} (${key})</option>`).join('')
  modal(ref?'Editar relación':'Crear relación',`
    <label>Tipo de relación<select id="kind">${choices}</select></label>
    <label><span id="fromLabel"></span><select id="from" required></select></label>
    <label><span id="toLabel"></span><select id="to">${options(keys,initial?.to)}</select></label>
    <p id="relationHint"></p>`,'Guardar',()=>{
    const from=$('#from').value,to=$('#to').value,kind=$('#kind').value
    const error=relationError(from,to,kind,ref)
    if(error)return error
    if(kind==='N:M'){
      commit(()=>{
        if(ref)db.refs=db.refs.filter(r=>r!==ref)
        selected=new Set([addJunction(from,to).id])
        filter.value=''
      })
      fit()
      return
    }
    commit(()=>{
      if(!ref)return db.refs.push({id:uid(),from,to,kind})
      if(from!==ref.from||to!==ref.to||$('#autoRoute')?.checked)delete ref.offset
      Object.assign(ref,{from,to,kind})
    })
  },ref?btn('deleteRef','close','Eliminar relación'):'')
  if(ref?.offset)$('#relationHint').insertAdjacentHTML('afterend','<label><input type="checkbox" id="autoRoute"> Restaurar recorrido automático</label>')
  const source=$('#from'),target=$('#to'),selector=$('#kind')
  let foreign=initial?.kind!=='N:M'?initial?.from:null
  function updateOptions(){
    const many=selector.value==='N:M'
    const single=selector.value==='1:1'
    const current=source.value||initial?.from
    const parent=owner(target.value)
    const candidates=many?keys:all
    const preferred=many?keys.find(c=>owner(c.id)===owner(current)&&c.id!==target.value)?.id:
      foreign||(single?current:null)
    const fallback=candidates.find(c=>owner(c.id)!==parent&&!relationError(c.id,target.value,selector.value,ref))
      ||candidates.find(c=>c.id!==target.value)
    source.innerHTML=options(candidates,preferred||fallback?.id)
    if(!many)foreign=source.value
    $('#fromLabel').textContent=many?'Clave primaria (N)':single?'Clave foránea única (1)':'Clave foránea (N)'
    $('#toLabel').textContent=many?'Clave primaria (M)':'Clave primaria (1)'
    $('#relationHint').textContent=many?'Se creará una tabla intermedia editable con una clave primaria compuesta y dos relaciones 1:N.':single?
      'Cada valor de la clave foránea podrá referenciar la otra tabla una sola vez.':
      'Varias filas podrán apuntar a la misma clave primaria.'
    $('#error').textContent=''
  }
  source.onchange=()=>{if(selector.value!=='N:M')foreign=source.value}
  selector.onchange=updateOptions
  updateOptions()
  if(ref){
    const remove=$('dialog [data-action=deleteRef]')
    remove.dataset.id=ref.id
    remove.classList.add('danger')
  }
}

function notifyExport(path,inline){
  $('#exportNotice')?.remove()
  const notice=document.createElement('section')
  notice.id='exportNotice'
  notice.setAttribute('aria-label','Exportación completada')
  notice.innerHTML=`<div class="export-success">${icon('check',18)}<strong>Exportación completada</strong>
    <button type="button" aria-label="Cerrar notificación">${icon('close',16)}</button></div>
    <div role="status" class="export-path"></div>
    <div class="export-links">
      <button type="button">${icon('external',16)}Abrir archivo</button>
      <button type="button">${icon('open',16)}Abrir carpeta</button>
    </div>
    <div role="alert"></div>`
  const label=notice.querySelector('.export-path')
  label.textContent=path
  label.title=path
  const [close,file,folder]=notice.querySelectorAll('button')
  let timeout
  const dismiss=()=>{clearTimeout(timeout);notice.remove()}
  const schedule=()=>{
    clearTimeout(timeout)
    if(!notice.matches(':hover,:focus-within'))timeout=setTimeout(dismiss,15000)
  }
  close.onclick=dismiss
  for(const button of [file,folder]){
    button.onclick=async()=>{
      const alert=notice.querySelector('[role=alert]')
      alert.textContent=''
      try{
        await invoke('open_export',{path,folder:button===folder})
      }catch(error){
        alert.textContent='No se pudo abrir '+(button===folder?'la carpeta. ':'el archivo. ')+String(error)
      }
    }
  }
  notice.onmouseenter=()=>clearTimeout(timeout)
  notice.onmouseleave=schedule
  notice.addEventListener('focusin',()=>clearTimeout(timeout))
  notice.addEventListener('focusout',()=>queueMicrotask(schedule))
  if(inline)$('#error').before(notice)
  else document.body.append(notice)
  schedule()
}

async function download(content,ext){
  if(invoke){
    const meta=JSON.stringify({project:currentFile?.path??null,name:db.name,ext})
    const bytes=await new Blob([meta,'\n',content]).arrayBuffer()
    const path=await invoke('save_export',new Uint8Array(bytes))
    if(!path)return false
    notifyExport(path,ext==='json'&&dialog.open)
    return
  }
  const a=document.createElement('a')
  a.href=URL.createObjectURL(content instanceof Blob?content:new Blob([content],{type:'application/octet-stream'}))
  a.download=db.name+'.'+ext
  a.click()
  setTimeout(()=>URL.revokeObjectURL(a.href),30000)
}

function validate(d){
  const ids=new Set()

  function register(obj){
    if(typeof obj.id!=='string'||!/^[\da-f-]{36}$/.test(obj.id)||ids.has(obj.id))throw Error()
    ids.add(obj.id)
  }
  const valid=s=>typeof s==='string'&&/^[a-zA-Z_]\w*$/.test(s)
  if(!valid(d.name)||!engines.includes(d.engine)||!Array.isArray(d.tables)||!Array.isArray(d.refs))throw Error()
  const cols=new Map()
  const uniqueNames=items=>new Set(items.map(a=>a.name.toLowerCase())).size===items.length
  if(!uniqueNames(d.tables))throw Error()
  for(const t of d.tables){
    register(t)
    if(!valid(t.name)||!Number.isFinite(t.x)||!Number.isFinite(t.y)||typeof t.color!=='string'||!/^#[a-f\d]{6}$/i.test(t.color)||!Array.isArray(t.cols)||!t.cols.length||!uniqueNames(t.cols))throw Error()
    for(const c of t.cols){
      register(c)
      if(!valid(c.name)||typeof c.type!=='string'||!validType.test(c.type)||typeof c.pk!=='boolean'||typeof c.required!=='boolean')throw Error()
      cols.set(c.id,c)
    }
  }
  const linked=new Set(),pairs=new Set()
  const primary=new Set(d.tables.flatMap(t=>{
    const keys=t.cols.filter(c=>c.pk)
    return keys.length===1?[keys[0].id]:[]
  }))
  for(const r of d.refs){
    register(r)
    if(r.offset!==undefined){
      if(!r.offset||typeof r.offset!=='object'||Array.isArray(r.offset))throw Error()
      for(const [key,value] of Object.entries(r.offset)){
        if(!['first','last','center','left','right'].includes(key)||!Number.isFinite(value))throw Error()
      }
    }
    r.kind??='1:N'
    if(!Object.keys(kinds).includes(r.kind)||!cols.has(r.from)||!primary.has(r.to)||r.from===r.to)throw Error()
    if(r.kind==='N:M'){
      const pair=[r.from,r.to].sort().join(':')
      if(!primary.has(r.from)||pairs.has(pair))throw Error()
      pairs.add(pair)
      continue
    }
    if(linked.has(r.from)||!sameType(cols.get(r.from),cols.get(r.to)))throw Error()
    linked.add(r.from)
  }
  validateGroups(d,register)
  validatePrograms(d,register)
  return d
}
$('#open').onchange=async e=>{
  try{
    const data=validate(JSON.parse(await e.target.files[0].text()))
    delete data.preview
    modal('Abrir diagrama','<p>Se reemplazará el diagrama actual por '+esc(data.name)+'.</p>','Abrir',()=>{replaceProject(data);save()})
  }catch{notify('Archivo de DBDrawer inválido.')}
  e.target.value=''
}

function popup(anchor,items,id=''){
  menu.dataset.id=id
  menu.innerHTML=items.map(([action,label])=>btn(action,null,label)).join('')
  menu.hidden=false
  const box=anchor.getBoundingClientRect()
  menu.style.left=Math.min(box.left,innerWidth-menu.offsetWidth-6)+'px'
  menu.style.top=Math.min(box.bottom+4,innerHeight-menu.offsetHeight-6)+'px'
}

function switchMode(next){
  $('#panel').hidden=false
  mode=next
  filter.value=''
  render()
  fit()
}
const actions={
  ...programActions,
  group:()=>editGroup(),
  editGroup:id=>editGroup(db.groups.find(g=>g.id===id)),
  ungroup:id=>{
    dialog.close()
    commit(()=>db.groups=db.groups.filter(g=>g.id!==id))
  },
  new:async()=>{if(await readyToSwitch())newProject()},
  open:()=>openFile().catch(reportWorkspaceError),save:saveCurrent,
  demo:()=>{
    dialog.close()
    const demo=example()
    demo.preview=true
    replaceProject(demo)
  },
  rename:()=>modal('Nombre del proyecto',nameInput(db.name)+(currentFile?'<p>'+esc(currentFile.path)+'</p>':''),'Guardar',()=>commit(()=>db.name=$('#name').value),
    invoke?btn('jsonCopy','download','Exportar JSON')+btn('copyFile',null,'Guardar copia'):''),
  jsonCopy:()=>download(projectJSON(db),'json').catch(error=>$('#error').textContent=String(error)),
  copyFile:()=>copyProject(),
  sql:()=>openExport('sql'),image:()=>openExport('image'),
  tables:()=>switchMode('tables'),refs:()=>switchMode('refs'),
  panel:()=>{$('#panel').hidden=!$('#panel').hidden;fit()},
  settings,
  pointer:()=>{hand=false;render()},hand:()=>{hand=true;render()},
  undo:()=>restore(past,future),redo:()=>restore(future,past),
  plus:()=>scale(zoom*1.2),minus:()=>scale(zoom/1.2),reset:()=>scale(1),fit,arrange,
  toggleGroup:(id,button)=>{
    const state=groupState()
    if(state.has(id))state.delete(id)
    else state.add(id)
    button.setAttribute('aria-expanded',!state.has(id))
    document.getElementById(button.getAttribute('aria-controls')).hidden=state.has(id)
  },
  expand:id=>{if(expanded.has(id))expanded.delete(id);else expanded.add(id);list()},
  focus:id=>{
    selected=new Set([id])
    const a=table(id)
    zoom=1
    x=canvas.clientWidth/2-a.x-W/2
    y=canvas.clientHeight/2-a.y-height(a)/2
    render()
  },
  more:(id,b)=>popup(b,[['edit','Editar tabla'],['focus','Centrar'],['delete','Eliminar tabla']],id),
  add:()=>editTable(),edit:id=>editTable(table(id)),
  delete:removeTable,
  link:()=>relation(),editRef:id=>relation(db.refs.find(r=>r.id===id)),
  deleteRef:id=>{
    dialog.close()
    commit(()=>db.refs=db.refs.filter(r=>r.id!==id))
  },
  cancel:()=>dialog.close(),
  Ayuda:()=>modal('Cómo usar DBDrawer','<p>Arrastra una tabla para moverla. Haz doble clic para editar sus columnas. Arrastra sobre el fondo para seleccionar varias tablas y mueve el grupo desde cualquiera de ellas. Mayús + clic añade o quita tablas. Usa Agrupar tablas en la barra inferior. Arrastra el título del grupo para moverlo o haz doble clic para editarlo. Para desplazarte usa la mano o arrastra con el botón central. La rueda cambia el zoom.</p><p>Arrastra un punto rosa a una columna marcada en verde para conectarla con una clave primaria simple del mismo tipo. Pulsa Escape para cancelar. Consulta y personaliza los comandos en Ajustes → Atajos de teclado.</p><p>Haz clic en el logo para volver a tus espacios. Pulsa el nombre del proyecto para guardar una copia o exportar JSON.</p>','Entendido',()=>{})
}
document.addEventListener('click',e=>{
  const button=e.target.closest('[data-action]')
  menu.hidden=true
  if(!button)return
  const action=button.dataset.action
  actions[action]?.(button.closest('[data-id]')?.dataset.id,button)
})
document.onkeydown=e=>{
  menu.hidden=true
  if(e.key==='Escape' && drag)return cancelDrag()
  if(dialog.open||drag)return
  if(!home.hidden){
    if(e.key==='Escape'&&opened)showEditor()
    return
  }
  if(e.key==='Escape'){selected.clear();paintSelection()}
  if(e.target.matches('input,select,textarea,[contenteditable]'))return
  const combo=keyCombo(e)
  if(!combo)return
  const action=actionKeys.find(id=>prefs.keys[id]===combo)
  if(!action&&combo!=='Ctrl + F')return
  e.preventDefault()
  if(e.repeat&&!['plus','minus'].includes(action))return
  if(combo==='Ctrl + F'){switchMode(mode==='programs'?'programs':'tables');filter.focus()}
  else if(action==='image')actions.image()
  else [...shortcutButtons()].find(button=>button.dataset.action===action).click()
}
canvas.ondblclick=e=>{
  const routine=e.target.closest('.routine')
  if(routine&&!e.target.closest('button'))return actions.editProgram(routine.dataset.id)
  const frame=e.target.closest('.group-frame')
  if(frame&&!e.target.closest('button'))return actions.editGroup(frame.dataset.id)
  const card=e.target.closest('article')
  if(card&&!e.target.closest('button,.port'))editTable(table(card.dataset.id))
}

// Either end can start the gesture. When both ends are keys, the drop is the parent.
function linkEnds(start,end){
  if(simpleKey(field(start))&&simpleKey(field(end)))return [start,end,'N:M']
  return simpleKey(field(start)) ? [end,start,'1:N'] : [start,end,'1:N']
}

function beginLink(e,port){
  const source=port.closest('.field')
  const start=source.dataset.col
  drag={port,start,pointer:e.pointerId}
  canvas.setPointerCapture(e.pointerId)
  canvas.classList.add('linking')
  source.classList.add('source')
  for(const row of document.querySelectorAll('article .field')){
    const ends=linkEnds(start,row.dataset.col)
    row.classList.toggle('compatible',!relationError(...ends))
  }
  previewLink(e)
}

function previewLink(e){
  const {port}=drag
  const row=document.elementFromPoint(e.clientX,e.clientY)?.closest('article .field')
  drag.target?.classList.remove('target')
  drag.target=row
  row?.classList.add('target')
  const rect=$('#world').getBoundingClientRect()
  const origin=port.getBoundingClientRect()
  const ax=(origin.left+origin.width/2-rect.left)/zoom
  const ay=(origin.top+origin.height/2-rect.top)/zoom
  const target=row?.getBoundingClientRect()
  const left=target && e.clientX<target.left+target.width/2
  const bx=((target?(left?target.left:target.right):e.clientX)-rect.left)/zoom
  const by=((target?target.top+target.height/2:e.clientY)-rect.top)/zoom
  const offset=Math.max(35,Math.abs(bx-ax)*.45)
  const cx=ax+(port.classList.contains('left')?-offset:offset)
  const dx=target?bx+(left?-offset:offset):bx
  $('#preview path').setAttribute('d',`M${ax} ${ay} C${cx} ${ay} ${dx} ${by} ${bx} ${by}`)
}

function finishLink(e){
  if(e)previewLink(e)
  const {start,target,pointer}=drag
  drag=null
  if(canvas.hasPointerCapture(pointer))canvas.releasePointerCapture(pointer)
  canvas.classList.remove('linking')
  $('#preview path').removeAttribute('d')
  document.querySelectorAll('article .field').forEach(row=>row.classList.remove('source','target','compatible'))
  if(!e||!target||target.dataset.col===start)return
  const [from,to,kind]=linkEnds(start,target.dataset.col)
  const error=relationError(from,to,kind)
  if(error)return notify(error)
  relation(null,{from,to,kind})
}
const marquee=$('#marquee')
function paintSelection(){
  for(const node of document.querySelectorAll('#cards article,#list .row')){
    node.classList.toggle('selected',selected.has(node.dataset.id))
  }
}

function cancelDrag(){
  if(!drag)return
  if(drag.port)return finishLink()
  const previous=drag
  drag=null
  marquee.hidden=true
  selected=previous.selection
  if(previous.before)db=previous.before
  x=previous.x
  y=previous.y
  render()
}
canvas.onlostpointercapture=e=>{
  if(drag?.pointer===e.pointerId)cancelDrag()
}
canvas.onwheel=e=>{
  e.preventDefault()
  if(drag)return
  const rect=canvas.getBoundingClientRect()
  scale(zoom*Math.exp(-e.deltaY*.001*prefs.speed),e.clientX-rect.left,e.clientY-rect.top)
}
canvas.onpointerdown=e=>{
  if(drag||e.target.closest('button,.dock,#map')||e.button>1)return
  const pan=hand||e.button===1
  const edge=e.target.closest('.edge')
  if(edge&&!pan){
    const segment=e.target.dataset.segment
    if(!segment)return
    const index=db.refs.findIndex(r=>r.id===edge.dataset.id)
    const route=routes(db.tables,diagramLinks(db.tables,db.refs))[index]
    drag={edge:db.refs[index],segment,route,pointer:e.pointerId,startX:e.clientX,startY:e.clientY,
      x,y,selection:selected,before:structuredClone(db),offset:{...db.refs[index].offset}}
    canvas.setPointerCapture(e.pointerId)
    return
  }
  const port=e.target.closest('.port')
  if(port&&!pan)return beginLink(e,port)
  const card=e.target.closest('article')
  const additive=e.shiftKey||e.ctrlKey||e.metaKey
  const frame=e.target.closest('.group-frame')
  const selection=new Set(selected)
  if(!pan&&card&&additive&&selected.has(card.dataset.id)){
    selected.delete(card.dataset.id)
    paintSelection()
    return
  }
  drag={pointer:e.pointerId,startX:e.clientX,startY:e.clientY,x,y,selection,pan,additive}
  if(pan)canvas.setPointerCapture(e.pointerId)
  else e.target.setPointerCapture(e.pointerId)
  if(pan)return
  const routine=e.target.closest('.routine')
  if(routine){
    selected.clear()
    paintSelection()
    drag.before=structuredClone(db)
    const t=drag.anchor=programById(routine.dataset.id)
    drag.origin={x:t.x,y:t.y}
    drag.items=[{t,card:routine,...drag.origin}]
    return
  }
  if(!card&&!frame){
    drag.box=true
    if(!additive)selected.clear()
  }else{
    if(frame)selected=new Set(db.groups.find(g=>g.id===frame.dataset.id).members)
    const id=card?card.dataset.id:selected.values().next().value
    if(!additive&&!selected.has(id))selected.clear()
    selected.add(id)
    drag.before=structuredClone(db)
    drag.anchor=table(id)
    drag.origin={x:drag.anchor.x,y:drag.anchor.y}
    const cards=[...document.querySelectorAll('#cards article')]
    drag.items=db.tables.flatMap((t,i)=>selected.has(t.id)?[{t,card:cards[i],x:t.x,y:t.y}]:[])
  }
  paintSelection()
}

function selectArea(e){
  const rect=canvas.getBoundingClientRect()
  const left=Math.min(e.clientX,drag.startX)-rect.left
  const top=Math.min(e.clientY,drag.startY)-rect.top
  const w=Math.abs(e.clientX-drag.startX),h=Math.abs(e.clientY-drag.startY)
  marquee.hidden=false
  Object.assign(marquee.style,{left:left+'px',top:top+'px',width:w+'px',height:h+'px'})
  selected=drag.additive?new Set(drag.selection):new Set()
  for(const t of db.tables){
    const tx=x+t.x*zoom,ty=y+t.y*zoom
    if(tx<left+w&&tx+W*zoom>left&&ty<top+h&&ty+height(t)*zoom>top)selected.add(t.id)
  }
  paintSelection()
}

function moveEdge(dx,dy){
  const {edge,segment,route,offset}=drag
  const next={...offset}
  const {mid,ax,bx,dir,end}=route
  const shift=(key,amount)=>(offset[key]||0)+Math.round(amount/zoom)
  if(segment==='both'){
    next.first=shift('first',dy)
    next.last=shift('last',dy)
  }else if(segment==='center'){
    // Keep the central segment outside the connected cards.
    let value=mid+shift('center',dx)
    for(const [port,side] of [[ax,dir],[bx,end]]){
      if((value-port)*side<26)value=port+side*26
    }
    next.center=value-mid
  }else if(segment==='left'||segment==='right'){
    next[segment]=Math.max(0,shift(segment,dx*(segment==='left'?dir:end)))
  }else next[segment]=shift(segment,dy)
  for(const key of Object.keys(next))if(!next[key])delete next[key]
  if(Object.keys(next).length)edge.offset=next
  else delete edge.offset
  draw()
}

canvas.onpointermove=e=>{
  if(!drag||e.pointerId!==drag.pointer)return
  if(drag.port)return previewLink(e)
  const dx=e.clientX-drag.startX,dy=e.clientY-drag.startY
  if(!drag.moved&&Math.hypot(dx,dy)<3)return
  drag.moved=true
  if(drag.edge)return moveEdge(dx,dy)
  if(drag.pan){x=drag.x+dx;y=drag.y+dy;view();return}
  if(drag.box)return selectArea(e)
  // Snap the anchor only, keeping all distances within the group unchanged.
  const step=prefs.snap?17:1
  const shift=(start,delta)=>Math.round((start+delta/zoom)/step)*step-start
  const mx=shift(drag.origin.x,dx),my=shift(drag.origin.y,dy)
  for(const item of drag.items){
    item.t.x=item.x+mx
    item.t.y=item.y+my
    item.card.style.left=item.t.x+'px'
    item.card.style.top=item.t.y+'px'
  }
  draw()
}
canvas.onpointercancel=e=>{
  if(drag?.pointer===e.pointerId)cancelDrag()
}
canvas.onpointerup=e=>{
  if(!drag||drag.pointer!==e.pointerId)return
  if(drag.port)return finishLink(e)
  const {anchor,origin,before,edge,moved,offset}=drag
  drag=null
  if(edge){
    if(!moved)relation(edge)
    else if(JSON.stringify(offset)!==JSON.stringify(edge.offset||{}))commit(()=>{},before)
    else draw()
    return
  }
  marquee.hidden=true
  if(anchor&&(anchor.x!==origin.x||anchor.y!==origin.y))commit(()=>{},before)
}
$('#map').onclick=e=>{
  const p=new DOMPoint(e.clientX,e.clientY).matrixTransform($('#map').getScreenCTM().inverse())
  x=canvas.clientWidth/2-p.x*zoom
  y=canvas.clientHeight/2-p.y*zoom
  view()
}
window.onresize=fit
applyPreferences()
render()
fit()
if(invoke)initWorkspaces()
else newProject()








for(const container of [$('#cards'),$('#list')]){
  const cardId=el=>el?.closest?.('article,.routine,.program-row,.row')?.dataset.id
  for(const event of ['pointerover','pointerout'])container.addEventListener(event,e=>{
    if(drag||!showPrograms||!programNodes.length)return
    const a=cardId(e.target),b=cardId(e.relatedTarget)
    if(a!==b)highlightProgram(event==='pointerover'?a:b)
  })
}
