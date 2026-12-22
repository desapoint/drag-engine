const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
for(const reduced of [false,true]){
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:reduced?'reduce':'no-preference',permissions:['clipboard-read','clipboard-write']}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(()=>{window.testPad=null;Object.defineProperty(navigator,'getGamepads',{value:()=>window.testPad?[window.testPad]:[]});});
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-create:enabled').click();await q('#create-start').waitFor();await p.waitForTimeout(300);
 const cta=q('#create-start'),initial=await cta.boundingBox(),neutral=await cta.evaluate(e=>getComputedStyle(e).backgroundImage);
 assert.equal(await cta.evaluate(e=>parseFloat(getComputedStyle(e).getPropertyValue('--launch-fill'))),0);assert(neutral.includes('158, 177, 122'),'muted green idle');
 await cta.hover();assert.equal(await cta.getAttribute('data-selected'),'true');
 if(!reduced){const a=await cta.evaluate(el=>{const fill=el.getAnimations().find(a=>a.transitionProperty==='--launch-fill'),shine=document.getAnimations().find(a=>a.animationName==='quick-launch-shine');if(!fill||!shine)return null;fill.pause();shine.pause();const duration=fill.effect.getTiming().duration;const points=[0,duration/2,duration].map(t=>{fill.currentTime=t;return parseFloat(getComputedStyle(el).getPropertyValue('--launch-fill'));});fill.finish();const timing=shine.effect.getTiming();shine.finish();return{duration,points,delay:timing.delay,shine:timing.duration}});assert(a);assert.equal(a.duration,155);assert.equal(a.delay,155);assert.equal(a.shine,180);assert.equal(a.points[0],0);assert(a.points[1]>0&&a.points[1]<120);assert.equal(a.points[2],120);}
 else{assert.equal(await cta.evaluate(el=>getComputedStyle(el,'::before').animationName),'none');assert.equal(await cta.evaluate(el=>parseFloat(getComputedStyle(el).getPropertyValue('--launch-fill'))),120);assert.equal(await cta.evaluate(el=>getComputedStyle(el).transitionDuration),'0s');}
 assert.deepEqual(await cta.boundingBox(),initial,'fixed button');await p.mouse.move(10,10);assert.equal(await cta.getAttribute('data-selected'),'false');await p.waitForTimeout(200);
 await q('#copy-create-seed').focus();await p.keyboard.press('Tab');assert.equal(await cta.evaluate(e=>document.activeElement===e),true);assert.equal(await cta.getAttribute('data-selected'),'true');assert.equal(await cta.evaluate(e=>getComputedStyle(e).outlineStyle),'none');
 await p.keyboard.press('Shift+Tab');assert.equal(await cta.getAttribute('data-selected'),'false');await p.keyboard.press('Escape');await q('#open-create').waitFor();
 await p.mouse.move(12,12);await p.evaluate(()=>{window.testPad={connected:true,mapping:'standard',axes:[0,0],buttons:Array.from({length:17},()=>({pressed:false,value:0}))};});
 const press=async n=>{await p.evaluate(n=>window.testPad.buttons[n].pressed=true,n);await p.waitForTimeout(70);await p.evaluate(n=>window.testPad.buttons[n].pressed=false,n);await p.waitForTimeout(70)};
 await press(13);assert.equal(await q('#open-create').getAttribute('data-selected'),'true');await press(0);
 assert(await q('#create-title').isVisible());assert.equal(await cta.getAttribute('data-selected'),'true');assert.equal(await p.evaluate(()=>window.dragSaves.list().length),0,'confirm edge does not submit on new screen');
 await press(12);assert.equal(await q('#copy-create-seed').getAttribute('data-nav-selected'),'true');await press(0);await p.waitForFunction(()=>document.querySelector('#copy-create-seed').dataset.copied==='true');assert.equal(await p.evaluate(()=>navigator.clipboard.readText()),await q('#create-seed').inputValue());
 await press(13);assert.equal(await cta.getAttribute('data-selected'),'true');await press(0);await q('[data-screen=garage]').waitFor();assert.equal(await p.evaluate(()=>window.dragSaves.list().length),1);
 assert.deepEqual(errors,[]);await p.close();
}
console.log('Quick Launch E: muted green idle, 155ms fill, delayed twin shine, pointer neutral, keyboard Tab focus, controller selection and copy, separate confirmation edge, actual save creation and reduced motion verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
