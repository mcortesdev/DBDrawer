function exclusionReason(p,{engine,tables}){
  if(!p.enabled)return 'Inactivo'
  if(!sqlMask(p.code).trim())return 'Sin código'
  if(engine==='SQLite'&&p.kind!=='trigger')return 'No disponible en SQLite'
  if(p.kind==='trigger'&&!tables.some(t=>t.id===p.tableId))return 'Sin tabla'
  return ''
}

// Generate DDL from the stored body, without executing or modifying the project.
function exportPrograms(project){
  const {engine,tables,programs=[]}=project
  const pg=engine==='PostgreSQL'||engine==='Supabase'
  const mysql=engine==='MySQL'||engine==='MariaDB'
  const server=engine==='SQL Server'
  const quote=name=>mysql?'`'+name+'`':server?'['+name+']':'"'+name+'"'
  const skipped=[],active=[]
  for(const p of programs){
    const reason=exclusionReason(p,project)
    if(reason)skipped.push(p.name+' ('+reason+')')
    else active.push(p)
  }
  const statements=[]
  if(!active.length)return {statements,skipped,count:0}

  const reserved=new Set(programs.map(p=>p.name.toLowerCase()))
  function helperName(name){
    // PostgreSQL limits identifiers to 63 bytes. Project identifiers are ASCII.
    let candidate
    for(let i=0;;i++){
      const suffix='_trigger_fn'+(i?'_'+i:'')
      candidate=name.slice(0,63-suffix.length)+suffix
      if(!reserved.has(candidate.toLowerCase()))break
    }
    reserved.add(candidate.toLowerCase())
    return quote(candidate)
  }
  function postgresRoutine(signature,body){
    let tag='$dbdrawer$'
    while(body.includes(tag))tag=tag.slice(0,-1)+'_$'
    return signature+'\nLANGUAGE plpgsql\nAS '+tag+'\n'+body+'\n'+tag+';'
  }
  let delimiter='$$'
  if(mysql){
    while(active.some(p=>[p.code,p.parameters,p.returns].some(s=>s?.includes(delimiter))))delimiter+='$'
    statements.push('DELIMITER '+delimiter)
  }
  if(server)statements.push('GO')

  for(const p of orderedPrograms(active)){
    const name=quote(p.name)
    const trigger=p.kind==='trigger',fn=p.kind==='function'
    const body=programBlock(p,pg,server)
    let statement
    if(trigger){
      const tableName=quote(tables.find(t=>t.id===p.tableId).name)
      const events=[...new Set(p.events)].join(server?', ':' OR ')
      const timing=p.timing+' '+events
      const create='CREATE TRIGGER '+name
      if(server)statement=create+' ON '+tableName+'\n'+timing+'\nAS\n'+body
      else {
        const header=create+'\n'+timing+' ON '+tableName+'\nFOR EACH ROW'
        if(pg){
          const helper=helperName(p.name)
          statement=postgresRoutine('CREATE FUNCTION '+helper+'() RETURNS trigger',body)
            +'\n\n'+header+' EXECUTE FUNCTION '+helper+'();'
        }else statement=header+'\n'+body
      }
    }else{
      const params=p.parameters.trim()
      const args=server&&!fn?(params?'\n  '+params:''):'('+params+')'
      const outputs=pg&&splitSignature(params).some(part=>/^(OUT|INOUT)\s/i.test(part))
      const returns=fn&&!outputs?'\nRETURNS '+p.returns.trim():''
      const signature=(fn?'CREATE FUNCTION ':'CREATE PROCEDURE ')+(server?'[dbo].':'')+name+args+returns
      statement=pg?postgresRoutine(signature,body):signature+(server?'\nAS':'')+'\n'+body
    }
    if(mysql)statement=statement.replace(/;$/,'')+delimiter
    if(server)statement+='\nGO'
    statements.push(statement)
  }
  if(mysql)statements.push('DELIMITER ;')
  return {statements,skipped,count:active.length}
}

// Keep offsets intact while ignoring comments and literal contents during inspection.
function sqlMask(text){
  return text.replace(/--[^\n]*|\/\*[\s\S]*?\*\/|'(?:''|[^'])*'/g,
    token=>token[0]==="'"?'x'.repeat(token.length):' '.repeat(token.length))
}

function programBlock(p,pg,server){
  const code=p.code.trim()
  const mask=sqlMask(code)
  const end=mask.trimEnd().length
  const full=/^\s*BEGIN\b/i.test(mask)||pg&&/^\s*DECLARE\b/i.test(mask)
  const closing=full&&/\bEND\s*;?\s*$/i.exec(mask)
  const fallback=pg&&p.kind==='trigger'?
    (p.events.includes('DELETE')?(p.events.length===1?'RETURN OLD;':"IF TG_OP = 'DELETE' THEN\n    RETURN OLD;\n  END IF;\n  RETURN NEW;"):'RETURN NEW;'):''
  const insertReturn=before=>fallback&&!/\bRETURN\s+[^;]+;\s*$/i.test(before)?'  '+fallback+'\n':''
  if(closing){
    const extra=insertReturn(mask.slice(0,closing.index))
    const block=code.slice(0,closing.index)+extra+code.slice(closing.index,end).replace(/;$/,'')
    // Keep trailing comments away from terminators and client delimiters.
    const comment=code.slice(end).trim()
    return (comment?comment+'\n':'')+block+';'
  }
  const terminated=mask[end-1]===';'?code:code.slice(0,end)+';'+code.slice(end)
  const prefix=server&&p.kind==='trigger'?'  SET NOCOUNT ON;\n':''
  return 'BEGIN\n'+prefix+'  '+terminated+'\n'+insertReturn(sqlMask(terminated))+'END;'
}

// Emit directly referenced functions first, even when created later in the project.
function orderedPrograms(active){
  const functions=new Map(active.filter(p=>p.kind==='function').map(p=>[p.name.toLowerCase(),p]))
  const result=[],visited=new Set()
  function visit(p){
    if(visited.has(p))return
    visited.add(p)
    for(const m of sqlMask(p.code).matchAll(/\b(\w+)["`\]]?\s*\(/g)){
      const dependency=functions.get(m[1].toLowerCase())
      if(dependency)visit(dependency)
    }
    result.push(p)
  }
  functions.forEach(visit)
  for(const kind of ['procedure','trigger'])active.filter(p=>p.kind===kind).forEach(visit)
  return result
}


// Keep the complete table catalog for triggers targeting an existing database.
function selectedSQL(project,ids){
  const {engine,tables,refs,programs=[]}=project
  const mysql=['MySQL','MariaDB'].includes(engine)
  const q=s=>mysql?'`'+s+'`':engine==='SQL Server'?'['+s+']':'"'+s+'"'
  const type=s=>engine==='SQL Server'?s.replace(/^boolean$/i,'bit'):s
  const included=item=>ids.has(item.id)
  const deferred=[],missing=new Set(),omitted=new Set()
  const columns=new Map()
  for(const t of tables)for(const c of t.cols)columns.set(c.id,{t,c})
  const ddl=tables.filter(included).map(t=>{
    const cols=t.cols.map(c=>q(c.name)+' '+type(c.type)+(c.required?' NOT NULL':''))
    const keys=t.cols.filter(c=>c.pk).map(c=>q(c.name))
    if(keys.length)cols.push('PRIMARY KEY ('+keys.join(', ')+')')
    for(const r of refs){
      const {t:child,c}=columns.get(r.from)
      if(child!==t)continue
      const parent=columns.get(r.to)
      if(r.kind==='1:1'&&!(c.pk&&keys.length===1))cols.push('UNIQUE ('+q(c.name)+')')
      if(!included(parent.t)){
        omitted.add(parent.t.name)
        continue
      }
      const clause='FOREIGN KEY ('+q(c.name)+') REFERENCES '+q(parent.t.name)+' ('+q(parent.c.name)+')'
      if(engine==='SQLite')cols.push(clause)
      else deferred.push('ALTER TABLE '+q(t.name)+' ADD '+clause+';')
    }
    return 'CREATE TABLE '+q(t.name)+' (\n  '+cols.join(',\n  ')+'\n);'
  })
  const chosen=programs.filter(included)
  const routines=exportPrograms({...project,programs:chosen})
  const functions=new Map(programs.filter(p=>p.kind==='function'&&!included(p)).map(p=>[p.name.toLowerCase(),p.name]))
  for(const p of chosen){
    for(const d of dependencies(p,tables))if(!included(d.table))missing.add(d.table.name)
    for(const m of sqlMask(p.code).matchAll(/\b(\w+)["`\]]?\s*\(/g)){
      const fn=functions.get(m[1].toLowerCase())
      if(fn)missing.add(fn+'()')
    }
  }
  const warnings=[]
  if(omitted.size)warnings.push('Se omiten claves foráneas hacia '+[...omitted].join(', ')+'.')
  if(missing.size)warnings.push('Deben existir en el destino o incluirse en la exportación: '+[...missing].join(', ')+'.')
  const statements=[...ddl,...deferred,...routines.statements]
  const content=statements.length?['-- '+project.name+' · '+engine,...statements].join('\n\n'):''
  return {content,warnings}
}
