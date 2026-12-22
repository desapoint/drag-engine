const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url'),fs=require('node:fs');
const wasm=new WebAssembly.Module(fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm')));
function fixture(){
 const x=new WebAssembly.Instance(wasm).exports,s=(k,i=0)=>x.de_f_status(k,i),f=x.de_f_frame;
 for(let seed=0;seed<2000;seed++){
  x.de_f_configure_route(seed,0,3,2);x.de_f_reward_model(2);x.de_f_launch_model(3);
  const node=Array.from({length:s(49,1)},(_,i)=>({id:s(64,4+i),kind:s(65,4+i)})).find(n=>n.kind===4);
  if(!node)continue;
  const events=[['m',3],['a',1,s(3)]];assert.equal(x.de_f_action(1,s(3)),1);
  for(let i=0;i<12000&&s(1);i++){
   const cmd=f(0)===0?1:0,last=events.at(-1);
   if(last[0]==='t'&&last[2]===cmd)last[1]++;else events.push(['t',1,cmd,100]);x.de_f_tick(cmd,1);
  }
  if(s(8)!==1||s(5)!==1)continue;
  assert.equal(s(141,node.id),0,'unrevealed');
  const old={cash:s(18),time:s(19),kits:s(69),wear:Array.from({length:5},(_,i)=>s(20,i)),rep:s(17),bans:s(25),rerolls:s(26)};
  assert.equal(x.de_f_action(1,node.id),0,'not a race');
  assert.equal(x.de_f_action(34,node.id),1);const award=s(141,node.id);
  if(award!==3)continue; // demonstrate an actual seeded jackpot
  assert.equal(s(69),old.kits+1);assert.equal(s(19),old.time);assert.equal(s(18),old.cash);assert.equal(s(5),2);assert.equal(x.de_f_action(34,node.id),0);
  return {save:{version:9,id:'mystery-test',name:'Mystery jackpot',seed,difficulty:0,assists:3,routeModel:2,rewardModel:2,updated:1,events},node,old};
 }
 throw Error('No seeded jackpot fixture');
}
function replay(save){
 const x=new WebAssembly.Instance(wasm).exports,s=(k,i=0)=>x.de_f_status(k,i);x.de_f_configure_route(save.seed,save.difficulty,save.assists,save.routeModel);x.de_f_reward_model(save.rewardModel);
 for(const e of save.events){if(e[0]==='m')assert(x.de_f_launch_model(e[1]));else if(e[0]==='a')assert(x.de_f_action(e[1],e[2]));else for(let n=0;n<e[1];n++)x.de_f_tick(e[2],e[3]/100);}
 return {cash:s(18),time:s(19),kits:s(69),wear:Array.from({length:5},(_,i)=>s(20,i)),rep:s(17),bans:s(25),rerolls:s(26),stage:s(5)};
}
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const {save,node,old}=fixture(),p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await q('#open-create:enabled').waitFor();await p.evaluate(s=>localStorage.setItem('drag-engine/f-e-save-v9/'+s.id,JSON.stringify(s)),save);
 const load=async()=>{await q('#open-slots').click();await p.getByRole('button',{name:/Mystery jackpot/}).click();await q('#primary-nav [data-view=map]').click();await q('#route-tree').waitFor();};
 await load();const tile=q('[data-mystery-id="'+node.id+'"]');
 assert(await tile.isEnabled());assert.equal(await tile.locator('.route-level').count(),0);
 await tile.hover();assert.match(await q('#map-node-detail').innerText(),/Récompense aléatoire/);assert.match(await q('#map-node-detail').innerText(),/SANS COURSE/);assert.doesNotMatch(await q('#map-node-detail').innerText(),/Kit secours/);
 await p.mouse.move(1900,10);if(process.env.CAPTURE)await p.screenshot({path:process.env.CAPTURE+'/mystery-map-1920.png'});
 await p.emulateMedia({reducedMotion:'no-preference'});await tile.click();await q('.route-motion-viewport').waitFor();assert(await q('#mystery-dialog').isHidden());await q('#mystery-dialog').waitFor();await p.waitForTimeout(400);assert.equal(await q('#mystery-tier').innerText(),'JACKPOT');assert.equal(await q('#mystery-reward').innerText(),'Kit secours complet');assert(await q('#stage-dialog').isHidden());
 if(process.env.CAPTURE)await p.screenshot({path:process.env.CAPTURE+'/mystery-jackpot-1920.png'});
 const stored=await p.evaluate(()=>window.dragSaves.list()[0]);assert.deepEqual(stored.events.at(-1),['a',34,node.id]);assert.deepEqual(replay(stored),{...old,kits:old.kits+1,stage:2});
 await q('#mystery-continue').click();assert(await q('#mystery-dialog').isHidden());assert.equal(await q('[data-node-id="'+node.id+'"]').getAttribute('data-state'),'done');
 await q('[data-node-id="'+node.id+'"]').hover();assert.match(await q('#map-node-detail').innerText(),/Kit secours complet/);
 await p.reload();await load();assert.equal(await q('[data-node-id="'+node.id+'"]').getAttribute('data-state'),'done');assert.equal(await q('[data-mystery-id="'+node.id+'"]').count(),0);
 assert.deepEqual(replay(await p.evaluate(()=>window.dragSaves.list()[0])),{...old,kits:old.kits+1,stage:2});
 assert.deepEqual(errors,[]);console.log('Actual game mystery tile: frozen jackpot, no race/time/wear/reputation/reroll use, saved and replayed exactly once; seed '+save.seed);
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
