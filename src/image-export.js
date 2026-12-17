// Use world coordinates and standalone SVG primitives so the file works outside a webview.
function diagramScene(ids,framesEnabled){
  const tables=db.tables.filter(t=>ids.has(t.id))
  const byId=new Map(tables.map(t=>[t.id,t]))
  const columns=new Set(tables.flatMap(t=>t.cols.map(c=>c.id)))
  const refs=db.refs.filter(r=>columns.has(r.from)&&columns.has(r.to))
  const programs=programNodes.filter(n=>ids.has(n.id)).map(n=>{
    const cols=n.cols.filter(c=>byId.has(c.to))
    return {...n,cols,cardHeight:86+30*Math.max(1,cols.length)}
  })
  const nodes=[...tables,...programs]
  if(!nodes.length)return null
  const groups=framesEnabled?(db.groups||[]).flatMap(g=>{
    const members=g.members.map(id=>byId.get(id)).filter(Boolean)
    return members.length?[{...g,...groupBounds(members)}]:[]
  }):[]
  const boxes=[...groups,...nodes.map(n=>({x:n.x,y:n.y,width:W,height:height(n)}))]
  const lines=document.createElementNS('http://www.w3.org/2000/svg','svg')
  lines.innerHTML=diagramEdges(nodes,refs,programs)
  lines.querySelectorAll('title,.hit').forEach(el=>el.remove())
  if(lines.childElementCount){
    lines.style.cssText='position:fixed;visibility:hidden;pointer-events:none'
    document.body.append(lines)
    try{boxes.push(lines.getBBox())}finally{lines.remove()}
  }
  const left=Math.floor(Math.min(...boxes.map(b=>b.x)))-32
  const top=Math.floor(Math.min(...boxes.map(b=>b.y)))-32
  const width=Math.ceil(Math.max(...boxes.map(b=>b.x+b.width)))+32-left
  const h=Math.ceil(Math.max(...boxes.map(b=>b.y+b.height)))+32-top

  const measure=document.createElement('canvas').getContext('2d')
  const family='Segoe UI,Arial,sans-serif'
  function text(value,x,y,max,size=13,color='#f1f3f2',weight=400,right=false){
    measure.font=`${weight} ${size}px ${family}`
    let visible=value
    if(measure.measureText(value).width>max){
      let lo=0,hi=value.length
      while(lo<hi){
        const mid=Math.ceil((lo+hi)/2)
        if(measure.measureText(value.slice(0,mid)+'…').width<=max)lo=mid
        else hi=mid-1
      }
      visible=value.slice(0,lo)+'…'
    }
    const title=value===visible?'':'<title>'+esc(value)+'</title>'
    return `<text x="${x}" y="${y}" fill="${color}" font-size="${size}" font-weight="${weight}" text-anchor="${right?'end':'start'}">${title}${esc(visible)}</text>`
  }
  const glyph=(name,x,y,size,color)=>`<path transform="translate(${x} ${y}) scale(${size/24})" d="${paths[name]}" stroke="${color}" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`
  const divider=y=>`<path d="M1 ${y}H${W-1}" stroke="#383c3a"/>`
  const frames=groups.map(g=>`<g transform="translate(${g.x} ${g.y})">
    <rect width="${g.width}" height="${g.height}" rx="10" fill="${g.color}" fill-opacity=".1" stroke="${g.color}" stroke-width="1.5"/>
    ${glyph('group',14,10,16,g.color)}${text(g.name,38,24,g.width-52,15,g.color,600)}
  </g>`).join('')

  // Keep exact routed bends and cardinality badges, excluding interactive hit targets.
  for(const el of lines.children){
    if(el.matches('.dependency'))el.setAttribute('opacity',el.matches('.inactive')?.58:.8)
    for(const attr of [...el.attributes])if(attr.name.startsWith('data-'))el.removeAttribute(attr.name)
    el.removeAttribute('class')
  }
  const fk=new Set(refs.map(r=>r.from))
  function tableCard(t){
    const rows=t.cols.map((c,i)=>{
      const y=47+33*i
      const key=c.pk?glyph('key',14,y+9,14,'#ffcc67'):fk.has(c.id)?glyph('refs',14,y+9,14,'#8ebaff'):''
      measure.font='12px '+family
      const typeWidth=prefs.types?Math.min(104,Math.ceil(measure.measureText(c.type).width)+4):0
      return divider(y)+key+text(c.name,36,y+21,W-53-typeWidth)+
        (prefs.types?text(c.type,W-13,y+21,typeWidth,12,'#adb7b3',400,true):'')
    }).join('')
    return `<rect width="${W}" height="${height(t)}" rx="10" fill="#1c1f1e" stroke="#414644"/>
      <path d="M0 47V10Q0 0 10 0H228Q238 0 238 10V47Z" fill="${t.color}" fill-opacity=".1"/>
      <path d="M2 10Q2 2 10 2H228Q236 2 236 10" fill="none" stroke="${t.color}" stroke-width="4"/>
      ${glyph('table',14,16,17,t.color)}${text(t.name,40,30,W-54,15,'#fff',600)}${rows}`
  }
  function programCard(n){
    const {program:p,cols,color}=n
    const spec=programKinds[p.kind]
    const label=spec.label.toUpperCase()+(p.enabled?'':' · Inactivo')
    const detail=p.kind==='trigger'?p.timing+' '+p.events.join(', '):programSummary(p)
    const rows=cols.map((d,i)=>{
      const y=85+30*i
      return divider(y)+glyph('table',14,y+8,14,d.table.color)+text(d.table.name,35,y+19,104,12)+text(d.label,W-13,y+19,80,12,color,400,true)
    }).join('')||divider(85)+text('Sin tablas incluidas',14,104,210,12,'#bbc3bf')
    return `<g opacity="${p.enabled?1:.58}">
      <rect width="${W}" height="${height(n)}" rx="11" fill="#1b1e1d" stroke="${color}" stroke-opacity=".65"/>
      <rect width="${W}" height="85" rx="11" fill="${color}" fill-opacity=".06"/>
      ${glyph(spec.symbol,14,9,16,color)}${text(label,37,21,190,11,color,600)}
      ${text(p.name,14,50,210,16,'#fff',600)}${text(detail,14,73,210,12,'#bbc3bf')}${rows}</g>`
  }
  const cards=nodes.map(n=>`<g transform="translate(${n.x} ${n.y})">${n.program?programCard(n):tableCard(n)}</g>`).join('')
  const content=(frames+lines.innerHTML+cards).replace(/[\x00-\x08\x0b\x0c\x0e-\x1f\ufffe\uffff]/g,'').replaceAll(']]>',']]&gt;')
  const cardsForLayout=nodes.map(n=>({x:n.x-left,y:n.y-top,width:W,height:height(n)}))
  return {width,height:h,cards:cardsForLayout,svg(transparent,grid,layout){
    const dots=grid?'<defs><pattern id="dots" width="17" height="17" patternUnits="userSpaceOnUse"><circle cx="8" cy="8" r=".9" fill="#343736"/></pattern></defs>':''
    const background=fill=>`<rect x="${left}" y="${top}" width="${width}" height="${h}" fill="${fill}"/>`
    const body=dots+(transparent?'':background('#121414'))+(grid?background('url(#dots)'):'')+content
    const xml=layout?pdfPreview(layout,body,left,top,family):
      `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${h}" viewBox="${left} ${top} ${width} ${h}" font-family="${family}">${body}</svg>`
    return new Blob([xml],{type:'image/svg+xml;charset=utf-8'})
  }}
}

// Load the local converter only when the first PDF is requested.
async function diagramPDF(blob,width,height,layout){
  if(!window.DiagramPDF){
    await new Promise((resolve,reject)=>{
      const script=document.createElement('script')
      script.src='vendor/pdf.js'
      script.onload=resolve
      script.onerror=reject
      document.head.append(script)
    })
  }
  return window.DiagramPDF.create(blob,width,height,db.name,layout)
}

async function rasterizeDiagram(blob,width,height){
  const url=URL.createObjectURL(blob)
  try{
    const img=new Image()
    img.src=url
    await img.decode()
    const output=document.createElement('canvas')
    output.width=width
    output.height=height
    output.getContext('2d').drawImage(img,0,0,width,height)
    return await new Promise(resolve=>output.toBlob(resolve,'image/png'))
  }finally{URL.revokeObjectURL(url)}
}
