const {chromium}=require('playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{pathToFileURL}=require('node:url'),{resolve}=require('node:path');
const fixture=()=>{
 const wasm=fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm'));
 const x=new WebAssembly.Instance(new WebAssembly.Module(wasm)).exports;
 const seed=2,difficulty=0,assists=0;
 assert.equal(x.de_f_configure_route(seed,difficulty,assists,2),1);
 assert.equal(x.de_f_reward_model(2),1);
 assert.equal(x.de_f_launch_model(3),1);
 const events=[['m',3]],s=(k,i=0)=>x.de_f_status(k,i),f=x.de_f_frame;
 function action(op,arg){assert.equal(x.de_f_action(op,arg),1);events.push(['a',op,arg]);}
 for(let pass=0;pass<4;pass++){
  action(1,s(3));
  let launched=false;for(let j=0;j<12000&&s(1);j++){
   let cmd=0;if(j===0)cmd=1;
   else if(!launched&&f(1)===1){cmd=2;launched=true;}
   else if(launched&&f(9)>0&&f(9)<5&&f(2)>=5500)cmd=2;
   const e=events.at(-1);if(e[0]==='t'&&e[2]===cmd)e[1]++;else events.push(['t',1,cmd,100]);
   x.de_f_tick(cmd,1);
  }
  assert.equal(s(8),1,'fixture won race '+pass);
  if(s(23)){
   const cards=Array.from({length:s(23)},(_,i)=>s(24,i));
   action(8,cards.find(c=>c===18)||cards.find(c=>c!==9)||cards[0]);
  }
 }
 assert.equal(s(71),1);assert.equal(s(72,2),0);assert.equal(s(74,2),0);
 return {version:7,id:'atelier-diag',name:'Atelier diagnostic',updated:Date.now(),routeModel:2,rewardModel:2,seed,difficulty,assists,events};
};
(async()=>{const save=fixture(),browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await p.evaluate(s=>localStorage.setItem('drag-engine/f-e-save-v7/'+s.id,JSON.stringify(s)),save);
 async function garage(){
   await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Atelier diagnostic/}).click();
   await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();
 }
 const tab=name=>q('[data-garage-tab='+name+']').click();
 const record=()=>p.evaluate(()=>window.dragSaves.list()[0]);
 await garage();
 assert.match(await q('#garage-observed').textContent(),/dégradé/);
 await tab('maintenance');
 const clutch=q('#parts').getByRole('row',{name:/Embrayage/});
 assert.match(await clutch.textContent(),/Non mesuré/);
 await tab('overview');await q('#garage-open-diag').click();
 assert.match(await q('#diag-findings').textContent(),/Aucune cause confirmée/);
 assert.doesNotMatch(await q('#garage-diagnostic').innerText(),/embrayage/i);
 assert(await q('#diag-maintenance').isHidden());
 await q('[data-test="0"]').click();
 assert.doesNotMatch(await q('#garage-diagnostic').innerText(),/embrayage/i);
 assert.match(await q('#diag-findings').textContent(),/n’ont pas confirmé/);
 await q('[data-test="2"]').click();
 assert.match(await q('#diag-findings').textContent(),/Embrayage en cause/);
 assert(await q('#diag-maintenance').isVisible());
 const saved=await record();
 assert.deepEqual(saved.events.slice(-2),[['a',21,0],['a',21,2]]);
 if(process.env.DRAG_DIAG_PNG)await p.screenshot({path:process.env.DRAG_DIAG_PNG});
 await q('#diag-maintenance').click();assert.match(await clutch.textContent(),/[0-9]+ %/);
 await p.reload();await garage();await tab('diagnostic');
 assert.match(await q('#diag-findings').textContent(),/Embrayage en cause/);
 assert.deepEqual((await record()).events.slice(-2),[['a',21,0],['a',21,2]]);
 for(const [w,h] of [[1920,1080],[1280,720],[390,844]]){
  await p.setViewportSize({width:w,height:h});
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
 }
 assert.deepEqual(errors,[]);
 console.log('Actual garage: degraded symptom, hidden clutch, specific confirmation, explicit maintenance choice and saved results verified.');
}finally{await browser.close()}})().catch(e=>{console.error(e);process.exit(1)});
