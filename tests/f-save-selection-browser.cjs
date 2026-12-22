const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
for(const reduced of [false,true]){
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:reduced?'reduce':'no-preference'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(()=>{window.testPad=null;Object.defineProperty(navigator,'getGamepads',{value:()=>window.testPad?[window.testPad]:[]});});
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-slots:enabled').click();await q('.slots-new').waitFor();await p.waitForTimeout(350);
 const selected=()=>q('#slots-list').evaluate(el=>el.querySelector('[data-selected=true]')?.className||null);
 assert.equal(await selected(),null,'mouse starts neutral');const first=q('.slots-new'),bounds=await first.boundingBox();await first.hover();
 assert.equal(await selected(),'slots-new');
 if(!reduced){const a=await first.evaluate(el=>{const fill=el.getAnimations().find(a=>a.transitionProperty==='--slot-fill'),shine=document.getAnimations().find(a=>a.animationName==='slot-momentum-shine');if(!fill||!shine)return null;fill.pause();shine.pause();const duration=fill.effect.getTiming().duration;const points=[0,duration/2,duration].map(t=>{fill.currentTime=t;return parseFloat(getComputedStyle(el).getPropertyValue('--slot-fill'));});fill.finish();const timing=shine.effect.getTiming();shine.finish();return {duration,points,delay:timing.delay,shine:timing.duration}});assert(a);assert.equal(a.duration,255);assert.equal(a.delay,255);assert.equal(a.shine,170);assert.equal(a.points[0],0);assert(a.points[1]>0&&a.points[1]<120);assert.equal(a.points[2],120);}
 else assert.equal(await first.evaluate(el=>getComputedStyle(el,'::before').animationName),'none');
 assert.deepEqual(await first.boundingBox(),bounds,'button stays fixed');await p.mouse.move(10,10);assert.equal(await selected(),null);
 await p.keyboard.press('ArrowDown');assert.equal(await selected(),'slots-new');await p.keyboard.press('Enter');await q('#save-name').waitFor();await p.keyboard.press('Escape');await q('#open-slots').waitFor();
 await p.evaluate(()=>{window.dragSaves.create('Test one',1,1,0);window.dragSaves.create('Test two',2,2,0);});
 await q('#open-slots').click();assert.equal(await selected(),null);await p.keyboard.press('ArrowDown');assert.equal(await selected(),'slot-entry');
 const rowIndex=()=>q('#slots-list').evaluate(el=>[...el.children].findIndex(r=>r.querySelector('[data-selected=true]')));
 assert.equal(await rowIndex(),0);await p.keyboard.press('ArrowDown');assert.equal(await rowIndex(),1);assert.equal(await selected(),'slot-entry');
 await p.keyboard.press('ArrowRight');assert.equal(await selected(),'slot-delete');await p.keyboard.press('Enter');assert(await q('#delete-save-dialog').isVisible());assert.equal(await q('#delete-save-cancel').evaluate(el=>el===document.activeElement),true);
 await p.keyboard.press('Escape');assert(!await q('#delete-save-dialog').isVisible());assert.equal(await q('.slot-row').count(),2);
 await p.keyboard.press('ArrowLeft');assert.equal(await selected(),'slot-entry');await p.mouse.move(15,15);assert.equal(await selected(),null);
 await p.evaluate(()=>{window.testPad={connected:true,mapping:'standard',axes:[0,0],buttons:Array.from({length:17},()=>({pressed:false,value:0}))};});
 const press=async n=>{await p.evaluate(n=>window.testPad.buttons[n].pressed=true,n);await p.waitForTimeout(60);await p.evaluate(n=>window.testPad.buttons[n].pressed=false,n);await p.waitForTimeout(60)};
 await press(13);assert.equal(await rowIndex(),0);await press(15);assert.equal(await selected(),'slot-delete');await press(0);assert(await q('#delete-save-dialog').isVisible());assert.equal(await q('#delete-save-cancel').evaluate(el=>el===document.activeElement),true);
 await press(1);assert(!await q('#delete-save-dialog').isVisible());assert.equal(await q('.slot-row').count(),2);
 await press(14);assert.equal(await selected(),'slot-entry');await press(0);assert(await q('[data-screen=garage]').isVisible());
 assert.deepEqual(errors,[]);await p.close();
}
console.log('Momentum save selection: empty and existing, pointer neutral, keyboard arrows, controller D-pad, safe delete cancel, fixed bounds, reduced motion, actual save load verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
