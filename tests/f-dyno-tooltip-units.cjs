const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await q('#open-create:enabled').click();await q('#save-name').fill('Dyno curve fixture');await q('#create-start').click();
 assert.equal((await p.evaluate(()=>window.dragSaves.list()[0])).torqueModel,2);
 const snap=await p.evaluate(()=>window.dragSaves.list()[0]);
 await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();await q('[data-garage-tab=dyno]').click();
 const initialScale=await q('#dyno-chart').getAttribute('data-scale');
 const plotBounds=await q('#dyno-chart').boundingBox();
 await q('#dyno-pull:enabled').click();
 assert.equal(await q('#dyno-chart').getAttribute('data-scale'),initialScale);
 await q('#dyno-chart[data-inspectable=true]').waitFor({timeout:40000});
 assert.equal(await q('#dyno-chart').getAttribute('data-scale'),initialScale,'never rescale at the result');
 assert.deepEqual(await q('#dyno-chart').boundingBox(),plotBounds,'chart dimensions stay fixed');
 const originalPath=await q('#dyno-chart path[stroke="#aee2f5"]').getAttribute('d');
 async function hover(rpm){
   const pt=await q('#dyno-chart').evaluate((svg,r)=>{const p=new DOMPoint(80+846*(r-1000)/6000,200).matrixTransform(svg.getScreenCTM());return {x:p.x,y:p.y}},rpm);
   await p.mouse.move(pt.x,pt.y);return q('#dyno-hover').innerText().catch(()=>q('#dyno-hover').textContent());
 }
 const h=await hover(5000);
 assert.match(h,/5\s*000 tr\/min/);assert.match(h,/hp/);assert.match(h,/N·m/);
 assert.equal(await q('#dyno-hover circle').count(),2);
 if(process.env.DRAG_DYNO_TOOLTIP)await p.screenshot({path:process.env.DRAG_DYNO_TOOLTIP});
 const hpText=await q('#dyno-hp-out').innerText(),tq=await q('#dyno-tq-out').innerText();
 // Settings are separate, display-only and the last measured curve survives
 // returning to the same bench setup.
 await q('.session-controls [data-view=setup]').click();
 await q('#torque-units').selectOption('lbft');await q('#power-units').selectOption('kw');await q('#boost-units').selectOption('bar');
 assert.deepEqual(await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-engine/race-units-v1'))),{distance:'metric',speed:'kmh',torque:'lbft',power:'kw',boost:'bar'});
 await q('#primary-nav [data-view=garage]').click();await q('[data-garage-tab=dyno]').click();
 assert.equal(await q('#dyno-chart').getAttribute('data-inspectable'),'true');
 assert.equal(await q('#dyno-chart').getAttribute('data-scale'),initialScale);
 assert.equal(await q('#dyno-chart path[stroke="#aee2f5"]').getAttribute('d'),originalPath,'units do not change curve geometry');
 const converted=await hover(5000);assert.match(converted,/lb·pi/);assert.match(converted,/kW/);
 assert.notEqual(await q('#dyno-hp-out').innerText(),hpText);assert.notEqual(await q('#dyno-tq-out').innerText(),tq);
 const saved=await p.evaluate(()=>window.dragSaves.list()[0]);assert.deepEqual(saved.events,snap.events);
 await q('[data-garage-tab=parts]').click();await q('#inventory-layout [data-part-key=fitted]').click();
 assert.match(await q('#inventory-layout .parts-detail').innerText(),/133 lb·pi/);
 assert.deepEqual(errors,[]);console.log('Actual smooth dyno, hover markers, RPM/power/torque values, independent units, cached sweep, and save unchanged.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
