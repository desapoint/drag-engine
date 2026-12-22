const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(()=>{window.testPad=null;Object.defineProperty(navigator,'getGamepads',{value:()=>window.testPad?[window.testPad]:[]});});
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await q('#open-create:enabled').click();await q('#create-seed').fill('450');await q('#create-start').click();
 const garage=()=>q('[data-screen=garage]').isVisible(),map=()=>q('#primary-nav [data-view=map]').click();
 assert(await garage());assert(await q('#garage-overview').isVisible());assert.equal(await q('[data-screen=hub]').count(),0);assert.equal(await q('[data-view=hub]').count(),0);
 const save=await p.evaluate(()=>window.dragSaves.list()[0]);assert.equal(save.version,9);assert.match(await q('#run-progress').innerText(),/Arbre F #1/);
 if(process.env.CAPTURE)await p.screenshot({path:process.env.CAPTURE+'/garage-home-1920.png'});
 await q('[data-garage-tab=paint]').click();await map();await q('#map-back').click();assert(await garage());assert(await q('#garage-overview').isVisible());
 await map();await p.keyboard.press('Escape');assert(await garage());
 await map();await p.evaluate(()=>{window.testPad={connected:true,mapping:'standard',axes:[0,0],buttons:Array.from({length:17},()=>({pressed:false,value:0}))};});
 await p.evaluate(()=>window.testPad.buttons[1].pressed=true);await p.waitForTimeout(150);await p.evaluate(()=>window.testPad.buttons[1].pressed=false);assert(await garage());
 await q('#open-menu').click();await q('#resume-session').click();assert(await garage());
 await p.reload();await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Sauvegarde 1/}).click();assert(await garage());assert(await q('#garage-overview').isVisible());assert.deepEqual(await p.evaluate(()=>window.dragSaves.list()[0].events),save.events);
 await map();await q('[data-race-id="1"]').click();await q('#stage-dialog').waitFor();await p.keyboard.press('Escape');assert(await q('[data-screen=map]').isVisible());assert(await q('#map-resume-race').isVisible());await q('#map-back').click();assert(await garage());await map();await q('#map-resume-race').click();assert(await q('[data-screen=race]').isVisible());
 await p.reload();await q('#open-slots:enabled').click();await p.getByRole('button',{name:/Sauvegarde 1/}).click();assert(await q('[data-screen=race]').isVisible());assert(await q('#stage-dialog').isVisible());assert.deepEqual(errors,[]);
 console.log('Garage home: new save and loaded idle save, no Paddock, mouse/keyboard/controller return, resume/active race restore, v9 preserved.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
