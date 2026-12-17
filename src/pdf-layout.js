// Sheet geometry in PDF points. Source diagrams use CSS pixels (96 per inch).
const mm=72/25.4
const paperSizes={
  A4:[210*mm,297*mm],A3:[297*mm,420*mm],A2:[420*mm,594*mm],
  A1:[594*mm,841*mm],A0:[841*mm,1189*mm],A5:[148*mm,210*mm],
  Carta:[612,792],Legal:[612,1008],Tabloide:[792,1224]
}
const maxPDFPages=256

// Move the tile seams into gaps between cards when there is spare space.
function posterOffset(length,span,count,intervals){
  const slack=Math.max(0,count*span-length)
  if(count===1)return {offset:slack/2,cuts:0}
  const changes=[]
  for(const [start,end] of intervals){
    const first=Math.max(1,Math.ceil((start-3)/span))
    const last=Math.min(count-1,Math.floor((end+3+slack)/span))
    for(let i=first;i<=last;i++){
      changes.push([i*span-end-3,1],[i*span-start+3,-1])
    }
  }
  changes.push([Math.max(slack,1e-7),0])
  changes.sort((a,b)=>a[0]-b[0])
  let left=0,cuts=0,best=slack/2,minimum=Infinity
  for(const [x,delta] of changes){
    if(x>left){
      const offset=Math.max(left,Math.min(x,slack/2))
      if(cuts<minimum||cuts===minimum&&Math.abs(offset-slack/2)<Math.abs(best-slack/2)){
        minimum=cuts
        best=offset
      }
      left=x
    }
    if(x>=Math.max(slack,1e-7))break
    cuts+=delta
  }
  return {offset:best,cuts:minimum}
}

function pdfLayout({width,height,cards},{paper,orientation,multiple,percent}){
  if(paper==='auto'){
    const scale=Math.min(.75,14400/Math.max(width,height))
    return {pageWidth:width*scale,pageHeight:height*scale,scale,margin:0,columns:1,rows:1,pages:[{x:0,y:0}]}
  }
  const [short,long]=paperSizes[paper]
  const landscape=orientation==='landscape'
  const pageWidth=landscape?long:short,pageHeight=landscape?short:long
  const margin=10*mm,w=pageWidth-2*margin,h=pageHeight-2*margin
  const fit=Math.min(w/width,h/height)
  const automatic=multiple&&!percent
  const scale=automatic?Math.max(.75,fit*1.25):multiple ? .0075*percent : fit
  const columns=multiple?Math.ceil(width*scale/w):1
  const rows=multiple?Math.ceil(height*scale/h):1
  const pages=[]
  const layout={pageWidth,pageHeight,margin,columns,rows,scale,pages}
  if(columns*rows>maxPDFPages)return layout
  // Enlarge the image within the same sheet count, prioritizing intact cards.
  const limit=automatic?Math.min(w*columns/width,h*rows/height):scale
  const steps=automatic?16:0
  let dx,dy,best=Infinity
  for(let step=steps;step>=0;step--){
    const s=steps?scale+(limit-scale)*step/steps:scale
    const x=posterOffset(width*s,w,columns,cards.map(c=>[c.x*s,(c.x+c.width)*s]))
    const y=posterOffset(height*s,h,rows,cards.map(c=>[c.y*s,(c.y+c.height)*s]))
    if(x.cuts+y.cuts<best){
      best=x.cuts+y.cuts
      dx=x.offset
      dy=y.offset
      layout.scale=s
    }
    if(!best)break
  }
  for(let row=0;row<rows;row++)for(let col=0;col<columns;col++){
    pages.push({x:margin+dx-col*w,y:margin+dy-row*h})
  }
  return layout
}


function pdfPreview(layout,body,left,top,family){
  const {pageWidth:w,pageHeight:h,columns,rows,pages,scale,margin:m}=layout
  const gap=Math.min(w,h)*.04
  const sheets=pages.map(({x,y},i)=>{
    const dx=(i%columns)*(w+gap),dy=Math.floor(i/columns)*(h+gap)
    return `<g transform="translate(${dx} ${dy})">
      <rect width="${w}" height="${h}" fill="white"/>
      <svg x="${m}" y="${m}" width="${w-2*m}" height="${h-2*m}" overflow="hidden">
        <use href="#diagram" transform="translate(${x-m} ${y-m}) scale(${scale})"/>
      </svg>
    </g>`
  }).join('')
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${columns*(w+gap)-gap} ${rows*(h+gap)-gap}" font-family="${family}">
    <defs><g id="diagram" transform="translate(${-left} ${-top})">${body}</g></defs>${sheets}</svg>`
}
