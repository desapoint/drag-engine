// Paid catalogue clutch, install and exact reload through the actual UI.
const {chromium}=require('playwright'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url');
const [file,out,mode='clutch']=process.argv.slice(2);const flywheel=mode==='flywheel';fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{
 const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures',flywheel?'flywheel-upgrade.json':'clutch-upgrade.json')));
 const start=fixture.events.findIndex(e=>e.Action?.[0]===(flywheel?28:24)&&e.Action?.[1]===(flywheel?29:2));assert(start>0);
 const expected=fixture.events.slice();const save={...fixture,events:expected.slice(0,start)};
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(s=>{Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});window.clutchFixtureInjected=false;if(performance.getEntriesByType('navigation')[0]?.type!=='reload'&&!sessionStorage.getItem('clutch-seeded')){sessionStorage.setItem('clutch-seeded','1');window.clutchFixtureInjected=true;localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([s]));}},save);
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
 const click=require('./frame-click.cjs').frameClick(p,1000);
 const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 await click(350,750);await click(350,310,1600);assert.deepEqual(await journal(),save.events);
 await click(1630,51);await click(195,514);await click(650,flywheel?780:514);await shot(flywheel?'light-flywheel-catalogue':'reinforced-clutch-catalogue');
 await click(1510,905);await shot('order-confirm');await click(775,707);assert.deepEqual(await journal(),expected.slice(0,start+1));
 await click(1530,1008);await click(118,124);await click(400,1018);assert.deepEqual(await journal(),expected.slice(0,start+2));await click(400,1018);assert.deepEqual(await journal(),expected.slice(0,start+3));
 await click(737,124);await click(195,514);await click(650,514);await shot(flywheel?'light-flywheel-spare':'reinforced-clutch-spare');
 await click(1510,900);await shot('fit-confirm');await click(775,707);assert.deepEqual(await journal(),expected);
 await p.reload();await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);assert.equal(await p.evaluate(()=>window.clutchFixtureInjected),false);assert.deepEqual(await journal(),expected);
 await click(350,750);await click(350,310,1600);await click(737,124);await click(195,514);await shot('clutch-fitted-reload');assert.deepEqual(await journal(),expected);assert.deepEqual(errors,[]);
 console.log('Paid catalogue '+mode+', delivery, fit and exact reload passed.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
