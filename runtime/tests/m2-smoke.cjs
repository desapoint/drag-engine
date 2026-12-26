const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const assert=require('node:assert/strict');const fs=require('node:fs');const [file,destination]=process.argv.slice(2);if(!file||!destination)throw Error('Usage: node m2-smoke.cjs offline.html screenshot-directory');fs.mkdirSync(destination,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});let errors=[];p.on('pageerror',e=>errors.push(e.message));
const url=pathToFileURL(path.resolve(file)).href;
const boot=async()=>{await p.goto(url);await p.waitForFunction(()=>!document.getElementById('boot'),{timeout:30000});await p.waitForTimeout(1700)};
const click=async(x,y,ms=350)=>{await p.mouse.click(x,y,{delay:150});await p.waitForTimeout(ms)};
const ss=async(n)=>{await p.mouse.move(8,1050);await p.screenshot({path:path.join(destination,'m2-'+n+'.png')})};
const saves=async()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]'));
await boot();await click(350,690,1000);await click(290,810,600);await p.keyboard.press('Control+a');await p.waitForTimeout(200);await p.keyboard.insertText('450');await p.waitForTimeout(500);await ss('create');await click(210,884,700);await require('./starter-flow.cjs').purchaseStarter(click);await ss('garage');
let v=await saves();assert.equal(v[0].seed,450);const initial=require('./current-civic-journal.cjs');assert.deepEqual(v[0].events,initial);
await click(170,1018);v=await saves();assert.deepEqual(v[0].events,[...initial,{Action:[20,0]}]);
await click(400,1018);v=await saves();assert.deepEqual(v[0].events,[...initial,{Action:[20,0]},{Action:[11,0]}]);await ss('garage-after-actions');
await click(327,124);await click(1270+10+2*43+18,310+104+36+21);v=await saves();assert.equal(v[0].paint[0][2],2);await ss('paint');
await click(532,124);await click(1140,412);v=await saves();assert.equal(v[0].events.at(-1).Action[0],21);await ss('diagnostic');
await click(1250,51);await ss('map');await click(448,572,1100);await ss('map-selected');
v=await saves();assert.equal(v[0].events.at(-1).Action[0],1); // Selected node opens the canonical race.
await p.keyboard.press('Escape'); await p.waitForTimeout(300);await p.keyboard.press('Escape'); await p.waitForTimeout(300);await ss('garage-return');
await boot();await click(350,750);await click(350,310);await ss('garage-reloaded');
let after=await saves();assert.deepEqual(after[0].events,v[0].events);assert.equal(after[0].paint[0][2],2);assert.equal(errors.length,0,errors.join('\n'));
console.log('M2 smoke OK',after[0]);await b.close()})().catch(e=>{console.error(e);process.exit(1)})
