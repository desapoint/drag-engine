const assert = require('node:assert/strict');
const {pathToFileURL}=require('node:url');
const path=require('node:path');
const {chromium}=require('playwright');
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,headless:true,args:['--autoplay-policy=no-user-gesture-required']});
  try {
    const ctx=await browser.newContext({offline:true,reducedMotion:'reduce',viewport:{width:390,height:900}});
    const page=await ctx.newPage(), errors=[], requests=[];
    page.on('pageerror',e=>errors.push(e.message));
    page.on('request',r=>{if(/^https?:/.test(r.url()))requests.push(r.url());});
    await page.addInitScript(()=>{
      const probe=window.audioProbe={contexts:0,mix:[],cues:[]};
      window.AudioContext=class extends AudioContext {
        constructor(...args){super(...args);probe.contexts++;probe.context=this;}
        createGain(){const gain=super.createGain();probe.gain??=gain;return gain;}
        createOscillator(){
          const osc=super.createOscillator(), start=osc.start.bind(osc);
          osc.start=(...args)=>{probe.cues.push(osc.frequency.value);start(...args);};
          return osc;
        }
      };
      window.AudioWorkletNode=class extends AudioWorkletNode {
        constructor(...args){super(...args);probe.mix.push(args[2].processorOptions.mix);
          const post=this.port.postMessage.bind(this.port);
          this.port.postMessage=(message)=>{if(message.mix)probe.mix.push(message.mix);post(message);};
        }
      };
      let next, t=1;
      window.requestAnimationFrame=fn=>{next=fn;return 1;};
      window.testAdvance=n=>{for(let i=0;next&&i<n;i++){const fn=next;next=null;fn(t+=1000/120);}};
    });
    await page.goto(pathToFileURL(path.resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
    await page.waitForFunction(()=>!document.getElementById('open-create').disabled&&document.getElementById('load').textContent==='');
    const btn = sel=>page.locator(sel);
    const activeView=()=>page.locator('body').getAttribute('data-ui');
    async function backIcon(selector){
      const b=btn(selector);
      assert(await b.isVisible());
      assert(await b.evaluate(e=>Boolean(e.getAttribute('aria-label'))&&!e.textContent.trim()&&
        e.querySelector('svg[aria-hidden=true] use')?.getAttribute('href')==='#ui-arrow-back'&&
        e.querySelector('use').getBBox().width>=18&&e.offsetWidth>=44&&e.offsetHeight>=44));
    }
    async function view(k){
      let current=await activeView();
      if(current===k)return;
      if(current==='race'){
        if(await btn('#stage-dialog').isVisible())await page.keyboard.press('Escape');
        else if(await btn('#race-result').isVisible()){
          if(await btn('#result-continue').isVisible())await btn('#result-continue').click();
          if(await btn('.reward-pick').first().isVisible())await btn('.reward-pick').first().click();
        } else await btn('#race-back').click();
        current=await activeView();if(current===k)return;
      }
      if(current==='map'){await btn('#map-back').click();if(k==='hub')return;}
      await btn(k==='setup'?'.setup-link':'.primary [data-view="'+k+'"]').click();
    }
    async function fullWindow(screen){
      assert(await page.evaluate(name=>{
        const el=document.querySelector('[data-screen="'+name+'"]');
        return el.getBoundingClientRect().x===0&&Math.abs(el.clientWidth-innerWidth)<2&&el.getBoundingClientRect().height>=innerHeight-1;
      },screen),screen+' should fill the window');
    }
    async function fit(width,height){
      await page.setViewportSize({width,height});
      for(const v of ['map','champ','garage','market','setup']){
        await view(v);
        assert.equal(await page.locator('[data-screen]:visible').count(),1);
        assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),v+' overflows at '+width);
      }
      assert(await btn('[data-screen=race]').isHidden());
      assert.equal(await btn('.primary [data-view="race"]').count(),0);
    }
    await page.waitForFunction(()=>document.body.classList.contains('civic-art-ready'));
    assert.equal(await page.locator('#player canvas').count(),1);
    assert.equal(await page.locator('#rival canvas').count(),1);
    for(const [width,height] of [[320,640],[390,844]]){
      await page.setViewportSize({width,height});
      assert(await btn('[data-screen=title]').isVisible());
      await fullWindow('title');
      assert(await btn('.primary').isHidden());
      assert(await page.evaluate(()=>document.querySelector('#open-slots').getBoundingClientRect().bottom<=innerHeight && document.documentElement.scrollWidth<=innerWidth));
    }
    await page.screenshot({path:'../drag-title-390.png'});
    await page.setViewportSize({width:1600,height:900});
    await fullWindow('title');
    await page.screenshot({path:'../Drag-Engine-Title-Fullscreen.png'});
    assert.equal(await page.evaluate(()=>window.audioProbe.contexts),0);
    await btn('#open-create').click();
    await backIcon('[data-screen=create] .back-button');
    await btn('[data-screen=create] .back-button').click();
    await btn('#open-slots').click();
    await backIcon('[data-screen=slots] .back-button');
    await btn('[data-screen=slots] .back-button').click();
    await page.setViewportSize({width:390,height:844});
    await btn('#open-create').click();
    await btn('#save-name').fill('Atelier test');
    // Exercise the historical graph, including its old saved race IDs.
    // Subsequent new slots and restarts below use the current generator.
    await page.evaluate(()=>{
      const create=window.dragSaves.create;
      window.dragSaves.create=(...args)=>{
        const save=create(...args);
        if(save.name==='Atelier test'){delete save.routeModel;window.dragSaves.save(save);}
        return save;
      };
    });
    if(!await btn('#create-seed').isVisible()) await btn('#create-save summary').click();await btn('#create-seed').fill('123');
    await btn('#create-start').click();
    assert(await btn('[data-screen=map]').isVisible());
    await fullWindow('map');
    assert(await btn('#primary-nav').isHidden());
    await backIcon('#map-back');
    assert.equal(await btn('#route-tree [data-kind=start]').count(),1);
    assert.equal(await btn('#route-tree [data-kind=rival]').count(),1);
    assert.equal(await btn('#route-tree [data-race-id]').count(),1);
    assert.equal(await btn('#route-tree').getAttribute('data-columns'),'7');
    assert.equal(await btn('#route-tree').getAttribute('data-route-model'),'1');
    assert.equal(await btn('#route-tree > .route-edges > path').count(),20);
    assert(await page.evaluate(()=>document.querySelector('[data-kind=start]').getBoundingClientRect().x <
      document.querySelector('[data-kind=rival]').getBoundingClientRect().x));
    assert.equal(await btn('#route-tree path[data-from="2"][data-to="101"]').count(),1);
    assert.equal(await btn('#route-tree path[data-from="3"][data-to="101"]').count(),0);
    await fit(320,640);await fit(390,844);
    await page.screenshot({path:'../drag-ui-390.png'});
    await view('setup');
    assert(await btn('#audio-enabled').isChecked());
    assert.equal(await btn('#cockpit-layout').inputValue(),'civic');
    await btn('#cockpit-layout').selectOption('compact');
    assert.equal(await btn('body').getAttribute('data-cockpit'),'compact');
    if(process.env.DRAG_TEST_AUDIO==='1'){
      await page.waitForFunction(()=>window.audioProbe.context.state==='running'&&window.audioProbe.mix.length>0,undefined,{polling:20});
      assert.deepEqual(await page.evaluate(()=>window.audioProbe.mix[0]),[.84,.83]);
    }
    async function volume(kind,value){
      await btn('#audio-'+kind).evaluate((e,p)=>{e.value=String(p);e.dispatchEvent(new Event('input',{bubbles:true}));},value);
    }
    await volume('master',65);await volume('engine',40);
    assert.match(await btn('#audio-master-value').innerText(),/65 %/);
    assert.match(await btn('#audio-engine-value').innerText(),/40 %/);
    if(process.env.DRAG_TEST_AUDIO==='1'){
      assert.deepEqual(await page.evaluate(()=>window.audioProbe.mix.at(-1)),[.84*.40,.83]);
      await page.waitForFunction(()=>Math.abs(window.audioProbe.gain.gain.value-.65)<.04,undefined,{polling:20});
    }
    await btn('#audio-enabled').uncheck();
    if(process.env.DRAG_TEST_AUDIO==='1')await page.waitForFunction(()=>window.audioProbe.gain.gain.value<.03,undefined,{polling:20});
    await btn('#audio-enabled').check();
    await view('garage');
    await btn('[data-garage-tab=paint]').click();
    const oldPaint=await btn('#civic-preview canvas').evaluate(c=>c.toDataURL());
    await btn('[data-paint-panel="5"][data-paint-color="1"]').click();
    assert.notEqual(await btn('#civic-preview canvas').evaluate(c=>c.toDataURL()),oldPaint);
    await btn('[data-garage-tab=overview]').click();
    await page.screenshot({path:'../drag-garage-390.png'});
    const raceActive=()=>btn('[data-screen=race]').getAttribute('data-active');
    const readRpm=async()=>Number((await btn('#rpm').innerText()).replace(/\D/g,''));
    async function pass(){
      await btn('#shift').click();
      await page.keyboard.down('w');
      await page.evaluate(()=>{
        const $=id=>document.getElementById(id);
        const race=document.querySelector('[data-screen=race]');
        const pressE=()=>window.dispatchEvent(new KeyboardEvent('keydown',{key:'e',code:'KeyE'}));
        let launched=false;
        for(let i=0;i<5000&&race.dataset.active==='true';i++){
          if(!launched&&$('lights').dataset.phase==='go'){pressE(); launched=true;}
          if(launched&&Number($('rpm').textContent.replace(/\D/g,''))>=5500&&Number($('gear').textContent)<5)pressE();
          window.testAdvance(1);
        }
      });
      await page.keyboard.up('w');
      assert.equal(await raceActive(),'false');
    }
    await view('map');await btn('[data-race-id="1"]').click();
    assert(await btn('[data-screen=race]').isVisible());
    await fullWindow('race');
    assert(await btn('.driver-dash #rpm').isVisible());
    assert(await btn('.dial-depth').first().isHidden());
    assert.equal(await btn('#race-back').getAttribute('aria-label'),'Retour');
    await backIcon('#race-back');
    assert(await btn('#stage-dialog').isVisible());
    assert.equal(await btn('#gas,#throttle').count(),0);
    assert(await btn('.primary').isHidden());
    await view('setup');
    assert(await btn('#return-race').isVisible());
    await btn('#cockpit-layout').selectOption('civic');
    await btn('#return-race').click();
    assert(await btn('[data-screen=race]').isVisible());
    assert(await btn('.civic-rim').isVisible());
    assert.equal(await btn('.civic-vent:visible').count(),2);
    assert.equal(await btn('.dial-depth .dial-bezel:visible').count(),2);
    assert(await btn('.dash-wheel').isHidden());
    assert(await btn('#aux-gauge').isHidden());
    assert(await btn('#rpm').evaluate(e=>getComputedStyle(e).clipPath==='inset(50%)'));
    assert(await page.evaluate(()=>Math.abs(document.querySelector('.civic-rim').getBoundingClientRect().bottom-innerHeight)<2));
    const framing=await page.evaluate(()=>{
      window.testAdvance(2);
      const rect=id=>document.getElementById(id).getBoundingClientRect();
      const player=rect('player'), rival=rect('rival'), tree=rect('start-tree'), road=rect('lanes');
      const stack=id=>Number(getComputedStyle(document.getElementById(id).parentElement).zIndex);
      const lit=sel=>getComputedStyle(document.querySelector(sel)).boxShadow;
      const treeElement=document.getElementById('start-tree');
      const redOff=lit('.tree-bank-player .red');
      treeElement.dataset.signal='red';
      const redNearOnly=lit('.tree-bank-player .red')!==redOff && lit('.tree-bank-rival .red')===redOff;
      treeElement.dataset.signal='idle';
      return {center:player.x+player.width/2, close:player.width>=85 && player.width>rival.width,
        overlap:player.top<rival.bottom && rival.top<player.top && player.bottom>rival.bottom &&
          player.left<rival.right && rival.left<player.right && stack('player')>stack('rival'),
        treeBetween:tree.bottom>rival.bottom && tree.bottom<player.bottom &&
          tree.top>=road.top && tree.right<road.right,
        banks:document.querySelectorAll('.tree-bank').length===2 &&
          [...document.querySelectorAll('.tree-bank')].every(bank=>bank.querySelectorAll('.tree-lamp').length===5),
        redNearOnly,
        noise:getComputedStyle(document.getElementById('lanes'),'::before').backgroundImage.includes('Turbulence')};
    });
    assert(framing.close&&framing.overlap&&framing.treeBetween&&framing.banks&&framing.redNearOnly&&framing.noise,JSON.stringify(framing));
    assert(await page.evaluate(()=>document.querySelector('.race-progress').getBoundingClientRect().width >= document.getElementById('lanes').getBoundingClientRect().width));
    assert(await btn('#stage-dialog').isVisible());
    await page.setViewportSize({width:1280,height:800});
    assert(await page.evaluate(()=>{
      window.testAdvance(2);
      const bounds=id=>document.getElementById(id).getBoundingClientRect();
      const car=bounds('player'), opponent=bounds('rival'), tree=bounds('start-tree');
      const wheel=document.querySelector('.civic-rim').getBoundingClientRect();
      return car.width/innerWidth>=.36 && car.width/innerWidth<=.43 &&
        car.bottom-opponent.bottom<car.width*.21 && car.bottom-tree.bottom>car.width*.10 &&
        tree.left+tree.width/2>car.right && tree.right<innerWidth &&
        wheel.width>=800 && Math.abs(wheel.bottom-innerHeight)<2;
    }),'tight framing keeps the foreground car, tree, and wheel visible');
    await page.screenshot({path:'../Drag-Engine-Start-Prompt.png'});
    await page.setViewportSize({width:390,height:844});
    const cueCount=await page.evaluate(()=>window.audioProbe.cues.length);
    await btn('#shift').click();
    await page.evaluate(()=>window.testAdvance(3));
    assert(!(await btn('#stage-dialog').isVisible()));
    assert.equal(await btn('#start-tree').getAttribute('data-staged'),'true');
    await page.keyboard.press('4');await page.evaluate(()=>window.testAdvance(130));
    const partialRpm=await readRpm();
    assert(partialRpm>2000&&partialRpm<6500);
    await page.keyboard.down('w');
    await page.keyboard.down('ArrowUp');
    await page.keyboard.up('w');
    await page.evaluate(()=>window.testAdvance(155));
    assert.equal(await readRpm(),6900);
    assert.equal(await btn('#gear').innerText(),'N');
    assert.equal(await btn('#distance-label').innerText(),'—');
    await page.keyboard.up('ArrowUp');
    await page.keyboard.press('0');
    await page.evaluate(()=>window.testAdvance(3));
    assert((await readRpm())<6900);
    assert.notEqual(await btn('#needle-rpm').getAttribute('transform'),'rotate(-128 80 77)');
    assert.equal(await btn('#shift-lights').getAttribute('data-layout'),'none');
    await page.setViewportSize({width:1280,height:800});
    await page.waitForFunction(()=>{
      window.testAdvance(1);
      return document.getElementById('player').getBoundingClientRect().width>190;
    },undefined,{polling:20});
    await btn('#lanes').screenshot({path:'../drag-side-by-side-1280.png'});
    await fullWindow('race');
    assert(await page.evaluate(()=>document.documentElement.scrollHeight<=innerHeight+1));
    await page.screenshot({path:'../Drag-Engine-Race-Fullscreen.png'});
    await page.setViewportSize({width:390,height:844});
    await page.waitForFunction(()=>{
      window.testAdvance(1);
      const w=document.getElementById('player').getBoundingClientRect().width;return w>160&&w<185;
    },undefined,{polling:20});
    await btn('#lanes').screenshot({path:'../drag-side-by-side-390.png'});
    await page.keyboard.down('w');
    const observed=await page.evaluate(()=>{
      const $=id=>document.getElementById(id), signals=new Set(), race=document.querySelector('[data-screen=race]');
      let launched=false;
      const pressE=()=>window.dispatchEvent(new KeyboardEvent('keydown',{key:'e',code:'KeyE'}));
      for(let i=0;i<5000&&race.dataset.active==='true';i++){
        const amber=$('start-tree').dataset.amber;
        if(amber!=='0')signals.add(amber);
        if(!launched&&$('start-tree').dataset.signal==='green'){pressE();launched=true;}
        if(launched&&Number($('rpm').textContent.replace(/\D/g,''))>=5500&&Number($('gear').textContent)<5)pressE();
        window.testAdvance(1);
      }
      return [...signals];
    });
    await page.keyboard.up('w');
    assert(observed.includes('3'));
    if(process.env.DRAG_TEST_AUDIO==='1')
      assert.deepEqual(await page.evaluate(n=>window.audioProbe.cues.slice(n),cueCount),[560,560,560,980]);
    assert.equal(await raceActive(),'false');
    assert.match(await btn('#distance-label').textContent(),/^[+−]?\d+,\d s$/);
    assert.equal(await btn('#player').evaluate(e=>e.getBoundingClientRect().x+e.getBoundingClientRect().width/2),framing.center);
    assert.match(await btn('#budget').innerText(), /42 crédits/);
    await view('map');
    assert.equal(await btn('#route-tree [data-race-id]').count(),2);
    assert.equal(await btn('#route-tree [data-node-id="1"]').getAttribute('data-state'),'done');
    await page.setViewportSize({width:1280,height:800});
    assert(await page.evaluate(()=>{
      const scroller=document.querySelector('.route-scroll');
      return scroller.scrollWidth===scroller.clientWidth &&
        document.querySelector('[data-kind=rival]').getBoundingClientRect().right<=innerWidth;
    }));
    await btn('#route-tree').screenshot({path:'../drag-route-map-landscape.png'});
    await fullWindow('map');
    const node=btn('#route-tree [data-race-id="2"]');
    await node.hover();
    assert.equal(await node.evaluate(e=>getComputedStyle(e).backgroundColor),'rgba(0, 0, 0, 0)');
    await page.screenshot({path:'../Drag-Engine-Map-Fullscreen.png'});
    await page.setViewportSize({width:390,height:844});
    await btn('[data-race-id="3"]').click();await pass();
    await btn('#race-result').waitFor();
    assert(await btn('#result-paper').isVisible());
    assert(await btn('#reward-area').isHidden());
    assert.match(await btn('#slip-rows tr').nth(1).innerText(),/60 pi\s+[0-9]/);
    await btn('#result-continue').click();
    assert.equal(await btn('#race-result .reward-pick').count(),3);
    assert.equal(await activeView(),'race');
    assert(await btn('#result-paper').isHidden());
    await page.keyboard.press('Escape');
    assert(await btn('#race-result').isVisible());
    const draft=await btn('.reward-pick').evaluateAll(ns=>ns.map(n=>n.dataset.rewardId));
    await page.reload();await btn('#open-slots').click();
    await page.getByRole('button',{name:/Atelier test/}).click();
    assert(await btn('#result-paper').isVisible());
    await btn('#result-continue').click();
    assert.deepEqual(await btn('.reward-pick').evaluateAll(ns=>ns.map(n=>n.dataset.rewardId)),draft);
    for(const width of [390,1280,1440]){
      await page.setViewportSize({width,height:900});
      assert(await btn('.reward-pick').first().evaluate(e=>Math.abs(e.offsetWidth/e.offsetHeight-2/3)<.015),
        'reward card must keep a 2:3 aspect ratio');
    }
    await btn('.reward-pick').nth(1).hover();
    assert.equal(await btn('.reward-pick[aria-pressed=true]').getAttribute('data-reward-id'),draft[1]);
    assert((await btn('#preview-stats .better,#preview-stats .worse,#preview-stats .changed-value').count())>0);
    assert.equal(await btn('#preview-stats tbody th[colspan]').count(),6);
    assert.match(await btn('#redline-value').textContent(),/6\s*900/);
    await page.screenshot({path:'../Drag-Engine-Actual-Draft.png'});
    await btn('#draft-block').click();
    await btn('.reward-pick').first().click();
    await page.waitForFunction(()=>document.querySelectorAll('.reward-pick').length===2&&!document.getElementById('draft-reroll').disabled&&document.getElementById('draft-block').getAttribute('aria-pressed')==='false',null,{polling:20});
    await btn('#draft-reroll').click();
    assert.equal(await btn('.reward-pick').count(),3);
    assert.equal(await btn('.reward-pick[data-reward-id="'+draft[0]+'"]').count(),0);
    await page.setViewportSize({width:390,height:844});
    await btn('.reward-pick').first().click();
    assert(await btn('#race-result').isHidden());
    assert.equal(await btn('#route-tree [data-node-id="2"]').getAttribute('data-state'),'skipped');
    assert.deepEqual(await btn('#route-tree [data-race-id]').evaluateAll(ns=>ns.map(n=>Number(n.dataset.raceId))),[4,102]);
    await view('garage');
    await btn('[data-garage-tab=maintenance]').click();
    const clutch=page.getByRole('row',{name:/Embrayage/});
    await clutch.getByRole('button',{name:/Commander/}).click();
    assert.match(await clutch.innerText(),/arrive/);
    await btn('[data-garage-tab=overview]').click();await btn('#wait').click();await btn('#wait').click();await btn('[data-garage-tab=maintenance]').click();
    await clutch.getByRole('button',{name:'Installer'}).click();
    assert.match(await clutch.innerText(),/100 %/);
    await view('setup');await btn('#reset').click();await view('champ');await btn('#enter').click();assert(await btn('#job').isDisabled());
    for(let i=0;i<3;i++){await view('champ');await btn('#heat').click();await pass();}
    assert.match(await btn('#result').innerText(),/Championnat F validé/);
    const budgetAfterF=await btn('#budget').innerText();
    await view('champ');await btn('#advance').click();
    assert.match(await btn('#progress').innerText(),/Arbre E #1 · 0 \/ 5/);
    assert.equal(await btn('#budget').innerText(),budgetAfterF);
    assert.equal(await btn('[data-race-id="1"]').count(),0);
    const opening=await btn('[data-race-id]').first().getAttribute('data-race-id');
    assert(Number(opening)>20);
    await btn('[data-race-id]').first().click();await pass();
    await view('map'); assert.match(await btn('#progress').innerText(),/Arbre E #1 · 1 \/ 5/);
    await view('setup');await btn('#seed').fill('121');
    await btn('#reset').click();
    const modified=page.getByRole('button',{name:/Acheter Civic EK bricolée/});
    await view('market');await page.getByRole('button',{name:/Civic EK bricolée.*Véhicule complet/}).click();assert(await modified.isDisabled());
    await view('map');await btn('[data-race-id="1"]').click();await pass();
    await view('garage');const originalRating=await btn('#rating').innerText();
    assert.match(originalRating,/Rang F/);
    const oldSave=await page.evaluate(()=>{const old=window.dragSaves.list()[0];old.events.push(...Array.from({length:6},()=>['a',5,0]));window.dragSaves.save(old);return old.name;});
    await btn('#open-menu').click();await btn('#open-slots').click();await page.getByRole('button',{name:new RegExp('^'+oldSave)}).first().click();
    await view('market');await page.getByRole('button',{name:/Civic EK bricolée.*Véhicule complet/}).click();await modified.click();await btn('#parts-accept').click();await view('garage');
    await btn('[data-garage-tab=vehicles]').click();await page.getByRole('button',{name:/Civic EK · Bricolée.*Choisir/}).click();
    assert.match(await btn('#rating').innerText(),/Civic EK bricolée/);
    await btn('[data-garage-tab=diagnostic]').click();await btn('[data-test="2"]').click();
    await btn('[data-garage-tab=maintenance]').click();assert.match(await clutch.innerText(),/100 %/);
    await btn('[data-garage-tab=vehicles]').click();await page.getByRole('button',{name:/Civic EK · D’origine.*Choisir/}).click();
    assert.equal(await btn('#rating').innerText(),originalRating);
    await btn('[data-garage-tab=maintenance]').click();assert.match(await clutch.innerText(),/Non mesuré/);
    await btn('[data-garage-tab=diagnostic]').click();await btn('[data-test="2"]').click();
    await btn('[data-garage-tab=maintenance]').click();assert.match(await clutch.innerText(),/88 %/);
    await view('market');await btn('#refresh').click();await view('garage');
    await btn('[data-garage-tab=vehicles]').click();await page.getByRole('button',{name:/Civic EK · Bricolée.*Choisir/}).click();
    await view('champ');await btn('#enter-e').click();
    for(let i=0;i<3;i++){await view('champ');await btn('#heat').click();await pass();}
    assert.match(await btn('#result').innerText(),/Championnat E validé/);
    await view('champ');assert.match(await btn('#rank-log').innerText(),/Championnats validés : E$/);
    const finished=await btn('#rank-log').textContent(), firstBudget=await btn('#budget').textContent();
    if(await activeView()==='map')await btn('#map-back').click();
    await btn('#open-menu').click();
    await btn('#open-create').click();
    await btn('#save-name').fill('Expert assisté');
    await page.locator('[name=difficulty][value="2"]').check();
    await btn('#assist-launch').check();await btn('#assist-shift').check();
    if(!await btn('#create-seed').isVisible()) await btn('#create-save summary').click();await btn('#create-seed').fill('123');await btn('#create-start').click();
    assert.equal(await btn('#route-tree').getAttribute('data-route-model'),'2');
    await view('setup');assert.match(await btn('#locked-settings').textContent(),/Difficile · Aides : départ automatique et vitesses automatiques \(verrouillées\)/);
    assert.equal(await page.locator('[data-screen=setup] [name=difficulty]').count(),0);
    await view('map');await btn('[data-race-id="1"]').click();
    await btn('#shift').click();await page.evaluate(()=>window.testAdvance(30));
    const stoppedAt=await btn('#rpm').textContent();
    await btn('#race-back').click();assert(await btn('#map-resume-race').isVisible());
    await page.evaluate(()=>window.testAdvance(500));
    await btn('#map-resume-race').click();assert.equal(await btn('#rpm').textContent(),stoppedAt);
    await page.keyboard.press('Escape');assert(await btn('[data-screen=map]').isVisible());
    await btn('#map-back').click();await btn('#open-menu').click();
    await page.evaluate(()=>window.testAdvance(500));
    await btn('#resume-session').click();
    await view('map');await btn('#map-resume-race').click();
    assert.equal(await btn('#rpm').textContent(),stoppedAt);
    await page.reload();await page.waitForFunction(()=>!document.getElementById('open-slots').disabled);
    assert(await btn('[data-screen=title]').isVisible());
    await btn('#open-slots').click();
    assert.equal(await btn('.slot-entry').count(),2);
    await page.getByRole('button',{name:/Atelier test/}).click();
    assert.equal(await btn('#rank-log').textContent(),finished);
    assert.equal(await btn('#budget').textContent(),firstBudget);
    await view('setup');
    assert.equal(await btn('#audio-master').inputValue(),'65');
    assert.equal(await btn('#audio-engine').inputValue(),'40');
    assert(await btn('#audio-enabled').isChecked());
    if(await activeView()==='map')await btn('#map-back').click();
    await btn('#open-menu').click();await btn('#open-slots').click();
    await page.getByRole('button',{name:/Expert assisté/}).click();
    assert(await btn('[data-screen=race]').isVisible());
    assert.equal(await btn('#shift').textContent(),'Engager / Lancer');
    assert.match(await btn('#budget').textContent(),/24 crédits/);
    await btn('#shift').click();await page.evaluate(()=>window.testAdvance(10));
    assert.equal(await btn('[data-screen=race]').getAttribute('data-shift-locked'),'true');
    assert(!(await btn('#stage-dialog').isVisible()));
    if(await activeView()==='race')await btn('#race-back').click();
    if(await activeView()==='map')await btn('#map-back').click();
    await btn('#open-menu').click();await btn('#open-create').click();
    await btn('#save-name').fill('Test du faux départ');await btn('#create-start').click();
    await btn('[data-race-id="1"]').click();
    await page.keyboard.press('e');await page.evaluate(()=>window.testAdvance(4));
    await page.keyboard.down('w');await page.keyboard.press('e');await page.evaluate(()=>window.testAdvance(120));await page.keyboard.up('w');
    assert(await btn('#loss-dialog').isVisible());
    assert(await btn('[data-screen=race]').isVisible());
    assert(await btn('#loss-dialog').evaluate(el=>el.matches(':modal')));
    assert(await btn('#lanes').isVisible());
    assert.match(await btn('#loss-reason').innerText(),/Faux départ/);
    await page.keyboard.press('Escape');
    assert(await btn('#loss-dialog').isVisible(),'Escape cannot leave a finished run in gameplay');
    await page.screenshot({path:'../drag-run-ended.png'});
    await page.setViewportSize({width:1920,height:1080});
    await page.evaluate(()=>window.testAdvance(2));
    await page.screenshot({path:'../Drag-Engine-Loss-1080.png'});
    assert(await btn('.primary').isHidden());
    await page.reload();await btn('#open-slots').click();
    await page.getByRole('button',{name:/Test du faux départ/}).click();
    assert(await btn('#loss-dialog').isVisible());
    assert(await btn('[data-screen=race]').isVisible());
    assert(await btn('#loss-dialog').evaluate(el=>el.matches(':modal')));
    assert(await btn('#lanes').isVisible());
    await btn('#retry-run').click();
    assert(!(await btn('#loss-dialog').isVisible()));
    assert(await btn('[data-screen=map]').isVisible());
    assert(await btn('[data-race-id="1"]').isEnabled());
    assert(await btn('[data-screen=race]').isHidden());
    await view('garage');
    await btn('[data-garage-tab=maintenance]').click();
    assert(!(await btn('#two-step-enabled').isChecked()));
    await btn('#two-step-enabled').check();
    await btn('#two-step-rpm').evaluate(e=>{e.value='4200';e.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.equal(await btn('#two-step-rpm').inputValue(),'4200');
    await view('map');await btn('[data-race-id="1"]').click();
    await page.evaluate(()=>{
      let rt=0,keys=[];
      window.setPad=(pedal,pressed)=>{rt=pedal;keys=pressed;};
      Object.defineProperty(navigator,'getGamepads',{configurable:true,value:()=>[{
        connected:true,mapping:'standard',buttons:Array.from({length:17},(_,i)=>({
          pressed:keys.includes(i),value:i===7?rt:keys.includes(i)?1:0
        }))
      }]});
      window.setPad(0,[0]);window.testAdvance(5);
      window.setPad(1,[]);window.testAdvance(255);
    });
    assert(!(await btn('#stage-dialog').isVisible()));
    assert((await readRpm())>=4080&&(await readRpm())<=4330);
    assert(await btn('#launch-limit-hud').isVisible());
    assert.equal(await btn('#start-tree').getAttribute('data-staged'),'true');
    await page.evaluate(()=>{
      for(let i=0;i<300&&document.getElementById('start-tree').dataset.signal!=='green';i++)window.testAdvance(1);
      window.setPad(1,[5]);window.testAdvance(2);
    });
    assert.equal(await btn('#gear').innerText(),'1');
    await page.evaluate(()=>window.setPad(0,[]));
    assert.deepEqual(requests,[]);assert.deepEqual(errors,[]);
    assert(await page.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth));
    console.log('Offline Chromium F: chase camera, full-width progression, start tree, race controls, draft, delivery, install, F→E transition, direct E, car swap, two save slots after reload, and title pause verified at 390px.');
  } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
