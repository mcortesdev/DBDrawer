const sqlDialects={
  PostgreSQL:['pgsql','postgresql','RETURNING ILIKE PERFORM RAISE EXCEPTION LANGUAGE DECLARE LOOP CONFLICT','NOW DATE_TRUNC JSONB_BUILD_OBJECT STRING_AGG GEN_RANDOM_UUID'],
  MySQL:['mysql','mysql','DELIMITER ELSEIF LEAVE REPEAT UNTIL REPLACE DUPLICATE','IFNULL DATE_FORMAT GROUP_CONCAT LAST_INSERT_ID JSON_EXTRACT'],
  MariaDB:['mysql','mariadb','DELIMITER ELSEIF LEAVE REPEAT UNTIL REPLACE RETURNING','IFNULL DATE_FORMAT GROUP_CONCAT LAST_INSERT_ID JSON_EXTRACT'],
  SQLite:['sql','sqlite','PRAGMA RAISE ABORT FAIL IGNORE REPLACE RETURNING','STRFTIME DATETIME JULIANDAY IFNULL GROUP_CONCAT LAST_INSERT_ROWID'],
  'SQL Server':['sql','transactsql','TOP EXEC OUTPUT DECLARE THROW MERGE TRY CATCH NOCOUNT','GETDATE ISNULL DATEADD DATEDIFF NEWID SCOPE_IDENTITY']
}
sqlDialects.Supabase=sqlDialects.PostgreSQL
const commonSQL='SELECT FROM AS JOIN INNER LEFT RIGHT ON WHERE AND OR NOT NULL IS IN EXISTS INSERT INTO VALUES UPDATE SET DELETE GROUP BY HAVING ORDER ASC DESC DISTINCT UNION ALL WITH CASE WHEN THEN ELSE END BEGIN IF RETURN RETURNS CREATE FUNCTION PROCEDURE TRIGGER DEFAULT'
const sqlTypes=engine=>Object.values(columnTypes.catalogs[engine]).join(' ').split(' ').filter(t=>!t.endsWith('serial'))

function triggerRows(engine,events){
  const names=[]
  if(events.some(e=>e!=='DELETE'))names.push(engine==='SQL Server'?'inserted':'NEW')
  if(events.some(e=>e!=='INSERT'))names.push(engine==='SQL Server'?'deleted':'OLD')
  return names
}

function sqlSuggestions(monaco,model,pos,context){
  const {engine,tables,programs=[]}=db
  const [, ,keywords,functions]=sqlDialects[engine]
  const K=monaco.languages.CompletionItemKind
  const prefix=model.getLineContent(pos.lineNumber).slice(0,pos.column-1)
  const word=prefix.match(/[@\w]*$/)[0]
  const before=prefix.slice(0,prefix.length-word.length)
  const qualifier=before.match(/([\w]+)\.\s*$/)?.[1].toLowerCase()
  const range=new monaco.Range(pos.lineNumber,pos.column-word.length,pos.lineNumber,pos.column)
  const suggestions=[]
  const add=(label,kind,detail,rank=4,insertText=label)=>{
    suggestions.push({label,kind,detail,insertText,range,sortText:rank+label.toLowerCase()})
  }
  const tableByName=new Map(tables.map(t=>[t.name.toLowerCase(),t]))
  const aliases=new Map()
  const statement=model.getValue().split(';')[model.getValueInRange(new monaco.Range(1,1,pos.lineNumber,pos.column)).split(';').length-1]||''
  for(const m of statement.matchAll(/\b(?:FROM|JOIN|UPDATE|INTO)\s+(?:\w+\.)?(\w+)(?:\s+(?:AS\s+)?(\w+))?/gi)){
    const source=tableByName.get(m[1].toLowerCase())
    if(source&&m[2]&&!commonSQL.split(' ').includes(m[2].toUpperCase()))aliases.set(m[2].toLowerCase(),source)
  }
  if(context.table){
    for(const name of triggerRows(engine,context.events)){
      aliases.set(name.toLowerCase(),context.table)
      if(!qualifier)add(name,K.Variable,'Registro del trigger',0)
    }
  }
  const addColumns=t=>t.cols.forEach(c=>add(c.name,K.Field,t.name+' · '+c.type,qualifier?0:2))
  if(qualifier){
    const source=aliases.get(qualifier)||tableByName.get(qualifier)
    if(source)addColumns(source)
    else if(qualifier==='public'||qualifier==='dbo')tables.forEach(t=>add(t.name,K.Class,'Tabla',0))
    if(engine==='Supabase'&&qualifier==='auth')for(const name of ['uid','jwt'])add(name,K.Function,'Supabase',0,name+'()')
    return {suggestions}
  }
  const afterFrom=/\b(FROM|JOIN|UPDATE|INTO)\s+$/i.test(before)
  for(const t of tables){
    add(t.name,K.Class,'Tabla · '+t.cols.length+' columnas',afterFrom?0:1)
    if(!afterFrom)addColumns(t)
  }
  if(afterFrom)return {suggestions}
  for(const p of context.params)if(p.name)add(p.name,K.Variable,'Parámetro · '+p.type,0)
  for(const p of programs)if(p.kind!=='trigger')add(p.name,p.kind==='function'?K.Function:K.Method,
    p.name+'('+p.parameters+')'+(p.returns?' → '+p.returns:''),1)
  for(const word of (commonSQL+' '+keywords).split(' '))add(word,K.Keyword,engine)
  for(const fn of ('COUNT SUM AVG MIN MAX COALESCE UPPER LOWER '+functions).split(' '))add(fn,K.Function,engine)
  for(const type of sqlTypes(engine))add(type.toUpperCase(),K.TypeParameter,engine)
  return {suggestions}
}

function templatesFor(kind,context){
  const pg=['PostgreSQL','Supabase'].includes(db.engine),server=db.engine==='SQL Server'
  const trigger=kind==='trigger'
  const t=context.table||context.templateTable||db.tables[0]
  const name=t?.name||'mi_tabla',col=(t?.cols.find(c=>c.pk)||t?.cols[0])?.name||'id'
  const arg=context.params.find(p=>p.direction!=='OUT')?.name||'NULL'
  const row=triggerRows(db.engine,context.events)[0]||(server?'inserted':'NEW')
  const result=kind==='function'?'RETURN '+arg+';':pg?'NULL;':server?'SET NOCOUNT ON;':'SELECT 1;'
  const triggerBody=pg?"IF TG_OP = 'DELETE' THEN\n    RETURN OLD;\n  END IF;\n  RETURN NEW;":
    server?'SET NOCOUNT ON;\n  SELECT '+col+' FROM '+row+';':'SELECT '+row+'.'+col+';'
  const body=trigger?(db.engine==='MySQL'||db.engine==='MariaDB'?'SET @valor = '+row+'.'+col+';':triggerBody):result
  const templates={'Bloque básico':'BEGIN\n  '+body+'\nEND;'}
  if(trigger){
    if(db.engine==='SQLite')templates['Validar registro']="SELECT RAISE(ABORT, 'Valor requerido') WHERE "+row+'.'+col+' IS NULL;'
    else if(server)templates['Validar registro']="IF EXISTS (SELECT 1 FROM "+row+" WHERE "+col+" IS NULL)\n  THROW 50001, 'Valor requerido', 1;"
    else templates['Validar registro']='IF '+row+'.'+col+" IS NULL THEN\n  "+(pg?"RAISE EXCEPTION 'Valor requerido';":"SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'Valor requerido';")+'\nEND IF;'
  }else if(kind==='function'){
    templates['Retornar valor']='RETURN '+arg+';'
    templates['Contar registros']='RETURN (SELECT COUNT(*) FROM '+name+');'
  }else{
    templates['Consulta por clave']=(pg?'PERFORM ':'SELECT ')+col+'\nFROM '+name+'\nWHERE '+col+' = '+(arg==='NULL'?'1':arg)+';'
    const target=t?.cols.find(c=>!c.pk)?.name||'campo'
    const value=context.params.filter(p=>p.direction!=='OUT')[1]?.name||target
    templates['Actualizar registro']='UPDATE '+name+'\nSET '+target+' = '+value+'\nWHERE '+col+' = '+arg+';'
  }
  return templates
}

function mountSQL(kind,item,params){
  const {monaco,format}=SQLMonaco
  const [language,dialect]=sqlDialects[db.engine]
  const context=()=>({
    params:params?.names()||[],
    table:kind==='trigger'?table($('#triggerTable').value):null,
    templateTable:table($('#templateTable')?.value),
    events:[...dialog.querySelectorAll('[name=event]:checked')].map(el=>el.value)
  })
  const host=$('#programCode')
  const editor=monaco.editor.create(host,{
    value:item.code,language,theme:'dbdrawer',ariaLabel:'Código SQL',automaticLayout:true,
    minimap:{enabled:false},fontSize:14,lineHeight:22,tabSize:2,insertSpaces:true,
    padding:{top:12},scrollBeyondLastLine:false,wordBasedSuggestions:'off',
    quickSuggestions:{other:true,comments:false,strings:false},suggestOnTriggerCharacters:true,
    lineNumbersMinChars:3,folding:false,renderLineHighlight:'all',unicodeHighlight:{ambiguousCharacters:false}
  })
  const model=editor.getModel()
  const provider=monaco.languages.registerCompletionItemProvider(language,{
    triggerCharacters:['.','@',' '],
    provideCompletionItems:(model,pos)=>sqlSuggestions(monaco,model,pos,context())
  })
  const templates=$('#templates')
  for(const key of Object.keys(templatesFor(kind,context())))templates.add(new Option(key,key))
  function insert(text,range){
    editor.pushUndoStop()
    editor.executeEdits('dbdrawer',[{range,text,forceMoveMarkers:true}])
    editor.pushUndoStop()
    editor.focus()
  }
  templates.onchange=()=>{
    if(!templates.value)return
    const range=editor.getSelection()
    const before=range.startColumn>1?'\n':''
    const after=range.endColumn<model.getLineMaxColumn(range.endLineNumber)?'\n':''
    insert(before+templatesFor(kind,context())[templates.value]+after,range)
    templates.selectedIndex=0
  }
  const formatCode=()=>{
    try{
      const selection=editor.getSelection()
      const range=selection.isEmpty()?model.getFullModelRange():selection
      const text=model.getValueInRange(range)
      if(text.trim())insert(format(text,{language:dialect,keywordCase:'upper',tabWidth:2}),range)
      $('#error').textContent=''
    }catch{$('#error').textContent='No se pudo formatear este bloque. Selecciona una sentencia SQL e inténtalo de nuevo.'}
  }
  $('#formatCode').onclick=formatCode
  $('#suggestCode').onclick=()=>{editor.focus();editor.trigger('toolbar','editor.action.triggerSuggest',{})}
  editor.addCommand(monaco.KeyMod.Shift|monaco.KeyMod.Alt|monaco.KeyCode.KeyF,formatCode)
  editor.addCommand(monaco.KeyMod.CtrlCmd|monaco.KeyCode.KeyS,()=>host.closest('form').requestSubmit())
  dialog.addEventListener('close',()=>{
    provider.dispose()
    editor.dispose()
    if(!model.isDisposed())model.dispose()
  },{once:true})
  return editor
}
