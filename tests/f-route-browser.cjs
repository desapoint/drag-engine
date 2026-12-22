const assert=require('node:assert/strict');
const {pathToFileURL}=require('node:url');
const {resolve}=require('node:path');
const {chromium}=require('playwright');
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined});
  try{
    const page=await browser.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'});
    const errors=[];page.on('pageerror',e=>errors.push(e.message));
    await page.addInitScript(()=>{
      let next,t=1;
      window.requestAnimationFrame=fn=>{next=fn;return 1;};
      window.testAdvance=n=>{for(let i=0;next&&i<n;i++){const fn=next;next=null;fn(t+=1000/120);}};
    });
    const url=pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href,q=s=>page.locator(s);
    const map=()=>page.evaluate(()=>{
      const nodes=[...document.querySelectorAll('#route-tree .route-node')];
      const edges=[...document.querySelectorAll('#route-tree path[data-from][data-to][vector-effect]')];
      return {widths:[1,2,3,4,5].map(c=>nodes.filter(n=>+n.dataset.column===c).length),
        links:edges.map(p=>[+p.dataset.from,+p.dataset.to]),
        playable:nodes.filter(n=>n.dataset.raceId).map(n=>+n.dataset.raceId),
        labels:nodes.map(n=>n.querySelector('strong').textContent)};
    });
    async function fresh(seed){
      await page.goto(url);await q('#open-create:enabled').click();await q('#save-name').fill('Route '+seed);
      await q('#create-seed').fill(String(seed));await q('#create-start').click();await q('#primary-nav [data-view=map]').click();
      assert.equal(await q('#route-tree').getAttribute('data-route-model'),'2');
      assert.equal(await q('#route-tree').getAttribute('data-columns'),'7');
      assert.equal(await q('#route-tree [data-kind=start]').count(),1);
      assert.equal(await q('#route-tree [data-kind=rival]').count(),1);
      return map();
    }
    async function paintActiveCar(){
      await q('[data-garage-tab=paint]').click();
      for(const [j,color] of [[0,4],[2,1],[6,2],[7,3]])await q('[data-paint-panel="'+j+'"][data-paint-color="'+color+'"]').click();
    }
    async function repaintStock(){
      await q('#map-back').click();await q('.primary [data-view=garage]').click();
      await paintActiveCar();await q('.primary [data-view=map]').click();
    }
    function markerPixels(){
      return q('.route-car canvas').evaluate(c=>c.toDataURL());
    }
    async function trackPixels(){
      await q('#stage-dialog').waitFor();
      await page.evaluate(()=>window.testAdvance(2));
      return q('#player canvas').evaluate(c=>c.toDataURL());
    }
    async function drive(id,alreadyOpen=false){
      if(!alreadyOpen)await q('[data-race-id="'+id+'"]').click();
      await q('#shift').click();await page.keyboard.down('w');
      await page.evaluate(()=>{
        const $=id=>document.getElementById(id),race=document.querySelector('[data-screen=race]');
        let launched=false;
        for(let i=0;i<5000&&race.dataset.active==='true';i++){
          if((!launched&&$('lights').dataset.phase==='go')||
             (launched&&Number($('rpm').textContent.replace(/\D/g,''))>=5500&&Number($('gear').textContent)<5)){
               launched=true;window.dispatchEvent(new KeyboardEvent('keydown',{key:'e',code:'KeyE'}));
          }
          window.testAdvance(1);
        }
      });
      await page.keyboard.up('w');
      if(await q('[data-screen=race]').getAttribute('data-finish')==='braking')await page.keyboard.press('Escape');
      await q('#race-result').waitFor();
      assert.match(await q('#result-title').innerText(),/Passe gagnée/i);
      await q('#result-continue').click();
      if(await q('#reward-area').isVisible())await q('.reward-pick').first().click();
      await q('#route-tree').waitFor();
    }
    const a=await fresh(6);await repaintStock();assert.deepEqual(a.widths,[1,4,3,2,1]);assert(a.labels.some(label=>/(Course|Défi) 2D/.test(label)));
    // Vertical space for four races at normal desktop height.
    const nodes=q('#route-tree [data-column="2"]');
    const bounds=await nodes.evaluateAll(ns=>ns.map(n=>n.getBoundingClientRect().toJSON()));
    assert(bounds.slice(1).every((b,i)=>bounds[i].bottom<b.top));
    await drive(1);
    const next=await map();assert.equal(next.playable.length,4);
    const forced=next.playable.find(id=>next.links.filter(([from])=>from===id).length===1);
    assert(forced);assert(next.playable.some(id=>next.links.filter(([from])=>from===id).length>1));
    assert(await page.evaluate(()=>{
      const edge=document.querySelector('#route-tree path[data-from="1"]');
      const from=document.querySelector('#route-tree [data-node-id="1"] .route-icon').getBoundingClientRect();
      const to=document.querySelector('#route-tree [data-node-id="'+edge.dataset.to+'"] .route-icon').getBoundingClientRect();
      const point=(distance,r)=>{const p=edge.getPointAtLength(distance).matrixTransform(edge.getScreenCTM());
        return Math.hypot(p.x-(r.x+r.width/2),p.y-(r.y+r.height/2));};
      return /^M [^A-Z]+ L [^A-Z]+$/.test(edge.getAttribute('d')) &&
        point(0,from)<1.5 && point(edge.getTotalLength(),to)<1.5;
    }),'straight edges precisely align with icon centers');
    await page.emulateMedia({reducedMotion:'no-preference'});
    await q('[data-race-id="'+forced+'"]').click();
    const alignment=()=>q('.route-car').evaluate(el=>{
      const animation=el.getAnimations()[0];
      animation.pause();
      const duration=animation.effect.getTiming().duration;
      const edge=document.querySelector('.route-edges path.route-driving');
      const point=f=>edge.getPointAtLength(edge.getTotalLength()*f).matrixTransform(edge.getScreenCTM());
      const start=point(0),end=point(1),dx=end.x-start.x,dy=end.y-start.y,length=Math.hypot(dx,dy);
      const canvas=el.querySelector('canvas'),style=getComputedStyle(canvas);
      const angle=parseFloat(style.rotate)*Math.PI/180;
      const tireAngle=parseFloat(style.getPropertyValue('--route-tire-angle'))*Math.PI/180;
      const error=Math.abs(Math.sin(angle+tireAngle-Math.atan2(dy,dx)));
      const layer=el.parentElement,map=layer.parentElement,scroll=map.closest('.route-scroll');
      const dimensions=()=>[document.scrollingElement,scroll,map].flatMap(n=>[n.scrollWidth,n.scrollHeight,n.scrollLeft,n.scrollTop]);
      layer.style.display='none';const baseline=dimensions();layer.style.display='';
      const from=document.querySelector('#route-tree [data-node-id="'+edge.dataset.from+'"]');
      const to=document.querySelector('#route-tree [data-node-id="'+edge.dataset.to+'"]');
      const underneath=[from,to].every(node=>Number(getComputedStyle(node).zIndex)>Number(getComputedStyle(layer).zIndex));
      const positions=[0,.22,.44,.66,.88,.96].map(f=>{
        animation.currentTime=duration*f;
        const {x,y}=el.getBoundingClientRect();
        return {distance:Math.abs(dx*(y-start.y)-dy*(x-start.x))/length,
          opacity:Number(getComputedStyle(el).opacity),widths:dimensions(),
          progress:((x-start.x)*dx+(y-start.y)*dy)/(length*length)};
      });
      return {positions,error,active:document.body.dataset.ui,duration,baseline,underneath};
    });
    function assertAlignment(animated){
      assert.equal(animated.active,'map');
      assert(animated.duration>=550 && animated.duration<=920);
      assert(animated.underneath,'both icons render in front of the car');
      assert.equal(animated.positions[0].opacity,0);
      assert.equal(animated.positions[2].opacity,1);
      assert.equal(animated.positions[4].opacity,0);
      for(const p of animated.positions) assert.deepEqual(p.widths,animated.baseline,'the car must not add overflow or move the scroll position');
      assert(animated.error<.001,'tire contact line points along the actual SVG edge');
      assert(animated.positions.every(p=>p.distance<1),'contact pivot stays on the edge throughout its sweep');
      assert(Math.abs(animated.positions[0].progress)<.003);
      assert(animated.positions.slice(1,5).every((p,i)=>p.progress>animated.positions[i].progress));
      assert(animated.positions.slice(4).every(p=>Math.abs(p.progress-1)<.003),'car settles exactly at the destination');
    }
    assertAlignment(await alignment());
    await page.setViewportSize({width:1280,height:800});await page.waitForTimeout(65);
    assertAlignment(await alignment());
    await page.setViewportSize({width:390,height:844});await page.waitForTimeout(65);
    assertAlignment(await alignment());
    await page.setViewportSize({width:1920,height:1080});await page.waitForTimeout(65);
    assertAlignment(await alignment());
    await q('.route-car').evaluate(el=>{const a=el.getAnimations()[0];a.currentTime=a.effect.getTiming().duration*.38;});
    const alternative=next.playable.find(id=>id!==forced);
    await q('[data-race-id="'+alternative+'"]').click();
    assert.equal(await q('.route-destination').getAttribute('data-race-id'),String(forced));
    assert(await q('[data-screen=race]').isHidden());
    const stockMarker=await markerPixels();
    await page.screenshot({path:resolve(__dirname,'../../Drag-Engine-Route-Car.png')});
    await q('.route-car').evaluate(el=>el.getAnimations()[0].finish());
    assert.equal(await trackPixels(),stockMarker,'marker and active repainted stock car are the same sprite');
    assert.equal(await q('.route-car').count(),0);
    assert(await q('#stage-dialog').evaluate(el=>el.classList.contains('route-arrival')));
    const raster=await q('#player canvas').evaluate(c=>({width:c.width,display:c.getBoundingClientRect().width,dpr:devicePixelRatio}));
    assert(raster.display>480 && raster.width>=raster.display*raster.dpr,'1080p race draws from a native-resolution sprite');
    await drive(forced,true);
    await page.emulateMedia({reducedMotion:'reduce'});
    const after=await map();assert.deepEqual(after.widths,a.widths);assert.deepEqual(after.links,a.links);
    assert.deepEqual(after.playable,next.links.filter(([from])=>from===forced).map(([,to])=>to));
    await page.screenshot({path:resolve(__dirname,'../../Drag-Engine-Seed-6-Forced-Path.png')});
    await page.reload();await q('#open-slots:enabled').click();await page.getByRole('button',{name:/^Route 6/}).click();await q('#primary-nav [data-view=map]').click();
    assert.deepEqual(await map(),after,'generated map and route choice survive reload');
    const b=await fresh(3);assert.deepEqual(b.widths,[1,4,1,3,4]);assert.notDeepEqual(a.links,b.links);
    await page.screenshot({path:resolve(__dirname,'../../Drag-Engine-Seed-3-Branching.png')});
    await page.emulateMedia({reducedMotion:'no-preference'});
    await q('[data-race-id="1"]').focus();await page.keyboard.press('Enter');
    await q('.route-car').evaluate(el=>el.getAnimations()[0].pause());
    await page.keyboard.press('Escape');
    assert.equal(await q('body').getAttribute('data-ui'),'garage');
    assert.equal(await q('.route-car').count(),0);
    await q('.primary [data-view=map]').click();
    assert(await q('[data-race-id="1"]').isVisible());
    assert(await q('[data-screen=race]').isHidden());
    await page.emulateMedia({reducedMotion:'reduce'});
    await fresh(95);
    await q('#map-back').click();await q('.primary [data-view=garage]').click();
    // Import an earned budget from an older save; legacy job events remain replayable.
    await page.evaluate(()=>{const old=window.dragSaves.list()[0];old.events.push(...Array.from({length:6},()=>['a',5,0]));window.dragSaves.save(old);});
    await q('#open-menu').click();await q('#open-slots').click();await page.getByRole('button',{name:/^Route 95/}).click();await q('[data-screen=garage]').waitFor();
    await q('.primary [data-view=market]').click();
    await page.getByRole('button',{name:/Civic EK bricolée.*Véhicule complet/}).click();
    await page.getByRole('button',{name:/Acheter Civic EK bricolée/}).click();await q('#parts-accept').click();
    await q('.primary [data-view=garage]').click();
    await q('[data-garage-tab=vehicles]').click();await page.getByRole('button',{name:/Civic EK · Bricolée.*Choisir/}).click();
    await paintActiveCar();
    await q('.primary [data-view=map]').click();
    await page.emulateMedia({reducedMotion:'no-preference'});
    await q('[data-race-id="1"]').click();
    await q('.route-car').evaluate(el=>el.getAnimations()[0].pause());
    const modifiedMarker=await markerPixels();
    assert.notEqual(modifiedMarker,stockMarker,'the modified wheel setup changes the sprite even with identical paint');
    await q('.route-car').evaluate(el=>el.getAnimations()[0].finish());
    assert.equal(await trackPixels(),modifiedMarker,'marker matches the selected modified car exactly');
    assert.deepEqual(errors,[]);
    console.log('Seeded map, animated route, and pixel-exact selected stock/modified car verified.');
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
