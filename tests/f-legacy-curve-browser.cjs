const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-create:enabled').waitFor();
 await p.evaluate(()=>{
   for(const [id,name,torqueModel,events] of [['mystery-alpha','Mystery alpha',2,[['m',3]]],['difficulty-alpha','Difficulty alpha',2,[['m',3]]],['map-alpha','Map alpha',2,[['m',3]]],['rank-alpha','Rank alpha',2,[['m',3]]],['shutdown-alpha','Shutdown alpha',2,[['m',3]]],['tire-alpha','Tire alpha',1,[['m',3]]],['previous-alpha','Previous alpha',1,[['m',3]]],['old-curve','Legacy curve',1,[['m',3]]],['opt-in','Opted in',1,[['m',3],['a',26,2]]],['new-curve','New curve v1',2,[['m',3]]]]){
     const old={version:id==='mystery-alpha'?8:id==='difficulty-alpha'?7:id==='map-alpha'?6:id==='rank-alpha'?5:id==='shutdown-alpha'?4:id==='tire-alpha'?3:id==='previous-alpha'?2:1,id,name,seed:2,difficulty:1,assists:0,updated:Date.now(),routeModel:2,rewardModel:2,torqueModel,events};
     localStorage.setItem('drag-engine/f-e-save-v'+old.version+'/'+id,JSON.stringify(old));
     if(window.dragSaves.start({},old)||window.dragSaves.replay({},old))throw Error('obsolete save accepted');
   }
 });
 await q('#open-slots').click();
 assert.equal(await q('.slot-entry').count(),0);
 assert.equal(await q('#slots-error').innerText(),'','no redundant warning');
 assert.equal(await q('.slot-obsolete').count(),10);
 for(const row of await q('.slot-obsolete').all())assert.match(await row.innerText(),/Ancienne version · incompatible/);
 await q('[data-screen=slots] .back-button').click();await q('#open-create').click();await q('#save-name').fill('Fresh alpha');
 await q('#create-start').click();
 assert(await q('[data-screen=map]').isVisible());
 assert.equal((await p.evaluate(()=>window.dragSaves.list()[0])).version,9);
 await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();await q('[data-garage-tab=dyno]').click();
 assert.equal(await q('#dyno-upgrade-curve,#dyno-curve-dialog').count(),0);
 assert.doesNotMatch(await q('#dyno-audio-status').innerText(),/ancienne/);
 await p.reload();await q('#open-slots:enabled').click();
 assert.equal(await q('.slot-entry').count(),1);
 await p.getByRole('button',{name:/Fresh alpha/}).click();assert(await q('[data-screen=map]').isVisible());
 assert.deepEqual(errors,[]);console.log('Alpha save reset: every v1 through v8 save is rejected; fresh v9 save loads; no legacy upgrade UI remains.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
