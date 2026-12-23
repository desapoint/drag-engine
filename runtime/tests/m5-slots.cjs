const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const assert=require('node:assert/strict');
const [file]=process.argv.slice(2);if(!file)throw Error('Usage: node m5-slots.cjs offline.html');
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 try{
  const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  const errors=[];p.on('pageerror',e=>errors.push(e.message));
  await p.addInitScript(()=>{
    Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});
    if(localStorage.getItem('test-seeded'))return;
    localStorage.setItem('test-seeded','1');
    localStorage.setItem('drag-engine/f-e-save-v8/old-test',JSON.stringify({name:'Ancienne sauvegarde'}));
    localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([
      {rules_version:9,name:'Ancienne sauvegarde',seed:450,difficulty:1,assists:0,legacy_key:'drag-engine/f-e-save-v8/old-test',events:[]},
      {rules_version:27,name:'Compatible',seed:450,difficulty:1,assists:0,events:[{Action:[20,0]}]}
    ]));
    localStorage.setItem('unrelated-test','leave me alone');
  });
  await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1700);
  const click=async(x,y,ms=700)=>{await p.mouse.click(x,y);await p.waitForTimeout(ms)};
  await click(350,750);
  await click(350,310); // obsolete row must do nothing
  assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')).length),2);
  await click(780,310); // delete dialog for obsolete row
  await click(1291,396); // dismiss via X, no deletion
  assert.notEqual(await p.evaluate(()=>localStorage.getItem("drag-engine/f-e-save-v8/old-test")),null);
  await click(780,310); // re-open
  await click(785,591); // confirm
  await p.waitForFunction(()=>localStorage.getItem('drag-engine/f-e-save-v8/old-test')===null,null,{timeout:15000});
  const saves=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')));
  assert.equal(saves.length,1);assert.equal(saves[0].name,'Compatible');assert.equal(saves[0].rules_version,27);assert.deepEqual(saves[0].events,[{Action:[20,0]}]);
  await click(350,310);
  await click(400,1018); // valid imported journal resumes and accepts a new action
  const after=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);assert.deepEqual(after.events,[{Action:[20,0]},{Action:[11,0]}]);
  assert.equal(await p.evaluate(()=>localStorage.getItem('unrelated-test')),'leave me alone');
  assert.equal(errors.length,0,errors.join(';'));console.log('Incompatible row blocked/deleted, valid v12 replayed, unrelated storage untouched.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
