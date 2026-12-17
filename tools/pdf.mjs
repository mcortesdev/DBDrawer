import PDFDocument from 'pdfkit/js/pdfkit.standalone.js'
import drawSVG from 'svg-to-pdfkit'
import regular from '@fontsource/inter/files/inter-latin-400-normal.woff'
import bold from '@fontsource/inter/files/inter-latin-600-normal.woff'

export async function create(svg,width,height,title,layout){
  const {pageWidth,pageHeight,scale,margin,pages}=layout
  const doc=new PDFDocument({autoFirstPage:false,size:[pageWidth,pageHeight],margin:0,info:{Title:title,Creator:'DBDrawer'}})
  doc.registerFont('Regular',regular)
  doc.registerFont('Bold',bold)
  const source=new DOMParser().parseFromString(await svg.text(),'image/svg+xml').documentElement
  if(source.localName!=='svg')throw Error('SVG inválido')
  // The SVG adapter paints pattern fills as solid black with this PDFKit version.
  const grid=source.querySelector('#dots')
  const background=source.querySelector(':scope > rect[fill="#121414"]')
  background?.remove()
  source.querySelector(':scope > rect[fill="url(#dots)"]')?.remove()
  grid?.remove()
  source.querySelectorAll('title').forEach(el=>el.remove())
  // The Latin font subset has no arrow glyph. Keep the return marker as a path.
  for(const el of source.querySelectorAll('text')){
    if(!el.textContent.startsWith('→ '))continue
    const x=Number(el.getAttribute('x')),y=Number(el.getAttribute('y'))
    const arrow=source.ownerDocument.createElementNS(source.namespaceURI,'path')
    arrow.setAttribute('d',`M${x} ${y-4}h10m-4 -4l4 4-4 4`)
    arrow.setAttribute('stroke',el.getAttribute('fill'))
    arrow.setAttribute('fill','none')
    el.before(arrow)
    el.setAttribute('x',x+14)
    el.textContent=el.textContent.slice(2)
  }
  return new Promise((resolve,reject)=>{
    const chunks=[]
    doc.on('data',chunk=>chunks.push(chunk))
    doc.on('error',reject)
    doc.on('end',()=>resolve(new Blob(chunks,{type:'application/pdf'})))
    for(const {x,y} of pages){
      doc.addPage()
      doc.save().rect(margin,margin,pageWidth-2*margin,pageHeight-2*margin).clip()
      doc.translate(x,y).scale(scale)
      if(background)doc.rect(0,0,width,height).fill(background.getAttribute('fill'))
      if(grid){
        const pattern=doc.pattern([0,0,17,17],17,17,'1.8 w 1 J 8 8 m 8 8 l S')
        doc.save().rect(0,0,width,height).fill([pattern,'#343736']).restore()
      }
      drawSVG(doc,source,0,0,{
        width,height,assumePt:true,
        fontCallback:(_,isBold)=>isBold?'Bold':'Regular'
      })
      doc.restore()
    }
    doc.end()
  })
}
