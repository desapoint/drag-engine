const {chromium}=require('playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
const wasm=new WebAssembly.Module(fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm')));
function replay(save){
 const x=new WebAssembly.Instance(wasm).exports;
 assert.equal(x.de_f_configure_route(save.seed,save.difficulty,save.assists,save.routeModel),1);
 assert.equal(x.de_f_reward_model(save.rewardModel),1);assert.equal(x.de_f_torque_model(save.torqueModel??1),1);assert.equal(x.de_f_launch_model(1),1);
 for(const e of save.events){if(e[0]==='m')assert.equal(x.de_f_launch_model(e[1]),1);else if(e[0]==='a')assert.equal(x.de_f_action(e[1],e[2]),1,JSON.stringify(e));else for(let i=0;i<e[1];i++)x.de_f_tick(e[2],e[3]/100);}
 return x;
}
function addPasses(save,count){
 const x=replay(save),s=(k,i=0)=>x.de_f_status(k,i),f=x.de_f_frame;
 const action=(op,arg)=>{assert.equal(x.de_f_action(op,arg),1);save.events.push(['a',op,arg]);};
 for(let pass=0;pass<count;pass++){
   action(1,s(3));let launched=false;
   for(let j=0;j<12000&&s(1);j++){
     let cmd=0;if(j===0)cmd=1;
     else if(!launched&&f(1)===1){cmd=2;launched=true;}
     else if(launched&&f(9)>0&&f(9)<5&&f(2)>=5500)cmd=2;
     const e=save.events.at(-1);if(e[0]==='t'&&e[2]===cmd)e[1]++;else save.events.push(['t',1,cmd,100]);
     x.de_f_tick(cmd,1);
   }
   assert.equal(s(8),1,'won fixture pass');
   if(s(23)){const cards=Array.from({length:s(23)},(_,i)=>s(24,i));action(8,cards.find(c=>c===18)||cards.find(c=>c!==9)||cards[0]);}
 }
 return save;
}
(async()=>{const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 const nav=name=>q('#primary-nav [data-view='+name+']').click(),tab=name=>q('[data-garage-tab='+name+']').click();
 const save=()=>p.evaluate(()=>window.dragSaves.list()[0]);
 await q('#open-create:enabled').click();await q('#save-name').fill('Fitting fixture');await q('#create-save summary').click();await q('#create-seed').fill('2');await q('[name=difficulty][value="0"]').check();await q('#create-start').click();
 await q('#map-back').click();await nav('garage');await q('#job').click();await nav('market');
 await q('#market-layout [data-part-key="offer-0"]').click();
 assert.match(await q('#market-layout .parts-detail').innerText(),/Embrayage renforcé/);
 assert.match(await q('#market-layout .parts-detail').innerText(),/86 %/);
 if(process.env.DRAG_PARTS_MARKET)await p.screenshot({path:process.env.DRAG_PARTS_MARKET});
 const before=await save(),pre=replay(before),credits=pre.de_f_status(18,0);
 await q('#market-layout [data-part-op="22"]').click();await q('#parts-cancel').click();assert.deepEqual((await save()).events,before.events);
 await q('#market-layout [data-part-op="22"]').click();await q('#parts-accept').click();
 let x=replay(await save());
 assert.equal(x.de_f_status(18,0),credits-26);assert.equal(x.de_f_status(80,0),1);assert.equal(x.de_f_status(83,0),86);assert.equal(x.de_f_status(20,2),100);
 assert.equal(x.de_f_action(22,0),0,'purchased listing cannot be bought twice');
 const worn=addPasses(await save(),4);
 await p.evaluate(s=>window.dragSaves.save(s),worn);await p.reload();
 async function enter(){await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Fitting fixture/}).click();await q('#map-back').click();await nav('garage');}
 await enter();await tab('parts');
 assert.match(await q('#inventory-layout [data-part-key="fitted"]').innerText(),/Non mesuré/);
 await tab('diagnostic');await q('[data-test="2"]').click();await tab('parts');
 const old=replay(await save()),oldHealth=old.de_f_status(20,2),oldTorque=old.de_f_dyno(2,4500),oldId=old.de_f_status(84,0);
 const id=old.de_f_status(81,0);
 assert(oldHealth<86);
 await q('#inventory-layout [data-part-key="spare-'+id+'"]').click();
 if(process.env.DRAG_PARTS_INV)await p.screenshot({path:process.env.DRAG_PARTS_INV});
 await q('#inventory-layout [data-part-op="23"]').click();
 if(process.env.DRAG_PARTS_FIT)await p.screenshot({path:process.env.DRAG_PARTS_FIT});
 await q('#parts-accept').click();
 x=replay(await save());
 assert.equal(x.de_f_status(84,0),id);assert.equal(x.de_f_status(20,2),86);assert.equal(x.de_f_status(81,0),oldId);assert.equal(x.de_f_status(83,0),oldHealth);
 assert.equal(x.de_f_status(18,0),old.de_f_status(18,0));assert.equal(x.de_f_status(19,0),old.de_f_status(19,0)+1);
 assert(x.de_f_dyno(2,4500)>oldTorque,'installed condition and clutch model change torque');
 assert.equal(x.de_f_action(23,id),0);
 await tab('dyno');await q('#dyno-pull:enabled').click();await p.waitForFunction(()=>!document.getElementById('dyno-stop').disabled);await q('#dyno-stop').click();
 await tab('parts');
 await p.reload();await enter();await tab('parts');
 assert.match(await q('#inventory-layout [data-part-key="fitted"]').innerText(),/86 %/);
 assert.match(await q('#inventory-layout [data-part-key="spare-'+oldId+'"]').innerText(),new RegExp(oldHealth+' %'));
 await nav('market');await q('#market-layout [data-part-key="order-current"]').click();
 await q('#market-layout [data-part-op="24"][data-part-arg="258"]').click();await q('#parts-accept').click();
 await q('[data-parts-view="orders"]').click();assert.match(await q('#market-layout').innerText(),/Embrayage renforcé/);
 x=replay(await save());assert.equal(x.de_f_status(86,0),1);let paid=x.de_f_status(18,0);
 await nav('garage');await tab('overview');await q('#wait').click();await tab('parts');
 x=replay(await save());assert.equal(x.de_f_status(86,0),0);assert.equal(x.de_f_status(18,0),paid);assert.equal(x.de_f_status(80,0),2);
 await q('#inventory-layout [data-part-key="spare-'+oldId+'"]').click();await q('#inventory-layout [data-part-op="25"]').click();await q('#parts-accept').click();
 x=replay(await save());assert.equal(x.de_f_status(80,0),1);assert(x.de_f_status(18,0)>paid);
 for(const [w,h] of [[1920,1080],[1280,720],[390,844]]){
   await p.setViewportSize({width:w,height:h});assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth&&document.documentElement.scrollHeight<=innerHeight));
   await nav('market');assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth&&document.documentElement.scrollHeight<=innerHeight));await nav('garage');await tab('parts');
 }
 assert.deepEqual(errors,[]);console.log('Shop: cancel, atomic used purchase, diagnosis, exact part swap, dyno torque, replay, express delivery, resale and viewport verified.');
}finally{await browser.close()}})().catch(e=>{console.error(e);process.exit(1)})
