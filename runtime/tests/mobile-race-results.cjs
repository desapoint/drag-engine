// Targeted real runtime visual/touch regression for race result scoreboard
// and physical right-edge scrim. Uses the canonical receipt replay fixture.
const {chromium}=require('playwright');
const {pathToFileURL}=require('node:url');
const path=require('node:path'),fs=require('node:fs'),assert=require('node:assert/strict');
const [file,out,expectation='fixed']=process.argv.slice(2);
if(!file||!out)throw Error('Usage: node mobile-race-results.cjs Offline.html output [baseline|fixed]');
fs.mkdirSync(out,{recursive:true});
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 const report=[];
 try{
  for(const [width,height,touch] of [[2048,945,true],[1560,720,true],[1920,1080,false]]){
   const p=await b.newPage({viewport:{width,height},deviceScaleFactor:1,hasTouch:touch,isMobile:touch,offline:true});
   const errors=[];p.on('pageerror',e=>errors.push(e.message));
   const url=pathToFileURL(path.resolve(file));url.searchParams.set('parity','receipt');
   await p.goto(url.href,{timeout:180000});await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:180000});
   await p.waitForFunction(()=>{const c=document.getElementById('game'),r=c.getBoundingClientRect();return c.width===Math.round(r.width*devicePixelRatio)&&c.height===Math.round(r.height*devicePixelRatio)},null,{timeout:15000});
   await p.waitForTimeout(1400);
   const prefix=`${width}x${height}`;
   const before=await p.screenshot({path:path.join(out,prefix+'-receipt.png')});
   // The original hard scrim edge was the centered 16:9 safe-fit right bound.
   // Measure a clear solid navbar row far from controls/text. On touch
   // landscape, no sharp step may remain at the old edge.
   const oldRight=Math.round((width+Math.min(width,height*1920/1080))/2);
   const sample=async(png)=>p.evaluate(async ({encoded,oldRight})=>{
     const image=await createImageBitmap(new Blob([Uint8Array.from(atob(encoded),c=>c.charCodeAt(0))],{type:'image/png'}));
     const cn=new OffscreenCanvas(image.width,image.height),ctx=cn.getContext('2d');ctx.drawImage(image,0,0);image.close();
     const rgb=(x,y)=>Array.from(ctx.getImageData(x,y,1,1).data).slice(0,3);
     const a=rgb(Math.max(0,Math.min(cn.width-1,oldRight-3)),8),b=rgb(Math.max(0,Math.min(cn.width-1,oldRight+3)),8);
     return {width:cn.width,height:cn.height,left:a,right:b,delta:Math.max(...a.map((v,i)=>Math.abs(v-b[i])))};
   },{encoded:png.toString('base64'),oldRight});
   const edge=await sample(before);
   assert.equal(edge.width,width);assert.equal(edge.height,height);
   let release=null;
   if(touch){
     // A blank margin touch must not trigger a receipt button or leave hover.
     await p.touchscreen.tap(width-12,Math.round(height*0.48));
     await p.waitForTimeout(400);
     const after=await p.screenshot({path:path.join(out,prefix+'-after-touch.png')});
     release=await sample(after);
     assert.equal(release.delta,edge.delta,'Touch release changes right-edge result scrim');
     assert(before.equals(after),'Neutral touch left a persistent visual state on receipt');
     if(expectation==='fixed')assert(edge.delta<=3,'Abrupt old safe-fit edge remains: '+JSON.stringify(edge));
     if(expectation==='baseline')assert(edge.delta>=6,'Baseline edge not reproduced: '+JSON.stringify(edge));
     assert((await p.evaluate(()=>navigator.maxTouchPoints))>0);
   }
   assert.deepEqual(errors,[]);
   report.push({width,height,touch,oldRight,edge,release});
   fs.writeFileSync(path.join(out,'result.json'),JSON.stringify(report,null,2));
   await p.close();
  }
 }finally{await b.close()}
 console.log(JSON.stringify(report,null,2));
})().catch(e=>{console.error(e);process.exit(1)});
