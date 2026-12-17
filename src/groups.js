function validateGroups(data,register){
  if(data.groups===undefined)return
  if(!Array.isArray(data.groups))throw Error()
  const available=new Set(data.tables.map(t=>t.id))
  for(const group of data.groups){
    register(group)
    if(typeof group.name!=='string'||!group.name.trim()||group.name.length>64||
       typeof group.color!=='string'||!/^#[a-f\d]{6}$/i.test(group.color)||
       !Array.isArray(group.members)||!group.members.length)throw Error()
    for(const id of group.members)if(!available.delete(id))throw Error()
  }
}

function editGroup(group){
  const groups=db.groups||[]
  const members=group?new Set(group.members):selected
  const occupied=new Set(groups.filter(g=>g!==group).flatMap(g=>g.members))
  if(!group&&members.size<2)return notify('Selecciona al menos dos tablas para agruparlas.')
  if(!group&&[...members].some(id=>occupied.has(id))){
    return notify('Edita el grupo existente para añadir o retirar tablas.')
  }
  const choices=db.tables.filter(t=>!occupied.has(t.id)).map(t=>
    `<label><input type="checkbox" value="${t.id}" ${members.has(t.id)?'checked':''}>${icon('table',16,t.color)}<b>${esc(t.name)}</b></label>`
  ).join('')
  modal(group?'Editar grupo':'Agrupar tablas',`
    <div class="group-options">
      <label>Nombre del grupo<input id="groupName" required maxlength="64" placeholder="Ej. Gestión de pedidos" value="${esc(group?.name||'')}"></label>
      <label>Color<input type="color" id="groupColor" value="${group?.color||colors[(groups.length+1)%colors.length]}"></label>
    </div>
    <fieldset id="members"><legend>Tablas del grupo</legend>${choices}</fieldset>`,
    group?'Guardar':'Crear grupo',()=>{
      const name=$('#groupName').value.trim()
      const color=$('#groupColor').value
      const ids=[...document.querySelectorAll('#members input:checked')].map(el=>el.value)
      if(!name)return 'Escribe un nombre para el grupo.'
      if(ids.length<(group?1:2))return group?'Selecciona una tabla o usa Desagrupar.':'Selecciona al menos dos tablas.'
      commit(()=>{
        const data={name,color,members:ids}
        if(group)Object.assign(group,data)
        else (db.groups??=[]).push({id:uid(),...data})
        selected.clear()
      })
    },group?btn('ungroup','close','Desagrupar'):'')
  if(group){
    const remove=$('dialog [data-action=ungroup]')
    remove.dataset.id=group.id
    remove.classList.add('danger')
  }
}

function renderGroups(){
  $('#groups').innerHTML=(db.groups||[]).map(g=>
    `<div class="group-frame" data-id="${g.id}" style="--tint:${g.color}">
      <div class="group-title" title="Arrastrar grupo · Doble clic para editar">
        ${icon('group',16)}<b>${esc(g.name)}</b>${btn('editGroup','dots','','Editar grupo')}
      </div>
    </div>`).join('')
}

function groupBounds(members){
  const x=Math.min(...members.map(t=>t.x))-30
  const y=Math.min(...members.map(t=>t.y))-54
  const width=Math.max(...members.map(t=>t.x+W))+30-x
  const bottom=Math.max(...members.map(t=>t.y+height(t)))+30
  return {x,y,width,height:bottom-y}
}

// The frame follows its members. Only the membership and style need to be stored.
function positionGroups(){
  if(!db.groups?.length)return
  const byId=new Map(db.tables.map(t=>[t.id,t]))
  const frames=$('#groups').children
  db.groups.forEach((group,i)=>{
    const members=group.members.map(id=>byId.get(id))
    const {x:left,y:top,width,height:h}=groupBounds(members)
    Object.assign(frames[i].style,{left:left+'px',top:top+'px',width:width+'px',height:h+'px'})
  })
}

// Arrange each group internally, then pack the resulting blocks without overlap.
function groupedLayout(aspect,nodes,links){
  const membership=new Map()
  for(const g of db.groups)for(const id of g.members)membership.set(id,g.id)
  const blocks=new Map()
  nodes.forEach((t,i)=>{
    const key=membership.get(t.id)||'loose'
    if(!blocks.has(key))blocks.set(key,[])
    blocks.get(key).push(i)
  })
  const positions=[]
  let x=0,y=0,rowHeight=0
  const parts=[...blocks.values()].map(indices=>{
    const tables=indices.map(i=>nodes[i])
    const cols=new Set(tables.flatMap(t=>[t.id,...t.cols.map(c=>c.id)]))
    const local=layoutTables(tables,links.filter(r=>cols.has(r.from)&&cols.has(r.to)),aspect)
    const w=Math.max(...local.map(p=>p.x))+W+136
    const h=Math.max(...local.map((p,i)=>p.y+height(tables[i])))+136
    return {indices,local,w,h}
  })
  const limit=Math.sqrt(parts.reduce((area,p)=>area+p.w*p.h,0)*aspect)
  for(const {indices,local,w,h} of parts){
    if(x&&x+w>limit*1.15){x=0;y+=rowHeight;rowHeight=0}
    indices.forEach((i,j)=>positions[i]={x:x+local[j].x,y:y+local[j].y})
    x+=w
    rowHeight=Math.max(rowHeight,h)
  }
  return positions
}
