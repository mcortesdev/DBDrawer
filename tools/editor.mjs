import 'monaco-editor/esm/vs/editor/browser/coreCommands.js'
import 'monaco-editor/esm/vs/base/browser/ui/codicons/codiconStyles.js'
import 'monaco-editor/esm/vs/editor/contrib/bracketMatching/browser/bracketMatching.js'
import 'monaco-editor/esm/vs/editor/contrib/clipboard/browser/clipboard.js'
import 'monaco-editor/esm/vs/editor/contrib/comment/browser/comment.js'
import 'monaco-editor/esm/vs/editor/contrib/contextmenu/browser/contextmenu.js'
import 'monaco-editor/esm/vs/editor/contrib/find/browser/findController.js'
import 'monaco-editor/esm/vs/editor/contrib/hover/browser/hoverContribution.js'
import 'monaco-editor/esm/vs/editor/contrib/linesOperations/browser/linesOperations.js'
import 'monaco-editor/esm/vs/editor/contrib/multicursor/browser/multicursor.js'
import 'monaco-editor/esm/vs/editor/contrib/snippet/browser/snippetController2.js'
import 'monaco-editor/esm/vs/editor/contrib/suggest/browser/suggestController.js'
import 'monaco-editor/esm/vs/editor/contrib/tokenization/browser/tokenization.js'
import 'monaco-editor/esm/vs/editor/contrib/wordOperations/browser/wordOperations.js'
import * as monaco from 'monaco-editor/esm/vs/editor/editor.api.js'
import * as sql from 'monaco-editor/esm/vs/basic-languages/sql/sql.js'
import * as pgsql from 'monaco-editor/esm/vs/basic-languages/pgsql/pgsql.js'
import * as mysql from 'monaco-editor/esm/vs/basic-languages/mysql/mysql.js'
export {format} from 'sql-formatter'
export {monaco}

const workerUrl=URL.createObjectURL(new Blob([WORKER_SOURCE],{type:'text/javascript'}))
self.MonacoEnvironment={getWorker:()=>new Worker(workerUrl)}
for(const [id,dialect] of Object.entries({sql,pgsql,mysql})){
  monaco.languages.register({id})
  monaco.languages.setLanguageConfiguration(id,dialect.conf)
  monaco.languages.setMonarchTokensProvider(id,dialect.language)
}
monaco.editor.defineTheme('dbdrawer',{
  base:'vs-dark',inherit:true,
  rules:[{token:'keyword',foreground:'BAA2FF'},{token:'string',foreground:'97DAB3'},
    {token:'number',foreground:'F5BB76'},{token:'comment',foreground:'849893'}],
  colors:{'editor.background':'#131515','editor.lineHighlightBackground':'#1e2221',
    'editorLineNumber.foreground':'#77847f','editorCursor.foreground':'#b39aff',
    'editor.selectionBackground':'#473b69','editorSuggestWidget.background':'#222524'}
})
