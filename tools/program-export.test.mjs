import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'
import {DatabaseSync} from 'node:sqlite'

const source=['parameters','program-draw','program-export'].map(name=>readFileSync(new URL('../src/'+name+'.js',import.meta.url),'utf8')).join('\n')
const generate=runInNewContext(source+'\nexportPrograms')
const select=runInNewContext(source+'\nselectedSQL')
const tables=[{id:'t',name:'stock'}]
const trigger={enabled:true,kind:'trigger',name:'check_stock',tableId:'t',events:['INSERT'],timing:'BEFORE',code:'SELECT 1;'}
const fn={enabled:true,kind:'function',name:'doble',parameters:'n int',returns:'int',code:'RETURN n*2'}
const proc={enabled:true,kind:'procedure',name:'guardar',parameters:'',code:'BEGIN\n  SELECT 1;\nEND;'}
const sql=(engine,...programs)=>generate({engine,tables,programs}).statements.join('\n')

for(const engine of ['PostgreSQL','Supabase'])test(engine,()=>{
  const script=sql(engine,{...trigger,events:['UPDATE','DELETE'],code:'NEW.id := 1;'},
    {...proc,code:'NULL;'}, {...fn,name:'check_stock_trigger_fn',code:'RETURN doble(n);'},fn)
  assert.ok(script.indexOf('FUNCTION "doble"')<script.indexOf('FUNCTION "check_stock_trigger_fn"'))
  assert.match(script,/CREATE PROCEDURE "guardar"\(\)\nLANGUAGE plpgsql/)
  assert.match(script,/CREATE FUNCTION "check_stock_trigger_fn_1"\(\) RETURNS trigger/)
  assert.match(script,/RETURN OLD;[\s\S]+RETURN NEW;/)
  assert.match(script,/BEFORE UPDATE OR DELETE ON "stock"\nFOR EACH ROW EXECUTE FUNCTION "check_stock_trigger_fn_1"\(\);/)
  assert.ok(sql(engine,{...proc,code:"RAISE NOTICE '$dbdrawer$';"}).includes('AS $dbdrawer_$'))
})

for(const engine of ['MySQL','MariaDB'])test(engine,()=>{
  const script=sql(engine,{...trigger,code:'SET NEW.id = 1;'}, {...proc,parameters:'OUT n int'}, fn)
  assert.ok(script.startsWith('DELIMITER $$\nCREATE FUNCTION `doble`(n int)\nRETURNS int'))
  assert.ok(script.includes('CREATE PROCEDURE `guardar`(OUT n int)\nBEGIN\n  SELECT 1;\nEND$$'))
  assert.ok(script.endsWith('BEFORE INSERT ON `stock`\nFOR EACH ROW\nBEGIN\n  SET NEW.id = 1;\nEND$$\nDELIMITER ;'))
  assert.ok(sql(engine,{...proc,code:"SELECT '$$';"}).startsWith('DELIMITER $$$\n'))
})

test('SQL Server',()=>{
  const script=sql('SQL Server',{...trigger,timing:'INSTEAD OF',events:['INSERT','UPDATE']},
    {...proc,parameters:'@n int = 1 OUTPUT'},{...fn,parameters:'@n int',code:'RETURN @n*2;'})
  assert.ok(script.startsWith('GO\nCREATE FUNCTION [dbo].[doble](@n int)\nRETURNS int\nAS'))
  assert.ok(script.includes('GO\nCREATE PROCEDURE [dbo].[guardar]\n  @n int = 1 OUTPUT\nAS'))
  assert.ok(script.includes('GO\nCREATE TRIGGER [check_stock] ON [stock]\nINSTEAD OF INSERT, UPDATE\nAS'))
  assert.ok(script.endsWith('\nGO'))
})

test('SQLite ejecuta triggers con bloque y con una sentencia',()=>{
  const db=new DatabaseSync(':memory:')
  try{
    const code="SELECT RAISE(ABORT, 'negativo') WHERE NEW.id < 0"
    db.exec('CREATE TABLE stock(id INTEGER);'+sql('SQLite',{...trigger,code},
      {...trigger,name:'check_update',events:['UPDATE'],code:'BEGIN\n'+code+';\nEND;'}))
    db.exec('INSERT INTO stock VALUES(1)')
    assert.throws(()=>db.exec('INSERT INTO stock VALUES(-1)'),/negativo/)
    assert.throws(()=>db.exec('UPDATE stock SET id=-1'),/negativo/)
  }finally{db.close()}
})

test('Omite inactivos y borradores sin emitir delimitadores',()=>{
  const result=generate({engine:'MySQL',tables,programs:[{...fn,enabled:false},{...proc,code:'-- pendiente\n/* texto */'}]})
  assert.equal(result.count,0)
  assert.equal(result.statements.length,0)
  assert.equal(result.skipped.length,2)
})

test('Exportación parcial sin alterar el proyecto',()=>{
  const project={name:'tienda',engine:'PostgreSQL',tables:[
    {id:'t',name:'stock',cols:[{id:'fk',name:'producto_id',type:'int'}]},
    {id:'p',name:'productos',cols:[{id:'pk',name:'id',type:'int',pk:true}]}
  ],refs:[{from:'fk',to:'pk'}],programs:[{...trigger,id:'tr',code:'NEW.producto_id := doble(1);'},{...fn,id:'f'}]}
  const original=structuredClone(project)
  const only=(...ids)=>select(project,new Set(ids))
  assert.equal(only().content,'')
  assert.doesNotMatch(only('t').content,/REFERENCES|CREATE TRIGGER/)
  assert.match(only('t').warnings.join(),/productos/)
  assert.match(only('tr').warnings.join(),/stock.*doble/)
  assert.match(only('tr').content,/CREATE TRIGGER/)
  assert.doesNotMatch(only('tr').content,/CREATE TABLE|CREATE FUNCTION "doble"/)
  assert.match(only('t','p').content,/ALTER TABLE "stock" ADD FOREIGN KEY/)
  assert.equal(only('t','p','tr','f').warnings.length,0)
  project.engine='SQLite'
  assert.match(only('t','p').content,/FOREIGN KEY/)
  assert.doesNotMatch(only('t','p').content,/ALTER TABLE/)
  project.engine='PostgreSQL'
  assert.deepEqual(project,original)
})

