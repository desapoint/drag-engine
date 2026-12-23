// Real canonical journal from successful paid hardware fitting. Verify the
// installed build reloads and that the worklet receives actual pressure in a dyno pull.
const {chromium}=require('playwright'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{for(const [kind,mode] of [[10,1],[11,2]]){
 const save=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures','induction-'+kind+'.json')));
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(s=>{
  Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});
  if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([s]));
  window.inductionFrames=[];window.inductionErrors=[];
  window.AudioWorkletNode=new Proxy(AudioWorkletNode,{construct(target,args){const node=new target(...args),post=node.port.postMessage.bind(node.port);node.addEventListener('processorerror',()=>inductionErrors.push('processorerror'));node.port.postMessage=data=>{if(data.frame)inductionFrames.push(data.frame);return post(data)};return node}});
 },save);
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
 const click=async(x,y,ms=1000)=>{await p.mouse.click(x,y,{delay:150});await p.waitForTimeout(ms)};
 const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 await click(350,750);await click(350,310,1600);assert.deepEqual(await journal(),save.events);
 // Idle load is 5%; the bypassed turbo at idle has exactly zero modeled boost,
 // while Roots has a small positive pressure (smooth ramp starts at 8% redline).
 // Verify the two distinct expected regimes, not a false exact-zero Roots assumption.
 await click(430,124,1200);
 try{
  await p.waitForFunction(m=>inductionFrames.some(f=>f[6]===m&&f[0]>600&&f[0]<1000&&f[1]<=0.06&&f[5]===0&&(m===1?f[7]===0:f[7]>0&&f[7]<0.1)),mode,{timeout:60000});
 }catch(e){
  console.log('Idle diagnostic',JSON.stringify(await p.evaluate(()=>({frames:inductionFrames.slice(-12),errors:inductionErrors}))));
  await p.screenshot({path:path.join(out,'idle-failure-'+kind+'.png')});throw e;
 }
 await click(970,1019,1800);await p.waitForFunction(m=>inductionFrames.some(f=>f[6]===m&&f[7]>1&&f[0]>3000),mode,{timeout:90000});
 await p.screenshot({path:path.join(out,'dyno-'+kind+'.png')});
 assert.deepEqual(await journal(),save.events,'Dyno may not mutate the journal');
 assert.deepEqual(await p.evaluate(()=>inductionErrors),[]);assert.deepEqual(errors,[]);await p.close();
 console.log('Reloaded paid kit '+kind+'; correct induction type and positive simulated dyno pressure delivered to audio.');
}}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
