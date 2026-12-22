const {chromium}=require('playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
const wasm=new WebAssembly.Module(fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm')));
function replay(save){
 const x=new WebAssembly.Instance(wasm).exports;
 assert.equal(x.de_f_configure_route(save.seed,save.difficulty,save.assists,save.routeModel),1);
 assert.equal(x.de_f_reward_model(save.rewardModel),1);assert.equal(x.de_f_launch_model(1),1);
 for(const e of save.events){if(e[0]==='m')assert.equal(x.de_f_launch_model(e[1]),1);else if(e[0]==='a')assert.equal(x.de_f_action(e[1],e[2]),1,JSON.stringify(e));else for(let i=0;i<e[1];i++)x.de_f_tick(e[2],e[3]/100);}
 return x;
}
(async()=>{const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const page=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>page.locator(s),errors=[];
 page.on('pageerror',e=>errors.push(e.message));
 await page.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 const nav=name=>q('#primary-nav [data-view='+name+']').click(),tab=name=>q('[data-garage-tab='+name+']').click(),save=()=>page.evaluate(()=>window.dragSaves.list()[0]);
 await q('#open-create:enabled').click();await q('#save-name').fill('Rolling fixture');await q('#create-save summary').click();await q('#create-seed').fill('95');await q('[name=difficulty][value="0"]').check();await q('#create-start').click();
 await q('#map-back').click();await nav('garage');await q('#job').click();await tab('parts');
 for(const [cat,art] of [[3,'tire-art'],[6,'brake-art']]){
   await q('#inventory-layout [data-part-key="installed-'+cat+'"]').click();
   assert.equal(await q('#inventory-layout .parts-detail [data-part-art]').getAttribute('data-part-art'),art);
   assert.match(await q('#inventory-layout .parts-detail').innerText(),/Usure (par passe|réf.)/);
   if(cat===3&&process.env.DRAG_RUNNING_TIRES_SCREENSHOT)await page.screenshot({path:process.env.DRAG_RUNNING_TIRES_SCREENSHOT});
 }
 // Order installed tire via actual UI, cancel first and then pay exactly once.
 await nav('market');await q('#market-layout [data-part-key="rolling-reorder-3"]').click();
 const before=await save(),pre=replay(before),cost=pre.de_f_status(111,1),credits=pre.de_f_status(18,0);
 assert(credits>=cost,'fixture must afford a tire');
 await q('#market-layout [data-part-op="28"][data-part-arg="1"]').click();await q('#parts-cancel').click();
 assert.deepEqual((await save()).events,before.events);
 await q('#market-layout [data-part-op="28"][data-part-arg="1"]').click();await q('#parts-accept').click();
 let x=replay(await save());assert.equal(x.de_f_status(18,0),credits-cost);assert.equal(x.de_f_status(107,0),1);
 await q('[data-parts-view="orders"]').click();assert.match(await q('#market-layout').innerText(),/Pneus route/);
 await nav('garage');await tab('overview');
 for(let i=0;i<4&&replay(await save()).de_f_status(107,0)>0;i++)await q('#wait').click();
 await tab('parts');x=replay(await save());assert.equal(x.de_f_status(107,0),0);
 const id=x.de_f_status(101,0),old=x.de_f_status(104,0);
 await q('#inventory-layout [data-part-key="rolling-spare-'+id+'"]').click();
 await q('#inventory-layout [data-part-op="27"]').click();await q('#parts-accept').click();
 x=replay(await save());assert.equal(x.de_f_status(104,0),id);
 assert.equal(x.de_f_status(101,0),old);
 await q('#inventory-layout [data-part-key="rolling-spare-'+old+'"]').click();
 await q('#inventory-layout [data-part-op="29"]').click();await q('#parts-accept').click();
 x=replay(await save());assert.equal(x.de_f_status(100,0),0);
 await tab('diagnostic');const check=q('[data-test="brakes"]');
 if(await check.isEnabled())await check.click();
 x=replay(await save());assert.equal(x.de_f_status(117,0),1);
 await tab('parts');await q('#inventory-layout [data-part-key="installed-6"]').click();
 assert.match(await q('#inventory-layout .parts-detail').innerText(),/100 %/);
 if(process.env.DRAG_RUNNING_BRAKES_SCREENSHOT)await page.screenshot({path:process.env.DRAG_RUNNING_BRAKES_SCREENSHOT});
 await nav('market');
 await q('#market-layout [data-part-key="offer-0"]').click();
 assert.match(await q('#market-layout .parts-detail').innerText(),/64 %/);
 const purchaseBalance=replay(await save()).de_f_status(18,0);
 await q('#market-layout [data-part-op="26"]').click();
 const dialog=await q('#parts-confirm').innerText();
 assert.match(dialog,/23 cr/);assert.match(dialog,/Immédiate/);
 await q('#parts-accept').click();
 assert.equal(await q('#market-layout [data-part-key="offer-0"]').count(),0);
 x=replay(await save());assert.equal(x.de_f_status(18,0),purchaseBalance-23);
 const pad=x.de_f_status(101,0);
 await nav('garage');await tab('parts');
 await q('#inventory-layout [data-part-key="rolling-spare-'+pad+'"]').click();
 await q('#inventory-layout [data-part-op="27"]').click();await q('#parts-accept').click();
 x=replay(await save());assert.equal(x.de_f_status(104,1),pad);
 assert.equal(x.de_f_status(106,1),64);assert.equal(x.de_f_status(105,1),6);
 await page.reload();await q('#open-slots:enabled').click();await page.getByRole('button',{name:/Rolling fixture/}).click();
 await q('#map-back').click();await nav('garage');await tab('parts');
 await q('#inventory-layout [data-part-key="installed-6"]').click();
 assert.match(await q('#inventory-layout .parts-detail').innerText(),/64 %/);
 assert.deepEqual(errors,[]);console.log('Running parts: offline UI artwork, independent brake inspection, cancel, order, debit, delivery, fit, and resale verified.');
 }finally{await browser.close()}})().catch(e=>{console.error(e);process.exit(1)});
