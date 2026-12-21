const $ = id => document.getElementById(id);
const key = 'drag-engine.career.v1';
const asset = name => new URL(name, import.meta.url);
const stepMs = 1000/120, maxFrame = 250;
let x, module, audio, audioNode, audioPending, action = 0, previous, accumulator = 0;
let finishedText = '', shiftText = '', lastScreen = '', lastSoundFrame = [0,0,0,0,0,0];
const numbers = new Intl.NumberFormat(undefined,{maximumFractionDigits:0});
const state = () => x.de_career(0), get = i => x.de_frame(i), car = () => x.de_career(3);
const seed = () => globalThis.crypto?.getRandomValues(new Uint32Array(1))[0] ?? Date.now()>>>0;
const text = (group,index=0) => {
  const bytes=[];
  for(let i=0;i<128;i++){const b=x.de_text(group,index,i);if(!b)break;bytes.push(b);}
  return new TextDecoder().decode(Uint8Array.from(bytes));
};
const call = (id,...args)=>x[id](...args);
function exportSave() {
  const n=x.de_save_len(),raw=new Uint8Array(n);
  for(let i=0;i<n;i++)raw[i]=x.de_save_byte(i);
  return new TextDecoder().decode(raw);
}
function importSave(s) {
  if(!s || s.length>16384)return false;
  x.de_load_reset();
  for(const b of new TextEncoder().encode(s.trim()))x.de_load_byte(b);
  return x.de_load()===1;
}
function persist() {
  try {localStorage.setItem(key,exportSave());}
  catch {$('save-status').textContent='Browser storage unavailable. Export your save before closing this page.';}
}
function doChoice(fn) {
  if(!fn())return;
  action=0;shiftText='';lastScreen='';persist();paint();
  if(state()===0)$('action').focus({preventScroll:true});
}
function card(title,detail,handler) {
  const b=document.createElement('button'), strong=document.createElement('strong'), sub=document.createElement('span');
  strong.textContent=title;sub.textContent=detail;b.append(strong,sub);b.onclick=()=>doChoice(handler);return b;
}
const plus = (value,digits=1) => '+'+(100*value).toFixed(digits)+'%';
function partDetail(i) {
  const d=k=>x.de_detail(0,i,k), labels=['power','low-gear grip','shift window','launch bite'];
  return labels.map((label,k)=>{const n=d(k);return n? (k===2?'+'+Math.round(n)+' RPM':plus(n))+' '+label:'';}).filter(Boolean).join(' · ');
}
function raceSlip() {
  if(get(17))return get(17)===1?'Red light. You launched before green.':get(17)===2?'Missed start. Launch when the tree goes green.':'Pass timed out. Shift up to finish.';
  return (get(16)>0?'Win':'Loss')+' · '+get(10).toFixed(3)+' s vs '+get(20).toFixed(3)+' s · '+Math.round(get(11)*1000)+' ms reaction · '+get(18)+'/5 clean shifts · '+Math.round(get(19)*2.23694)+' mph trap';
}
function decisions() {
  const s=state(),round=x.de_career(1),rerolls=x.de_career(4),chips=x.de_career(2),rank=x.de_career(5);
  const signature=[s,round,rerolls,chips,rank].join(':');
  if(signature===lastScreen)return;lastScreen=signature;
  const box=$('decision'), list=$('choices'), title=$('decision-title'), copy=$('decision-copy');
  box.hidden=s===0;list.replaceChildren();
  if(s===0)return;
  if(s===1) {
    title.textContent='Choose one reward';
    copy.textContent=(finishedText||'Win saved.')+' Fitting a part, banking chips or taking pit supplies uses this pick.';
    for(let i=0;i<3;i++){const part=x.de_offer(i);if(part!==0xffffffff)list.append(card(text(1,part),partDetail(part),()=>call('de_draft',i)));}
    list.append(card('Sponsor purse','Bank 12 extra permanent chips.',()=>call('de_reward',1)));
    if(!rerolls && (round+1)%6!==0)list.append(card('Pit supplies','Restore one reroll for a future draft.',()=>call('de_reward',2)));
    if(rerolls)list.append(card('Reroll part offers',rerolls+' available this district. Does not spend your reward.',()=>call('de_reroll')));
  } else if(s===4) {
    title.textContent='Choose your next rival';
    copy.textContent='Both races rejoin the same ladder. The tougher option offers more chips.';
    for(let i=0;i<2;i++){
      list.append(card(text(4,i),(i?'Higher risk · +8 chips on a win':'Lower risk')+' · target '+x.de_detail(1,i,0).toFixed(2)+' s · grip '+Math.round(x.de_detail(1,i,1)*100)+'%',()=>call('de_fork',i)));
    }
  } else {
    title.textContent=s===3?'Career cleared':'Run over';
    copy.textContent=(finishedText||'Result saved.')+' The next run starts at the first rival. Chips and permanent ranks carry over; drafted parts reset.';
    if(chips>=20 && rank<5)list.append(card('Buy permanent garage rank','20 chips · +1.8% power and +25 RPM shift window per rank.',()=>call('de_spend')));
    list.append(card('Return to round one','Start a new seeded run.',()=>call('de_continue')));
  }
}
function paint() {
  const p=get(1),s=state(),gear=get(13),rpm=get(3), green=get(2),round=x.de_career(1);
  $('district').textContent=text(3);$('rival').textContent=text(2);
  $('round').textContent=(round+1)+' / '+x.de_detail(3,0,1);
  $('chips').textContent=x.de_career(2);$('perk').textContent='Rank '+x.de_career(5);$('car').textContent=text(0,car());
  $('car-caption').textContent='YOUR CAR';
  $('player-lane').value=get(6);$('rival-lane').value=get(7);$('gear').textContent=gear||'N';
  $('rpm').textContent=numbers.format(rpm);$('speed').textContent=Math.round(get(5)*2.23694);
  $('clock').textContent=get(10).toFixed(3);
  const limiter=car()===0?7100:6500, lo=get(8)/limiter*100, hi=get(9)/limiter*100;
  $('window').style.left=lo+'%';$('window').style.width=(hi-lo)+'%';
  $('needle').style.left=Math.min(99.5,rpm/limiter*100)+'%';
  const lamps=$('tree').children, amber=Math.min(3,Math.floor(get(0)%1000000/90));
  for(let i=0;i<lamps.length;i++)lamps[i].className= p===3&&get(17)&&i===4?'red': p===1&&green&&i===3?'green':p===1&&!green&&i<amber?'amber':'';
  const hint=s!==0?(finishedText||'Continue below.'):
    p===0?'Target '+get(20).toFixed(2)+' s · Track grip '+Math.round(x.de_detail(3,0,0)*100)+'%. Stage when ready.':
    p===1?(green?'GREEN. Launch now.':'Watch the tree. An early launch is a foul.'):
    p===2?(shiftText||'Clean launch timing matters. Shift inside the yellow band.'):(finishedText||'Pass complete.');
  if($('hint').textContent!==hint)$('hint').textContent=hint;
  $('action').textContent=p===0?'Stage race':p===1?'Launch':p===2?'Shift up':'Pass complete';
  $('action').disabled=s!==0||p===3||(p===2&&gear>=6);
  $('starter').disabled=!(p===0 && s===0 && round===0 && x.de_career(2)===0 && x.de_career(5)===0);
  $('starter').value=car();
  decisions();
}
function intent() {
  if(!x || state()!==0 || document.hidden || action)return;
  const p=get(1);
  action=p===0?1:p===1?2:p===2&&get(13)<6?3:0;
  if(audio?.state==='suspended')void audio.resume().catch(()=>{});
}
function audioFrame(ev) {
  lastSoundFrame=[get(3),get(4),get(12),get(14),0,get(5)];
  if(audioNode)audioNode.port.postMessage({frame:[...lastSoundFrame.slice(0,4),ev,lastSoundFrame[5]]});
}
function frame(now) {
  if(previous!==undefined && !document.hidden && state()===0) {
    const delta=now-previous;
    // Unbounded catch-up after a suspended tab would make a player foul during absence.
    if(delta<=maxFrame)accumulator+=Math.max(delta,0);
    else accumulator=0;
    let changed=false;
    while(accumulator>=stepMs && state()===0 && (action || get(1)===1 || get(1)===2)) {
      const a=action;action=0;
      const event=x.de_step(a);accumulator-=stepMs;changed=true;
      if(event===1)persist();
      if(event===4)shiftText=(get(15)<0?'Early':get(15)>0?'Late':'Clean')+' shift · gear '+get(13);
      if(event===3)shiftText=Math.round(get(11)*1000)+' ms reaction';
      if(event===5||event===6||state()!==0) {
        finishedText=raceSlip();persist();
      }
      if(event||get(0)%3===0)audioFrame(event);
    }
    if(get(1)===0 && !action)accumulator=0;
    if(changed)paint();
  }
  previous=now;requestAnimationFrame(frame);
}
function updateMix() {
  audioNode?.port.postMessage({mix:[$('engine-volume').value/100,$('fx-volume').value/100]});
}
async function toggleSound() {
  if(audioPending)return;
  audioPending=true;
  try {
    if(!audio){
      audio=new AudioContext();
      await audio.resume();
      await audio.audioWorklet.addModule(asset('./audio-worklet.js'));
      audioNode=new AudioWorkletNode(audio,'drag-dsp',{numberOfInputs:0, numberOfOutputs:1,outputChannelCount:[1],processorOptions:{module,kind:car()}});
      audioNode.connect(audio.destination);updateMix();
      audioNode.port.postMessage({frame:lastSoundFrame});
    }else if(audio.state==='running'){await audio.suspend();}
    else{await audio.resume();}
    const on=audio.state==='running';$('sound').textContent=on?'Sound on':'Sound off';$('sound').setAttribute('aria-pressed',String(on));
  }catch(e){
    if(audio && audio.state!=='closed') await audio.close().catch(()=>{});
    audio=null;audioNode=null;$('sound').textContent='Sound unavailable';console.error(e);
  }finally{audioPending=false;}
}
$('action').onclick=intent;
$('sound').onclick=toggleSound;
$('engine-volume').oninput=$('fx-volume').oninput=updateMix;
$('starter').onchange=e=>{if($('starter').disabled)return;x.de_new(seed(),+e.target.value);audioNode?.port.postMessage({kind:car()});persist();paint();};
$('save-out').onclick=()=>{
  const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([exportSave()],{type:'text/plain'}));
  a.download='drag-engine-save.txt';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
};
$('save-in').onchange=async e=>{
  const f=e.target.files[0];e.target.value='';
  if(!f)return;
  if(!confirm('Replace the current career with this save?'))return;
  if(f.size>16384||!importSave(await f.text())){$('save-status').textContent='Save not recognized. Current career kept.';return;}
  action=0;finishedText='';lastScreen='';audioNode?.port.postMessage({kind:car(),silence:true});persist();paint();
};
document.addEventListener('keydown',e=>{
  if(e.code!=='Space'||e.repeat||e.altKey||e.ctrlKey||e.metaKey||e.target.closest('button, input, select, textarea, a, summary'))return;
  if(x&&state()===0){e.preventDefault();intent();}
});
document.addEventListener('visibilitychange',()=>{
  previous=undefined;accumulator=0;action=0;
  if(document.hidden)audioNode?.port.postMessage({silence:true});
  else if(x)audioFrame(0);
});
try{
  const response=await fetch(asset('./drag_engine.wasm'));
  if(!response.ok)throw new Error('HTTP '+response.status+' loading Rust game module');
  module=await WebAssembly.compile(await response.arrayBuffer());
  x=new WebAssembly.Instance(module).exports;
  let raw=null;
  try{raw=localStorage.getItem(key);}catch{/* optional local storage */}
  if(!importSave(raw))x.de_new(seed(),0);
  for(let i=0;i<2;i++){$('starter').add(new Option(text(0,i),String(i)));}
  for(const id of ['save-out','save-in'])$(id).disabled=false;
  $('sound').disabled=typeof AudioContext==='undefined'||typeof AudioWorkletNode==='undefined';
  paint();requestAnimationFrame(frame);
}catch(e){$('hint').textContent='Cannot load the Rust engine. Serve the full web build over HTTP(S).';console.error(e);}
