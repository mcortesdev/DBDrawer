import {build} from 'esbuild'
import {readFileSync,writeFileSync} from 'node:fs'

await build({
  entryPoints:['tools/pdf.mjs'],outfile:'src/vendor/pdf.js',bundle:true,minify:true,
  target:'es2022',format:'iife',globalName:'DiagramPDF',loader:{'.woff':'binary'},
  legalComments:'eof'
})
const packages=['pdfkit','svg-to-pdfkit','@fontsource/inter']
writeFileSync('src/vendor/PDF-NOTICE.txt',packages.map(name=>
  name+'\n'+readFileSync('node_modules/'+name+'/LICENSE','utf8')
).join('\n\n'))
