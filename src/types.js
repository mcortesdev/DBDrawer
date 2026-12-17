// Common column types supported by the editor, grouped by SQL dialect.
const columnTypes = (() => {
  const postgres = {
    'Números': 'smallint int integer bigint smallserial serial bigserial decimal numeric real float8 money',
    'Texto': 'char varchar text',
    'Fecha y hora': 'date time timetz timestamp timestamptz interval',
    'Otros': 'boolean uuid json jsonb bytea xml inet cidr macaddr'
  }
  const mysql = {
    'Números': 'tinyint smallint mediumint int integer bigint decimal numeric float double',
    'Texto': 'char varchar tinytext text mediumtext longtext',
    'Fecha y hora': 'date time datetime timestamp year',
    'Binarios': 'binary varbinary tinyblob blob mediumblob longblob',
    'Otros': 'boolean bit json geometry point'
  }
  const catalogs = {
    PostgreSQL: postgres,
    Supabase: postgres,
    MySQL: mysql,
    MariaDB: {...mysql, 'Otros': mysql['Otros'] + ' uuid'},
    SQLite: {'Afinidades': 'integer real text blob numeric'},
    'SQL Server': {
      'Números': 'tinyint smallint int bigint decimal numeric float real smallmoney money',
      'Texto': 'char varchar nchar nvarchar',
      'Fecha y hora': 'date time datetime datetime2 datetimeoffset smalldatetime',
      'Binarios': 'binary varbinary rowversion',
      'Otros': 'bit uniqueidentifier xml geography geometry hierarchyid'
    }
  }

  function parameters(engine, type) {
    if (engine === 'SQLite') return []
    if (['decimal','numeric'].includes(type)) {
      const limits = {MySQL:[65,30], MariaDB:[65,38], 'SQL Server':[38,38]}
      const [precision,scale] = limits[engine] || [1000,1000]
      return [['Precisión',1,precision,10],['Escala',0,scale,2]]
    }
    if (!['char','varchar','nchar','nvarchar','binary','varbinary'].includes(type)) return []
    let max = 10485760
    if (engine === 'SQL Server') max = type.startsWith('n') ? 4000 : 8000
    if (['MySQL','MariaDB'].includes(engine)) max = type.startsWith('var') ? 65535 : 255
    return [['Longitud',1,max,type.startsWith('var') || type==='nvarchar' ? 255 : 1]]
  }

  function mount(container, engine, initial) {
    const select = document.createElement('select')
    select.setAttribute('aria-label','Tipo de dato')
    const args = document.createElement('div')
    args.className = 'type-args'
    container.append(select,args)
    for (const [label,types] of Object.entries(catalogs[engine])) {
      const group = document.createElement('optgroup')
      group.label = label
      for (const type of types.split(' ')) group.append(new Option(type.toUpperCase(),type))
      select.append(group)
    }

    const [base,...values] = initial.toLowerCase().split(/[(),]/).map(s=>s.trim()).filter(Boolean)
    const params = parameters(engine,base)
    const known = [...select.options].some(o=>o.value===base)
    // Keep pre-existing declarations outside this catalog local to this column.
    const legacy = !known || values.length !== params.length || params.some(([,min,max],i)=>
      Number(values[i]) < min || Number(values[i]) > max)
    if (legacy) select.add(new Option(initial+' (actual)','legacy'))
    select.value = legacy ? 'legacy' : base

    function showArgs(existing) {
      args.replaceChildren()
      if (select.value==='legacy') return
      parameters(engine,select.value).forEach(([name,min,max,fallback],i)=>{
        const label = document.createElement('label')
        label.textContent = name
        const input = document.createElement('input')
        Object.assign(input,{type:'number',min,max,required:true,value:existing[i] ?? fallback})
        label.append(input)
        args.append(label)
      })
      if (args.childElementCount===2 && !['PostgreSQL','Supabase'].includes(engine)) {
        const [precision,scale] = args.querySelectorAll('input')
        const limit = Number(scale.max)
        precision.oninput = ()=>scale.max=Math.min(limit,Number(precision.value))
        precision.oninput()
      }
    }
    showArgs(values)
    select.onchange = ()=>showArgs([])
    return ()=>{
      if (select.value==='legacy') return initial
      const numbers = [...args.querySelectorAll('input')].map(input=>input.valueAsNumber)
      const result = select.value + (numbers.length ? '('+numbers.join(',')+')' : '')
      return result===initial.toLowerCase().replaceAll(' ','') ? initial : result
    }
  }
  return {mount,catalogs}
})()
