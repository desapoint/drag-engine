const assert=require('node:assert/strict');
const {pathToFileURL}=require('node:url');
const {resolve}=require('node:path');
const {chromium}=require('playwright');
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined});
  try{
    const page=await browser.newPage({viewport:{width:1440,height:900},offline:true});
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
      await q('#create-save summary').click();await q('#create-seed').fill(String(seed));await q('#create-start').click();
      assert.equal(await q('#route-tree').getAttribute('data-route-model'),'2');
      assert.equal(await q('#route-tree').getAttribute('data-columns'),'7');
      assert.equal(await q('#route-tree [data-kind=start]').count(),1);
      assert.equal(await q('#route-tree [data-kind=rival]').count(),1);
      return map();
    }
    async function drive(id){
      await q('[data-race-id="'+id+'"]').click();await q('#shift').click();await page.keyboard.down('w');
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
      await page.keyboard.up('w');await q('#race-result').waitFor();
      assert.match(await q('#result-title').innerText(),/Passe gagnée/i);
      await q('#result-continue').click();
      if(await q('#reward-area').isVisible())await q('.reward-pick').first().click();
      await q('#route-tree').waitFor();
    }
    const a=await fresh(6);assert.deepEqual(a.widths,[1,4,3,2,1]);assert(a.labels.includes('Course 2D'));
    // Vertical space for four races at normal desktop height.
    const nodes=q('#route-tree [data-column="2"]');
    const bounds=await nodes.evaluateAll(ns=>ns.map(n=>n.getBoundingClientRect().toJSON()));
    assert(bounds.slice(1).every((b,i)=>bounds[i].bottom<b.top));
    await drive(1);
    const next=await map();assert.equal(next.playable.length,4);
    const forced=next.playable.find(id=>next.links.filter(([from])=>from===id).length===1);
    assert(forced);assert(next.playable.some(id=>next.links.filter(([from])=>from===id).length>1));
    await drive(forced);
    const after=await map();assert.deepEqual(after.widths,a.widths);assert.deepEqual(after.links,a.links);
    assert.deepEqual(after.playable,next.links.filter(([from])=>from===forced).map(([,to])=>to));
    await page.screenshot({path:resolve(__dirname,'../../Drag-Engine-Seed-6-Forced-Path.png')});
    await page.reload();await q('#open-slots:enabled').click();await page.getByRole('button',{name:/^Route 6/}).click();
    assert.deepEqual(await map(),after,'generated map and route choice survive reload');
    const b=await fresh(3);assert.deepEqual(b.widths,[1,4,1,3,4]);assert.notDeepEqual(a.links,b.links);
    await page.screenshot({path:resolve(__dirname,'../../Drag-Engine-Seed-3-Branching.png')});
    assert.deepEqual(errors,[]);
    console.log('Seeded maps show four choices, enforce a one-link branch, and replay the same map after reload.');
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
