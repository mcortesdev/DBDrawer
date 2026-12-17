// Object metadata and SQL bodies are part of the project, never executed here.
const programKinds={
  trigger:{title:'Triggers',label:'trigger',color:'#ffb464',symbol:'bolt',prefix:'trg_'},
  procedure:{title:'Procedimientos',label:'procedimiento',color:'#b699ff',symbol:'gear',prefix:'sp_'},
  function:{title:'Funciones',label:'función',color:'#64dcba',symbol:'fn',prefix:'fn_'}
}
const programById=id=>db.programs?.find(p=>p.id===id)
const availableKinds=engine=>engine==='SQLite'?['trigger']:Object.keys(programKinds)
const triggerTimes=engine=>engine==='SQL Server'?['AFTER','INSTEAD OF']:['AFTER','BEFORE']
const triggerEvents=['INSERT','UPDATE','DELETE']
const multiEvent=engine=>['PostgreSQL','Supabase','SQL Server'].includes(engine)

function validatePrograms(data,register){
  if(data.programs===undefined)return
  if(!Array.isArray(data.programs))throw Error()
  const names=new Set()
  for(const p of data.programs){
    register(p)
    if(('x' in p||'y' in p)&&(!Number.isFinite(p.x)||!Number.isFinite(p.y)))throw Error()
    if(!availableKinds(data.engine).includes(p.kind)||typeof p.name!=='string'||
       !/^[a-zA-Z_]\w{0,63}$/.test(p.name)||typeof p.code!=='string'||
       typeof p.description!=='string'||typeof p.enabled!=='boolean')throw Error()
    const key=p.kind+':'+p.name.toLowerCase()
    if(names.has(key))throw Error()
    names.add(key)
    if(p.kind==='trigger'){
      if(!data.tables.some(t=>t.id===p.tableId)||!triggerTimes(data.engine).includes(p.timing)||
        !Array.isArray(p.events)||!p.events.length||!p.events.every(e=>triggerEvents.includes(e))||
        (!multiEvent(data.engine)&&p.events.length!==1))throw Error()
    }else if(typeof p.parameters!=='string'||(p.kind==='function'&&typeof p.returns!=='string'))throw Error()
  }
}

function programSummary(p){
  if(p.kind==='trigger')return table(p.tableId).name+' · '+p.timing+' '+p.events.join(', ')
  return p.kind==='function'?'→ '+p.returns:p.parameters||'Sin parámetros'
}

function programList(match){
  const sections=availableKinds(db.engine).map(kind=>{
    const spec=programKinds[kind]
    const items=(db.programs||[]).filter(p=>p.kind===kind&&
      match([spec.title,p.name,p.description,programSummary(p)].join(' ')))
    if(filter.value.trim()&&!items.length)return ''
    const open=!groupState().has(kind)
    return `<section class="table-group program-list" style="--tint:${spec.color}">
      <div class="program-category" data-id="${kind}">
        <button class="group-toggle" data-action="toggleGroup" data-id="${kind}" aria-expanded="${open}" aria-controls="items-${kind}">
          ${icon('down',14)}${icon(spec.symbol,16,spec.color)}<b>${spec.title}</b><small>${items.length}</small>
        </button>
        ${btn('newProgram','plus','','Crear '+spec.label)}
      </div>
      <div class="program-items" id="items-${kind}" data-id="${kind}" ${open?'':'hidden'}>
        ${items.map(p=>`<div class="program-row" data-id="${p.id}">
          <button data-action="editProgram" title="${esc(p.name)}">
            <b>${esc(p.name)}</b><small>${p.enabled?'':'Inactivo · '}${esc(programSummary(p))}</small>
          </button>${btn('programMenu','dots','','Opciones de '+spec.label)}
        </div>`).join('')||'<small>Sin objetos</small>'}
      </div>
    </section>`
  }).join('')
  if(!sections)return '<p>Sin resultados</p>'
  return sections+(db.engine==='SQLite'?'<p>SQLite solo admite triggers en el esquema SQL.</p>':'')
}

function editProgram(kind,original,duplicate=false){
  const spec=programKinds[kind]
  const trigger=kind==='trigger'
  if(trigger&&!db.tables.length){
    modal('Crear trigger','<p>Primero crea la tabla que activará el trigger.</p>','Crear tabla',()=>{
      dialog.close()
      setTimeout(()=>editTable(),0)
    })
    return
  }
  const item=original||{name:'',description:'',enabled:true,code:'',events:['INSERT'],timing:'AFTER',parameters:'',returns:'int'}
  const editing=original&&!duplicate
  const name=duplicate?item.name.slice(0,58)+'_copia':item.name
  const events=triggerEvents.map(event=>`<label><input type="${multiEvent(db.engine)?'checkbox':'radio'}" name="event" value="${event}" ${item.events?.includes(event)?'checked':''}>${event}</label>`).join('')
  const properties=trigger?`
    <label>Tabla<select id="triggerTable">${db.tables.map(t=>`<option value="${t.id}" ${t.id===(item.tableId||selected.values().next().value)?'selected':''}>${esc(t.name)}</option>`).join('')}</select></label>
    <label>Momento<select id="triggerTiming">${triggerTimes(db.engine).map(t=>`<option ${item.timing===t?'selected':''}>${t}</option>`).join('')}</select></label>
    <fieldset><legend>Evento</legend>${events}</fieldset>`:`
    <datalist id="sqlTypes">${sqlTypes(db.engine).map(t=>'<option>'+t+'</option>').join('')}</datalist>
    ${kind==='function'?`<label>Tipo de retorno<input id="returns" list="sqlTypes" required value="${esc(item.returns)}"></label>`:''}
    <div class="param-heading">Parámetros<button type="button" id="parameterMode"></button></div>
    <div id="paramRows"></div>
    <textarea id="parameters" aria-label="Parámetros SQL" placeholder="Declaraciones separadas por comas" spellcheck="false"></textarea>
    <small id="paramHint"></small>
    <button id="addParam" type="button">${icon('plus',15)} Agregar parámetro</button>`
  modal((editing?'Editar ':duplicate?'Duplicar ':'Crear ')+spec.label,`
    <div class="program-editor" style="--tint:${spec.color}">
      <section class="program-properties">
        <div class="program-engine">${icon(spec.symbol,18,spec.color)}${spec.title} · ${db.engine}</div>
        <label>Nombre<input id="programName" required autofocus maxlength="64" pattern="[a-zA-Z_][a-zA-Z_0-9]*" title="Usa letras sin acentos, números y guiones bajos." placeholder="${spec.prefix}nombre" value="${esc(name)}"></label>
        ${properties}
        <label>Descripción (opcional)<input id="programDescription" value="${esc(item.description)}"></label>
        <label><input type="checkbox" id="enabled" ${item.enabled?'checked':''}>Habilitado</label>
      </section>
      <section class="code-pane">
        <div class="code-tools"><b>Código SQL</b>
          <select id="templates" aria-label="Insertar plantilla"><option value="">Plantillas</option></select>
          <button id="suggestCode" type="button" title="Sugerencias (Ctrl + Espacio)">Sugerir</button>
          <button id="formatCode" type="button" title="Formatear SQL (Alt + Mayús + F)">Formatear</button>
        </div>
        <div id="programCode"></div>
        ${!trigger&&db.tables.length?`<label class="template-source">Tabla para plantillas<select id="templateTable">${db.tables.map(t=>`<option value="${t.id}" ${selected.has(t.id)?'selected':''}>${esc(t.name)}</option>`).join('')}</select></label>`:''}
        <small>Ctrl + Espacio para sugerencias · Escribe el cuerpo SQL sin CREATE. Al exportar se genera la declaración.</small>
      </section>
    </div>`,'Guardar',()=>{
      const name=$('#programName').value
      const obj={id:editing?item.id:uid(),kind,name,description:$('#programDescription').value,
        enabled:$('#enabled').checked,code:editor.getValue()}
      if(db.programs?.some(p=>p.id!==obj.id&&p.kind===kind&&p.name.toLowerCase()===name.toLowerCase())){
        return 'Ya existe un objeto de este tipo con ese nombre.'
      }
      if(trigger){
        obj.tableId=$('#triggerTable').value
        obj.timing=$('#triggerTiming').value
        obj.events=[...dialog.querySelectorAll('[name=event]:checked')].map(el=>el.value)
        if(!obj.events.length)return 'Selecciona al menos un evento.'
      }else{
        const error=params.validate()
        if(error)return error
        obj.parameters=$('#parameters').value.trim()
        if(kind==='function'){
          obj.returns=$('#returns').value.trim()
          if(!obj.returns)return 'Indica el tipo de retorno.'
        }
      }
      commit(()=>{
        if(editing)Object.assign(item,obj)
        else {
          showPrograms=true
          ;(db.programs??=[]).push(obj)
        }
        filter.value=''
        collapsedGroups.delete(kind)
      })
      if(!editing)fit()
    })
  const params=trigger?null:parameterPanel(kind,item.parameters)
  const editor=mountSQL(kind,item,params)
  dialog.querySelector('form').onkeydown=e=>{
    if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='s'){
      e.preventDefault()
      e.currentTarget.requestSubmit()
    }
  }
}

function removeTable(id){
  const triggers=(db.programs||[]).filter(p=>p.tableId===id)
  const warning=triggers.length?'<p>También se eliminarán estos triggers: '+triggers.map(p=>esc(p.name)).join(', ')+'.</p>':''
  modal('Eliminar '+esc(table(id).name),'Se eliminarán la tabla y sus relaciones.'+warning,'Eliminar',()=>commit(()=>{
    db.tables=db.tables.filter(t=>t.id!==id)
    if(triggers.length)db.programs=db.programs.filter(p=>p.tableId!==id)
    prune()
  }))
}

const programActions={
  programs:()=>switchMode('programs'),
  programPicker:(_,button)=>popup(button,availableKinds(db.engine).map(k=>['create_'+k,'Crear '+programKinds[k].label])),
  ...Object.fromEntries(Object.keys(programKinds).map(k=>['create_'+k,()=>editProgram(k)])),
  newProgram:kind=>editProgram(kind),
  editProgram:id=>editProgram(programById(id).kind,programById(id)),
  duplicateProgram:id=>editProgram(programById(id).kind,programById(id),true),
  togglePrograms:()=>{showPrograms=!showPrograms;render();fit()},
  focusProgram:id=>{
    showPrograms=true
    render()
    const p=programNodes.find(n=>n.id===id)
    zoom=1
    x=canvas.clientWidth/2-p.x-W/2
    y=canvas.clientHeight/2-p.y-height(p)/2
    view()
    highlightProgram(id)
  },
  programMenu:(id,button)=>popup(button,[['editProgram','Editar'],['focusProgram','Centrar en el lienzo'],['duplicateProgram','Duplicar'],['removeProgram','Eliminar']],id),
  removeProgram:id=>modal('Eliminar '+esc(programById(id).name),'El objeto se quitará del proyecto.','Eliminar',
    ()=>commit(()=>db.programs=db.programs.filter(p=>p.id!==id)))
}
