const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
 p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(()=>{window.testPad=null;Object.defineProperty(navigator,'getGamepads',{value:()=>window.testPad?[window.testPad]:[]});});
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);await q('#open-create:enabled').click();
 await q('#create-seed').fill('6');await q('#create-start').click();await q('#primary-nav [data-view=map]').click();await q('#route-tree').waitFor();await p.mouse.move(1900,10);await p.waitForTimeout(350);
 assert.equal(await q('#progress').innerText(),'RANG F');assert.equal(await q('.map-key').count(),0);
 assert.equal(await q('#challenge .route-reward').innerText(),'Fin du parcours');assert((await q('#map-back').boundingBox()).y>=9);
 const crossing=()=>p.evaluate(()=>{
  const edges=[...document.querySelectorAll('#route-tree>.route-edges>path')].map(e=>{const a=e.getPointAtLength(0),b=e.getPointAtLength(e.getTotalLength());return [[a.x,a.y],[b.x,b.y]]});
  return edges.some(([[x,y],[X,Y]],i)=>edges.slice(i+1).some(([[a,b],[A,B]])=>Math.abs(x-a)<.001&&Math.abs(X-A)<.001&&(y-b)*(Y-B)<-.001));
 });
 assert.equal(await crossing(),false);
 if(process.env.CAPTURE)await p.screenshot({path:process.env.CAPTURE+'/map-1920.png'});
 const unlocked=q('#route-tree button.route-node').first(),locked=q('#route-tree .route-node[data-kind=cards][data-state=locked]').first(),tip=q('#map-node-detail');
 await locked.hover();assert(await tip.isVisible());assert.match(await tip.innerText(),/VERROUILLÉ/);assert.match(await tip.innerText(),/Choix de cartes/);await p.mouse.move(1900,10);assert(await tip.isHidden());
 await q('#challenge').hover();assert.match(await tip.innerText(),/Termine le parcours/);await p.mouse.move(1900,10);
 await unlocked.hover();assert.match(await tip.innerText(),/DISPONIBLE/);assert.match(await tip.innerText(),/Crédits/);
 if(process.env.CAPTURE)await p.screenshot({path:process.env.CAPTURE+'/map-hover-1920.png'});
 await p.mouse.move(1900,10);await unlocked.focus();await p.keyboard.press('ArrowRight');assert.equal(await q(':focus').getAttribute('data-column'),'2');assert(await tip.isVisible());assert.match(await tip.innerText(),/VERROUILLÉ/);
 await p.keyboard.press('Enter');assert(await q('#route-tree').isVisible());
 await p.evaluate(()=>{window.testPad={connected:true,mapping:'standard',axes:[0,0],buttons:Array.from({length:17},()=>({pressed:false,value:0}))};});
 const press=async n=>{await p.evaluate(n=>window.testPad.buttons[n].pressed=true,n);await p.waitForTimeout(70);await p.evaluate(n=>window.testPad.buttons[n].pressed=false,n);await p.waitForTimeout(70);};
 await press(14);assert.equal(await q(':focus').getAttribute('data-column'),'1');assert.match(await tip.innerText(),/DISPONIBLE/);
 for(const [width,height] of [[1280,720],[390,844],[320,640]]){
  await p.setViewportSize({width,height});assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  assert.equal(await crossing(),false);const rect=await q('#map-rank').boundingBox();assert(rect.x>=0&&rect.x+rect.width<=width+1);
 }
 await p.setViewportSize({width:1920,height:1080});await unlocked.focus();await press(0);await q('#stage-dialog').waitFor();assert(await tip.isHidden());
 assert.deepEqual(errors,[]);console.log('Map: clean header, no crossed straight SVG links, hover/focus details, locked nodes cannot launch, controller navigation/confirm, and 320–1920px viewport checks.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
