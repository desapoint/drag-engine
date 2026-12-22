const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce',permissions:['clipboard-read','clipboard-write']}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(()=>{const original=crypto.getRandomValues.bind(crypto);let next=2147483648;crypto.getRandomValues=a=>a instanceof Uint32Array&&a.length===1?(a[0]=next++,a):original(a);});
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await q('#open-create:enabled').click();const seed=q('#create-seed');assert(await seed.isVisible());assert.equal(await seed.inputValue(),'2147483648');
 assert.equal(await q('#create-save details').count(),0);await q('#copy-create-seed').click();await p.waitForFunction(()=>document.querySelector('#copy-create-seed').dataset.copied==='true');assert.equal(await p.evaluate(()=>navigator.clipboard.readText()),'2147483648');
 await seed.fill('4294967296');assert.equal(await seed.evaluate(e=>e.checkValidity()),false);
 await q('#create-start').click();assert(await q('#create-title').isVisible());assert.equal(await p.evaluate(()=>window.dragSaves.list().length),0);
 await seed.fill('4294967295');await q('#copy-create-seed').click();await p.waitForFunction(()=>document.querySelector('#copy-create-seed').dataset.copied==='true');assert.equal(await p.evaluate(()=>navigator.clipboard.readText()),'4294967295');
 await q('#create-start').click();await q('#route-tree').waitFor();const one=await p.evaluate(()=>window.dragSaves.list()[0]);assert.equal(one.seed,4294967295);
 await q('#map-back').click();await q('#open-menu').click();await q('#open-create').click();assert.equal(await seed.inputValue(),'2147483649','new seed on each entry');
 await p.evaluate(()=>{navigator.clipboard.writeText=()=>Promise.reject(Error('clipboard not available'));window.copyFallbackValue=null;document.execCommand=cmd=>{if(cmd!=='copy')return false;const a=document.activeElement;window.copyFallbackValue=a.value.slice(a.selectionStart,a.selectionEnd);return true;}});
 await seed.fill('42');await q('#copy-create-seed').click();await p.waitForFunction(()=>document.querySelector('#copy-create-seed').dataset.copied==='true');assert.equal(await p.evaluate(()=>window.copyFallbackValue),'42');
 await seed.fill('4294967295');await q('#create-start').click();await q('#route-tree').waitFor();const saves=await p.evaluate(()=>window.dragSaves.list());assert.equal(saves.length,2);assert(saves.every(s=>s.seed===4294967295),'pasted seed equals saved numeric seed');
 assert.deepEqual(errors,[]);await p.close();
 console.log('Seed visible, randomized on entry, actual browser clipboard copy, offline fallback, uint32 validation, same shared seed persisted without reroll.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
