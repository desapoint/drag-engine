const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url'),fs=require('node:fs');
const url=pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href;
function fixture(){
  const x=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm')))).exports;
  const s=(k,i=0)=>x.de_f_status(k,i),f=x.de_f_frame,seed=6,difficulty=0,assists=3;
  assert.equal(x.de_f_configure_route(seed,difficulty,assists,2),1);
  assert.equal(x.de_f_reward_model(2),1);assert.equal(x.de_f_launch_model(3),1);
  const events=[['m',3]];
  function a(op,id=0){assert.equal(x.de_f_action(op,id),1);events.push(['a',op,id]);}
  for(let stage=0;stage<5;stage++){
    const options=Array.from({length:s(2)},(_,i)=>[s(3,i),s(4,i)]);
    const [id]=options.find(n=>n[1]===3)||options.find(n=>n[1]===2)||options[0];
    a(1,id);
    for(let i=0;i<12000&&s(1);i++){
      const cmd=f(0)===0?1:0,prev=events.at(-1);
      if(prev[0]==='t'&&prev[2]===cmd&&prev[3]===100)prev[1]++;else events.push(['t',1,cmd,100]);
      x.de_f_tick(cmd,1);
    }
    assert.equal(s(8),1);
    if(s(23)){const cards=Array.from({length:s(23)},(_,i)=>s(24,i));a(8,cards.find(c=>[9,10,11].includes(c))||cards[0]);}
    if(s(20,2)<35){if(s(69))a(19);else{a(6,2);a(11);a(11);a(7,2);}}
  }
  assert.equal(s(6),1);
  return {version:9,id:'loop-test',name:'Loop check',seed,difficulty,assists,routeModel:2,rewardModel:2,updated:1,events};
}
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const page=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>page.locator(s),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{let next,t=1;window.requestAnimationFrame=fn=>{next=fn;return 1;};window.testAdvance=n=>{for(let i=0;next&&i<n;i++){const fn=next;next=null;fn(t+=1000/120);}};});
  await page.goto(url);await q('#open-create:enabled').waitFor();
  await page.evaluate(save=>localStorage.setItem('drag-engine/f-e-save-v9/'+save.id,JSON.stringify(save)),fixture());
  async function open(){await q('#open-slots:enabled').click();await page.getByRole('button',{name:/Loop check/}).click();await q('#primary-nav [data-view=map]').click();await q('#route-tree').waitFor();}
  const graph=()=>q('#route-tree').evaluate(el=>[...el.querySelectorAll('[data-node-id]')].map(n=>[n.dataset.nodeId,n.dataset.kind,n.dataset.state]));
  await open();
  const original=await graph();assert(original.some(n=>n[1]==='challenge'));
  assert.match(await q('#run-progress').textContent(),/#1/);
  await q('button#challenge').click();await q('#stage-dialog').waitFor();await q('#shift').click();await page.keyboard.down('w');
  await page.evaluate(()=>window.testAdvance(5000));await page.keyboard.up('w');
  await q('#race-result').waitFor();
  assert.match(await q('#result-title').innerText(),/Rival battu/i);
  assert.match(await q('#result-continue').innerText(),/Arbre suivant/i);
  await q('#result-continue').click();await q('#route-tree').waitFor();
  assert.match(await q('#run-progress').textContent(),/#2.*0 \/ 5/);
  const fresh=await graph();assert.notDeepEqual(fresh,original);
  assert.equal(await q('button[data-race-id]').count(),1);
  assert.equal(await q('button#challenge').count(),0);
  if(process.env.TREE_LOOP_PNG)await page.screenshot({path:process.env.TREE_LOOP_PNG});
  await page.reload();await open();assert.deepEqual(await graph(),fresh);
  assert.match(await q('#run-progress').textContent(),/#2/);
  assert.deepEqual(errors,[]);
  console.log('Actual browser: challenge marked, rival timing slip, next-tree button, fresh map, and saved/reloaded map verified.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
