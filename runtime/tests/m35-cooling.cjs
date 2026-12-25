// Real paid cooling orders through the same Rust UI used by native/WASM.
const {chromium}=require('playwright'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{
 const save=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures','cooling-upgrades.json')));
 const start=save.events.findIndex(e=>e.Action?.[0]===28&&e.Action?.[1]===20);assert(start>0);const expectedInstall=save.events.slice(start).find(e=>e.Action?.[0]===27).Action;save.events=save.events.slice(0,start);
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(s=>{Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});window.partFixtureInjected=false;if(performance.getEntriesByType('navigation')[0]?.type!=='reload'&&!sessionStorage.getItem('cooling-seeded')){sessionStorage.setItem('cooling-seeded','1');window.partFixtureInjected=true;localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([s]));}},save);
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
 const click=require('./frame-click.cjs').frameClick(p,850);
 const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 await click(350,750);await click(350,310,1600);assert.deepEqual(await journal(),save.events);
 await click(1630,51);await click(195,857);await click(650,647);await shot('radiator-market');
 // Cooling category lists fitted references, then the three immediately available
 // catalogue upgrade orders. Confirm the paid standard radiator delivery.
 await click(1510,905);await shot('order-confirm');await click(775,707);assert.deepEqual((await journal()).at(-1).Action,[28,20]);
 await click(1530,1008);await click(118,124);await click(400,1018);assert.deepEqual((await journal()).at(-1).Action,[11,0]);await click(400,1018);assert.deepEqual((await journal()).slice(-2).map(e=>e.Action),[[11,0],[11,0]]);
 await click(737,124);await click(195,857);await click(650,647);await shot('radiator-spare');
 await click(1510,905);await shot('fit-confirm');await click(775,707);assert.deepEqual((await journal()).at(-1).Action,expectedInstall);
 const saved=await journal();await p.reload();await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);assert.equal(await p.evaluate(()=>window.partFixtureInjected),false,'Reload cannot re-inject original fixture');assert.deepEqual(await journal(),saved,'Exact journal before UI resume');await click(350,750);await click(350,310,1600);assert.deepEqual(await journal(),saved);
 await click(737,124);await click(195,857);await shot('cooling-installed-reload');assert.deepEqual(errors,[]);
 console.log('Radiator ordered, paid, delivered, fitted and reloaded with exact journal.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
