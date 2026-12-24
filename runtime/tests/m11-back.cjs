// UI-only regression: keyboard/controller Back and arrow must return to the
// same scene. Actual browser runtime, synthetic disposable save only.
const {chromium}=require('playwright'),{pathToFileURL}=require('url'),path=require('path'),assert=require('assert/strict');
const [file]=process.argv.slice(2);
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(()=>localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{name:'Navigation',seed:450,difficulty:1,assists:0,events:[]}])));
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1800);
 const click=async(x,y)=>{await p.mouse.click(x,y);await p.waitForTimeout(800)};
 const shot=async()=>await p.screenshot();
 // Compare deterministic regions that identify the active header/tab rather
 // than whole animated frames. On both paths the prior workshop is restored.
 const crop=async()=>await p.screenshot({clip:{x:52,y:103,width:970,height:46}});
 await click(350,750);await click(350,310);
 // Top-level destinations use their common navigation, not arbitrary Back.
 await click(1380,51);await click(1510,51);const back=await crop();
 await click(1380,51);await p.keyboard.press('Escape');await p.waitForTimeout(800);const esc=await crop();assert.deepEqual(esc,back,'Championship nav and Escape restore garage');
 await click(1630,51);await click(1510,51);const marketNav=await crop();
 await click(1630,51);await p.keyboard.press('Escape');await p.waitForTimeout(800);const marketEsc=await crop();assert.deepEqual(marketEsc,marketNav,'Direct market nav and Escape restore same garage');
 // Contextual Market must restore the inventory list/category, not reset it.
 await click(737,124);await click(195,662);const category=await p.screenshot({clip:{x:70,y:630,width:255,height:70}});
 await click(190,969);await click(62,42);const restored=await p.screenshot({clip:{x:70,y:630,width:255,height:70}});
 assert.deepEqual(restored,category,'Contextual Back restores the exact selected inventory category');
 await click(190,969);await p.keyboard.press('Escape');await p.waitForTimeout(800);
 assert.deepEqual(await p.screenshot({clip:{x:70,y:630,width:255,height:70}}),category,'Escape restores the same contextual inventory');
 assert.deepEqual(await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events),[]);
 assert.deepEqual(errors,[]);console.log('Contextual Back and Escape preserve category; direct destinations retain common navigation without gameplay changes.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
