const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
for(const [width,height] of [[1920,1080],[390,844]]){
 const p=await b.newPage({viewport:{width,height},offline:true,reducedMotion:'reduce',permissions:['clipboard-read','clipboard-write']}),q=s=>p.locator(s);
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await q('#open-create:enabled').click();await p.waitForTimeout(300);await p.mouse.move(width-1,15);
 const controls=q('#create-save input:is([type=radio],[type=checkbox])');
 for(const el of await controls.all()){
  const st=await el.evaluate(e=>{const c=getComputedStyle(e);return {w:c.width,h:c.height,bg:c.backgroundPosition,size:c.backgroundSize,appearance:c.appearance,border:c.borderWidth}});
  assert.deepEqual(st,{w:'22px',h:'22px',bg:'50% 50%',size:'100% 100%',appearance:'none',border:'2px'});
 }
 const radio=q('[name=difficulty][value="1"]');
 assert(await radio.isChecked());assert((await radio.evaluate(e=>getComputedStyle(e).backgroundImage)).includes("cx='9' cy='9'"));
 const assist=q('#assist-launch');await assist.check();
 assert((await assist.evaluate(e=>getComputedStyle(e).backgroundImage)).includes('stroke-width'));
 const copy=q('#copy-create-seed'),style=()=>copy.evaluate(el=>({bg:getComputedStyle(el).backgroundColor,fg:getComputedStyle(el).color}));
 await p.mouse.move(width-1,15);assert.equal((await style()).bg,'rgba(26, 44, 58, 0.8)');
 await copy.hover();assert.equal((await style()).bg,'rgb(210, 228, 162)');
 await p.mouse.move(width-1,15);await q('#create-seed').focus();await p.keyboard.press('Tab');assert.equal(await copy.getAttribute('data-nav-selected'),'true');assert.equal((await style()).bg,'rgb(210, 228, 162)');
 if(width===1920&&process.env.CAPTURE){await p.screenshot({path:process.env.CAPTURE+'/new-save-controls-active-1920.png'});}
 await p.keyboard.press('Enter');await p.waitForFunction(()=>document.querySelector('#copy-create-seed').dataset.copied==='true');
 assert.equal((await style()).bg,'rgb(159, 223, 167)');assert(await copy.locator('.seed-check-icon').isVisible());
 if(width===1920&&process.env.CAPTURE){await p.screenshot({path:process.env.CAPTURE+'/new-save-controls-copied-1920.png'});}
 await q('#create-seed').fill('123');await p.mouse.move(width-1,15);assert.equal(await copy.getAttribute('data-copied'),'false');
 assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));await p.close();
}
console.log('New Save: 22px aligned native-semantic controls, vector radio center, custom check, distinct pointer/keyboard focus, copy confirmation, desktop/mobile layout.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
