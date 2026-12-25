// UI-only regression: keyboard/controller Back and arrow must return to the
// same scene. Actual browser runtime, synthetic disposable save only.
const {chromium}=require('playwright'),{pathToFileURL}=require('url'),path=require('path'),assert=require('assert/strict');
const [file]=process.argv.slice(2);
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(()=>localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,name:'Navigation',seed:450,difficulty:1,assists:0,events:[]}])));
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1800);
 const click=async(x,y)=>{await p.mouse.move(x,y);await p.waitForTimeout(100);await p.mouse.down();await p.waitForTimeout(150);await p.mouse.up();await p.waitForTimeout(1000)};
 const neutral=async()=>{await p.mouse.move(350,330);await p.waitForTimeout(700)};
 const categoryClip={x:70,y:642,width:254,height:39};
 const selectedMarker=async(clip)=>p.evaluate(async b64=>{
   const bm=await createImageBitmap(new Blob([Uint8Array.from(atob(b64),c=>c.charCodeAt(0))],{type:'image/png'}));
   const cn=document.createElement('canvas');cn.width=bm.width;cn.height=bm.height;const ctx=cn.getContext('2d');ctx.drawImage(bm,0,0);
   const v=ctx.getImageData(0,0,cn.width,cn.height).data;let count=0;
   for(let i=0;i<v.length;i+=4)if(v[i]>165&&v[i+1]>180&&v[i+2]>100&&v[i+2]<180)count++;
   return count>=12;
 },(await p.screenshot({clip,timeout:120000})).toString('base64'));
 const context=async()=>{
   await neutral();
   // One rendered frame, then extract the three static regions from that
   // very frame; concurrent screenshots congest software WebGL readback.
   const bounds={x:70,y:186,width:1768,height:805};
   const png=await p.screenshot({clip:bounds,timeout:120000});
   return p.evaluate(async ({png,bounds,regions})=>{
     const bm=await createImageBitmap(new Blob([Uint8Array.from(atob(png),c=>c.charCodeAt(0))],{type:'image/png'}));
     return regions.map(r=>{const c=document.createElement('canvas');c.width=r.width;c.height=r.height;
       c.getContext('2d').drawImage(bm,r.x-bounds.x,r.y-bounds.y,r.width,r.height,0,0,r.width,r.height);
       return c.toDataURL('image/png');
     });
   },{png:png.toString('base64'),bounds,regions:[categoryClip,{x:365,y:335,width:870,height:656},{x:1283,y:186,width:555,height:110}]});
 };
 const expectContext=async(reference,message)=>{let observed;for(let i=0;i<5;i++){observed=await context();if(observed.every((v,j)=>v===reference[j]))return;await p.waitForTimeout(500)}assert.deepEqual(observed,reference,message);};
 const marketTitle=()=>p.screenshot({clip:{x:365,y:185,width:340,height:115},timeout:120000});
 const expectMarket=async(reference)=>{await neutral();let observed;for(let i=0;i<5;i++){observed=await marketTitle();if(observed.equals(reference))return;await p.waitForTimeout(700)}assert.deepEqual(observed,reference,'Contextual Market actually opened');};
 // Compare deterministic regions that identify the active header/tab rather
 // than whole animated frames. On both paths the prior workshop is restored.
 const crop=async()=>{await neutral();return p.screenshot({clip:{x:65,y:203,width:420,height:125},timeout:120000})};
 const garageReference=async()=>{for(let i=0;i<5;i++){const observed=await crop();if(await selectedMarker({x:68,y:207,width:250,height:14}))return observed;}throw Error('Painted Garage vehicle kicker did not appear');};
 const expectCrop=async(reference,message)=>{let observed;for(let i=0;i<5;i++){observed=await crop();if(observed.equals(reference))return;await p.waitForTimeout(500)}assert.deepEqual(observed,reference,message);};
 await click(350,750);await click(350,310);
 // Top-level destinations use their common navigation, not arbitrary Back.
 await click(1380,51);await click(1510,51);const back=await garageReference();
 await click(1380,51);await p.keyboard.press('Escape');await p.waitForTimeout(800);await expectCrop(back,'Championship nav and Escape restore garage');
 await click(1630,51);await neutral();const directMarketTitle=await marketTitle();assert(await selectedMarker({x:365,y:186,width:170,height:14}),'Painted Market kicker');await click(1510,51);const marketNav=await garageReference();
 await click(1630,51);await p.keyboard.press('Escape');await p.waitForTimeout(800);await expectCrop(marketNav,'Direct market nav and Escape restore same garage');
 // Contextual Market must restore the inventory list/category, not reset it.
 for(let attempt=0;attempt<5;attempt++){await click(737,124);await neutral();if(await selectedMarker({x:365,y:186,width:170,height:14}))break;}
 assert(await selectedMarker({x:365,y:186,width:170,height:14}),'Painted inventory workshop kicker');
 for(let attempt=0;attempt<5;attempt++){await click(195,662);await neutral();if(await selectedMarker({x:70,y:650,width:4,height:12}))break;}
 assert(await selectedMarker({x:70,y:650,width:4,height:12}),'Brake category visibly selected');
 await click(612,355);await neutral();assert(await selectedMarker({x:565,y:343,width:96,height:27}),'Installed filter visibly selected');await click(650,445);await neutral();
 assert(await selectedMarker({x:365,y:430,width:3,height:12}),'Installed brake row visibly selected');
 const category=await context();
 await click(190,969);await expectMarket(directMarketTitle);await click(62,42);
 await expectContext(category,'Contextual Back restores selected category, filtered list and part detail');
 await click(190,969);await expectMarket(directMarketTitle);await p.keyboard.press('Escape');await p.waitForTimeout(800);
 await expectContext(category,'Escape restores the exact same category, filtered list and detail');
 assert.deepEqual(await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events),[]);
 assert.deepEqual(errors,[]);console.log('Contextual Back and Escape preserve category; direct destinations retain common navigation without gameplay changes.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
