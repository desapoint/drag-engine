const assert = require('node:assert/strict');
const {pathToFileURL}=require('node:url');
const path=require('node:path');
const {chromium}=require('playwright');
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,headless:true,args:['--autoplay-policy=no-user-gesture-required']});
  try {
    const ctx=await browser.newContext({offline:true,viewport:{width:390,height:900}});
    const page=await ctx.newPage(), errors=[], requests=[];
    page.on('pageerror',e=>errors.push(e.message));
    page.on('request',r=>{if(/^https?:/.test(r.url()))requests.push(r.url());});
    await page.addInitScript(()=>{
      let next, t=1;
      window.requestAnimationFrame=fn=>{next=fn;return 1;};
      window.testAdvance=n=>{for(let i=0;next&&i<n;i++){const fn=next;next=null;fn(t+=1000/120);}};
    });
    await page.goto(pathToFileURL(path.resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
    await page.waitForFunction(()=>document.getElementById('load').textContent==='Prototype prêt.');
    const btn = sel=>page.locator(sel);
    const view=async k=>btn(k==='setup'?'.setup-link':'.primary [data-view="'+k+'"]').click();
    async function fit(width,height){
      await page.setViewportSize({width,height});
      for(const v of ['race','map','champ','garage','market','setup']){
        await view(v);
        assert.equal(await page.locator('[data-screen]:visible').count(),1);
        assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),v+' overflows at '+width);
      }
      await view('race');
      assert(await page.evaluate(()=>document.querySelector('.race-next').getBoundingClientRect().bottom<=innerHeight));
    }
    await page.waitForFunction(()=>document.body.classList.contains('civic-art-ready'));
    assert.equal(await page.locator('#player canvas').count(),1);
    assert.equal(await page.locator('#rival canvas').count(),1);
    for(const [width,height] of [[320,640],[390,844]]){
      await page.setViewportSize({width,height});
      assert(await btn('[data-screen=title]').isVisible());
      assert(await btn('.primary').isHidden());
      assert(await page.evaluate(()=>document.querySelector('#open-slots').getBoundingClientRect().bottom<=innerHeight && document.documentElement.scrollWidth<=innerWidth));
    }
    await page.screenshot({path:'../drag-title-390.png'});
    await btn('#open-create').click();
    await btn('#save-name').fill('Atelier test');
    if(!await btn('#create-seed').isVisible()) await btn('#create-save summary').click();await btn('#create-seed').fill('123');
    await btn('#create-start').click();
    assert(await btn('[data-screen=map]').isVisible());
    await fit(320,640);await fit(390,844);
    await page.screenshot({path:'../drag-ui-390.png'});
    await view('garage');
    await page.locator('.body-paint summary').click();
    const oldPaint=await btn('#civic-preview canvas').evaluate(c=>c.toDataURL());
    await btn('#car-color-1').selectOption('1');
    assert.notEqual(await btn('#civic-preview canvas').evaluate(c=>c.toDataURL()),oldPaint);
    await page.locator('.body-paint summary').click();
    await page.screenshot({path:'../drag-garage-390.png'});
    if(process.env.DRAG_TEST_AUDIO==='1'){
      await btn('#sound').click();await page.waitForFunction(()=>document.getElementById('sound').textContent==='Couper le son');
    }
    async function pass(){
      await btn('#shift').click();
      await page.evaluate(()=>{
        const $=id=>document.getElementById(id);
        $('throttle').value='100';
        let launched=false;
        for(let i=0;i<5000&&!$('shift').disabled;i++){
          if(!launched&&$('lights').dataset.phase==='go'){ $('shift').click(); launched=true; }
          if(launched&&$('shift').classList.contains('ideal')&&Number($('gear').textContent)<5) $('shift').click();
          window.testAdvance(1);
        }
      });
      assert(await btn('#shift').isDisabled());
    }
    await view('map');await btn('[data-race-id="1"]').click();
    const framing=await page.evaluate(()=>{
      window.testAdvance(2);
      const rect=id=>document.getElementById(id).getBoundingClientRect();
      const player=rect('player'), rival=rect('rival'), tree=rect('start-tree'), road=rect('lanes');
      return {center:player.x+player.width/2, close:player.width>=85,
        treeBetween:tree.top+tree.height/2>player.top+player.height/2 &&
          tree.top+tree.height/2<rival.top+rival.height/2 && tree.left<road.right,
        noise:getComputedStyle(document.getElementById('lanes'),'::before').backgroundImage.includes('Turbulence')};
    });
    assert(framing.close&&framing.treeBetween&&framing.noise);
    assert(await page.evaluate(()=>document.querySelector('.race-progress').getBoundingClientRect().width >= document.getElementById('lanes').getBoundingClientRect().width));
    await pass();
    assert.match(await btn('#distance-label').textContent(),/VOUS 402 m/);
    assert.equal(await btn('#player').evaluate(e=>e.getBoundingClientRect().x+e.getBoundingClientRect().width/2),framing.center);
    assert.match(await btn('#budget').innerText(), /42 crédits/);
    await view('map');await btn('[data-race-id="3"]').click();await pass();
    await view('map'); assert.equal(await page.getByRole('button',{name:/Prendre carte/}).count(),3);
    await page.getByRole('button',{name:/Bloquer carte/}).first().click();
    assert.equal(await page.getByRole('button',{name:/Prendre carte/}).count(),2);
    await page.getByRole('button',{name:/Relancer/}).click();
    assert.equal(await page.getByRole('button',{name:/Prendre carte/}).count(),3);
    await page.getByRole('button',{name:/Prendre carte/}).first().click();
    await view('garage');
    const clutch=page.getByRole('row',{name:/Embrayage/});
    await clutch.getByRole('button',{name:/Commander/}).click();
    assert.match(await clutch.innerText(),/arrive/);
    await btn('#wait').click();await btn('#wait').click();
    await clutch.getByRole('button',{name:'Installer'}).click();
    assert.match(await clutch.innerText(),/100 %/);
    await view('setup');await btn('#reset').click();await view('champ');await btn('#enter').click();assert(await btn('#job').isDisabled());
    for(let i=0;i<3;i++){await view('champ');await btn('#heat').click();await pass();}
    assert.match(await btn('#result').innerText(),/Championnat F validé/);
    const budgetAfterF=await btn('#budget').innerText();
    await view('champ');await btn('#advance').click();
    assert.match(await btn('#progress').innerText(),/Arbre E · 0 \/ 5/);
    assert.equal(await btn('#budget').innerText(),budgetAfterF);
    assert.equal(await btn('[data-race-id="1"]').count(),0);
    const opening=await btn('[data-race-id]').first().getAttribute('data-race-id');
    assert(Number(opening)>20);
    await btn('[data-race-id]').first().click();await pass();
    await view('map'); assert.match(await btn('#progress').innerText(),/Arbre E · 1 \/ 5/);
    await view('setup');await btn('#seed').fill('120');
    await btn('#reset').click();
    const modified=page.getByRole('button',{name:/Acheter Civic EK bricolée/});
    await view('market');assert(await modified.isDisabled());
    await view('map');await btn('[data-race-id="1"]').click();await pass();
    await view('garage');const originalRating=await btn('#rating').innerText();
    assert.match(originalRating,/Rang F/);
    for(let i=0;i<6;i++) await btn('#job').click();
    await view('market');await modified.click();await view('garage');
    await page.getByRole('button',{name:'Choisir la Civic bricolée'}).click();
    assert.match(await btn('#rating').innerText(),/Civic EK bricolée/);
    assert.match(await clutch.innerText(),/100 %/);
    await page.getByRole('button',{name:'Choisir la Civic d’origine'}).click();
    assert.equal(await btn('#rating').innerText(),originalRating);
    assert.match(await clutch.innerText(),/88 %/);
    await view('market');await btn('#refresh').click();await view('garage');
    await page.getByRole('button',{name:'Choisir la Civic bricolée'}).click();
    await view('champ');await btn('#enter-e').click();
    for(let i=0;i<3;i++){await view('champ');await btn('#heat').click();await pass();}
    assert.match(await btn('#result').innerText(),/Championnat E validé/);
    await view('champ');assert.match(await btn('#rank-log').innerText(),/Championnats validés : E$/);
    const finished=await btn('#rank-log').textContent(), firstBudget=await btn('#budget').textContent();
    await btn('#open-menu').click();
    await btn('#open-create').click();
    await btn('#save-name').fill('Expert assisté');
    await page.locator('[name=difficulty][value="2"]').check();
    await btn('#assist-launch').check();await btn('#assist-shift').check();
    if(!await btn('#create-seed').isVisible()) await btn('#create-save summary').click();await btn('#create-seed').fill('123');await btn('#create-start').click();
    await view('setup');assert.match(await btn('#locked-settings').textContent(),/Expert · Aides : départ et rapports \(verrouillées\)/);
    assert.equal(await page.locator('[data-screen=setup] [name=difficulty]').count(),0);
    await view('map');await btn('[data-race-id="1"]').click();
    await btn('#shift').click();await page.evaluate(()=>window.testAdvance(30));
    const stoppedAt=await btn('#rpm').textContent();
    await btn('#open-menu').click();await page.evaluate(()=>window.testAdvance(500));
    await btn('#resume-session').click();assert.equal(await btn('#rpm').textContent(),stoppedAt);
    await page.reload();await page.waitForFunction(()=>!document.getElementById('open-slots').disabled);
    assert(await btn('[data-screen=title]').isVisible());
    await btn('#open-slots').click();
    assert.equal(await btn('.slot-entry').count(),2);
    await page.getByRole('button',{name:/Atelier test/}).click();
    assert.equal(await btn('#rank-log').textContent(),finished);
    assert.equal(await btn('#budget').textContent(),firstBudget);
    await btn('#open-menu').click();await btn('#open-slots').click();
    await page.getByRole('button',{name:/Expert assisté/}).click();
    assert(await btn('[data-screen=race]').isVisible());
    assert.equal(await btn('#shift').textContent(),'Mettre en scène');
    assert.match(await btn('#budget').textContent(),/24 crédits/);
    await btn('#shift').click();await page.evaluate(()=>window.testAdvance(10));
    assert.match(await btn('#shift').textContent(),/Départ assisté/);
    assert(await btn('#shift').isDisabled());
    assert.deepEqual(requests,[]);assert.deepEqual(errors,[]);
    assert(await page.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth));
    console.log('Offline Chromium F: chase camera, full-width progression, start tree, race controls, draft, delivery, install, F→E transition, direct E, car swap, two save slots after reload, and title pause verified at 390px.');
  } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
