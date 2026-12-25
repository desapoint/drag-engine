const {chromium}=require("playwright"),assert=require("node:assert/strict");const {pathToFileURL}=require("node:url"),path=require("node:path"),fs=require("node:fs");
const {frameClick}=require("./frame-click.cjs");
const [file,out]=process.argv.slice(2);if(!file||!out)throw Error("Usage: node m13-paint.cjs offline.html screenshot-directory");fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({args:["--no-sandbox","--enable-unsafe-swiftshader","--use-angle=swiftshader","--enable-webgl"]});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on("pageerror",e=>errors.push(e.message));
 await p.addInitScript(()=>{window.paintFixtureInjected=false;if(performance.getEntriesByType('navigation')[0]?.type!=='reload'&&!sessionStorage.getItem('m13-seeded')&&!localStorage.getItem('drag-runtime-preview-v1')){sessionStorage.setItem('m13-seeded','1');window.paintFixtureInjected=true;localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,name:'Peinture',seed:450,difficulty:1,assists:0,events:[]}]))}});
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById("boot"),null,{timeout:60000});await p.waitForTimeout(1800);
 const click=frameClick(p);
 const saved=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);
 await click(350,750);await click(350,310);await click(327,124);
 await click(1512,364);await p.screenshot({path:path.join(out,'paint-open.png')});await click(1460,723);await p.keyboard.press('Control+a');await p.keyboard.insertText('#12AB34');await p.waitForTimeout(600);await click(1710,723);await click(1400,970);await p.screenshot({path:path.join(out,'paint-applied.png')});
 const target=0x1000000|0x12ab34;let v=await saved();assert.equal(v.paint[0][0],target);assert.deepEqual(v.events,[]);
 await p.waitForTimeout(600);assert.equal((await saved()).paint[0][0],target,"Paint stable before reload");await p.reload();await p.waitForFunction(()=>!document.getElementById("boot"),null,{timeout:60000});await p.waitForTimeout(1800);assert.equal(await p.evaluate(()=>window.paintFixtureInjected),false,"Reload cannot re-inject the original fixture");assert.equal((await saved()).paint[0][0],target,"Paint persisted immediately after reload");await click(350,750);await click(350,310);await click(327,124);assert.equal((await saved()).paint[0][0],target);
 await click(1512,468);await click(1290,850);await click(1700,970);assert.equal((await saved()).paint[0][0],target);assert.equal((await saved()).paint[0][2],0);
 await click(1512,468);await click(1290,850);await click(1826,186);await p.screenshot({path:path.join(out,"favorite-x-cancel.png")});assert.equal((await saved()).paint[0][2],0,"X cancels without applying");
 await click(1512,468);await click(1290,850);await p.screenshot({path:path.join(out,"favorite-recalled.png")});await click(1400,970);await p.screenshot({path:path.join(out,"favorite-applied.png")});assert.equal((await saved()).paint[0][2],target);
 await click(1512,572);await click(1413,509);await click(1695,303);await p.screenshot({path:path.join(out,'visual-green.png')});await click(1400,970);
 const green=(await saved()).paint[0][4];assert(green>=0x1000000);assert(((green>>8)&255)>240);assert(((green>>16)&255)<15);assert((green&255)<15);assert.deepEqual((await saved()).events,[]);
 assert.equal(errors.length,0,errors.join(';'));console.log('Visual HSV selection verified.');console.log('Custom hex paint, save/reload, shared favorite recall, cancel/apply passed; journal unchanged.')
 }finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
