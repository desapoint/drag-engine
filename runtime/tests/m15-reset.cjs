// Real canvas settings workflow; modal dismissal must leave the exact journal
// and seed untouched. Confirming changes only the existing reset semantics.
const {chromium}=require('playwright'),assert=require('node:assert/strict');
const {frameClick}=require('./frame-click.cjs');
const {pathToFileURL}=require('node:url'),path=require('node:path'),fs=require('node:fs');
const [file,out]=process.argv.slice(2);if(!file||!out)throw Error('Usage: m15-reset.cjs offline.html output');fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 // Supply all canonical fields, so a delayed normal serialization is not
 // mistaken for a mutation caused by cancel/X. Exact equality stays required.
 await p.addInitScript(()=>{Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,meta:false,start_xp:[0,0,0,0],start_progression_points:0,start_progression_levels:0,started_ms:0,paint:[[0,0,0,0,0,0,0,0],[2,2,0,0,1,1,1,2]],name:'Sauvegarde test',seed:450,difficulty:1,assists:0,events:[{Action:[20,0]}]}]));});
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1800);
 const click=frameClick(p,1000);
 // Actual 1920x1080 rendered seed glyphs from a successful pending modal.
 // Require the heading AND the specific 777 digits; matching only a
 // background rectangle could accept a different seed or closed dialog.
 const seedMask=[
  '01111111110011111111100111111111',
  '11111111110111111111101111111111',
  '01111111110011111111100111111111',
  '00000001110000000011100000000111',
  '00000011100000000111000000001110',
  '00000011100000000111000000001110',
  '00000111000000001110000000011100',
  '00000111000000001110000000011100',
  '00000111000000001110000000011100',
  '00001110000000011100000000111000',
  '00001110000000011100000000111000',
  '00011100000000111000000001110000',
  '00011100000000111000000001110000',
  '00111000000001110000000011100000',
 ];
 const waitRenderedSeed=async(name)=>{
  const deadline=Date.now()+15000;
  let metrics;
  do {
   const png=await p.screenshot({clip:{x:420,y:238,width:1080,height:610}});
   metrics=await p.evaluate(async({png,seedMask})=>{
    const bytes=Uint8Array.from(atob(png),c=>c.charCodeAt(0));
    const img=await createImageBitmap(new Blob([bytes],{type:'image/png'}));
    const canvas=new OffscreenCanvas(img.width,img.height),ctx=canvas.getContext('2d');
    ctx.drawImage(img,0,0);img.close();
    const {data,width}=ctx.getImageData(0,0,canvas.width,canvas.height);
    const pixel=(x,y)=>{const i=4*((y-238)*width+x-420);return [data[i],data[i+1],data[i+2]]};
    const bright=(x,y)=>Math.min(...pixel(x,y))>160;
    let heading=0;
    for(let y=280;y<=324;y++)for(let x=460;x<=849;x++)heading+=bright(x,y);
    let seedIoU=0;
    for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){
     const intersection=[0,0,0],union=[0,0,0];
     let suffix=0;
     // Include margin: an extra digit or stray mark must reduce similarity.
     for(let y=373;y<=392;y++)for(let x=616;x<=720;x++){
      const expected=seedMask[y-376]?.[x-619]==='1';
      const actual=bright(x+dx,y+dy);
      if(x>=653){suffix+=actual;continue;}
      const digit=x<630?0:x<641?1:2;
      intersection[digit]+=expected&&actual;union[digit]+=expected||actual;
     }
     if(suffix<=2)seedIoU=Math.max(seedIoU,Math.min(...intersection.map((v,i)=>union[i]?v/union[i]:0)));
    }
    let button=0;for(let y=745;y<800;y++)for(let x=805;x<1085;x++){
     const [r,g,b]=pixel(x,y);button+=r>80&&r>g*1.5&&r>b*1.5;
    }
    return {heading,seedIoU,button};
   },{png:png.toString('base64'),seedMask});
   if(metrics.heading>3000&&metrics.seedIoU>=0.75&&metrics.button>8000)return;
   await p.waitForTimeout(250);
  }while(Date.now()<deadline);
  await shot(name+'-modal-timeout');
  throw Error('Expected rendered reset modal with seed 777: '+JSON.stringify(metrics));
 };
 const save=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 await click(350,750);await click(350,315);const before=await save();assert.deepEqual(before.events,[{Action:[20,0]}]);
 await click(1845,50);await click(265,800);await p.keyboard.press('Control+a');await p.keyboard.insertText('777');await p.waitForTimeout(600);
 await click(350,878);await waitRenderedSeed('pending');await shot('pending');assert.deepEqual(await save(),before);
 // Try clicking underlying seed: the modal must block the underlying input.
 await click(265,800);assert.deepEqual(await save(),before);
 await click(1275,770);await shot('cancelled');assert.deepEqual(await save(),before);
 await click(350,878);await waitRenderedSeed('corner-x');await click(1461,274);assert.deepEqual(await save(),before,'corner X is cancel');
 await click(350,878);await waitRenderedSeed('escape');await p.keyboard.press('Escape',{delay:180});await p.waitForTimeout(800);assert.deepEqual(await save(),before);
 await click(350,878);await waitRenderedSeed('confirm');await shot('confirm-pending');assert.deepEqual(await save(),before);
 await click(945,770);await require("./starter-flow.cjs").purchaseStarter(click);try{await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))?.[0]?.seed===777,null,{timeout:20000});}catch(e){await shot('confirm-timeout');fs.writeFileSync(path.join(out,'confirm-timeout-journal.json'),JSON.stringify(await save(),null,2));throw e;}
 const after=await save();assert.equal(after.seed,777);assert.deepEqual(after.events,require('./current-civic-journal.cjs'));assert.equal(after.name,before.name);assert.equal(after.difficulty,before.difficulty);assert.equal(after.assists,before.assists);await shot('reset-finished');
 assert.deepEqual(errors,[]);console.log('Reset cancel, X, Escape, underlay isolation and explicit confirm verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
