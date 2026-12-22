const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 for(const [width,height,reduced] of [[1920,1080,false],[390,844,true]]){
  const p=await b.newPage({viewport:{width,height},deviceScaleFactor:1,offline:true,reducedMotion:reduced?'reduce':'no-preference'}),q=s=>p.locator(s),errors=[];
  p.on('pageerror',e=>errors.push(e.message));
  await p.addInitScript(()=>{window.testPad=null;Object.defineProperty(navigator,'getGamepads',{value:()=>window.testPad?[window.testPad]:[]});});
  await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  await q('#open-create:enabled').waitFor();await q('#title-car canvas').waitFor();
  await p.waitForFunction(()=>document.querySelector('#title-car canvas').getAnimations().length===0);
  assert.equal(await q('#load').textContent(),'');assert.equal(await q('.title-index').isVisible(),false);
  const selected=()=>q('.title-actions').evaluate(el=>el.querySelector('[data-selected=true]')?.id||null);
  const bounds=()=>q('.title-actions').evaluate(el=>[...el.querySelectorAll('button:not([hidden])')].map(b=>b.getBoundingClientRect().toJSON()));
  const initial=await bounds();assert.equal(await selected(),null,'mouse starts with no highlight');
  const styles=()=>q('.title-actions').evaluate(el=>[...el.querySelectorAll('button:not([hidden])')].map(b=>{const s=getComputedStyle(b);return [s.backgroundImage,s.backgroundColor,s.color,s.borderLeftColor];}));
  const neutral=await styles();assert.deepEqual(neutral[0],neutral[1],'both buttons actually have identical neutral styling');
  await q('#open-slots').hover();assert.equal(await selected(),'open-slots');
  if(reduced){
    assert.equal(await q('#open-slots').evaluate(el=>getComputedStyle(el).transitionDuration),'0s');
    assert.equal(await q('#open-slots').evaluate(el=>getComputedStyle(el,'::before').animationName),'none');
  }else{
    const sweep=await q('#open-slots').evaluate(el=>{
      const anim=document.getAnimations().find(a=>a.transitionProperty==='--title-fill');
      const shine=document.getAnimations().find(a=>a.animationName==='title-finish-shine');
      if(!anim||!shine)return null;
      shine.pause();
      anim.pause();const duration=anim.effect.getTiming().duration;
      const points=[0,duration*.5,duration].map(t=>{anim.currentTime=t;return parseFloat(getComputedStyle(el).getPropertyValue('--title-fill'))});
      anim.finish();
      const timing=shine.effect.getTiming(),delay=timing.delay;
      const sheen=[0,.5,1].map(t=>{shine.currentTime=delay+t*timing.duration;const st=getComputedStyle(el,'::before'),m=new DOMMatrix(st.transform);return [m.m41,m.m42,parseFloat(st.opacity)];});
      shine.finish();return {duration,points,delay,shineDuration:timing.duration,sheen};
    });
    assert(sweep,'real CSS animation is running');
    assert.equal(sweep.duration,315);
    assert.equal(sweep.delay,sweep.duration,'second shine starts on completed fill');
    assert.equal(sweep.shineDuration,240);
    assert(sweep.sheen[0][0]<0&&sweep.sheen[1][0]>sweep.sheen[0][0]&&sweep.sheen[2][0]>sweep.sheen[1][0]);
    assert(sweep.sheen.every(v=>Math.abs(v[1])<.01));
    assert(sweep.sheen[1][2]>.5,'second shine visibly crosses the completed fill');
    assert.equal(sweep.points[0],0,'no green ahead of shine initially');
    assert(sweep.points[1]>0&&sweep.points[1]<100,'partial fill during sweep');
    assert.equal(sweep.points[2],120,'fully revealed at end');
    assert.equal(await q('#open-slots').evaluate(el=>getComputedStyle(el).backgroundImage),neutral[1][0],'base stays neutral; overlay reveals selection');
  }
  assert.deepEqual(await bounds(),initial,'hover does not move hitbox');
  const box=await q('#open-slots').boundingBox();await p.mouse.move(box.x+1,box.y+box.height/2);
  await p.waitForTimeout(220);assert.equal(await selected(),'open-slots','edge hover stays selected');
  await p.mouse.move(10,10);assert.equal(await selected(),null,'leaving menu clears selection');
  if(!reduced){
    const retract=await q('#open-slots').evaluate(el=>{
      const a=el.getAnimations().find(a=>a.transitionProperty==='--title-fill');if(!a)return null;
      a.pause();const duration=a.effect.getTiming().duration;const points=[0,duration*.5,duration].map(t=>{a.currentTime=t;return parseFloat(getComputedStyle(el).getPropertyValue('--title-fill'));});a.finish();return{duration,points};
    });
    assert(retract,'deselection smoothly retracts');
    assert.equal(retract.duration,235);assert.equal(retract.points[0],120);assert.equal(retract.points[2],0);assert(retract.points[1]>0&&retract.points[1]<120);
  }
  await p.waitForTimeout(220);assert.deepEqual(await styles(),neutral);
  await p.keyboard.press('ArrowDown');assert.equal(await selected(),'open-create','keyboard selects default');
  assert.equal(await q('#open-create').evaluate(el=>getComputedStyle(el).outlineStyle),'none','no browser focus outline on title selection');
  assert.equal(await q('#game-title').evaluate(el=>getComputedStyle(el).userSelect),'none','game text is not selectable');
  await p.evaluate(()=>getSelection().removeAllRanges());
  const heading=await q('#game-title').boundingBox();
  await p.mouse.move(heading.x+10,heading.y+10);await p.mouse.down();await p.mouse.move(heading.x+heading.width/2,heading.y+heading.height/2,{steps:8});await p.mouse.up();
  assert.equal(await p.evaluate(()=>getSelection().toString()),'','drag over title does not select text');
  await p.keyboard.press('ArrowDown');assert.equal(await selected(),'open-create');
  await p.waitForTimeout(335);await p.keyboard.press('ArrowDown');assert.equal(await selected(),'open-slots','keyboard moves selection');
  if(!reduced){const pair=await q('.title-actions').evaluate(el=>[...el.querySelectorAll('button:not([hidden])')].map(b=>b.getAnimations().some(a=>a.transitionProperty==='--title-fill')));assert.deepEqual(pair,[true,true],'old button retracts while next button fills');}
  await p.keyboard.press('ArrowUp');assert.equal(await selected(),'open-create');
  await p.mouse.move(11,11);assert.equal(await selected(),null,'mouse restores neutral state');
  await p.evaluate(()=>{window.testPad={connected:true,mapping:'standard',axes:[0,0],buttons:Array.from({length:17},()=>({pressed:false,value:0}))};window.testPad.buttons[13].pressed=true;});
  await p.waitForFunction(()=>document.querySelector('#open-create').dataset.selected==='true');
  await p.evaluate(()=>window.testPad.buttons[13].pressed=false);await p.waitForTimeout(40);
  await p.evaluate(()=>window.testPad.buttons[13].pressed=true);
  await p.waitForFunction(()=>document.querySelector('#open-slots').dataset.selected==='true');
  await p.evaluate(()=>window.testPad.buttons[13].pressed=false);await p.waitForTimeout(40);
  await p.evaluate(()=>window.testPad.buttons[0].pressed=true);
  await q('#slots-title').waitFor();await p.evaluate(()=>window.testPad=null);
  await p.keyboard.press('Escape');await p.waitForFunction(()=>document.querySelector('#open-slots').dataset.selected==='true');
  await p.mouse.move(12,12);assert.equal(await selected(),null);
  await p.waitForTimeout(340);
  await q('#open-create').click();const input=q('#save-name');await input.fill('Editable name');
  assert.equal(await input.evaluate(el=>getComputedStyle(el).userSelect),'text','input text remains selectable');
  await input.focus();await p.keyboard.press('Control+a');assert.equal(await input.evaluate(el=>el.selectionEnd-el.selectionStart),13);
  await p.keyboard.press('Escape');await p.mouse.move(13,13);await p.waitForTimeout(350);
  assert.deepEqual(await bounds(),initial);
  if(width===1920&&process.env.TITLE_PNG){await p.evaluate(()=>document.activeElement.blur());await p.mouse.move(10,10);await p.screenshot({path:process.env.TITLE_PNG});}
  assert.deepEqual(errors,[]);await p.close();
 }
 console.log('Title labels removed, fixed hitboxes, Gloss Glide E: 315ms fill, 240ms shine, 235ms retract, concurrent switching, pointer-neutral, keyboard, controller, reduced motion, no web selection and editable inputs verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
