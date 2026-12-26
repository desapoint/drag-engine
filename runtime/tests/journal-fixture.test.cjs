// Test-only staging contract; hosted Chromium must also execute real fixtures.
const test=require('node:test'),assert=require('node:assert/strict'),vm=require('node:vm');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),{pathToFileURL,fileURLToPath}=require('node:url');
const {seedOnce,reloadChecked,mustMatchExisting,makeConfig,writeFixture}=require('./journal-fixture.cjs');
const sourceDir=fs.mkdtempSync(path.join(os.tmpdir(),'fixture-source-')),source=path.join(sourceDir,'offline.html');
const bytes=Buffer.from('<!doctype html><canvas id="game"></canvas>');fs.writeFileSync(source,bytes);
const url=pathToFileURL(source).href,key='drag-runtime-preview-v1';
const opts={raw:'[{"name":"Witness","events":[]}]',sessionMarker:'session-witness',localMarker:'local-witness',flag:'wasSeeded',alias:'initAlias'};
process.once('exit',()=>fs.rmSync(sourceDir,{recursive:true,force:true}));
function mock({failGoto=false,failReload=false,preexisting=false}={}){
 const local=new Map(preexisting?[[key,'existing']]:[]),session=new Map(),calls=[],persistent=[];let doc,timeOrigin=0,location;
 const storage=m=>({getItem:k=>m.has(k)?m.get(k):null,setItem:(k,v)=>m.set(k,String(v))});
 const page={
  once:(event,fn)=>{assert.equal(event,'close');page.close=async()=>fn()},
  addInitScript:async(fn,args)=>{persistent.push([fn,args]);calls.push('probe');},
  goto:async(target)=>{calls.push('goto');location=target;if(failGoto)throw Error('navigation failed');navigate(location,'navigate');},
  reload:async()=>{calls.push('reload');if(failReload)throw Error('reload failed');navigate(location,'reload');},
  evaluate:async(fn,arg)=>{if(fn.name==='writeFixture')calls.push('seed');return vm.runInNewContext('('+fn.toString()+')('+JSON.stringify(arg)+')',doc)},
  screenshot:async()=>{},
 };
 function navigate(target,type){
  const body=fs.readFileSync(fileURLToPath(target),'utf8'),token=body.match(/data-token="([a-f0-9]+)"/)?.[1];
  doc={location:{href:target,origin:'file://'},performance:{timeOrigin:++timeOrigin,getEntriesByType:()=>[{type}]},localStorage:storage(local),sessionStorage:storage(session),
   document:{getElementById:id=>id==='journal-fixture-staging'&&token?{dataset:{token}}:null}};
  doc.window=doc;doc.top=doc;
  persistent.forEach(([f,a])=>vm.runInNewContext('('+f.toString()+')('+JSON.stringify(a)+')',doc));
 }
 return {page,calls,persistent,local,session,navigate,location:()=>location};
}
const out=()=>fs.mkdtempSync(path.join(os.tmpdir(),'fixture-evidence-'));
test('explicit seed only once; exact app/reload bytes; read-only probe',async()=>{
 const m=mock(),o=out();
 try{
  const state=await seedOnce(m.page,url,{...opts,out:o});assert.equal(state.stageSeeded,true);assert.equal(state.injected,false);
  assert.notEqual(m.location(),url);assert.deepEqual(fs.readFileSync(fileURLToPath(m.location())),bytes);assert.deepEqual(fs.readFileSync(source),bytes);
  assert.deepEqual(m.calls,['goto','seed','probe','reload']);assert.equal(m.persistent.length,1);assert.equal(m.persistent[0][0].name,'readProbe');assert(!Object.hasOwn(m.persistent[0][1],'raw'));
  const paid='[{"name":"Witness","events":[{"Action":[26,3]}]}]';m.local.set(key,paid);
  const after=await reloadChecked(m.page,o);m.local.set(key,'[{"name":"Witness","events":[{"Action":[26,3]}],"started_ms":0}]');await after();
  const e=JSON.parse(fs.readFileSync(path.join(o,'fixture-reload-storage.json')));
  assert.equal(e.firstRead.preApp.raw,paid);assert.equal(e.firstRead.injected,false);
  await assert.rejects(seedOnce(m.page,url,opts),/only be seeded once/);assert.equal(m.calls.filter(x=>x==='seed').length,1);
 }finally{await m.page.close();assert(!fs.existsSync(fileURLToPath(m.location())));fs.rmSync(o,{recursive:true,force:true});}
});
test('unique per page directory, no shared artifact alteration',async()=>{
 const a=mock(),b=mock();try{await seedOnce(a.page,url,opts);await seedOnce(b.page,url,opts);assert.notEqual(a.location(),b.location());assert.deepEqual(fs.readFileSync(source),bytes);}finally{await a.page.close();await b.page.close();}
});
for(const [condition,error] of [['failGoto','navigation failed'],['failReload','reload failed'],['preexisting','staging storage must be empty']])test('cleanup on '+condition,async()=>{
 const m=mock({[condition]:true});await assert.rejects(seedOnce(m.page,url,opts),new RegExp(error));assert(!fs.existsSync(fileURLToPath(m.location())));assert.deepEqual(fs.readFileSync(source),bytes);
});
test('guard denies wrong document/token, preexisting data and child',()=>{
 for(const condition of ['wrong-url','wrong-token','existing','child']){
  const local=new Map(),session=new Map();if(condition==='existing')local.set(key,'already persisted');
  const storage=m=>({getItem:k=>m.has(k)?m.get(k):null,setItem:(k,v)=>m.set(k,String(v))});
  const d={location:{href:condition==='wrong-url'?'file:///wrong':url},document:{getElementById:()=>({dataset:{token:condition==='wrong-token'?'x':'token'}})},performance:{timeOrigin:1},localStorage:storage(local),sessionStorage:storage(session)};
  d.window=d;d.top=condition==='child'?{}:d;
  assert.throws(()=>vm.runInNewContext('('+writeFixture.toString()+')('+JSON.stringify({...makeConfig(url,opts),stageToken:'token'})+')',d));
  assert.equal(local.get(key),condition==='existing'?'already persisted':undefined);assert.equal(session.size,0);
 }
});
test('reload loses raw or markers and never reseeds',async()=>{
 for(const loss of ['journal','session','local']){
  const m=mock(),o=out();try{
   await seedOnce(m.page,url,opts);const original='[{"name":"Witness","events":[{"Action":[27,5]}]}]';m.local.set(key,original);
   const reload=m.page.reload;m.page.reload=async()=>{if(loss==='journal')m.local.delete(key);if(loss==='session')m.session.delete(opts.sessionMarker);if(loss==='local')m.local.delete(opts.localMarker);await reload();};
   await assert.rejects(reloadChecked(m.page,o),/before application startup/);
   assert.equal(m.calls.filter(x=>x==='seed').length,1);assert.equal(m.local.get(key),loss==='journal'?undefined:original);
   const e=JSON.parse(fs.readFileSync(path.join(o,'fixture-reload-storage.json')));assert.equal(e.before.raw,original);assert.equal(e.firstRead.injected,false);
  }finally{await m.page.close();fs.rmSync(o,{recursive:true,force:true});}
 }
});
test('pre-app probe detects transient overwrite later restored',async()=>{
 const m=mock(),o=out();try{
  await seedOnce(m.page,url,opts);const expected='[{"name":"Witness","events":[{"Action":[27,5]}]}]';m.local.set(key,expected);
  const reload=m.page.reload;m.page.reload=async()=>{m.local.set(key,opts.raw);await reload();m.local.set(key,expected);};
  await assert.rejects(reloadChecked(m.page,o),/before application startup/);assert.equal(m.local.get(key),expected);
  const e=JSON.parse(fs.readFileSync(path.join(o,'fixture-reload-storage.json')));assert.equal(e.firstRead.preApp.raw,opts.raw);assert.equal(e.firstRead.raw,expected);
 }finally{await m.page.close();fs.rmSync(o,{recursive:true,force:true});}
});
test('stale probe rejected even if raw unchanged',async()=>{
 const m=mock(),o=out();try{
  await seedOnce(m.page,url,opts);const reload=m.page.reload;m.page.reload=async()=>{const prev=await m.page.evaluate(()=>window.__dragJournalPreApp);await reload();await m.page.evaluate(old=>{window.__dragJournalPreApp={...old,navigation:'reload',injected:false}},prev);};
  await assert.rejects(reloadChecked(m.page,o),/actual reloaded document/);
 }finally{await m.page.close();fs.rmSync(o,{recursive:true,force:true});}
});
test('semantic comparison allows only known benign defaults',()=>{
 mustMatchExisting([{events:[],started_ms:0}],[{events:[]}],'valid');
 assert.throws(()=>mustMatchExisting([{events:[],started_ms:99}],[{events:[]}],'bad default'));
 assert.throws(()=>mustMatchExisting([{events:[],unknown:0}],[{events:[]}],'unknown'));
 assert.throws(()=>mustMatchExisting([{events:[]}],[{events:[1]}],'changed'));
 assert.throws(()=>mustMatchExisting([{events:[{Action:[1,2],extra:0}]}],[{events:[{Action:[1,2]}]}],'nested addition'));
 assert.throws(()=>mustMatchExisting([],[{events:[]}],'lost'));
});
