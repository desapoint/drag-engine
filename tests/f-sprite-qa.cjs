const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const {pathToFileURL}=require('node:url');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined});
 try{
  const page=await browser.newPage({offline:true});
  const errors=[];page.on('pageerror',e=>errors.push(e));
  await page.addInitScript(()=>{window.requestAnimationFrame=()=>1;});
  await page.goto(pathToFileURL(path.resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  await page.waitForFunction(()=>document.body.classList.contains('civic-art-ready'));
  const output=process.env.SPRITE_QA_DIR;
  if(output)fs.mkdirSync(output,{recursive:true});
  let angles=[];
  for(const alternate of [0,1]){
   const seen=[];
   for(const angle of [0,45,90,180]){
     const result=await page.evaluate(([angle,alternate])=>{
       const c=document.querySelector('#player canvas');
       const {width,height}=window.dragCivicAssets.manifest;
       c.width=width;c.height=height;
       window.dragCivicRender(.12,0,alternate);
       window.dragCivicRender(angle*Math.PI/180*.29,0,alternate);
       const ctx=c.getContext('2d');
       return {image:c.toDataURL().split(',')[1],glass:[...ctx.getImageData(370,80,1,1).data],
         background:ctx.getImageData(0,0,1,1).data[3]};
     },[angle,alternate]);
     assert.equal(result.background,0,'background remains transparent');
     if(seen.length)assert.deepEqual(result.glass,seen[0].glass,'rotating parts do not affect exterior glass');
     seen.push(result);
     if(output) fs.writeFileSync(path.join(output,(alternate?'modified':'stock')+'-'+angle+'.png'),Buffer.from(result.image,'base64'));
   }
   assert.equal(new Set(seen.map(x=>x.image)).size,4,'each wheel angle has a distinct composition');
   angles.push(seen);
  }
  assert.deepEqual(angles[0][0].glass,angles[1][0].glass,'paint does not tint glass');
  assert.notEqual(angles[0][0].image,angles[1][0].image);
  assert.deepEqual(errors,[]);
  console.log('Offline Civic sprite QA: both variants, four rotations, transparent background, neutral glass.');
 } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
