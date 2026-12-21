const {chromium}=require('playwright'),a=require('node:assert/strict');
const dir=require('path').resolve(__dirname,'..');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),err=[];p.on('pageerror',e=>err.push(e.message));
 const tab=name=>q('[data-garage-tab='+name+']').click();
 async function frame(url,name){
  await p.goto('file://'+url);
  await p.waitForFunction(()=>document.body.classList.contains('civic-art-ready'));
  const read=s=>q(s).evaluate(e=>e.toDataURL());
  const base=await p.evaluate(()=>window.dragCivicRouteCar(0).toDataURL());
  const title=await read('#title-car canvas');
  await q('#open-create:enabled').click();await q('#save-name').fill(name);
  await q('#create-start').click();await q('#map-back').click();await q('.primary [data-view=garage]').click();
  a.equal(await read('#civic-preview canvas'),base);
  if(process.env.DRAG_CEL_CAPTURE)await p.screenshot({path:'/tmp/'+name+'-Garage-1080p.png'});
  await tab('dyno');
  a.equal(await read('#dyno-car-art'),base,'parked dyno uses exact garage sprite');
  if(process.env.DRAG_CEL_CAPTURE)await p.screenshot({path:'/tmp/'+name+'-Dyno-1080p.png'});
  await q('.primary [data-view=map]').click();await q('[data-race-id="1"]').click();await q('#stage-dialog').waitFor();
  await p.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  a.equal(await read('#player canvas'),base,'staged player uses identical sprite');
  await q('#shift').click();await q('#stage-dialog').waitFor({state:'hidden'});
  if(process.env.DRAG_CEL_CAPTURE)await p.screenshot({path:'/tmp/'+name+'-Piste-1080p.png'});
  return {base,title};
 }
 const old=process.env.DRAG_CEL_BASELINE?await frame(process.env.DRAG_CEL_BASELINE,'Reference'):null;
 const current=await frame(dir+'/dist/Drag-Engine-F-Offline.html','Drag-Engine-Cel');
 if(old){
 a.notEqual(current.base,old.base);a.notEqual(current.title,old.title);
 const info=await p.evaluate(async (images)=>{
  const ctx=document.createElement('canvas').getContext('2d',{willReadFrequently:true});ctx.canvas.width=963;ctx.canvas.height=357;
  const pixels=async url=>{const im=new Image();im.src=url;await im.decode();ctx.clearRect(0,0,963,357);ctx.drawImage(im,0,0);return ctx.getImageData(0,0,963,357).data};
  const [a,b]=await Promise.all(images.map(pixels));let color=0,alpha=0,neutral=0;
  for(let i=0;i<a.length;i+=4){if(a[i+3]!==b[i+3])alpha++;if(a[i]!==b[i]||a[i+1]!==b[i+1]||a[i+2]!==b[i+2]){color++;if(a[i+3]===255&&Math.max(a[i],a[i+1],a[i+2])-Math.min(a[i],a[i+1],a[i+2])<=3)neutral++;}}
  return {color,alpha,neutral};
 },[old.base,current.base]);
 a.equal(info.alpha,0,'retain silhouettes and feathering');a.ok(info.color>10000);a.equal(info.neutral,0,'untinted materials are preserved');
  console.log('Baseline: silhouette and neutral materials unchanged.',info);
 }
 a.deepEqual(err,[]);
 console.log('Shared cel sprite is pixel-identical across garage, dyno and track.');
 }finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
