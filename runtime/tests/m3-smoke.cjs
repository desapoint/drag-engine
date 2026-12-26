const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const assert=require('node:assert/strict');const fs=require('node:fs');const [file,destination]=process.argv.slice(2);if(!file||!destination)throw Error('Usage: node m3-smoke.cjs offline.html screenshot-directory');fs.mkdirSync(destination,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});let errors=[];p.on('pageerror',e=>{errors.push(e.message);console.log('ERROR',e.message)});p.on('console',m=>{if(m.type()==='error')console.log('CONSOLE',m.text().slice(0,200));});
await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),{timeout:30000});await p.waitForTimeout(1800);
const click=require('./frame-click.cjs').frameClick(p,500);
const ss=async(n)=>{await p.mouse.move(8,1050);await p.screenshot({path:path.join(destination,'m3b-'+n+'.png')})};
const saves=async()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]'));
await click(350,690,1000);await click(290,810,600);await p.keyboard.press('Control+a');await p.waitForTimeout(200);await p.keyboard.insertText('450');await p.waitForTimeout(500);await click(210,884,700);await require('./starter-flow.cjs').purchaseStarter(click);assert.equal((await saves())[0].seed,450);const initial=require('./current-civic-journal.cjs');assert.deepEqual((await saves())[0].events,initial);
await click(1250,51,900);await ss('map-before-node');await click(448,572,1000);
// On software-rendered CI, the frame-based map travel may take longer than
// a fixed wall-clock sleep. Wait for the real canonical race-entry action.
try{await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))?.[0]?.events?.at(-1)?.Action?.[0]===1,null,{timeout:30000});}catch(e){await ss('race-entry-timeout');throw e;}
await ss('stage');assert.deepEqual((await saves())[0].events,[...initial,{Action:[1,1]}]);
await click(950,660,700);await ss('staged');await p.keyboard.down('w');await p.waitForTimeout(300);await p.keyboard.press('e');await p.waitForTimeout(1800);await p.keyboard.up('w');await ss('foul');
const s=(await saves())[0];assert(s.events.some(e=>e.Ticks));assert.equal(errors.length,0,errors.join('\n'));
console.log('M3 staged/foul persisted',JSON.stringify(s.events).slice(0,500));
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
