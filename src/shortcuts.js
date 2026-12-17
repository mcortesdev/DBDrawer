const defaultKeys={
  panel:'B',pointer:'V',hand:'H',add:'T',link:'R',group:'Ctrl + G',arrange:'A',
  minus:'-',reset:'0',plus:'+',fit:'F',undo:'Ctrl + Z',redo:'Ctrl + Y',
  new:'Ctrl + N',open:'Ctrl + O',save:'Ctrl + S',tables:'1',refs:'2',programs:'3',
  sql:'Ctrl + Shift + E',image:'Ctrl + Shift + X',settings:'Ctrl + ,',Ayuda:'F1'
}
const fixedKeys={'Ctrl + F':'Buscar tabla','Escape':'Cancelar'}
const actionKeys=Object.keys(defaultKeys)
const shortcutButtons=()=>document.querySelectorAll('aside button[data-action],#zoom button[data-action]')

function keyCombo(event){
  const key=event.key
  if(event.isComposing||['Control','Alt','Meta','Shift','AltGraph','Dead','Unidentified','Process'].includes(key))return ''
  const parts=[]
  if(event.ctrlKey)parts.push('Ctrl')
  if(event.altKey)parts.push('Alt')
  if(event.metaKey)parts.push('Cmd')
  // '+' can require Shift on some keyboards. Treat printed punctuation as one key.
  if(event.shiftKey&&(key.length>1||/\p{L}/u.test(key)))parts.push('Shift')
  parts.push(key===' '?'Espacio':key.length===1?key.toUpperCase():key)
  return parts.join(' + ')
}

function shortcutConflicts(keys){
  const owners=new Map(Object.entries(fixedKeys))
  const conflicts=new Map()
  for(const id of actionKeys){
    const combo=keys[id]
    if(!combo)continue
    if(!owners.has(combo))owners.set(combo,id)
    else conflicts.set(id,owners.get(combo))
  }
  return conflicts
}

function readKeys(saved){
  const keys={}
  const used=new Set(Object.keys(fixedKeys))
  // Existing custom bindings take priority over newly introduced defaults.
  for(const id of actionKeys){
    const combo=saved?.[id]
    if(typeof combo==='string'&&combo.length<=60){
      keys[id]=used.has(combo)?'':combo
      used.add(combo)
    }
  }
  for(const id of actionKeys){
    if(id in keys)continue
    keys[id]=used.has(defaultKeys[id])?'':defaultKeys[id]
    used.add(keys[id])
  }
  return keys
}

function updateKeyHints(keys){
  for(const button of shortcutButtons()){
    const combo=keys[button.dataset.action]
    button.dataset.label??=button.title
    button.title=button.dataset.label+(combo?' ('+combo+')':'')
    button.setAttribute('aria-label',button.dataset.label)
  }
}

function shortcutEditor(){
  const section=$('#shortcuts')
  const buttons=[...shortcutButtons()]
  const names=new Map(buttons.map(b=>[b.dataset.action,b.dataset.label]))
  names.set('sql','Exportar SQL')
  names.set('image','Exportar imagen')
  const inputs=new Map()
  const warning=$('#keyWarning')
  const submit=$('dialog .actions .primary')
  const tabs=[['#generalTab','#preferences'],['#keysTab','#shortcuts']]
  if($('#updatesTab'))tabs.push(['#updatesTab','#settingsUpdates'])
  function showTab(active){
    for(const [tab,panel] of tabs){
      $(panel).hidden=tab!==active
      $(tab).setAttribute('aria-pressed',tab===active)
    }
    const reset=$('[data-action=resetPrefs]')
    reset.hidden=active==='#updatesTab'
    reset.textContent=active==='#keysTab'?'Restablecer atajos':'Restablecer ajustes'
  }
  for(const [tab] of tabs)$(tab).onclick=()=>showTab(tab)
  const values=()=>Object.fromEntries([...inputs].map(([id,input])=>[id,input.value]))
  function check(){
    const conflicts=shortcutConflicts(values())
    const invalid=new Set([...conflicts.keys(),...conflicts.values()])
    for(const [id,input] of inputs)input.setAttribute('aria-invalid',invalid.has(id))
    warning.textContent=[...conflicts].map(([id,other])=>
      inputs.get(id).value+' está asignado a «'+(names.get(other)||other)+'» y «'+names.get(id)+'».').join(' ')
    submit.disabled=conflicts.size>0
    $('#keysTab').classList.toggle('invalid',submit.disabled)
  }
  for(const id of actionKeys){
    const button=buttons.find(b=>b.dataset.action===id)
    const label=document.createElement('label')
    const symbol=button?.querySelector('svg')
    if(symbol)label.append(symbol.cloneNode(true))
    else label.insertAdjacentHTML('beforeend',icon(id==='image'?'image':'search',17))
    label.append(names.get(id))
    const input=document.createElement('input')
    input.readOnly=true
    input.dataset.shortcut=id
    input.placeholder='Sin atajo'
    input.onkeydown=e=>{
      if(e.key==='Tab')return
      e.preventDefault()
      e.stopPropagation()
      if(e.key==='Escape'){input.blur();return}
      const combo=keyCombo(e)
      if(!combo||e.repeat)return
      input.value=['Backspace','Delete'].includes(combo)?'':combo
      check()
    }
    label.append(input)
    $(button?.closest('#zoom')?'#canvasKeys':'#sidebarKeys').append(label)
    inputs.set(id,input)
  }
  function fill(keys){
    for(const [id,input] of inputs)input.value=keys[id]
    check()
  }
  showTab('#generalTab')
  fill(prefs.keys)
  return {values,fill}
}
