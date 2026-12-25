// Actual WASM runtime, mobile layout only; no gameplay transaction is invoked
// by browsing/scrolling. It uses a disposable seeded slot and touch.
const {chromium}=require('playwright'),{pathToFileURL}=require('url'),path=require('path'),fs=require('fs'),assert=require('assert/strict');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 try{
 const W=780,H=360;const p=await b.newPage({viewport:{width:W,height:H},deviceScaleFactor:2,hasTouch:true,isMobile:true,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(()=>{if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,name:'Responsive UI',seed:450,difficulty:1,assists:0,events:[]}]))});
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1700);
 const fit=async(x,y)=>{await p.touchscreen.tap((W-1920*H/1080)/2+x*H/1080,y*H/1080);await p.waitForTimeout(750)};
 const wide=async(x,y)=>{await p.touchscreen.tap(x*W/1920,y*H/1080);await p.waitForTimeout(750)};
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 await fit(350,750);await fit(350,310);await shot('garage-s24');
 await wide(1540,308);await shot('garage-technical-detail-s24');
 await wide(1120,125);await shot('parts-s24');
 await wide(270,300);await shot('category-menu-s24');
 await wide(270,550);await shot('category-selected-s24');
 await wide(760,300);await shot('context-market-s24');await wide(62,48);await shot('context-back-s24');
 await wide(1100,49);await shot('market-s24');
 await wide(975,49);await wide(625,124);await shot('dyno-s24');
 await wide(1320,49);await wide(840,124);await shot('settings-controls-s24');
 await wide(570,600);await wide(1660,600);
 const prefs=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-display-v1')));
 assert.equal(prefs.touch_knob,1);assert.equal(prefs.touch_pedal,1);
 await wide(62,48);await wide(650,49);await shot('map-s24');
 await wide(810,49);await shot('championship-s24');
 assert.deepEqual(await journal(),[],'Browsing must not modify gameplay events');
 assert.deepEqual(errors,[]);console.log('Responsive S24 browsing + settings selection and journal safety passed.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
