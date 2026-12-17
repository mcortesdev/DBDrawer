import {build} from 'esbuild'
import {readFileSync,writeFileSync,existsSync} from 'node:fs'

// Commit the bundle with the static frontend. Cargo and users need no Node installation.
const shared={bundle:true,minify:true,target:'es2022',legalComments:'none',format:'iife'}
const worker=await build({...shared,entryPoints:['monaco-editor/esm/vs/editor/editor.worker.js'],write:false})
const result=await build({...shared,entryPoints:['tools/editor.mjs'],outfile:'src/vendor/editor.js',
  loader:{'.ttf':'dataurl'},metafile:true,globalName:'SQLMonaco',
  define:{WORKER_SOURCE:JSON.stringify(worker.outputFiles[0].text)}})
const packages=new Set(Object.keys(result.metafile.inputs).filter(n=>n.startsWith('node_modules/')).map(n=>n.split('/')[1]))
const notices=[]
for(const name of packages){
  const root='node_modules/'+name+'/'
  for(const file of ['LICENSE','LICENSE.md','LICENSE.txt','ThirdPartyNotices.txt']){
    if(existsSync(root+file))notices.push(name+'\n'+readFileSync(root+file,'utf8'))
  }
}
writeFileSync('src/vendor/NOTICE.txt',notices.join('\n\n'))
