// Actual Rust/WASM entry. Defaults to S24 19.5:9; configurable landscape tablet dimensions.
const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const fs=require('node:fs');const assert=require('node:assert/strict');
const [file,destination]=process.argv.slice(2);if(!file||!destination)throw Error('Usage: node m58-touch.cjs offline.html screenshot-directory');fs.mkdirSync(destination,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
const W=Number(process.env.M58_WIDTH||780),H=Number(process.env.M58_HEIGHT||360);const p=await b.newPage({viewport:{width:W,height:H},deviceScaleFactor:2,hasTouch:true,isMobile:true,offline:true});
if(process.env.M58_NO_GAMEPAD)await p.addInitScript(()=>Object.defineProperty(Navigator.prototype,"getGamepads",{value:()=>[]}));
const errors=[];p.on('pageerror',e=>errors.push(e.message));const url=pathToFileURL(path.resolve(file)).href;
await p.goto(url);await p.waitForFunction(()=>!document.getElementById('boot'),{timeout:60000});await p.waitForTimeout(1400);
assert((await p.evaluate(()=>navigator.maxTouchPoints))>0);await p.waitForFunction(()=>{const c=document.getElementById('game'),r=c.getBoundingClientRect();return c.width===Math.round(r.width*devicePixelRatio)&&c.height===Math.round(r.height*devicePixelRatio)},null,{timeout:15000});
const scale=Math.min(W/1920,H/1080),x0=(W-1920*scale)/2,fitY=(H-1080*scale)/2;
const tap=async(x,y,ms=300)=>{await p.touchscreen.tap(x0+x*scale,fitY+y*scale);await p.waitForTimeout(ms)};
const sx=W/H>=1.90?Math.min(W/1920,scale*1.5):scale;
const tapWide=async(x,y,ms=300)=>{await p.touchscreen.tap((W-1920*sx)/2+x*sx,fitY+y*scale);await p.waitForTimeout(ms)};
const mobileScale=Math.min(W/1920,H/850),mobileX=(W-1920*mobileScale)/2,y0=H-1080*mobileScale;
const touch=(id,x,y)=>({id,x:mobileX+x*mobileScale,y:y0+y*mobileScale,radiusX:4,radiusY:4,force:1});
const cdp=await p.context().newCDPSession(p);
const fingers=async(type,points,ms=220)=>{await cdp.send('Input.dispatchTouchEvent',{type,touchPoints:points});await p.waitForTimeout(ms);};
const ss=async(n)=>{await p.screenshot({path:path.join(destination,n+'.png')})};
const saves=async()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]'));
await ss('title-s24');await tap(350,690,800);await ss('create-s24');await tap(290,810,350);await p.keyboard.press('Control+a');await p.keyboard.insertText('450');await p.waitForTimeout(350);await tap(210,884,900);await ss('garage-s24');assert.equal((await saves()).length,1);assert.equal((await saves())[0].seed,450);const initial=require('./current-civic-journal.cjs');assert.deepEqual((await saves())[0].events,initial);
await tapWide(1320,49,650);await tapWide(850,124,400);await ss('display-settings-s24');await tapWide(570,600,300);await tapWide(1660,600,300);await ss('settings-selected-s24');
const prefs=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-display-v1')||'{}'));assert.equal(prefs.touch_knob,1);assert.equal(prefs.touch_pedal,1);
await tapWide(62,38,700);await tapWide(655,49,800);
const before=(await saves())[0].events;const dialogY=900-Math.min(176,Math.max(110,44/scale))/2;
await tapWide(448,572,700);await ss('race-info-before-confirm');
assert.deepEqual((await saves())[0].events,before,'first tap only opens the race preview');
await tapWide(630,dialogY,500);assert.deepEqual((await saves())[0].events,before,'cancel leaves node unspent');
await tapWide(448,572,700);await tapWide(1290,dialogY,1100);
try{await p.waitForFunction(n=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))?.[0]?.events?.slice(n).some(e=>e.Action?.[0]===1),before.length,{timeout:30000});}catch(e){await ss('race-entry-timeout');throw e;}
assert.deepEqual(before,initial);assert.deepEqual((await saves())[0].events,[...initial,{Action:[1,1]}],'one exact race only after explicit confirmation');
await ss('stage-s24');await tap(950,660,700);await ss('staged-s24');
await fingers('touchStart',[touch(1,175,815)],300);await fingers('touchEnd',[],300);
const gas=touch(1,175,815),start=touch(2,1700,880);
await fingers('touchStart',[gas,start],450);await fingers('touchMove',[gas,touch(2,1700,850)],250);await fingers('touchMove',[gas,touch(2,1700,792)],400);await ss('launch-s24');await fingers('touchEnd',[],500);await ss('released-s24');
await p.touchscreen.tap(mobileX+62*mobileScale,38*mobileScale);await p.waitForTimeout(800);
const j=(await saves())[0].events.filter(e=>e.Ticks).map(e=>e.Ticks);
console.log('Touch race journal',JSON.stringify(j).slice(0,900));
assert(j.some(([n,cmd,throttle])=>(cmd&3)===1),'stage command missing');
assert(j.some(([n,cmd,throttle])=>(cmd&3)===2&&throttle===100),'simultaneous upward-swipe launch with throttle missing');
const hot=j.findIndex(([n,cmd,throttle])=>throttle===100);assert(hot>=0&&j.slice(hot+1).some(([n,cmd,throttle])=>throttle===0),'pedal release did not produce zero after held throttle');
assert.equal(errors.length,0,errors.join('\n'));console.log(`M58 ${W}×${H} landscape multi-touch smoke passed`);
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
