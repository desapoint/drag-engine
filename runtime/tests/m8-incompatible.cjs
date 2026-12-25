const {chromium}=require('playwright'),{pathToFileURL}=require('node:url'),path=require('node:path'),fs=require('node:fs'),assert=require('node:assert/strict');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});const url=pathToFileURL(path.resolve(file)).href;
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});let errors=[];p.on('pageerror',e=>errors.push(e.message));
await p.addInitScript(()=>{if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,name:'Incompatible',seed:2,difficulty:1,assists:0,events:[{Action:[20,0]}]}]));});
await p.goto(url);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await p.waitForTimeout(1500);
const click=async(x,y,ms=900)=>{await p.mouse.click(x,y,{delay:150});await p.waitForTimeout(ms)};
const events=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
await click(350,750);await click(350,310);await click(1630,51);await click(195,662);await shot('incompatible-market');await click(1520,945);await shot('incompatible-confirm');await click(775,707);await p.waitForFunction(()=>JSON.stringify(JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1)?.Action)==='[26,3]',null,{timeout:20000});
await click(190,969);await click(195,662);await click(650,510);await shot('incompatible-spare');await click(1510,943);await shot('disabled-install');assert.deepEqual((await events()).map(e=>e.Action),[[20,0],[26,3]]);
assert.equal(errors.length,0,errors.join(';'));console.log('Incompatible brake offered and purchased legitimately; installation disabled, journal unchanged on click.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
