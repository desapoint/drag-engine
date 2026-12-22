const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url'),fs=require('node:fs');
function fixture(){
 const x=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm')))).exports;
 const s=(k,i=0)=>x.de_f_status(k,i),f=x.de_f_frame;
 assert.equal(x.de_f_configure_route(6,0,3,2),1);assert.equal(x.de_f_reward_model(2),1);x.de_f_launch_model(3);
 const events=[['m',3]],a=(op,id=0)=>{assert.equal(x.de_f_action(op,id),1);events.push(['a',op,id]);};
 function drive(){for(let i=0;i<12000&&s(1);i++){
  const cmd=f(0)===0?1:0,last=events.at(-1);
  if(last[0]==='t'&&last[2]===cmd)last[1]++;else events.push(['t',1,cmd,100]);x.de_f_tick(cmd,1);
 }assert.equal(s(1),0);}
 a(1,s(3));drive();assert.equal(s(8),1);
 a(2,1);for(let i=0;i<3;i++){a(3);drive();}assert.equal(s(46),1);a(16);
 return {version:6,id:'rank-picker',name:'Rank picker',seed:6,difficulty:0,assists:3,routeModel:2,rewardModel:2,updated:1,events};
}
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
  p.on('pageerror',e=>errors.push(e.message));await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  await q('#open-create:enabled').waitFor();
  await p.evaluate(save=>localStorage.setItem('drag-engine/f-e-save-v6/'+save.id,JSON.stringify(save)),fixture());
  async function open(){await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Rank picker/}).click();await q('#route-tree').waitFor();}
  const graph=()=>q('#route-tree').evaluate(el=>[...el.querySelectorAll('[data-node-id]')].map(n=>[n.dataset.nodeId,n.dataset.kind,n.dataset.state]));
  await open();assert.equal(await q('#map-rank').inputValue(),'0');assert.match(await q('#progress').innerText(),/Arbre E/);
  const e=await graph();
  await q('#map-rank').selectOption('1');assert.match(await q('#progress').innerText(),/Arbre F.*1 \/ 5/);
  const f=await graph();assert.notDeepEqual(f,e);
  assert(await q('#map-rank option[value="2"]').isDisabled());
  assert.equal(await q('#map-rank option[value="2"]').getAttribute('hidden'),'');
  await q('#map-rank').evaluate(el=>{el.value='2';el.dispatchEvent(new Event('change'));});
  assert.equal(await q('#map-rank').inputValue(),'1');assert.deepEqual(await graph(),f);
  await q('#map-rank').selectOption('0');assert.deepEqual(await graph(),f);
  if(process.env.RANK_PNG)await p.screenshot({path:process.env.RANK_PNG});
  await p.reload();await open();assert.equal(await q('#map-rank').inputValue(),'0');assert.deepEqual(await graph(),f);
  assert(await q('#map-rank option[value="2"]').isDisabled());
  await q('#map-rank').evaluate(el=>{el.value='2';el.dispatchEvent(new Event('change'));});
  assert.equal(await q('#map-rank').inputValue(),'0');assert.deepEqual(await graph(),f);
  await p.setViewportSize({width:390,height:844});assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  assert.deepEqual(errors,[]);console.log('Lower rank selection preserves the tree on reload; highest-rank option hidden and rejected, Auto never rerolls.');
 }finally{await b.close();}
})().catch(e=>{console.error(e);process.exit(1)});
