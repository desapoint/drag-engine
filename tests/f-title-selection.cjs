const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 for(const [width,height,reduced] of [[1920,1080,false],[390,844,true]]){
  const p=await b.newPage({viewport:{width,height},deviceScaleFactor:1,offline:true,reducedMotion:reduced?'reduce':'no-preference'}),q=s=>p.locator(s),errors=[];
  p.on('pageerror',e=>errors.push(e.message));await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  await q('#open-create:enabled').waitFor();await q('#title-car canvas').waitFor();
  await p.waitForFunction(()=>document.querySelector('#title-car canvas').getAnimations().length===0);
  assert.equal(await q('#load').textContent(),'');assert.equal(await q('.title-index').isVisible(),false);
  const selected=()=>q('.title-actions [data-selected=true]').getAttribute('id');
  const position=()=>q('.title-actions').evaluate(el=>{
   const css=getComputedStyle(el,'::before'),m=new DOMMatrix(css.transform),target=el.querySelector('[data-selected=true]');
   return {x:m.m41,y:m.m42,target:target.offsetTop,height:Number.parseFloat(css.height),duration:css.transitionDuration,
      bounds:[...el.querySelectorAll('button:not([hidden])')].map(b=>b.getBoundingClientRect().toJSON())};
  });
  const initial=await position();assert.equal(await selected(),'open-create');
  await q('#open-slots').hover();await p.waitForTimeout(150);assert.equal(await selected(),'open-slots');
  const hovered=await position();assert(Math.abs(hovered.y-hovered.target)<1);assert.deepEqual(hovered.bounds,initial.bounds,'hover does not move hitbox');
  const box=await q('#open-slots').boundingBox();await p.mouse.move(box.x+1,box.y+box.height/2);
  await p.waitForTimeout(150);assert.equal(await selected(),'open-slots','edge hover stays selected');
  await p.mouse.move(10,10);await p.waitForTimeout(150);assert.equal(await selected(),'open-create');
  await q('#open-slots').focus();await p.waitForTimeout(150);assert.equal(await selected(),'open-slots','keyboard focus drives highlight');
  await q('#open-create').focus();await p.waitForTimeout(150);
  if(reduced)assert.equal((await position()).duration,'0s');
  else assert.match((await position()).duration,/0\.11s/);
  assert.deepEqual((await position()).bounds,initial.bounds);
  if(width===1920&&process.env.TITLE_PNG){await p.evaluate(()=>document.activeElement.blur());await p.mouse.move(10,10);await p.screenshot({path:process.env.TITLE_PNG});}
  assert.deepEqual(errors,[]);await p.close();
 }
 console.log('Title labels removed, fixed button hitboxes, 110ms sliding indicator, keyboard and reduced motion verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
