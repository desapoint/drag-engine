const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const fs=require('node:fs');const assert=require('node:assert/strict');
const [file,out]=process.argv.slice(2);if(!file||!out)throw Error('Usage: node m6-workshop.cjs offline.html output');fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(()=>localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,name:'Atelier',seed:450,difficulty:1,assists:0,events:[]}])));
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1700);
 const click=require('./frame-click.cjs').frameClick(p,800);
 const events=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 const shot=async n=>{await p.mouse.move(15,1045);await p.screenshot({path:path.join(out,n+'.png')});};
 // Wait through actual rendered navigation frames; never retry a
 // journalled click. Keep exact action and total-journal assertions.
 await click(350,750);await click(350,310);await click(532,124);await shot('diagnostic-ready');
 assert.deepEqual(await events(),[],'Navigation must not create a journal entry');
 await click(1140,412);
 try{
  await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))?.[0]?.events?.length>0,null,{timeout:5000});
  assert.deepEqual(await events(),[{Action:[21,0]}]);
 }catch(e){await shot('diagnostic-failure');fs.writeFileSync(path.join(out,'diagnostic-journal.json'),JSON.stringify(await events(),null,2));throw e;}
 await shot('known-diagnostic');
 await click(630,124);await click(1500,376);assert.deepEqual((await events()).at(-1).Action,[17,4000]);
 await click(1600,480);const tune=(await events()).at(-1).Action;assert.equal(tune[0],17);assert(tune[1]>1500&&tune[1]!==4000);
 await click(1400,658);await click(1400,729);assert.deepEqual((await events()).at(-1).Action,[4,1]);
 await click(960,732);assert.deepEqual((await events()).at(-1).Action,[31,0]);await shot('maintenance-measured');
 await click(1100,403+2*62+27);await shot('clutch-inventory');assert.equal((await events()).length,5);assert.equal(errors.length,0,errors.join(';'));
 console.log('Diagnostic, limiter slider, exhaust and brake test retained through workshop redesign; inventory navigation does not change journal.');
}finally{await b.close();}})().catch(e=>{console.error(e);process.exit(1)});
