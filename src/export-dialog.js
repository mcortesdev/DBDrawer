function exportSections(image,selection){
  const kinds={table:{title:'Tablas',symbol:'table',color:'#86baff'},...programKinds}
  const byId=new Map(db.tables.map(t=>[t.id,t]))
  return Object.entries(kinds).map(([kind,spec])=>{
    const items=kind==='table'?db.tables:(db.programs||[]).filter(p=>p.kind===kind)
    if(!items.length)return ''
    function row(item){
      const reason=kind==='table'||image?'':exclusionReason(item,db)
      const checked=selection?selection.has(item.id):!image||kind==='table'||showPrograms
      return `<label title="${esc(item.name)}">
        <input type="checkbox" value="${item.id}" name="object" ${reason?'disabled':checked?'checked':''}>
        <b>${esc(item.name)}</b>${reason?'<small>'+reason+'</small>':''}</label>`
    }
    const grouped=new Set()
    const groups=kind==='table'?(db.groups||[]).map(g=>{
      const members=g.members.map(id=>byId.get(id))
      g.members.forEach(id=>grouped.add(id))
      return `<div class="export-group">
        <label title="${esc(g.name)}"><input type="checkbox" name="group" value="${g.id}">
        ${icon('group',15,g.color)}<b>${esc(g.name)}</b><small></small></label>
        ${members.map(row).join('')}</div>`
    }).join(''):''
    const rows=items.filter(item=>!grouped.has(item.id)).map(row).join('')
    return `<section data-kind="${kind}">
      <label class="export-category"><input type="checkbox" name="category">
      ${icon(spec.symbol,16,spec.color)}${spec.title}<small></small></label>${groups}${rows}</section>`
  }).join('')
}

function openExport(initial){
  $('#exportNotice')?.remove()
  let mode,content,blob,url,width,height,layout
  const selections={}
  const outputFormat=()=>mode==='image'?$('#imageFormat').value:mode
  const selectionKey=()=>mode==='sql'?'sql':'diagram'
  modal('Exportar · '+esc(db.name),`
    <div class="export-tabs" role="group" aria-label="Tipo de exportación">
      <button type="button" data-format="sql">${icon('sql')} SQL</button>
      <button type="button" data-format="image">${icon('image')} Imagen</button>
      <button type="button" data-format="pdf">${icon('pdf')} PDF</button>
    </div>
    <div class="export-grid">
      <div class="export-options">
        <label class="export-all"><input type="checkbox" id="exportAll">Seleccionar todo<small></small></label>
        <div class="export-list"></div>
      </div>
      <div class="export-preview">
        <label for="sqlPreview">Vista previa SQL · ${db.engine}</label>
        <textarea id="sqlPreview" readonly wrap="off" placeholder="Selecciona al menos un objeto para exportar."></textarea>
        <div class="sql-skipped" role="status"></div>
      </div>
      <div class="image-export">
        <div class="image-sample"><img alt="Vista previa de la selección"><span>Selecciona al menos un objeto para exportar.</span></div>
        <div class="image-settings">
          <label id="formatOption">Formato<select id="imageFormat"><option value="png">PNG</option><option value="svg">SVG · Vectorial</option></select></label>
          <label id="scaleOption">Resolución<select id="imageScale">
            <option value="1">1× · Original</option><option value="2" selected>2× · Alta</option><option value="3">3× · Máxima</option>
          </select></label>
          <label id="paperOption" hidden>Hoja<select id="pdfPaper">
            ${Object.keys(paperSizes).map(name=>'<option>'+name+'</option>').join('')}
            <option value="auto">Al diagrama</option>
          </select></label>
          <label id="orientationOption" hidden>Orientación<select id="pdfOrientation">
            <option value="landscape">Horizontal</option><option value="portrait">Vertical</option>
          </select></label>
          <small id="imageSize" aria-live="polite"></small>
        </div>
        <div class="image-settings" id="pdfOptions" hidden>
          <label>Distribución<select id="pdfMode">
            <option value="fit">Ajustar a una página</option><option value="poster">Dividir en varias páginas</option>
          </select></label>
          <label id="posterOption">Escala<select id="pdfScale">
            <option value="0">Automática</option>
            ${[25,50,75,100,125,150,200,300,400].map(n=>`<option value="${n}">${n} %</option>`).join('')}
          </select></label>
        </div>
        <div class="image-settings">
          <label><input id="imageTransparent" type="checkbox">Fondo transparente</label>
          <label><input id="imageGrid" type="checkbox" ${prefs.grid?'checked':''}>Cuadrícula</label>
          <label ${db.groups?.length?'':'hidden'}><input id="imageGroups" type="checkbox" checked>Recuadros de grupos</label>
        </div>
      </div>
    </div>`,'Descargar',async()=>{
      if(submit.disabled)return 'Selecciona objetos para exportar.'
      const format=outputFormat()
      let file=mode==='sql'?content:blob
      try{
        if(format==='png')file=await rasterizeDiagram(blob,width,height)
        if(format==='pdf')file=await diagramPDF(blob,width,height,layout)
        if(!file)throw Error()
      }catch(error){
        console.error(error)
        return format==='pdf'?'No se pudo generar el PDF. Prueba el formato SVG.':'No se pudo generar la imagen. Prueba una resolución menor o el formato SVG.'
      }
      return download(file,format)
    })
  const options=$('.export-options'),submit=$('dialog .primary'),preview=$('.image-sample img')
  const checkboxes=root=>[...root.querySelectorAll('[name=object]:enabled')]
  function updateGroup(box,items){
    const n=items.filter(el=>el.checked).length
    box.disabled=!items.length
    box.checked=n>0&&n===items.length
    box.indeterminate=n>0&&n<items.length
    box.parentElement.querySelector('small').textContent=n+' / '+items.length
  }
  function refresh(){
    const items=checkboxes(options)
    updateGroup($('#exportAll'),items)
    for(const box of options.querySelectorAll('[name=category],[name=group]')){
      updateGroup(box,checkboxes(box.closest('section,.export-group')))
    }
    const ids=new Set(items.filter(el=>el.checked).map(el=>el.value))
    selections[selectionKey()]=ids
    $('#error').textContent=''
    if(url){URL.revokeObjectURL(url);url=null}
    if(mode==='sql'){
      const result=selectedSQL(db,ids)
      content=result.content
      $('#sqlPreview').value=content
      $('.sql-skipped').textContent=result.warnings.join(' ')
      submit.disabled=!content
      submit.textContent=invoke?'Guardar SQL como…':'Descargar SQL'
      return
    }
    const scene=diagramScene(ids,$('#imageGroups').checked)
    const format=outputFormat()
    const png=format==='png'
    const pdf=format==='pdf',paper=$('#pdfPaper').value
    const fixed=pdf&&paper!=='auto'
    const multiple=fixed&&$('#pdfMode').value==='poster'
    $('#formatOption').hidden=pdf
    $('#paperOption').hidden=!pdf
    $('#orientationOption').hidden=$('#pdfOptions').hidden=!fixed
    $('#posterOption').hidden=!multiple
    const factor=png?Number($('#imageScale').value):1
    $('#scaleOption').hidden=!png
    submit.textContent=invoke?'Guardar '+format.toUpperCase()+' como…':'Descargar '+format.toUpperCase()
    preview.hidden=!scene
    $('.image-sample span').hidden=!!scene
    $('.image-sample span').textContent='Selecciona al menos un objeto para exportar.'
    if(!scene){
      preview.removeAttribute('src')
      $('#imageSize').textContent=''
      submit.disabled=true
      blob=null
      return
    }
    width=scene.width*factor
    height=scene.height*factor
    layout=pdf?pdfLayout(scene,{paper,multiple,orientation:$('#pdfOrientation').value,percent:Number($('#pdfScale').value)}):null
    const count=pdf?layout.columns*layout.rows:0
    $('#imageSize').textContent=pdf?(count===1?'1 página':count+' páginas · '+layout.columns+' × '+layout.rows):width+' × '+height+' px'
    if(count>maxPDFPages){
      submit.disabled=true
      preview.hidden=true
      $('.image-sample span').hidden=false
      $('.image-sample span').textContent='Reduce la escala o elige una hoja más grande.'
      $('#error').textContent='El límite por exportación es de '+maxPDFPages+' páginas.'
      return
    }
    submit.disabled=png&&(width>16384||height>16384||width*height>64000000)
    if(submit.disabled)$('#error').textContent='El PNG sería demasiado grande. Reduce la resolución o selecciona SVG.'
    const transparent=$('#imageTransparent').checked,grid=$('#imageGrid').checked
    blob=scene.svg(transparent,grid)
    url=URL.createObjectURL(pdf?scene.svg(transparent,grid,layout):blob)
    preview.src=url
  }
  function switchExport(next){
    mode=next
    for(const tab of dialog.querySelectorAll('[data-format]'))tab.setAttribute('aria-pressed',tab.dataset.format===mode)
    $('.export-preview').hidden=mode!=='sql'
    $('.image-export').hidden=mode==='sql'
    $('.export-list').innerHTML=exportSections(mode!=='sql',selections[selectionKey()])||'<p>El proyecto está vacío.</p>'
    refresh()
  }
  for(const tab of dialog.querySelectorAll('[data-format]'))tab.onclick=()=>switchExport(tab.dataset.format)
  options.onchange=({target})=>{
    if(target.name!=='object'){
      for(const item of checkboxes(target.closest('section,.export-group')||options))item.checked=target.checked
    }
    refresh()
  }
  $('.image-export').onchange=refresh
  dialog.addEventListener('close',()=>{if(url)URL.revokeObjectURL(url)},{once:true})
  switchExport(initial)
}
