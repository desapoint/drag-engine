const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-create:enabled').waitFor();
 await p.evaluate(()=>{const s=window.dragSaves.create('Legacy curve',2,1,0);delete s.torqueModel;s.events=[['m',3]];window.dragSaves.save(s)});
 const load=async()=>{await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Legacy curve/}).click();await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();await q('[data-garage-tab=dyno]').click();};
 await load();const snapshot=await p.evaluate(()=>window.dragSaves.list()[0]);
 assert(await q('#dyno-upgrade-curve').isVisible());assert.match(await q('#dyno-audio-status').innerText(),/ancienne courbe/);
 await q('#dyno-upgrade-curve').click();await q('#dyno-curve-cancel').click();
 assert.deepEqual((await p.evaluate(()=>window.dragSaves.list()[0])).events,snapshot.events);
 await q('#dyno-upgrade-curve').click();await q('#dyno-curve-accept').click();
 assert(await q('#dyno-upgrade-curve').isHidden());assert.doesNotMatch(await q('#dyno-audio-status').innerText(),/ancienne/);
 const updated=await p.evaluate(()=>window.dragSaves.list()[0]);
 assert.deepEqual(updated.events.slice(-1),[['a',26,2]]);
 assert.equal(updated.torqueModel,undefined,'old starting rules are preserved for replay');
 assert.deepEqual(updated.events.slice(0,-1),snapshot.events);
 await p.reload();await load();assert(await q('#dyno-upgrade-curve').isHidden());assert.doesNotMatch(await q('#dyno-audio-status').innerText(),/ancienne/);
 assert.deepEqual(errors,[]);console.log('Existing save can adopt revised torque model without resetting the run; reload verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
