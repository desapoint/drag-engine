const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
for(const [width,height] of [[1920,1080],[390,844]]){
 const p=await b.newPage({viewport:{width,height},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-create:enabled').click();assert.equal(await q('#save-name').inputValue(),'Sauvegarde 1');
 const controls=q('#create-save input:is([type=radio],[type=checkbox])');assert.equal(await controls.count(),5);
 for(const el of await controls.all())assert.equal(await el.evaluate(e=>getComputedStyle(e).appearance),'none');
 assert.deepEqual(await q('#create-save fieldset').first().locator('label span').allTextContents(),['Facile','Moyen','Difficile']);assert.equal(await q('#create-save .hint').count(),0);assert.equal(await q('[data-screen=create]>p').count(),0);
 await q('[name=difficulty][value="2"]').check();await q('#assist-launch').check();assert(await q('#assist-launch').isChecked());await q('#create-save summary').click();await q('#create-seed').fill('12345');assert(await q('#create-seed').isVisible());
 await q('#create-start').click();await q('#route-tree').waitFor();
 let saved=await p.evaluate(()=>window.dragSaves.list()[0]);assert.equal(saved.name,'Sauvegarde 1');assert.equal(saved.difficulty,2);assert.equal(saved.assists,1);assert.equal(saved.seed,12345);
 await q('#map-back').click();await q('#open-menu').click();await q('#open-create').click();assert.equal(await q('#save-name').inputValue(),'Sauvegarde 2');
 await p.keyboard.press('Escape');await p.evaluate(()=>window.dragSaves.create('Sauvegarde 3',1,1,0));await q('#open-create').click();assert.equal(await q('#save-name').inputValue(),'Sauvegarde 4','avoid existing name even when number is available by count');
 await q('#save-name').fill('Custom name');await q('#create-start').click();await q('#route-tree').waitFor();saved=await p.evaluate(()=>window.dragSaves.list()[0]);assert.equal(saved.name,'Custom name');
 assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));assert.deepEqual(errors,[]);await p.close();
}
console.log('New save: custom native-semantic check/radio controls, simpler copy, default names count and collision handling, editable name, choices and seed persisted; desktop and mobile.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
