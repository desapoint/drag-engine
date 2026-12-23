const {chromium}=require('playwright');const fs=require('node:fs');const assert=require('node:assert/strict');const path=require('node:path');const {pathToFileURL}=require('node:url');
const [file,dest]=process.argv.slice(2);if(!file||!dest)throw Error('Usage: offline.html destination');fs.mkdirSync(dest,{recursive:true});
const witness=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/full-fs.json')));
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{
const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
const finalStart=witness.events.findIndex(e=>e.Action?.[0]===36);assert(finalStart>=0);
const initial={...witness,events:witness.events.slice(0,finalStart),started_ms:Date.now()-3600000};delete initial.terminal;
await p.addInitScript(s=>{Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([s]));},initial);
await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
const click=async(x,y,ms=600)=>{await p.mouse.click(x,y,{delay:90});await p.waitForTimeout(ms)};
const save=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);
const shot=n=>p.screenshot({path:path.join(dest,n+'.png')});
await click(350,750);await click(350,310,1600);await click(1380,51);await shot('final-ready');
await click(1000,723);await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1).Action?.[0]===36,null,{timeout:30000});
for(let heat=0;heat<2;heat++){
 await click(250,770,1200);await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1).Action?.[0]===3,null,{timeout:30000});
 await p.keyboard.down('w');await p.keyboard.press('e');await p.waitForTimeout(1200);await p.keyboard.press('e');
 const expected=witness.events.slice(0,finalStart+4+heat*3);
 await p.waitForFunction(n=>{const events=JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events;return events.length>=n&&events.at(-1)?.Ticks?.[0]>1500},expected.length,{timeout:150000});
 // Actual final result/receipt is driven by the fixed timestep, not a direct state injection.
 await p.waitForFunction(e=>JSON.stringify(JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events)===JSON.stringify(e),expected,{timeout:150000});await p.keyboard.up('w');
 for(let i=0;i<70;i++){await click(1777,610,250);if(heat===1&&(await save()).terminal?.outcome==='Victory'){await p.waitForTimeout(200);}}
 if(heat===1)break;
}
const completed=await save();assert.deepEqual(completed.events,witness.events);assert.equal(completed.terminal.outcome,'Victory');assert.equal(completed.terminal.medals,127);assert(completed.terminal.elapsed_ms>=3600000);assert.equal(errors.length,0,errors.join(';'));
await shot('final-won');
await click(1750,51);await click(330,880);await shot('leaderboard');console.log('Real final entry, two passes, exact full F–S journal and wall-clock result verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
