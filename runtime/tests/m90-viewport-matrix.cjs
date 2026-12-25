// Real compiled Rust runtime, not mockups. Compare input modes independently
// of aspect ratio and use the canvas content bounds, not the page bounds.
const {chromium}=require('playwright'),{pathToFileURL}=require('url'),path=require('path'),fs=require('fs'),assert=require('assert/strict');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 const seed={name:'Viewport matrix',seed:450,difficulty:1,assists:0,events:[]};
 try{
 for(const touch of [true,false]){
  const p=await b.newPage({viewport:{width:780,height:360},deviceScaleFactor:touch?2:1.5,hasTouch:touch,isMobile:touch,offline:true});
  const errors=[];p.on('pageerror',e=>errors.push(e.message));
  await p.addInitScript(save=>{if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([save]));},seed);
  await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1250);
  const canvas=()=>p.locator('#game').boundingBox();
  const coords=async(x,y,session=true)=>{const r=await canvas();const s=Math.min(r.width/1920,r.height/1080),sx=session&&r.width/r.height>=1.90?Math.min(r.width/1920,s*1.5):s;return{x:r.x+(r.width-1920*sx)/2+x*sx,y:r.y+(r.height-1080*s)/2+y*s};};
  const click=async(x,y,session=true)=>{const q=await coords(x,y,session);if(touch)await p.touchscreen.tap(q.x,q.y);else await p.mouse.click(q.x,q.y,{delay:75});await p.waitForTimeout(500);};
  const prefs=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-display-v1')||'{}'));
  const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
  // Title and slots use uniform fit; they are intentionally not stretched.
  await click(350,750,false);await click(350,310,false);
  const sizes=[[640,360],[780,360],[800,360],[840,360],...(touch?[[480,360]]:[[1024,768],[1280,540]])];
  for(const [i,[width,height]] of sizes.entries()){
    await p.setViewportSize({width,height});
    // Emulate a host reserving space for notch/gestures: actual browser
    // environment variables are zero in desktop emulation.
    await p.locator('#game').evaluate((c,offset)=>{if(offset){c.style.left='17px';c.style.top='7px';c.style.width='calc(100% - 29px)';c.style.height='calc(100% - 13px)';}else{c.style.left='';c.style.top='';c.style.width='';c.style.height='';}},i===2);
    await p.waitForTimeout(1100);
    const mapping=await p.locator('#game').evaluate(c=>({w:c.width,h:c.height,cw:c.clientWidth,ch:c.clientHeight,dpr:devicePixelRatio}));
    assert.equal(mapping.w,Math.round(mapping.cw*mapping.dpr),'backing width and CSS/DPR agree');assert.equal(mapping.h,Math.round(mapping.ch*mapping.dpr),'backing height and CSS/DPR agree');
    await click(touch?1322:1847,49); // Settings uses mode-specific masthead.
    const knob=(i%2)+1,pedal=i%2===0?1:0;
    if(touch){await click(840,124);await click(knob===1?570:910,600);await click(pedal?1660:1290,600);}
    else{await click(knob===1?1165:1311,755);await click(pedal?1672:1487,755);}
    const got=await prefs();assert.equal(got.touch_knob,knob,`knob at ${width}×${height}, touch=${touch}`);assert.equal(got.touch_pedal,pedal,`pedal at ${width}×${height}, touch=${touch}`);
    await p.screenshot({path:path.join(out,`${touch?'touch':'mouse'}-${width}x${height}-settings.png`)});
    await click(62,48); // contextual Back stays within the session
    // Distinct scene transitions then return Garage by mode-specific nav.
    await click(touch?1100:1632,49);await click(touch?973:1517,49);
    await p.screenshot({path:path.join(out,`${touch?'touch':'mouse'}-${width}x${height}-garage.png`)});
    if(touch&&i===0){
      await click(1690,308); // État détaillé, on a 16:9 touch viewport
      const min=await coords(1266,355),max=await coords(1850,865);
      const clip={x:Math.ceil(min.x),y:Math.ceil(min.y),width:Math.floor(max.x-min.x)-2,height:Math.floor(max.y-min.y)-2};
      const before=await p.screenshot({clip,path:path.join(out,'16x9-touch-detail-before-pan.png')});
      const cdp=await p.context().newCDPSession(p);const start=await coords(1500,780),end=await coords(1500,405);
      await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...start,id:9}]});await p.waitForTimeout(150);
      for(let n=1;n<=6;n++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:start.x,y:start.y+(end.y-start.y)*n/6,id:9}]});await p.waitForTimeout(75);}
      await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await p.waitForTimeout(300);await cdp.detach();
      const after=await p.screenshot({clip,path:path.join(out,'16x9-touch-detail-after-pan.png')});
      assert.ok(!before.equals(after),'real touch pan changes bounded technical detail content on 16:9');
    }
    assert.deepEqual(await journal(),[],'browsing and resizing do not modify a race journal');
    assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth>innerWidth||document.documentElement.scrollHeight>innerHeight),false);
  }
  assert.deepEqual(errors,[]);await p.close();
 }
 console.log('Viewport matrix passed: 16:9, 19.5:9, 20:9 with inset, 21:9, 4:3 and desktop ultrawide; DPR 2/1.5, touch/mouse settings and journal safety.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
