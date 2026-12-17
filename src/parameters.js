// The stored signature stays plain SQL so older projects and custom declarations round-trip.
function splitSignature(text){
  const parts=[]
  let depth=0,quote='',start=0
  for(let i=0;i<text.length;i++){
    const ch=text[i]
    if(quote){
      if(ch===quote){
        if(text[i+1]===quote)i++
        else quote=''
      }
    }else if(["'",'"',"`"].includes(ch))quote=ch
    else if(ch==='('||ch==='[')depth++
    else if(ch===')'||ch===']')depth--
    else if(ch===','&&!depth){parts.push(text.slice(start,i).trim());start=i+1}
  }
  if(text.trim())parts.push(text.slice(start).trim())
  return parts
}

function parameterModes(engine,kind){
  if(engine==='SQL Server')return kind==='procedure'?['IN','OUTPUT']:['IN']
  if(kind==='function'&&['MySQL','MariaDB'].includes(engine))return ['IN']
  return ['IN','OUT','INOUT']
}

function parseParameter(part,engine,kind){
  const server=engine==='SQL Server'
  const output=server&&/\s+OUTPUT$/i.test(part)
  if(output)part=part.replace(/\s+OUTPUT$/i,'')
  const match=part.match(/^(?:(INOUT|IN|OUT)\s+)?(@?[a-z_]\w*)\s+([a-z_]\w*(?:\(\d+(?:,\s*\d+)?\))?)(?:\s+(OUTPUT))?(?:\s+(?:DEFAULT|=)\s+(.+))?$/i)
  if(!match||server!==match[2].startsWith('@'))return null
  const direction=output?'OUTPUT':(match[4]||match[1]||'IN').toUpperCase()
  if(!parameterModes(engine,kind).includes(direction))return null
  return {direction,name:match[2],type:match[3],value:match[5]||''}
}

function parameterPanel(kind,initial){
  const engine=db.engine
  const raw=$('#parameters'),rows=$('#paramRows'),toggle=$('#parameterMode')
  const server=engine==='SQL Server'
  const modes=parameterModes(engine,kind)
  const defaults=['PostgreSQL','Supabase','SQL Server'].includes(engine)
  let manual=false
  raw.value=initial
  const read=()=>[...rows.children].map(row=>({
    name:row.querySelector('.param-name').value.trim(),
    type:row.querySelector('.param-type').value.trim(),
    direction:row.querySelector('select').value,
    value:row.querySelector('.param-default')?.value.trim()||''
  }))
  function sync(){
    raw.value=read().map(({direction,name,type,value})=>{
      const prefix=direction==='IN'||server?'':direction+' '
      const fallback=value?(server?' = ':' DEFAULT ')+value:''
      return prefix+name+' '+type+fallback+(direction==='OUTPUT'?' OUTPUT':'')
    }).join(', ')
  }
  function append(p={direction:'IN',name:server?'@':'',type:'int',value:''}){
    const row=document.createElement('div')
    row.className='param-row'
    row.innerHTML=`<input aria-label="Nombre de parámetro" class="param-name" placeholder="Nombre" value="${esc(p.name)}">
      <select aria-label="Dirección" ${modes.length===1?'disabled':''}>${modes.map(m=>'<option>'+m+'</option>').join('')}</select>
      ${btn('removeParam','close','','Quitar parámetro')}
      <input aria-label="Tipo de parámetro" class="param-type" list="sqlTypes" placeholder="Tipo" value="${esc(p.type)}">
      ${defaults?'<input aria-label="Valor predeterminado" class="param-default" placeholder="Predeterminado" value="'+esc(p.value)+'">':''}`
    row.querySelector('select').value=p.direction
    row.querySelector('button').onclick=()=>{row.remove();sync()}
    rows.append(row)
  }
  function switchMode(useText){
    if(!useText){
      const parts=splitSignature(raw.value).map(s=>parseParameter(s,engine,kind))
      if(parts.some(p=>!p||(!defaults&&p.value))){
        useText=true
        $('#paramHint').textContent='Esta firma usa sintaxis personalizada. Puedes editarla directamente en SQL.'
      }else{
        rows.replaceChildren()
        parts.forEach(append)
        $('#paramHint').textContent=''
      }
    }
    manual=useText
    rows.hidden=manual
    $('#addParam').hidden=manual
    raw.hidden=!manual
    toggle.textContent=manual?'Editar por filas':'Editar como SQL'
  }
  toggle.onclick=()=>switchMode(!manual)
  rows.oninput=sync
  $('#addParam').onclick=()=>{append();sync();rows.lastElementChild.querySelector('input').focus()}
  switchMode(false)
  return {
    names:()=>manual?splitSignature(raw.value).map(s=>{
      const parsed=parseParameter(s,engine,kind)
      if(parsed)return parsed
      const custom=s.match(/^(?:(INOUT|IN|OUT)\s+)?(@?[a-z_]\w*)\s+(.+)$/i)
      return custom&&{direction:custom[1]?.toUpperCase()||'IN',name:custom[2],type:custom[3]}
    }).filter(Boolean):read(),
    validate(){
      if(manual)return
      const seen=new Set()
      for(const p of read()){
        if(!(server?/^@[a-z_]\w*$/i:/^[a-z_]\w*$/i).test(p.name)||!p.type)return 'Revisa el nombre y el tipo de cada parámetro.'
        if(seen.has(p.name.toLowerCase()))return 'Los nombres de los parámetros deben ser únicos.'
        seen.add(p.name.toLowerCase())
      }
    }
  }
}
