// Read-only visual baseline for the original main release. The input is the
// self-contained legacy build produced by scripts/build-f-offline.mjs.
// Never point this at a user's browser profile. Each scene gets a synthetic save.
const {chromium}=require('playwright');
const {pathToFileURL}=require('node:url');
const path=require('node:path'),fs=require('node:fs');
const [file,destination]=process.argv.slice(2);
if(!file||!destination)throw Error('Usage: node capture-legacy.cjs legacy-offline.html destination');
fs.mkdirSync(destination,{recursive:true});
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 try{
 const scenes=['title','create','slots','garage','paint','diagnostic','maintenance','parts','market','champ','settings','map'];
 for(const scene of scenes){
  const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  let errors=[];p.on('pageerror',e=>errors.push(e.message));
  const seed=scene==='market'?123:450;
  const journal=scene==='market'?[['a',20,0]]:scene==='champ'?[['m',3],['a',2,1],['a',3,0],['t',1,1,100],['t',2446,0,100],['a',3,0],['t',1,1,100],['t',2467,0,100],['a',3,0],['t',1,1,100],['t',2530,0,100]]:[];
  await p.addInitScript(({scene,seed,journal})=>{
    localStorage.setItem('drag-engine/f-e-save-v9/abc-def',JSON.stringify({version:9,id:'abc-def',name:'Sauvegarde 1',seed,difficulty:scene==='champ'?0:1,assists:scene==='champ'?3:0,updated:100,routeModel:2,rewardModel:2,events:journal,panelPaint:{version:1,colors:[[0,0,0,0,0,0,0,0],[2,2,0,0,1,1,1,2]]}}));
    if(scene==='slots')localStorage.setItem('drag-engine/f-e-save-v8/old-def',JSON.stringify({name:'Sauvegarde ancienne'}));
  },{scene,seed,journal});
  await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('open-create').disabled,{timeout:30000});
  if(scene==='create'){await p.locator('#open-create').click();await p.locator('#create-seed').fill('450');}
  else if(scene!=='title'){
   await p.locator('#open-slots').click();
   if(scene!=='slots'){
    await p.locator('.slot-entry').first().click();await p.waitForTimeout(500);
    if(['paint','diagnostic','maintenance','parts'].includes(scene))await p.locator('#garage-tab-'+scene).click();
    else if(['map','market','champ','settings'].includes(scene))await p.locator('header button[data-view="'+(scene==='settings'?'setup':scene)+'"]').click();
   }
  }
  await p.mouse.move(1918,1078);await p.waitForTimeout(1000);
  await p.screenshot({path:path.join(destination,scene+'.png')});
  if(errors.length)throw Error(errors.join('; '));await p.close();
 }
 }finally{await b.close();}
})().catch(e=>{console.error(e);process.exit(1)});
