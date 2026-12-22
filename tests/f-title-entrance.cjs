const {chromium}=require('playwright'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url'),{resolve}=require('node:path');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  for(const [width,height,reduced] of [[1920,1080,false],[390,844,false],[390,844,true]]){
   const page=await browser.newPage({offline:true,viewport:{width,height},reducedMotion:reduced?'reduce':'no-preference'});
   await page.addInitScript(()=>{
    let release;const ready=new Promise(r=>release=r),decode=HTMLImageElement.prototype.decode;
    window.releaseArtwork=release;
    HTMLImageElement.prototype.decode=function(){return ready.then(()=>decode.call(this));};
   });
   const q=s=>page.locator(s),car=q('#title-car canvas');
   await page.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
   await q('#open-create:enabled').waitFor();
   assert.equal(await car.count(),0,'no incomplete sprite while decoding');
   await page.evaluate(()=>window.releaseArtwork());
   await car.waitFor();
   const parked=await q('#title-car').boundingBox();
   if(!reduced){
    const result=await car.evaluate(el=>{
      const a=el.getAnimations()[0];a.pause();
      a.currentTime=0;
      const origin=el.getBoundingClientRect().right;
      a.currentTime=730;
      const mid=el.getBoundingClientRect().left;
      return {origin,mid,width:document.documentElement.scrollWidth};
    });
    assert(result.origin<0,'starts fully offscreen on the left');
    assert(result.mid<parked.x,'approaches its existing resting position');
    assert(result.width<=width,'entrance does not add horizontal scrolling');
    await car.evaluate(e=>e.getAnimations()[0].finish());
    await page.waitForFunction(()=>document.querySelector('#title-car canvas')?.getAnimations().length===0);
   }else assert.equal(await car.evaluate(e=>e.getAnimations().length),0);
   assert.equal((await car.boundingBox()).x,parked.x);
   // The hero Civic uses the same eight physical masks, not a loaded palette.
   assert(await car.evaluate(el=>{
     const showcase=[4,3,0,3,2,4,3,3];
     window.dragCivicPaint([Array(8).fill(0),showcase]);
     return el.toDataURL()===window.dragCivicRouteCar(1).toDataURL();
   }));
   await q('#open-create').click();await q('#create-title').waitFor();
   assert.equal(await car.evaluate(e=>e.getAnimations().length),0,'no entrance on New Save');
   await q('[data-screen=create] .back-button').click();await q('#open-slots').click();
   await q('#slots-title').waitFor();
   assert.equal(await car.evaluate(e=>e.getAnimations().length),0,'no entrance on Load Save');
   await page.close();
  }
  console.log('Decoded title car enters once, parks precisely, and respects reduced motion.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
