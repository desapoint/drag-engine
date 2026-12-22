const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url'),fs=require('node:fs');
function fixture(){
 const x=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm')))).exports;
 const s=(k,i=0)=>x.de_f_status(k,i),f=x.de_f_frame,seed=6,difficulty=0,assists=3;
 assert.equal(x.de_f_configure_route(seed,difficulty,assists,2),1);
 assert.equal(x.de_f_reward_model(2),1);assert.equal(x.de_f_launch_model(3),1);
 const events=[['m',3],['a',1,s(3)]];assert.equal(x.de_f_action(1,s(3)),1);
 for(let i=0;i<12000&&s(1);i++){
  const cmd=f(0)===0?1:0,last=events.at(-1);
  if(last[0]==='t'&&last[2]===cmd)last[1]++;else events.push(['t',1,cmd,100]);x.de_f_tick(cmd,1);
 }assert.equal(s(8),1);assert.equal(s(5),1);
 const expected={};for(let i=0;i<20;i++){const id=s(64,i);if(id)expected[id]={level:s(139,i),target:s(140,i)};}
 const available=Array.from({length:s(2)},(_,i)=>expected[s(3,i)]);
 assert(available.some(n=>n.level===1)&&available.some(n=>n.level===3));
 assert(available.find(n=>n.level===1).target>available.find(n=>n.level===3).target);
 const save={version:9,id:'level-branch',name:'Branch difficulty',seed,difficulty,assists,routeModel:2,rewardModel:2,updated:1,events};
 return {expected,save};
}
(async()=>{const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));const {expected,save}=fixture();
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-create:enabled').waitFor();
 await p.evaluate(save=>localStorage.setItem('drag-engine/f-e-save-v9/'+save.id,JSON.stringify(save)),save);
 async function load(){await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Branch difficulty/}).click();await q('#primary-nav [data-view=map]').click();await q('#route-tree').waitFor();}
 await load();
 const levels=['','Facile','Normal','Difficile','Extrême'];
 const read=()=>q('#route-tree [data-node-id]:not([data-kind=rival])').evaluateAll(nodes=>Object.fromEntries(nodes.map(n=>[n.dataset.nodeId,[+n.dataset.routeLevel,n.querySelector('.route-level').textContent]])));
 const shown=await read();for(const [id,info] of Object.entries(expected)) assert.deepEqual(shown[id],[info.level,levels[info.level]]);
 assert.equal(await q('#challenge .route-level').textContent(),'Difficile');
 const hard=q('#route-tree [data-state=open][data-route-level="3"]').first();assert(await hard.isEnabled());
 await hard.hover();assert.match(await q('#map-node-detail').innerText(),/DIFFICILE/);
 await p.mouse.move(1900,10);await p.waitForTimeout(200);
 if(process.env.CAPTURE)await p.screenshot({path:process.env.CAPTURE+'/map-difficulty-1920.png'});
 // All four nodes and their additional labels fit at each compared aspect ratio.
 for(const [width,height] of [[1920,1080],[1280,720],[390,844],[320,640]]){
  await p.setViewportSize({width,height});assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  const boxes=await q('#route-tree [data-column="2"]').evaluateAll(ns=>ns.map(n=>n.getBoundingClientRect().toJSON()));
  assert(boxes.slice(1).every((b,i)=>boxes[i].bottom<b.top),'labels must not overlap vertically');
 }
 await p.setViewportSize({width:1920,height:1080});await p.reload();await load();assert.deepEqual(await read(),shown,'levels survive saved-route reload exactly');
 await hard.click();await q('#stage-dialog').waitFor();assert.deepEqual(errors,[]);console.log('Map difficulty: actual faster hard target, explicit badge on each node, separate challenge level, hover detail, no overlapping labels, replay stability and actual hard race entry.');
}finally{await browser.close()}})().catch(e=>{console.error(e);process.exit(1)})
