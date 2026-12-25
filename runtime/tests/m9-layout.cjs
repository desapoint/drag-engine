const {chromium}=require('playwright'),{pathToFileURL}=require('node:url'),path=require('node:path'),fs=require('node:fs'),assert=require('node:assert/strict');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});const url=pathToFileURL(path.resolve(file)).href;
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 const A=(a,b)=>({Action:[a,b]}),T=(n,c,g)=>({Ticks:[n,c,g]});
 const failed={rules_version:29,name:'Non qualifié',seed:450,difficulty:0,assists:3,events:[A(2,1),A(3,0),T(1,1,0),T(646,0,0),A(3,0),T(1,1,0),T(632,0,0),A(3,0),T(1,1,0),T(650,0,0)]};
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});let errors=[];p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(save=>{if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([save]));},failed);
 const click=async(x,y,ms=650)=>{let v=p.viewportSize(),s=Math.min(v.width/1920,v.height/1080),sx=v.width/v.height>=1.90?Math.min(v.width/1920,s*1.5):s,ox=(v.width-sx*1920)/2,oy=(v.height-s*1080)/2;await p.mouse.click(ox+x*sx,oy+y*s,{delay:90});await p.waitForTimeout(ms)};
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 const events=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 try{
 await p.goto(url);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await p.waitForTimeout(1500);
 await click(350,750);await click(350,310,1000);await click(1380,51);await shot('failed-qualifying');
 assert.deepEqual(await events(),failed.events);await click(625,588);assert.deepEqual(await events(),failed.events);
 await click(625,444);await p.waitForFunction(()=>JSON.stringify(JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1)?.Action)==='[2,1]',null,{timeout:20000});assert.deepEqual(await events(),[...failed.events,A(2,1)]);
 await shot('reentered-f');
 for(const [width,height] of [[1366,768],[1280,1024],[2560,1080]]){
  await p.setViewportSize({width,height});await p.waitForTimeout(900);
  assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth>innerWidth||document.documentElement.scrollHeight>innerHeight),false,'no DOM overflow');
  await click(width/height>=1.90?973:1510,51);await shot('garage-'+width+'x'+height);
  await click(width/height>=1.90?810:1380,51);await shot('champ-'+width+'x'+height);
  assert.deepEqual(await events(),[...failed.events,A(2,1)],'resizing/viewing does not mutate journal');
 }
 assert.equal(errors.length,0,errors.join(';'));console.log('Failed qualifying, disabled higher tier, F reentry, 1366x768 / 1280x1024 / 2560x1080 transformed input and no scrollbar passed.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
