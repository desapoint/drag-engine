// New-run starter dealer: exact seed, no purchase on focus/preview,
// cancellation and re-entry, explicit selection and confirmation, replay.
const {chromium}=require('playwright'),{pathToFileURL}=require('node:url'),path=require('node:path'),fs=require('node:fs'),assert=require('node:assert/strict');
const {frameClick}=require('./frame-click.cjs');
const [file,out]=process.argv.slice(2);if(!file||!out)throw Error('Usage m96-starter.cjs offline.html output');fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{
 for(const mobile of [false,true]){
  const W=mobile?780:1920,H=mobile?360:1080,s=H/1080,x0=(W-1920*s)/2;
  const p=await b.newPage({viewport:{width:W,height:H},deviceScaleFactor:mobile?2:1,hasTouch:mobile,isMobile:mobile,offline:true});
  const errors=[];p.on('pageerror',e=>errors.push(e.message));
  await p.addInitScript(()=>Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true}));
  await p.goto(pathToFileURL(path.resolve(file)).href);
  await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
  const mouse=frameClick(p,800);
  const tap=async(x,y,ms=800)=>{await p.touchscreen.tap(x,y);await p.waitForTimeout(ms)};
  const uniform=(x,y,ms)=>mobile?tap(x0+x*s,y*s,ms):mouse(x,y,ms);
  const wide=(x,y,ms)=>mobile?tap(x*W/1920,y*s,ms):mouse(x,y,ms);
  const saved=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]'));
  const shot=n=>p.screenshot({path:path.join(out,(mobile?'s24-':'desktop-')+n+'.png')});
  await uniform(350,690);
  await wide(290,810);await p.keyboard.press('Control+a');await p.keyboard.insertText('450');await p.waitForTimeout(300);
  await wide(210,884);await shot('unselected');assert.deepEqual(await saved(),[]);
  await wide(1690,1010);assert.deepEqual(await saved(),[]);
  const first=mobile?262:318,focus=mobile?867:838;
  if(!mobile){
   await p.keyboard.press('ArrowDown');await p.waitForTimeout(300);
   assert.deepEqual(await saved(),[],'controller/keyboard focus alone does not buy');
  }else{
   const cdp=await p.context().newCDPSession(p);
   const point={x:250*W/1920,y:focus*s,id:1};
   await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[point]});
   await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...point,x:point.x+85}]});
   await cdp.send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});
   await wide(1690,1010);assert.deepEqual(await saved(),[],'cancelled gesture cannot select or buy');
  }
  await wide(250,focus);await shot('selected');assert.deepEqual(await saved(),[]);
  await wide(mobile?1222:1399,mobile?623:907);await wide(250,mobile?504:526);await shot('compare');assert.deepEqual(await saved(),[]);await wide(mobile?792:850,mobile?623:675);
  await wide(70,51);await wide(210,884);await shot('reopened');
  await wide(1690,1010);await shot('confirm');assert.deepEqual(await saved(),[]);
  await wide(750,672);assert.deepEqual(await saved(),[]);
  await wide(1690,1010);await wide(1145,672);await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]').length===1,null,{timeout:15000});
  const s0=(await saved())[0];assert.equal(s0.seed,450);assert.equal(s0.rules_version,30);assert.equal(s0.economy_version,1);assert.equal(s0.starter_model,39);assert.deepEqual(s0.events,[{Action:[102,0]},{Action:[104,0]}]);
  await shot('garage');
  await p.reload();await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1000);
  assert.deepEqual(await saved(),[s0]);await uniform(350,750);await uniform(350,310);await shot('replayed');assert.deepEqual(await saved(),[s0]);
  assert.deepEqual(errors,[]);await p.close();
 }
 console.log('Starter dealer: actual desktop and S24 explicit selection, cancelled gestures and purchase, deterministic save and replay passed.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
