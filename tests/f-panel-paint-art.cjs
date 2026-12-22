const {chromium}=require('playwright'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url'),{resolve}=require('node:path');
(async()=>{const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const page=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'});
 await page.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await page.waitForFunction(()=>document.body.classList.contains('civic-art-ready'));
 const result=await page.evaluate(()=>{
  const palette=[0,0,0,0,0,0,0,0],painting=r=>window.dragCivicPaint([r,r]);
  const image=()=>window.dragCivicRouteCar(0).getContext('2d').getImageData(0,0,963,357).data;
  painting(palette);
  const neutral=image(),counts=[],overlap=new Uint8Array(neutral.length/4),keypoints=[];
  const coloredPoints=[[33,236],[120,144],[510,178],[500,284],[735,157],[730,129],[901,226],[156,28]];
  const protectedPoints=[[265,78],[447,70],[370,153],[868,175],[42,157],[775,275],[512,209],[336,135]];
  const different=(a,b,k)=>a[k]!==b[k]||a[k+1]!==b[k+1]||a[k+2]!==b[k+2];
  const trimChanges=[];let alteredAlpha=0,alteredTrim=0,previewUnpainted=0,overlapping=0;
  for(let i=0;i<8;i++){
   const colors=palette.slice();colors[i]=1;painting(colors);
   const tinted=image();
   painting(palette);
   const preview=window.dragCivicPanelPreview(0,i).getContext('2d').getImageData(0,0,963,357).data;
   const sample=([x,y])=>(y*963+x)*4;
   keypoints.push(coloredPoints.map(p=>different(tinted,neutral,sample(p))));
   for(const p of protectedPoints)if(different(tinted,neutral,sample(p))){alteredTrim++;trimChanges.push(p);}
   let n=0;
   for(let k=0;k<neutral.length;k+=4){
    if(neutral[k+3]!==tinted[k+3]||neutral[k+3]!==preview[k+3])alteredAlpha++;
    if(different(tinted,neutral,k)){
      n++;if(overlap[k/4]++)overlapping++;
    }else if(different(preview,neutral,k))previewUnpainted++;
   }
   counts.push(n);
  }
  return {counts,overlapping,alteredAlpha,alteredTrim,trimChanges,previewUnpainted,keypoints};
 });
 assert(result.counts.every(n=>n>=800),JSON.stringify(result));
 assert.equal(result.overlapping,0);
 assert.equal(result.alteredAlpha,0);
 assert.equal(result.alteredTrim,0,JSON.stringify(result));
 assert.equal(result.previewUnpainted,0,JSON.stringify(result));
 for(const [i,row] of result.keypoints.entries())assert.deepEqual(row,Array.from({length:8},(_,j)=>i===j),JSON.stringify(result));
 console.log('All eight paint masks are independent; lines, glass, lamps, wheels and alpha stayed unchanged.',result.counts);
}finally{await browser.close()}})().catch(e=>{console.error(e);process.exit(1)});
