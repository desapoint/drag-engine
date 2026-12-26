const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const fs=require('node:fs');const assert=require('node:assert/strict');const [file,destination]=process.argv.slice(2);if(!file||!destination)throw Error('Usage: node m4-dyno.cjs offline.html screenshot-directory');fs.mkdirSync(destination,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
await p.addInitScript(()=>{Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});window.dynoAudio=[];window.dynoSilence=0;window.AudioWorkletNode=new Proxy(AudioWorkletNode,{construct(target,args){const node=new target(...args);const post=node.port.postMessage.bind(node.port);node.port.postMessage=data=>{if(data.frame)window.dynoAudio.push(data.frame);if(data.silence)window.dynoSilence++;return post(data)};return node}});});
await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1700);
const click=require('./frame-click.cjs').frameClick(p,500);const shot=async(n)=>{await p.screenshot({path:path.join(destination,n+'.png')})};
const save=()=>p.evaluate(()=>localStorage.getItem('drag-runtime-preview-v1'));
await click(350,690,800);await click(290,810,600);await p.keyboard.press('Control+a');await p.keyboard.insertText('450');await p.waitForTimeout(400);await click(210,884,700);await require('./starter-flow.cjs').purchaseStarter(click);const before=await save();
await click(430,124,1200);await p.waitForFunction(()=>dynoAudio.some(x=>x[0]>=827&&x[0]<=829&&x[3]===1),null,{timeout:30000});await shot('dyno-idle');
await click(970,1019,1800);await p.waitForFunction(()=>dynoAudio.some(x=>x[0]>4000),null,{timeout:60000});await shot('dyno-pull');
await p.waitForFunction(()=>dynoAudio.some(x=>x[0]>6800),null,{timeout:60000});await p.waitForFunction(()=>{const peak=dynoAudio.findIndex(x=>x[0]>6800);return peak>=0&&dynoAudio.slice(peak+1).some(x=>x[0]>=827&&x[0]<=829&&x[5]===0)},null,{timeout:180000});await p.mouse.move(1540,620);await p.waitForTimeout(400);await shot('dyno-result-hover');assert.equal(await save(),before,'Dyno must not mutate the save');let counts=await p.evaluate(()=>({frames:dynoAudio.length,peak:Math.max(...dynoAudio.map(x=>x[0])),silence:dynoSilence}));assert(counts.peak>6800);
await click(118,124,600);assert((await p.evaluate(()=>dynoSilence))>counts.silence,'Leaving dyno should silence engine');await click(1845,51,700);await click(1260,277+96*1,600);await click(1260,277+96*2,600);await click(1490,277+96*3,600);await click(1490,277+96*4,600);const units=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-display-v1')));assert.deepEqual([units.speed,units.torque,units.power,units.boost],[1,1,2,2]);await click(74,44,500);const reopenStart=await p.evaluate(()=>dynoAudio.length);await click(430,124,500);await p.waitForFunction(n=>dynoAudio.slice(n).some(x=>x[0]>=827&&x[0]<=829&&x[3]===1),reopenStart,{timeout:30000});await p.mouse.move(1540,620);await shot('dyno-unit-hover');assert.equal(await save(),before);
 // The hub selector is an actual shared choice control: switch only at idle.
 await click(247,1019,700);await shot('hub-idle');
 const hubStart=await p.evaluate(()=>dynoAudio.length);
 await click(970,1019,900);await p.waitForFunction(n=>dynoAudio.slice(n).some(x=>x[0]>4000),hubStart,{timeout:60000});await shot('hub-pull');
 await click(124,1019,500); // bench type locked during a pull
 await shot('hub-mode-locked');
 await click(1120,1019,500); // user interrupts and coasts, no abrupt cutoff
 await p.waitForFunction(n=>{const a=dynoAudio.slice(n);return a.some(x=>x[0]>4000)&&a.slice(a.findIndex(x=>x[0]>4000)+1).some(x=>x[0]>=827&&x[0]<=829&&x[5]===0)},hubStart,{timeout:180000});
 await shot('hub-coast-complete');
 assert.equal(await save(),before,'Hub mode must not modify the campaign save');
 assert.equal(errors.length,0,errors.join(';'));console.log('Real roller and hub idle/pull/coast and no save mutation:',counts,units);
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
