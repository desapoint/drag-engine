const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
const p=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
p.on('pageerror',e=>errors.push(e.message));await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-create:enabled').waitFor();
await q('#title-car canvas').waitFor();const titleBox=await q('#title-car').boundingBox();assert(titleBox.x+titleBox.width<1920-60,'car has comfortable title margin');
await q('#open-slots').click();await q('#slots-title').waitFor();assert.equal(await q('#slots-title').textContent(),'Sauvegardes');assert.equal(await q('.slots-empty button').count(),1);assert.doesNotMatch(await q('.slots-empty').innerText(),/Aucune sauvegarde/);assert.match(await q('.slots-new').innerText(),/Nouvelle sauvegarde/);assert.equal(await q('.title-index').count(),0);assert(!await q('[data-screen=slots]').innerText().then(s=>s.includes('sans compte')));
const saveBox=await q('#title-car').boundingBox();assert(saveBox.x+saveBox.width<1920-60,'car has comfortable save scene margin');
await q('.slots-new').click();await q('#save-name').fill('Active test');await q('#create-start').click();await q('#route-tree').waitFor();
const active=await p.evaluate(()=>window.dragSaves.list()[0]);await q('#map-back').click();await q('#open-menu').click();await q('#open-slots').click();
await p.evaluate(()=>{window.dragSaves.create('Keep me',5,1,0);localStorage.setItem('drag-engine/f-e-save-v5/old-alpha',JSON.stringify({name:'Old alpha',version:5,id:'old-alpha'}));localStorage.setItem('unrelated-test','preserve');});
await q('[data-screen=slots] .back-button').click();await q('#open-slots').click();
const row=name=>q('.slot-row').filter({hasText:name});
await row('Active test').locator('.slot-delete').click();
assert(await q('#delete-save-dialog').isVisible());assert.equal(await q('#delete-save-name').innerText(),'Active test');assert.equal(await q('#delete-save-cancel').evaluate(el=>document.activeElement===el),true);
await p.keyboard.press('Escape');assert.equal(await q('#delete-save-dialog').isVisible(),false);assert.equal(await row('Active test').count(),1);assert(await q('[data-screen=slots]').isVisible());
await row('Old alpha').locator('.slot-delete').click();await q('#delete-save-confirm').click();assert.equal(await row('Old alpha').count(),0);assert.equal(await p.evaluate(()=>localStorage.getItem('drag-engine/f-e-save-v5/old-alpha')),null);
await row('Active test').locator('.slot-delete').click();await q('#delete-save-confirm').click();assert.equal(await row('Active test').count(),0);assert.equal(await row('Keep me').count(),1);
assert.equal(await p.evaluate(s=>{try{window.dragSaves.save(s);return 'resurrected'}catch{return 'blocked'}},active),'blocked','deleted save cannot be resurrected by stale session');
assert.equal(await p.evaluate(()=>localStorage.getItem('unrelated-test')),'preserve');await q('[data-screen=slots] .back-button').click();assert.equal(await q('#resume-session').isVisible(),false);
await p.reload();await q('#open-slots:enabled').click();assert.equal(await row('Keep me').count(),1);assert.equal(await row('Active test').count(),0);await row('Keep me').locator('.slot-entry').click();assert(await q('#route-tree').isVisible());
assert.deepEqual(errors,[]);await p.close();
const mobile=await browser.newPage({viewport:{width:390,height:844},offline:true,reducedMotion:'reduce'});
await mobile.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await mobile.locator('#open-slots:enabled').click();await mobile.locator('.slots-empty').waitFor();assert(await mobile.evaluate(()=>document.documentElement.scrollWidth<=390));await mobile.close();
console.log('Save screen: copy and margins, empty CTA, cancel, delete active slot and legacy slot safely, no resurrection, other save preserved and reload, mobile width tested.');
}finally{await browser.close()}})().catch(e=>{console.error(e);process.exit(1)})
