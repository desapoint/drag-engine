const {chromium}=require('playwright'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url'),{resolve}=require('node:path');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const page=await browser.newPage({viewport:{width:1920,height:1080},offline:true});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{
   const Original=window.AudioWorkletNode, messages=[];
   window.dynoTestMessages=messages;
   window.AudioWorkletNode=class extends Original{
    constructor(...args){super(...args);const post=this.port.postMessage.bind(this.port);this.port.postMessage=(msg,...opts)=>{if(msg?.frame||msg?.silence)messages.push(msg);return post(msg,...opts);};}
   };
  });
  await page.goto(process.env.DRAG_TEST_URL||pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  const q=s=>page.locator(s),nav=name=>q('#primary-nav [data-view='+name+']').click();
  const tab=name=>q('[data-garage-tab='+name+']').click();
  const saved=()=>page.evaluate(()=>window.dragSaves.list()[0]);
  await q('#open-create:enabled').click();
  await q('#save-name').fill('Garage validation');await q('#create-start').click();
  await q('[data-screen=garage]').waitFor();
  assert.equal(await q('#primary-nav').evaluate(el=>el.closest('header')?.id),'session-masthead');
  assert.equal(await q('[data-garage-tab]').count(),7);
  await q('#job').click();assert(await q('#job').isDisabled());
  await q('#wait').click();assert(await q('#job').isDisabled(),'passing a day does not refresh the contract');
  await tab('vehicles');assert(await q('#cars [aria-pressed=true]').isVisible());
  await tab('paint');
  await page.waitForFunction(()=>document.querySelector('#garage-paint-art').naturalWidth>0);
  const original=await q('#garage-paint-art').getAttribute('src');
  assert.equal(await q('[data-paint-row]').count(),8);
  assert.equal(await q('.garage-swatch').count(),40);
  const beforePaint=await saved();
  const bumper=q('[data-paint-panel="0"][data-paint-color="3"]');
  const spoiler=q('[data-paint-panel="7"][data-paint-color="4"]');
  await bumper.hover();
  await page.waitForFunction(src=>document.querySelector('#garage-paint-art').src!==src,original);
  assert.match(await q('#garage-paint-caption').textContent(),/Pare-chocs arrière/);
  assert.deepEqual(await saved(),beforePaint,'hover is a non-persistent preview');
  await spoiler.focus();
  await page.mouse.move(1,1);
  assert.match(await q('#garage-paint-caption').textContent(),/Aileron/);
  assert.deepEqual(await saved(),beforePaint,'focus is a non-persistent preview');
  await bumper.click();await spoiler.click();
  assert.notEqual(await q('#garage-paint-art').getAttribute('src'),original);
  const painted=await saved();
  assert.deepEqual(painted.panelPaint,{version:1,colors:[[3,0,0,0,0,0,0,4],[2,2,0,0,1,1,1,2]]});
  assert.deepEqual(painted.events,beforePaint.events,'paint does not change race input history');
  assert.deepEqual(painted.paint,[[3,0,0],[2,0,1]],'legacy triplet remains valid');
  await tab('maintenance');assert.equal(await q('#parts tbody tr').count(),6);assert.match(await q('#parts tbody tr').last().innerText(),/Freins/i);
  await tab('dyno');
  await page.waitForFunction(()=>window.dynoTestMessages.some(e=>e.frame?.[3]===1&&e.frame[0]>600&&e.frame[0]<1100));
  assert.equal(await q('#garage-dyno input[type=range]').count(),0);
  const parked=await q('#dyno-car-art').evaluate(c=>c.toDataURL());
  const preDyno=await saved();
  await q('#dyno-pull').click();
  await page.waitForFunction(()=>window.dynoTestMessages.some(e=>e.frame?.[0]>4500&&e.frame[1]>.99&&e.frame[5]>0));
  assert.notEqual(await q('#dyno-car-art').evaluate(c=>c.toDataURL()),parked);
  const dims=await page.evaluate(()=>[innerWidth,innerHeight,document.documentElement.scrollWidth,document.documentElement.scrollHeight]);
  assert.deepEqual(dims,[1920,1080,1920,1080]);
  if(process.env.DRAG_DYNO_PNG)await page.screenshot({path:process.env.DRAG_DYNO_PNG});
  await q('#dyno-stop').click();
  assert.match(await q('#dyno-state').textContent(),/ralenti/i);
  await page.waitForFunction(()=>window.dynoTestMessages.slice(-20).some(e=>e.frame?.[0]>1100&&e.frame?.[5]>0));
  await q('#dyno-pull:enabled').waitFor({timeout:25000});
  assert.equal((await saved()).events.length,preDyno.events.length,'testing does not mutate the campaign');
  assert.match(await q('#dyno-hp-out').textContent(),/hp/i);
  await tab('overview');
  await page.waitForFunction(()=>window.dynoTestMessages.at(-1)?.silence===true);
  await page.reload();await q('#open-slots:enabled').click();await page.getByRole('button',{name:/Garage validation/}).click();
  await q('[data-screen=garage]').waitFor();await tab('paint');
  assert.equal(await q('[data-paint-panel="0"][data-paint-color="3"]').getAttribute('aria-pressed'),'true');
  assert.equal(await q('[data-paint-panel="7"][data-paint-color="4"]').getAttribute('aria-pressed'),'true');
  // Exercise the loaded game renderer with alternative axle metadata.
  // These are synthetic visual checks, not additional vehicles in the release.
  for(const [mask,expected,count] of [[[false,true],'01',2],[[true,false],'10',2],[[true,true],'11',4]]){
    await page.evaluate(m=>window.dragCivicAssets.manifest.drivenAxles=m,mask);
    await tab('dyno');
    assert.equal(await q('.dyno-bench').getAttribute('data-driven'),expected);
    assert.equal(await q('[data-drum-end]').count(),count);
    assert.equal(await q('[data-drum-shadow]').count(),count);
    for(const [w,h] of [[1920,1080],[1280,720],[390,844]]){
      await page.setViewportSize({width:w,height:h});
      assert(await q('.dyno-bench').evaluate(svg=>{
        if(svg.getAttribute('preserveAspectRatio')!=='xMidYMid meet')return false;
        const car=svg.querySelector('#dyno-car-frame').getBoundingClientRect(),scene=svg.getBoundingClientRect();
        return car.width>0&&car.left>=scene.left&&car.right<=scene.right&&car.top>=scene.top&&car.bottom<=scene.bottom&&document.documentElement.scrollWidth<=innerWidth;
      }));
    }
    await tab('overview');
  }
  // Open an actual old-format save in the same offline game. Merely opening
  // and previewing it must not write panelPaint or alter the legacy palette.
  await page.setViewportSize({width:1920,height:1080});
  await page.evaluate(()=>{
    const slot=window.dragSaves.create('Peinture ancienne',44,1,0);
    slot.paint=[[4,1,2],[0,3,4]];window.dragSaves.save(slot);
  });
  await page.reload();await q('#open-slots:enabled').click();
  await page.getByRole('button',{name:/Peinture ancienne/}).click();
  await q('[data-screen=garage]').waitFor();await tab('paint');
  for(const [panel,color] of [4,4,1,1,2,2,2,4].entries()){
    assert.equal(await q('[data-paint-panel="'+panel+'"][data-paint-color="'+color+'"]').getAttribute('aria-pressed'),'true');
  }
  assert.equal((await saved()).panelPaint,undefined);
  await q('[data-paint-panel="5"][data-paint-color="3"]').click();
  assert.deepEqual((await saved()).panelPaint.colors,[[4,4,1,1,2,3,2,4],[0,0,3,3,4,4,4,0]]);
  assert.deepEqual((await saved()).paint,[[4,1,2],[0,3,4]]);
  assert.deepEqual(errors,[]);
  console.log('Garage 1080p: seven tabs, save paint, capped contract, real engine frames and dyno coastdown verified.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
