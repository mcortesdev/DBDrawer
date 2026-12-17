// Derived from the current SQL on render. Only the coordinates belong to the project.
let showPrograms=true, programNodes=[]
const drawNodes=()=>showPrograms?[...db.tables,...programNodes]:db.tables
const programLinks=()=>showPrograms?programNodes.flatMap(n=>n.cols):[]

function dependencies(p,tables){
  const found=new Map()
  function add(t,operation){
    if(!t)return
    if(!found.has(t.id))found.set(t.id,{id:p.id+':'+t.id,to:t.id,table:t,operations:new Set()})
    found.get(t.id).operations.add(operation)
  }
  if(p.kind==='trigger')add(tables.find(t=>t.id===p.tableId),'Activa')
  const names=new Map(tables.map(t=>[t.name.toLowerCase(),t]))
  // Skip comments and literal values, retaining quoted identifiers and schema qualifiers.
  const clean=p.code.replace(/--[^\n]*|\/\*[\s\S]*?\*\/|'(?:''|[^'])*'/g,' ')
  const pattern=/\b(delete\s+from|insert\s+(?:ignore\s+)?into|merge\s+into|update|from|join|truncate(?:\s+table)?)\s+(?:only\s+)?(?:(?:[\w]+|"[\w]+"|`[\w]+`|\[[\w]+\])\s*\.\s*)*("?[\w]+"?|`[\w]+`|\[[\w]+\])/gi
  for(const [,verb,identifier] of clean.matchAll(pattern)){
    const name=identifier.replace(/["`\[\]]/g,'').toLowerCase()
    const op=verb.toLowerCase().split(/\s/)[0]
    add(names.get(name),({from:'Lee',join:'Lee',delete:'Elimina',insert:'Inserta',update:'Actualiza',merge:'Modifica',truncate:'Vacía'})[op])
  }
  return [...found.values()].map(d=>({...d,from:d.id,label:[...d.operations].join(' · ')}))
}

function preparePrograms(){
  programNodes=(db.programs||[]).map(program=>{
    const cols=dependencies(program,db.tables)
    return {program,id:program.id,cols,color:programKinds[program.kind].color,
      get x(){return program.x},get y(){return program.y},cardHeight:86+30*Math.max(1,cols.length)}
  })
  const placed=[...db.tables,...programNodes.filter(n=>n.x!==undefined)]
  for(const node of programNodes){
    if(node.x!==undefined)continue
    const anchor=node.cols[0]?.table||placed[0]||{x:0,y:0}
    const lanes=[anchor.x,anchor.x+pitch,anchor.x-pitch]
    const options=lanes.map(x=>{
      let y=anchor.y
      const neighbors=placed.filter(a=>Math.abs(a.x-x)<W+85).sort((a,b)=>a.y-b.y)
      for(const t of neighbors){
        if(y+height(node)+65<=t.y)break
        y=Math.max(y,t.y+height(t)+76)
      }
      return {x,y}
    })
    Object.assign(node.program,options.sort((a,b)=>a.y-b.y+.6*(Math.abs(a.x-anchor.x)-Math.abs(b.x-anchor.x)))[0])
    placed.push(node)
  }
}

function programCards(){
  if(!showPrograms)return ''
  return programNodes.map(({program:p,cols,color})=>{
    const spec=programKinds[p.kind]
    const detail=p.kind==='trigger'?p.timing+' '+p.events.join(', '):programSummary(p)
    return `<div class="routine ${p.enabled?'':'inactive'}" data-id="${p.id}" style="left:${p.x}px;top:${p.y}px;--color:${color}" title="${esc(p.description||p.name)} · Doble clic para editar">
      <div class="routine-kind">${icon(spec.symbol,16)}${spec.label}${p.enabled?'':' · Inactivo'}${btn('programMenu','dots','','Opciones')}</div>
      <b>${esc(p.name)}</b><small title="${esc(detail)}">${esc(detail)}</small>
      ${cols.map(d=>`<div class="usage" title="${esc(d.label+' · '+d.table.name)}">${icon('table',14,d.table.color)}<b>${esc(d.table.name)}</b><span>${d.label}</span></div>`).join('')||'<div class="usage">Sin tablas detectadas</div>'}
    </div>`
  }).join('')
}

function programEdges(paths,nodes,programs,startIndex){
  let i=startIndex
  return programs.map(n=>n.cols.map(d=>{
    const route=paths[i++]
    const {ax,ay,bx,by,dir,end}=route
    let {path}=edgeGeometry(route)
    const arrow=(x,y,angle)=>`<path transform="translate(${x} ${y}) rotate(${angle})" d="M9 -5 L0 0 L9 5" stroke-width="2.5"/>`
    let start=arrow(ax,ay,dir>0?0:180),finish=arrow(bx,by,end>0?0:180)
    // Stack a single dependency vertically if the space between the cards is clear.
    const t=d.table,above=n.y<t.y
    const a=above?n.y+height(n):n.y,b=above?t.y:t.y+height(t)
    const x=(n.x+t.x+W)/2
    if(n.cols.length===1&&Math.abs(n.x-t.x)<W-50&&(above?b-a:a-b)>24&&
      !nodes.some(o=>o!==n&&o!==t&&o.x<x&&o.x+W>x&&o.y<Math.max(a,b)&&o.y+height(o)>Math.min(a,b))){
      path=`M${x} ${a} V${b}`
      start=arrow(x,a,above?90:-90)
      finish=arrow(x,b,above?-90:90)
    }
    const activation=d.operations.has('Activa')
    return `<g class="dependency ${n.program.enabled?'':'inactive'}" data-program="${n.id}" data-table="${d.to}" stroke="${n.color}" fill="none">
      <path d="${path}" stroke-width="2" stroke-dasharray="6 5"/>
      ${activation?start:''}${!activation||d.operations.size>1?finish:''}
    </g>`
  }).join('')).join('')
}

function highlightProgram(id){
  const related=new Set()
  for(const edge of document.querySelectorAll('.dependency')){
    const match=id===edge.dataset.program||id===edge.dataset.table
    edge.classList.toggle('lit',match)
    if(match){related.add(edge.dataset.program);related.add(edge.dataset.table)}
  }
  for(const node of document.querySelectorAll('#cards > [data-id]'))node.classList.toggle('related',related.has(node.dataset.id))
}

