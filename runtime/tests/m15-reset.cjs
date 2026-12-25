// Real canvas settings workflow; modal dismissal must leave the exact journal
// and seed untouched. Confirming changes only the existing reset semantics.
const {chromium}=require('playwright'),assert=require('node:assert/strict');
const {pathToFileURL}=require('node:url'),path=require('node:path'),fs=require('node:fs');
const [file,out]=process.argv.slice(2);if(!file||!out)throw Error('Usage: m15-reset.cjs offline.html output');fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 // Supply all canonical fields, so a delayed normal serialization is not
 // mistaken for a mutation caused by cancel/X. Exact equality stays required.
 await p.addInitScript(()=>{Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:28,meta:false,start_xp:[0,0,0,0],start_progression_points:0,start_progression_levels:0,started_ms:0,paint:[[0,0,0,0,0,0,0,0],[2,2,0,0,1,1,1,2]],name:'Sauvegarde test',seed:450,difficulty:1,assists:0,events:[{Action:[20,0]}]}]));});
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1800);
 const click=async(x,y)=>{await p.mouse.click(x,y,{delay:420});await p.waitForTimeout(1000)};
 const save=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 await click(350,750);await click(350,315);const before=await save();assert.deepEqual(before.events,[{Action:[20,0]}]);
 await click(1845,50);await click(265,800);await p.keyboard.press('Control+a');await p.keyboard.insertText('777');await p.waitForTimeout(600);
 await click(350,878);await shot('pending');assert.deepEqual(await save(),before);
 // Try clicking underlying seed: the modal must block the underlying input.
 await click(265,800);assert.deepEqual(await save(),before);
 await click(1275,770);await shot('cancelled');assert.deepEqual(await save(),before);
 await click(350,878);await click(1461,274);assert.deepEqual(await save(),before,'corner X is cancel');
 await click(350,878);await p.keyboard.press('Escape',{delay:180});await p.waitForTimeout(800);assert.deepEqual(await save(),before);
 await click(350,878);await click(945,770);await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))?.[0]?.seed===777,null,{timeout:20000});
 const after=await save();assert.equal(after.seed,777);assert.deepEqual(after.events,require('./current-civic-journal.cjs'));assert.equal(after.name,before.name);assert.equal(after.difficulty,before.difficulty);assert.equal(after.assists,before.assists);await shot('reset-finished');
 assert.deepEqual(errors,[]);console.log('Reset cancel, X, Escape, underlay isolation and explicit confirm verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
