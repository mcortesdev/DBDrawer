import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'

const {pdfLayout,paperSizes}=runInNewContext(readFileSync(new URL('../src/pdf-layout.js',import.meta.url),'utf8')+'\n;({pdfLayout,paperSizes})')
const scene={width:1094,height:804,cards:[]}
test('Una página centrada y sin recortes en cada formato y orientación',()=>{
  for(const paper of Object.keys(paperSizes))for(const orientation of ['portrait','landscape']){
    const {pageWidth:w,pageHeight:h,margin,scale,pages}=pdfLayout(scene,{paper,orientation})
    assert.equal(pages.length,1)
    assert.equal(w>h,orientation==='landscape')
    assert.ok(pages[0].x>=margin-1e-6&&pages[0].y>=margin-1e-6)
    assert.ok(Math.abs(2*pages[0].x+scene.width*scale-w)<1e-6)
    assert.ok(Math.abs(2*pages[0].y+scene.height*scale-h)<1e-6)
  }
})

test('El mosaico cubre la selección de izquierda a derecha y de arriba abajo',()=>{
  for(const percent of [0,25,75,100,200,400]){
    const {pageWidth:w,pageHeight:h,margin:m,scale,pages,columns,rows}=pdfLayout(scene,{paper:'Carta',orientation:'portrait',multiple:true,percent})
    assert.equal(pages.length,columns*rows)
    assert.ok(pages[0].x>=m-1e-6&&pages[0].y>=m-1e-6)
    assert.ok(pages.at(-1).x+scene.width*scale<=w-m+1e-6)
    assert.ok(pages.at(-1).y+scene.height*scale<=h-m+1e-6)
    pages.forEach(({x,y},i)=>{
      if(i%columns)assert.ok(Math.abs(pages[i-1].x-x-(w-2*m))<1e-6)
      if(i>=columns)assert.ok(Math.abs(pages[i-columns].y-y-(h-2*m))<1e-6)
    })
  }
})

test('El corte se mueve fuera de una tabla si hay espacio libre',()=>{
  const cards=[{x:400,y:20,width:238,height:180}]
  const layout=pdfLayout({...scene,height:300,cards},{paper:'Carta',orientation:'portrait',multiple:true,percent:100})
  assert.equal(layout.columns,2)
  const seam=(layout.pageWidth-layout.margin-layout.pages[0].x)/layout.scale
  assert.ok(seam<400||seam>638)
})

test('El tamaño libre conserva las proporciones originales',()=>{
  const layout=pdfLayout(scene,{paper:'auto'})
  assert.equal(layout.pageWidth,820.5)
  assert.equal(layout.pageHeight,603)
  assert.equal(layout.pages.length,1)
})
