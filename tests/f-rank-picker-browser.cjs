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
 return {version:9,id:'rank-picker',name:'Rank picker',seed:6,difficulty:0,assists:3,routeModel:2,rewardModel:2,updated:1,events};
}
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
  p.on('pageerror',e=>errors.push(e.message));await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  await q('#open-create:enabled').waitFor();
  await p.evaluate(save=>localStorage.setItem('drag-engine/f-e-save-v9/'+save.id,JSON.stringify(save)),fixture());
  async function open(){await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Rank picker/}).click();await q('#primary-nav [data-view=map]').click();await q('#route-tree').waitFor();}
  const graph=()=>q('#route-tree').evaluate(el=>[...el.querySelectorAll('[data-node-id]')].map(n=>[n.dataset.nodeId,n.dataset.kind,n.dataset.state]));
  const btn=rank=>q('#map-rank [data-rank-pref="'+rank+'"]');
  const selected=()=>q('#map-rank [aria-pressed=true]').getAttribute('data-rank-pref');
  await open();assert.equal(await selected(),'0');assert.match(await q('#run-progress').textContent(),/Arbre E/);
  assert.deepEqual(await q('#map-rank button').allTextContents(),['F','E','D','C','B','A','S','Auto']);
  for(let rank=1;rank<=7;rank++){assert(await btn(rank).isVisible());assert.equal(await btn(rank).isDisabled(),rank>=2);}
  assert(await btn(0).isEnabled());
  const e=await graph();
  await btn(1).click();assert.match(await q('#run-progress').textContent(),/Arbre F.*1 \/ 5/);
  const f=await graph();assert.notDeepEqual(f,e);
  assert.equal(await selected(),'1');
  await btn(2).evaluate(el=>el.dispatchEvent(new MouseEvent('click',{bubbles:true})));
  assert.equal(await selected(),'1');assert.deepEqual(await graph(),f);
  await btn(0).click();assert.deepEqual(await graph(),f);
  if(process.env.RANK_PNG)await p.screenshot({path:process.env.RANK_PNG});
  await p.reload();await open();assert.equal(await selected(),'0');assert.deepEqual(await graph(),f);
  await btn(2).evaluate(el=>el.dispatchEvent(new MouseEvent('click',{bubbles:true})));
  assert.equal(await selected(),'0');assert.deepEqual(await graph(),f);
  for(const [width,height] of [[1920,1080],[1280,720],[390,844],[320,640]]){
    await p.setViewportSize({width,height});
    assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    const bounds=await q('#map-rank').evaluate(el=>{
      const rect=el.getBoundingClientRect(),header=el.closest('.hud-row').getBoundingClientRect(),buttons=[...el.querySelectorAll('button')].map(b=>b.getBoundingClientRect());
      return {left:rect.left,right:rect.right,headerRight:header.right,buttons:buttons.map(r=>({x:r.x,right:r.right,y:r.y})),
        shape:getComputedStyle(el.firstElementChild).clipPath,autoShape:getComputedStyle(el.lastElementChild).clipPath};
    });
    assert(bounds.left>=0&&bounds.right<=width+1);
    assert(Math.abs(bounds.right-bounds.headerRight)<1.1,'buttons align to the right of the header');
    assert(bounds.buttons.every(b=>Math.abs(b.y-bounds.buttons[0].y)<1),'one aligned row');
    assert(bounds.shape.startsWith('polygon(')&&bounds.autoShape.includes('100% 100%'),'slanted shapes with straight Auto ending');
  }
  await q('#map-back').click();await q('#open-menu').click();await q('#open-create').click();await q('#save-name').fill('Starting rank');await q('#create-start').click();await q('#primary-nav [data-view=map]').click();
  assert.equal(await selected(),'0');
  for(let rank=1;rank<=7;rank++)assert(await btn(rank).isDisabled(),'all manual ranks disabled initially');
  assert.deepEqual(errors,[]);console.log('Rank buttons: visible F–S, lower rank allowed, highest/locked disabled, Auto never rerolls; right alignment at four resolutions.');
 }finally{await b.close();}
})().catch(e=>{console.error(e);process.exit(1)});
