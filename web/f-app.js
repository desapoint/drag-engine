const $ = id => document.getElementById(id);
const status = (k, i = 0) => x.de_f_status(k, i);
const frame = k => x.de_f_frame(k);
const names = ['Vous', 'Pilote 1', 'Pilote 2', 'Pilote 3', 'Rival de l’arbre'];
const parts = ['Moteur', 'Boîte', 'Embrayage', 'Pneus', 'Fluides'];
const prizes = ['', 'Crédits', 'Cartes de pièces'];
const formats = [0,1,2,3].map(d => new Intl.NumberFormat('fr-CA',{minimumFractionDigits:d, maximumFractionDigits:d}));
const number = (n, digits = 0) => formats[digits].format(n);
function setText(id, value) { const el=$(id), v=String(value); if(el.textContent!==v) el.textContent=v; }
let x, wasm, audio, context, soundBusy = false, command = 0, up = false;
let gasPointer = null;
let screenName='title', slot=null, priorScreen='map', passLog=[];
const titleScreens=new Set(['title','create','slots']);
const difficultyNames=['Accessible','Standard','Expert'];
const assistSummary=bits=>[bits&1?'départ':null,bits&2?'rapports':null].filter(Boolean).join(' et ')||'aucune';
function saveCheckpoint() {
  if(!slot)return;
  try { window.dragSaves.save(slot);setText('save-health','Sauvegarde locale à jour.'); }
  catch {setText('save-health','Sauvegarde locale indisponible. Garde cette page ouverte.');}
}
function rememberTick(cmd,pedal) {
  const percent=Math.round(pedal*100);
  const last=passLog.at(-1);
  if(last&&last[2]===cmd&&last[3]===percent&&last[1]<12000)last[1]++;
  else passLog.push(['t',1,cmd,percent]);
  return percent/100;
}
function listSlots() {
  const list=$('slots-list');list.replaceChildren();setText('slots-error','');
  try {
    const entries=window.dragSaves.list();
    if(!entries.length)list.textContent='Aucune sauvegarde pour le moment.';
    for(const item of entries){
      const b=document.createElement('button');b.type='button';b.className='slot-entry';
      b.append(document.createTextNode(item.name));
      const meta=document.createElement('small');meta.textContent=difficultyNames[item.difficulty]+' · Aides : '+assistSummary(item.assists);b.append(meta);
      b.onclick=()=>{
        const candidate=new WebAssembly.Instance(wasm).exports;
        if(!window.dragSaves.replay(candidate,item)){
          setText('slots-error','Impossible d’ouvrir cette sauvegarde avec cette version.');return;
        }
        x=candidate;openSave(item);
      };
      list.append(b);
    }
  } catch {setText('slots-error','Ce navigateur ne permet pas l’accès aux sauvegardes locales.');}
}
function openSave(item) {
  slot=item;passLog=[];seen='';queue=0;releaseAll();
  $('seed').value=String(item.seed);
  setText('locked-settings',item.name+' · '+difficultyNames[item.difficulty]+' · Aides : '+assistSummary(item.assists)+' (verrouillées)');
  if(audio)audio.port.postMessage({civicExhaust:status(15),silence:true});
  goView(status(1)?'race':'map');render();
}
function goView(view) {
  if (!document.querySelector('[data-screen="'+view+'"]')) return;
  const wasMenu=titleScreens.has(screenName);
  if(titleScreens.has(view) && !wasMenu){
    priorScreen=screenName;releaseAll();queue=0;
    if(audio) audio.port.postMessage({silence:true});
  }
  screenName=view;
  $('session-masthead').hidden=$('primary-nav').hidden=titleScreens.has(view);
  $('resume-session').hidden=!slot;
  if(view==='slots')listSlots();
  for (const panel of document.querySelectorAll('[data-screen]')) panel.hidden = panel.dataset.screen !== view;
  for (const b of document.querySelectorAll('.primary [data-view], .setup-link')) {
    if (b.dataset.view === view) b.setAttribute('aria-current','page');
    else b.removeAttribute('aria-current');
  }
  window.scrollTo(0,0);
}
let stamp = 0, queue = 0, seen = '', lastPhase = '', lastSoundTick = 0;

function pedal() { return up || gasPointer !== null ? 1 : Number($('throttle').value) / 100; }
function choice(action, arg) {
  if (!slot || !x.de_f_action(action, arg ?? 0)) return false;
  slot.events.push(['a',action,arg ?? 0]);saveCheckpoint();
  queue = command = 0;
  if (!status(1)) zeroPedal();
  if (status(1) && (action===1 || action===3)) goView("race");
  if (action===16) goView("map");
  render();
  return true;
}
function zeroPedal() { $('throttle').value = '0'; up = false; gasPointer=null; $('gas').classList.remove('pressed'); }
function shift() {
  if (!x || !slot || screenName!=='race' || !status(1)) return;
  command = frame(0) === 0 ? 1 : 2;
}
function releaseAll() { zeroPedal(); command = 0; }
function standings() {
  const table = $('standings');
  table.hidden = status(9) === 0;
  const tb = table.tBodies[0];
  tb.replaceChildren();
  for (let i = 0; i < status(9); i++) {
    const tr = tb.insertRow(), best = status(13,i), qualified = status(14,i);
    for (const value of [status(11,i), names[status(10,i)-1], status(12,i),
      best ? number(best/1e6,3)+' s' : '—', qualified === 1 ? 'Qualifié' : qualified === 2 ? 'Non qualifié' : '—']) {
      tr.insertCell().textContent = String(value);
    }
  }
}
function screen() {
  const state = status(0), active = status(1), count = status(2);
  const key = [state,active,count,status(3,0),status(3,1),status(5),status(6),status(7),status(8),status(9),status(15),status(17),...Array.from({length:10},(_,i)=>status(18+i)),
    ...parts.flatMap((_,i)=>[status(20,i),status(21,i),status(29,i),status(24,i)]),
    ...Array.from({length:14},(_,i)=>status(35+i)), ...Array.from({length:4},(_,i)=>status(38,i)),
    ...Array.from({length:4},(_,i)=>[status(10,i),status(12,i),status(13,i),status(14,i)].join(':'))].join('|');
  if (key === seen) return;
  seen = key;
  const branches = $('branches');
  branches.replaceChildren();
  for (let i=0;i<count;i++) {
    const id = status(3,i), tip = prizes[status(4,i)];
    const b = document.createElement('button');
    b.type = 'button'; b.dataset.raceId = String(id);
    b.textContent = 'Course '+id+' · '+tip;
    b.onclick = () => choice(1,id);
    branches.append(b);
  }
  const tier=status(44)===2?'E':'F', edition=status(45)===2?'E':'F', medals=status(46);
  $('progress').textContent = 'Arbre '+tier+' · '+status(5)+' / '+status(48)+' étapes · '+status(17)+' réputation (test)';
  $('rank-log').textContent = medals ?
    'Championnats validés : '+[medals&1?'F':'',medals&2?'E':''].filter(Boolean).join(', ') :
    'Aucun championnat validé.';
  $('edition').textContent = 'Résultats · Championnat '+edition;
  $('edition').hidden = !status(9);
  $('advance').hidden = state!==4 || edition!=='F' || tier!=='F';
  $('challenge').textContent = 'Défier le rival '+status(47)+' (facultatif)';
  $('challenge').disabled = !status(6);
  const roadmap=$('roadmap');roadmap.replaceChildren();
  for(let i=0;i<status(48);i++){
    const row=document.createElement('li');
    const lanes=Array.from({length:status(49,i)},(_,j)=>{
      const ix=i*2+j;return 'Course '+status(50,ix)+' ('+prizes[status(51,ix)]+')';
    });
    row.textContent = lanes.join(' ou ') + (i<status(5) ? ' · terminée' : '');
    if (i === status(5)) row.setAttribute('aria-current','step');
    roadmap.append(row);
  }
  const available=state===0 && !active && status(27) && !status(23);
  $('enter').disabled = !available || status(35)!==1 || Boolean(medals&1);
  $('enter-e').disabled = !available || status(35)!==2;
  $('enter').hidden = tier !== 'F';
  $('heat').hidden = state !== 2 || Boolean(active);
  $('throttle').disabled = !active;
  $('shift').disabled = $('gas').disabled = !active;
  document.querySelector('.race-next').hidden = Boolean(active);
  $('exhaust').disabled = state !== 0 || Boolean(active);
  $('exhaust').value = String(status(15));
  $('reset').disabled = Boolean(active);
  standings();
  garage(state === 0 && !active && !status(23));
  const results = ['', 'Passe gagnée.', 'Passe perdue.', 'Faux départ, départ manqué ou passe non terminée.', 'Rival battu.'];
  let message = results[status(8)] || '';
  if (status(7) === 1) message += ' Récompense : 18 crédits de test.';
  if (status(7) === 2 && status(23)) message += ' Choisis une carte de test.';
  if (!status(27) && state === 0) message += ' Auto immobilisée : commande une pièce et travaille à l’atelier en attendant.';
  if (state === 3) message += ' Égalité non résolue : aucun départage arbitraire.';
  if (state === 4) message += edition==='F' ?
    ' Championnat F validé. Tu peux maintenant ouvrir l’arbre E.' :
    ' Championnat E validé. Fin de cet essai, pas de la carrière complète.';
  if (state === 5) message += ' Run terminée. Une nouvelle tentative repart de la première course.';
  if (state === 0 && status(9) && status(8)) message += ' Le championnat ne termine pas la run.';
  $('result').textContent = message.trim();
}
function garage(free) {
  const make = (parent, label, op, arg, disabled = false) => {
    const b = document.createElement('button');
    b.type = 'button'; b.textContent = label; b.disabled = disabled;
    b.onclick = () => choice(op, arg); parent.append(b);
  };
  const n = status(23), credits = status(18), time = status(19), day = status(30);
  $('budget').textContent = credits + ' crédits · Jour ' + (1 + Math.floor(time/day)) + ' · ' + (time % day) + '/' + day;
  const cards = $('cards');
  cards.hidden = !n; cards.replaceChildren();
  if (n) {
    for (let i=0; i<n; i++) {
      const id = status(24,i);
      make(cards, 'Prendre carte puissance +' + id + ' (test)', 8, id);
      make(cards, 'Bloquer carte ' + id, 9, id, n < 2 || !status(25));
    }
    make(cards, 'Relancer (' + status(26) + ') · ' + status(25) + ' blocages', 10, 0, !status(26));
  }
  const label = status(41) ? 'Civic EK bricolée' : 'Civic EK d’origine';
  const estimate = ms => ms ? number(ms/1000,3)+' s' : 'non roulant';
  $('rating').textContent = label + ' · Rang ' + ('FEDCBAS'[status(35)-1] ?? '—') +
    ' · Référence '+ estimate(status(36))+' · État actuel '+ estimate(status(37));
  const select = $('cars'); select.replaceChildren();
  make(select,'Choisir la Civic d’origine',14,0,!free || !status(41));
  if (status(40)) make(select,'Choisir la Civic bricolée',14,1,!free || Boolean(status(41)));
  const shelf = $('shelf'); shelf.replaceChildren();
  for(let i=0;i<4;i++){
    const id=status(38,i), price=status(39,i);
    if(id) make(shelf,'Acheter '+(parts[id-1] ?? 'Civic EK bricolée')+' ('+price+' cr)',13,i,
      !free || price>credits || (id===6 && Boolean(status(40))));
  }
  if (!shelf.childElementCount) shelf.textContent='Aucune annonce.';
  $('refresh').textContent='Changer une annonce ('+status(42)+' cr)';
  $('refresh').disabled=!free || credits<status(42);
  $('job').textContent = 'Contrat (+' + status(32) + ' crédits, ' + status(31) + '/' + day + ' jour)';
  $('job').disabled = $('wait').disabled = !free;
  const body = $('parts').tBodies[0]; body.replaceChildren();
  parts.forEach((part,i)=>{
    const tr=body.insertRow(), due=status(29,i), stock=status(21,i);
    for(const text of [part,status(20,i)+' %',stock+(due ? ' · arrive dans '+due+'/'+day+' j' : '')])
      tr.insertCell().textContent=text;
    const actions=tr.insertCell();
    make(actions,'Commander ('+status(22,i)+' cr)',6,i,!free||credits<status(22,i));
    make(actions,'Express ('+status(28,i)+' cr)',6,256+i,!free||credits<status(28,i));
    make(actions,'Installer',7,i,!free||!stock);
    if (i >= 3 && status(43) && !status(1)) make(actions,'Aux puits',15,i,!stock);
  });
}
const stripEnd=402.336;
let stripWidth=320;
const stripResize=new ResizeObserver(entries=>{
  const width=entries[0]?.contentRect.width;
  if(width>0)stripWidth=width;
});
stripResize.observe($('lanes'));
function drawTrack(player,rival,signal,ambers,phase){
  const ppm=Math.max(23,Math.min(48,stripWidth*.081));
  const lane=$('lanes');
  lane.style.setProperty('--road-scroll', (-player*ppm % 240)+'px');
  lane.style.setProperty('--car-width', (ppm*4.35)+'px');
  lane.style.setProperty('--rubber-width', (ppm*11)+'px');
  const position=(id,m)=>$(id).style.setProperty('--world', (m*ppm)+'px');
  position('player',0);position('rival',rival-player);
  position('start-tree',3.55-player);position('rubber-start',-5.25-player);
  position('track-finish',stripEnd-player);
  const tree=$('start-tree');
  tree.dataset.amber=String(ambers);
  tree.dataset.signal=signal;
  tree.dataset.staged=String(phase===1);
  const percent=m=>Math.max(0,Math.min(100,m/stripEnd*100))+'%';
  $('progress-player').style.left=percent(player);
  $('progress-rival').style.left=percent(rival);
  setText('distance-label','VOUS '+number(player)+' m · RIVAL '+number(rival)+' m');
}
function render() {
  screen();
  const phase = frame(0), racing = phase === 2, go = Boolean(frame(1)), active = Boolean(status(1));
  const light = !active && !phase ? ['idle','En attente'] :
    phase === 3 ? [frame(13) ? 'foul' : 'idle',frame(13) ? 'Départ / passe invalide' : 'Arrivée'] :
    go ? ['go','Vert'] : phase === 1 ? ['staged','En pré-stage'] : ['idle','Prêt'];
  if (light[1] !== lastPhase) {
    $('lights').dataset.phase = light[0]; document.querySelector('.race-stage').dataset.phase=light[0];
    $('lights').textContent = lastPhase = light[1];
  }
  const assists=status(53);
  const automatic=phase===1 ? assists&1 : phase===2 ? assists&2 : 0;
  $('shift').disabled=!active||Boolean(automatic);
  setText('shift',phase===0?'Mettre en scène':phase===1?(automatic?'Départ assisté':'Engager / lancer'):
    (automatic?'Rapports assistés':'Monter un rapport'));
  if (racing) $('shift').classList.toggle('ideal',frame(2)>=frame(11)&&frame(2)<=frame(12));
  setText('speed',number(frame(4)*3.6)+' km/h');
  setText('rpm',number(frame(2))+' tr/min');
  $('tach-bar').style.transform='scaleX('+Math.min(1,Math.max(0,frame(2)/6900))+')';
  setText('gear',frame(9) || 'N');
  setText('elapsed',number(frame(7),2)+' s');
  setText('throttle-value',number(pedal()*100)+' %');
  const player=frame(5), rival=frame(6);
  drawTrack(player,rival,frame(13)===1?'red':go?'green':'idle',frame(15),phase);
  window.dragCivicRender?.(player,rival,status(41));
}
function tick(now) {
  if (!stamp) stamp = now;
  if(!titleScreens.has(screenName))queue += Math.min(60,now-stamp);
  stamp = now;
  let stepped = false;
  while(queue >= 1000/120) {
    queue -= 1000/120;
    if (slot && status(1)) {
      x.de_f_tick(command,rememberTick(command,pedal())); command=0;stepped=true;
      if(!status(1)){
        for(const e of passLog)slot.events.push(e);
        passLog=[];saveCheckpoint();
      }
    }
  }
  if (stepped && audio && now-lastSoundTick>=12) {
    audio.port.postMessage({frame:[frame(2),frame(3),0,frame(10),0]});
    lastSoundTick = now;
  }
  render();
  requestAnimationFrame(tick);
}
async function toggleSound() {
  if (soundBusy || !x) return;
  soundBusy = true;
  try {
    if (!context) {
      context = new AudioContext();
      const inline=$('worklet-source');
      // A self-contained data module loads from file://; Blob worklets do not
      // in Chromium for this origin.
      const url=inline ? 'data:text/javascript;base64,'+inline.textContent.trim() : './audio-worklet.js';
      await Promise.all([context.resume(),context.audioWorklet.addModule(url)]);
      audio = new AudioWorkletNode(context,'drag-dsp',{numberOfInputs:0,numberOfOutputs:1,outputChannelCount:[1],
        processorOptions:{module:wasm,civic:true,exhaust:status(15)}});
      audio.connect(context.destination);
    } else if(context.state==='running') await context.suspend();
    else await context.resume();
    $('sound').textContent = context.state==='running'?'Couper le son':'Activer le son';
  } catch(e) {
    if (context) await context.close().catch(()=>{});
    context = audio = null;
    $('load').textContent = 'Audio indisponible; les courses restent jouables.';
  } finally { soundBusy = false; }
}
async function boot() {
  try {
    const inline=$('wasm-source');
    if(inline) {
      const bytes=Uint8Array.from(atob(inline.textContent.trim()), x=>x.charCodeAt(0));
      wasm=await WebAssembly.compile(bytes);
    } else {
      const res=await fetch('./drag_engine.wasm');
      if(!res.ok) throw new Error('WebAssembly introuvable');
      wasm=await WebAssembly.compile(await res.arrayBuffer());
    }
    x = new WebAssembly.Instance(wasm).exports;
    $('shift').onclick=shift;
    $('open-create').disabled=$('open-slots').disabled=false;
    $('resume-session').onclick=()=>{if(slot)goView(priorScreen);};
    $('create-save').onsubmit=e=>{
      e.preventDefault();
      setText('create-error','');
      const name=$('save-name').value.trim();
      if(!name){setText('create-error','Entre un nom de sauvegarde.');return;}
      const seedValue=$('create-seed').value;
      const seed=seedValue===''?Math.floor(Math.random()*4294967296):Number(seedValue);
      const difficulty=Number(new FormData(e.currentTarget).get('difficulty'));
      const bits=Number($('assist-launch').checked)+2*Number($('assist-shift').checked);
      try {
        const item=window.dragSaves.create(name,seed,difficulty,bits);
        x.de_f_configure(seed,difficulty,bits);
        openSave(item);
      } catch {setText('create-error','Impossible d’enregistrer cette sauvegarde dans le navigateur.');}
    };
    for (const b of document.querySelectorAll('[data-view]')) b.onclick=()=>goView(b.dataset.view);
    const gas=$('gas');
    const releaseGas=e=>{if (gasPointer===e.pointerId) {gasPointer=null;gas.classList.remove('pressed');}};
    gas.addEventListener('pointerdown',e=>{
      if (gas.disabled || gasPointer!==null) return;
      e.preventDefault();gasPointer=e.pointerId;gas.setPointerCapture(gasPointer);gas.classList.add('pressed');
    });
    for(const event of ['pointerup','pointercancel','lostpointercapture'])gas.addEventListener(event,releaseGas);
    $('sound').onclick=toggleSound;
    $('challenge').onclick=()=>choice(1,status(47));
    $('enter').onclick=()=>choice(2,1);
    $('enter-e').onclick=()=>choice(2,2);
    $('advance').onclick=()=>choice(16);
    $('heat').onclick=()=>choice(3);
    $('job').onclick=()=>choice(5);
    $('wait').onclick=()=>choice(11);
    $('refresh').onclick=()=>choice(12);
    $('exhaust').onchange=()=>{if(choice(4,Number($('exhaust').value)) && audio) audio.port.postMessage({civicExhaust:status(15)});};
    $('new-run').onsubmit=e=>{
      e.preventDefault();
      if(!slot||status(1))return;
      slot.seed=Number($('seed').value);slot.events=[];passLog=[];
      x.de_f_configure(slot.seed,slot.difficulty,slot.assists);
      saveCheckpoint();releaseAll();seen='';
      if(audio) audio.port.postMessage({civicExhaust:0, silence:true});
      render();
    };
    window.addEventListener('keydown',e=>{
      if(e.code==='Escape'&&!titleScreens.has(screenName)){goView('title');return;}
      if(screenName!=='race'||e.altKey||e.ctrlKey||e.metaKey||e.target.closest?.('input,select'))return;
      if(e.code==='ArrowUp'){e.preventDefault();up=true;}
      if(e.code==='Space'&&!e.repeat&&!e.target.closest?.('button')){e.preventDefault();shift();}
    });
    window.addEventListener('keyup',e=>{ if(e.code==='ArrowUp') up=false; });
    window.addEventListener('blur',releaseAll);
    document.addEventListener('visibilitychange',()=>{if(document.hidden){releaseAll(); if(audio) audio.port.postMessage({silence:true});}});
    $('load').textContent='Prototype prêt.';
    render(); requestAnimationFrame(tick);
  } catch(e) { $('load').textContent='La simulation n’a pas chargé. Lancez le dossier dist avec un serveur HTTP local.'; console.error(e); }
}
boot();
