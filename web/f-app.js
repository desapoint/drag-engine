const $ = id => document.getElementById(id);
const status = (k, i = 0) => x.de_f_status(k, i);
const frame = k => x.de_f_frame(k);
const names = ['Vous', 'Pilote 1', 'Pilote 2', 'Pilote 3', 'Rival de l’arbre'];
const parts = ['Moteur', 'Boîte', 'Embrayage', 'Pneus', 'Fluides'];
const prizes = ['', 'Crédits', 'Cartes de pièces'];
const formats = [0,1,2,3].map(d => new Intl.NumberFormat('fr-CA',{minimumFractionDigits:d, maximumFractionDigits:d}));
const number = (n, digits = 0) => formats[digits].format(n);
function setText(id, value) { const el=$(id), v=String(value); if(el.textContent!==v) el.textContent=v; }
let x, wasm, audio, context, masterGain, soundBusy = false, command = 0;
const throttleKeys = new Set();
let keyPedal=0, padPedal=0, padNeedsNeutral=true, padButtons=[false,false,false];
let screenName='title', slot=null, priorScreen='map', passLog=[], passShown=false, raceOrigin='map';
const titleScreens=new Set(['title','create','slots']);
const difficultyNames=['Accessible','Standard','Expert'];
const assistSummary=bits=>[bits&1?'départ automatique':null,bits&2?'vitesses automatiques':null].filter(Boolean).join(' et ')||'aucune';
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
  passShown=Boolean(status(1));raceOrigin=status(0)===2?'champ':'map';
  slot=item;passLog=[];seen='';queue=0;releaseAll();
  // Old laps use the old dynamics. A pending, not-yet-started pass can switch.
  if(!slot.events.some(e=>e[0]==='m'))slot.events.push(['m',2]);
  x.de_f_launch_model(2);
  $('seed').value=String(item.seed);
  setText('locked-settings',item.name+' · '+difficultyNames[item.difficulty]+' · Aides : '+assistSummary(item.assists)+' (verrouillées)');
  if(audio)audio.port.postMessage({civicExhaust:status(15),silence:true});
  goView(status(0)===5?'loss':status(1)?'race':'map');render();
}
function chrome() {
  const menu=titleScreens.has(screenName), racing=Boolean(slot&&status(1));
  const full=screenName==='race'||screenName==='map';
  $('session-masthead').hidden=menu||full;
  $('primary-nav').hidden=menu||full||screenName==='loss';
  $('return-race').hidden=!racing;
  $('map-resume-race').hidden=!racing;
  $('champ-resume-race').hidden=!racing||raceOrigin!=='champ';
}
function goView(view) {
  if(view==='race'&&!passShown) view='map';
  if (!document.querySelector('[data-screen="'+view+'"]')) return;
  const previous=screenName,wasMenu=titleScreens.has(previous);
  if(titleScreens.has(view) && !wasMenu){
    priorScreen=screenName;releaseAll();queue=0;
    if(audio) audio.port.postMessage({silence:true});
  }
  if(screenName==='race' && view!=='race'){releaseAll();queue=0;if(audio)audio.port.postMessage({silence:true});}
  if(view!=='race'&&$('stage-dialog').open)$('stage-dialog').close();
  screenName=view;
  document.body.dataset.ui=view;
  chrome();
  $('front-end').hidden=!titleScreens.has(view);
  $('resume-session').hidden=!slot;
  if(view==='slots')listSlots();
  for (const panel of document.querySelectorAll('[data-screen]')) panel.hidden = panel.dataset.screen !== view;
  for (const b of document.querySelectorAll('.primary [data-view], .setup-link')) {
    if (b.dataset.view === view) b.setAttribute('aria-current','page');
    else b.removeAttribute('aria-current');
  }
  window.scrollTo(0,0);
  if(view==='create'||view==='slots') $(view+'-title').focus({preventScroll:true});
  if(view==='title'&&(previous==='create'||previous==='slots')) $(previous==='create'?'open-create':'open-slots').focus({preventScroll:true});
  if(view==='loss')$('loss-title').focus({preventScroll:true});
}
let stamp = 0, queue = 0, seen = '', lastPhase = '', lastSoundTick = 0;

function pedal(){return throttleKeys.size?1:Math.max(keyPedal,padPedal);}
function pollController(){
  let pad;
  try{pad=Array.from(navigator.getGamepads?.()??[]).find(p=>p?.connected&&p.mapping==='standard');}catch{}
  const buttons=[0,5,1].map(i=>Boolean(pad?.buttons[i]?.pressed));
  const edge=i=>buttons[i]&&!padButtons[i];
  const raw=Math.min(1,Math.max(0,pad?.buttons[7]?.value||0));
  if(screenName==='race'&&document.hasFocus()){
    if(raw<0.06)padNeedsNeutral=false;
    padPedal=padNeedsNeutral||raw<0.06?0:raw;
    if(edge(2))goView(raceOrigin);
    else if((edge(0)&&$('stage-dialog').open)||edge(1))shift();
  } else {
    padPedal=0;
    padNeedsNeutral=raw>=0.06;
  }
  padButtons=buttons;
}
function choice(action, arg) {
  if (!slot || !x.de_f_action(action, arg ?? 0)) return false;
  slot.events.push(['a',action,arg ?? 0]);saveCheckpoint();
  queue = command = 0;
  if (!status(1)) zeroPedal();
  if (status(1) && (action===1 || action===3)){passShown=true;raceOrigin=action===3?"champ":"map";goView("race");}
  if (action===16) goView("map");
  render();
  return true;
}
function zeroPedal(){throttleKeys.clear();keyPedal=padPedal=0;padNeedsNeutral=true;}
function shift(){
  if(!x||!slot||screenName!=='race'||!status(1))return;
  const phase=frame(0),assists=status(53);
  if(phase===0)command=1;
  else if((phase===1&&!(assists&1)&&frame(9)===0)||(phase===2&&!(assists&2)))command=2;
}
function releaseAll(){zeroPedal();command=0;}
function stagePrompt(active,phase){
  const dialog=$('stage-dialog');
  const open=screenName==='race'&&Boolean(active)&&phase===0;
  if(open&&!dialog.open)dialog.showModal();
  else if(!open&&dialog.open)dialog.close();
}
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
function raceMap(count) {
  const map=$('route-tree'), steps=status(48), current=status(5);
  const available=new Set(Array.from({length:count},(_,i)=>status(3,i)));
  const columns=[[{name:'Départ',label:'',state:'done',kind:'start',y:50}]];
  for(let i=0;i<steps;i++){
    const n=status(49,i), completed=status(54,i);
    columns.push(Array.from({length:n},(_,j)=>{
      const index=i*3+j,id=status(50,index),reward=prizes[status(51,index)];
      return {id,name:'Course '+(i+1)+(n===1?'':'ABC'[j]),label:reward,
        kind:status(51,index)===1?'credits':'cards',y:[[50],[28,72],[17,50,83]][n-1][j],
        state:id===completed?'done':i<current?'skipped':available.has(id)?'open':'locked'};
    }));
  }
  columns.push([{id:status(47),name:'Rival '+status(47),label:'Facultatif',y:50,rival:true,kind:'rival',
    state:status(55)?'done':status(6)?'open':'locked'}]);
  const width=100*columns.length;
  const x=i=>50+i*100;
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  svg.setAttribute('viewBox','0 0 '+width+' 100');
  svg.setAttribute('preserveAspectRatio','none');
  svg.setAttribute('aria-hidden','true');
  svg.classList.add('route-edges');
  for(let i=0;i<columns.length-1;i++){
    columns[i].forEach((from,j)=>columns[i+1].forEach((to,k)=>{
      if(i>0 && i<columns.length-2 && !status(56,(i-1)*9+j*3+k))return;
      const path=document.createElementNS(svg.namespaceURI,'path');
      path.setAttribute('d','M '+x(i)+' '+from.y+' C '+(x(i)+47)+' '+from.y+', '+(x(i+1)-47)+' '+to.y+', '+x(i+1)+' '+to.y);
      path.setAttribute('vector-effect','non-scaling-stroke');
      if(from.id)path.dataset.from=from.id;
      if(to.id)path.dataset.to=to.id;
      if(from.state==='done'&&(to.state==='done'||to.state==='open'))path.classList.add(to.state==='done'?'taken':'reachable');
      svg.append(path);
    }));
  }
  map.replaceChildren(svg);
  map.dataset.columns=columns.length;
  const summary={done:'Terminé',skipped:'Non choisie',locked:'Verrouillé',open:'Disponible'};
  columns.forEach((column,i)=>column.forEach(node=>{
    const el=document.createElement(node.state==='open'?'button':'div');
    el.className='route-node'+(node.rival?' route-rival':'');
    el.dataset.state=node.state;
    el.dataset.kind=node.kind;
    el.style.setProperty('--node-x',x(i)/width*100+'%');
    el.style.setProperty('--node-y',node.y+'%');
    if(node.id)el.dataset.nodeId=String(node.id);
    if(node.rival)el.id='challenge';
    if(node.state==='open'){
      el.type='button';
      if(!node.rival)el.dataset.raceId=String(node.id);
      el.onclick=()=>choice(1,node.id);
    }
    if(node.id)el.setAttribute('aria-label',node.name+' · '+node.label+' · '+summary[node.state]);
    const icon=document.createElementNS(svg.namespaceURI,'svg');icon.classList.add('route-icon');
    icon.setAttribute('viewBox','0 0 24 24');icon.setAttribute('aria-hidden','true');
    const mark=document.createElementNS(svg.namespaceURI,'path');
    mark.setAttribute('d',{
      start:'M8 5l10 7-10 7z',
      rival:'M4 4l15 16m1-16L5 20M4 4v7l7-3m9-4v7l-7-3',
      credits:'M4 8c0-2 3-4 8-4s8 2 8 4-3 4-8 4-8-2-8-4v4c0 2 3 4 8 4s8-2 8-4V8M4 12v4c0 2 3 4 8 4s8-2 8-4v-4',
      cards:'M9 4h10v15H9zM6 7l-3 1 3 13 7-1M12 9h4m-4 4h4',
    }[node.kind]);
    icon.append(mark);
    const name=document.createElement('strong');name.textContent=node.name;
    const detail=document.createElement('span');
    detail.textContent=node.state==='done'&&node.id?'✓ '+node.label:node.label;
    el.append(icon,name);if(node.label)el.append(detail);
    map.append(el);
  }));
}
function screen() {
  const state = status(0), active = status(1), count = status(2);
  const key = [state,active,count,status(3,0),status(3,1),status(3,2),status(5),status(6),status(7),status(8),status(9),status(15),status(17),status(55),status(57),...Array.from({length:6},(_,i)=>status(54,i)),...Array.from({length:10},(_,i)=>status(18+i)),
    ...parts.flatMap((_,i)=>[status(20,i),status(21,i),status(29,i),status(24,i)]),
    ...Array.from({length:14},(_,i)=>status(35+i)), ...Array.from({length:4},(_,i)=>status(38,i)),
    ...Array.from({length:4},(_,i)=>[status(10,i),status(12,i),status(13,i),status(14,i)].join(':'))].join('|');
  if (key === seen) return;
  seen = key;
  chrome();
  raceMap(count);
  const tier=status(44)===2?'E':'F', edition=status(45)===2?'E':'F', medals=status(46);
  const p='Arbre '+tier+' · '+status(5)+' / '+status(48)+' étapes · '+status(17)+' rép.';
  setText('progress',p);setText('hub-progress',p);
  $('rank-log').textContent = medals ?
    'Championnats validés : '+[medals&1?'F':'',medals&2?'E':''].filter(Boolean).join(', ') :
    'Aucun championnat validé.';
  $('edition').textContent = 'Résultats · Championnat '+edition;
  $('edition').hidden = !status(9);
  $('advance').hidden = state!==4 || edition!=='F' || tier!=='F';
  const available=state===0 && !active && status(27) && !status(23);
  $('enter').disabled = !available || status(35)!==1 || Boolean(medals&1);
  $('enter-e').disabled = !available || status(35)!==2;
  $('enter').hidden = tier !== 'F';
  $('heat').hidden = state !== 2 || Boolean(active);
  $('exhaust').disabled = state !== 0 || Boolean(active);
  $('exhaust').value = String(status(15));
  $('reset').disabled = Boolean(active);
  const twoStep=status(57), canTune=state===0&&!active&&!status(23);
  $('two-step-enabled').checked=Boolean(twoStep);
  $('two-step-enabled').disabled=!canTune;
  $('two-step-rpm').max=String(status(58)-100);
  if(twoStep)$('two-step-rpm').value=String(twoStep);
  $('two-step-rpm').disabled=!canTune||!twoStep;
  setText('two-step-value',number(Number($('two-step-rpm').value))+' tr/min');
  standings();
  garage(state === 0 && !active && !status(23));
  const foul = Math.round(frame(13));
  const foulText = ['', 'Faux départ : tu as franchi le faisceau avant le vert.', 'Départ manqué : tu n’as pas lancé la voiture à temps.', 'Passe non terminée : ta voiture n’a pas franchi l’arrivée.'][foul] || 'Passe non terminée.';
  const results = ['', 'Passe gagnée.', 'Passe perdue.', foulText, 'Rival battu.'];
  let message = results[status(8)] || '';
  if (status(7) === 1) message += ' Récompense : 18 crédits de test.';
  if (status(7) === 2 && status(23)) message += ' Choisis une carte de test.';
  if (!status(27) && state === 0) message += ' Auto immobilisée : commande une pièce et travaille à l’atelier en attendant.';
  if (state === 3) message += ' Égalité non résolue : aucun départage arbitraire.';
  if (state === 4) message += edition==='F' ?
    ' Championnat F validé. Tu peux maintenant ouvrir l’arbre E.' :
    ' Championnat E validé. Fin de cet essai, pas de la carrière complète.';
  if (state === 5) {
    setText('loss-reason',foul ? foulText :
      'Ton adversaire a franchi l’arrivée en premier. '+number(frame(7),3)+' s pour toi · '+number(frame(14),3)+' s pour ton adversaire.');
    setText('loss-progress','Arbre '+tier+' · '+status(5)+' / '+status(48)+' étapes terminées');
    if(!titleScreens.has(screenName)&&screenName!=='loss')goView('loss');
  }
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
function drawTrack(player,rival,signal,ambers,phase,rollout){
  const ppm=Math.max(23,Math.min(70,stripWidth*.068));
  const lane=$('lanes'), camera=player+rollout;
  lane.style.setProperty('--road-scroll', (-camera*ppm)+'px');
  lane.style.setProperty('--stands-scroll',(-camera*ppm*.37)+'px');
  lane.style.setProperty('--horizon-scroll',(-camera*ppm*.13)+'px');
  lane.style.setProperty('--car-width', (ppm*4.35)+'px');
  lane.style.setProperty('--rubber-width', (ppm*11)+'px');
  const position=(id,m)=>$(id).style.setProperty('--world', (m*ppm)+'px');
  position('player',0);position('rival',rival-camera);
  position('track-start',3.25-camera);position('start-tree',3.55-camera);position('rubber-start',-5.25-camera);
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
  const assists=status(53), speed=frame(4)*3.6, rpm=frame(2);
  stagePrompt(active,phase);
  const raceScreen=document.querySelector('[data-screen=race]');
  raceScreen.dataset.active=String(active);
  raceScreen.dataset.shiftLocked=String(!active||(phase===1&&Boolean(assists&1))||(phase===2&&Boolean(assists&2)));
  const setNeedle=(id,value,max)=>$(id).setAttribute('transform','rotate('+(-128+256*Math.min(1,Math.max(0,value/max))).toFixed(1)+' 80 77)');
  setNeedle('needle-speed',speed,240);
  setNeedle('needle-rpm',rpm,7000);
  setText('speed',number(speed));
  setText('rpm',number(rpm));
  setText('gear',frame(9)||'N');
  setText('elapsed',number(frame(7),2)+' s');
  // The housings are part of the dashboard. They are dark on stock builds;
  // a future fitted single/three lamp module can use the same RPM telemetry.
  const lampLayout=status(59);
  $('shift-lights').dataset.layout=lampLayout===1?'single':lampLayout===3?'triple':'none';
  $('shift-lights').dataset.level=String(lampLayout&&racing&&frame(9)>0&&rpm>=frame(11)*.9?
    (rpm>=frame(12)?3:rpm>=frame(11)?2:1):0);
  const twoStepLive=slot&&active&&frame(9)===0&&status(57)>0;
  $('launch-limit-hud').hidden=!twoStepLive;
  if(twoStepLive)setText('launch-limit-hud','2-STEP · '+number(status(57))+' tr/min');
  const player=frame(5), rival=frame(6);
  drawTrack(player,rival,frame(13)===1?'red':go?'green':'idle',frame(15),phase,frame(16));
  window.dragCivicRender?.(player+frame(16),rival,status(41));
}
function tick(now) {
  pollController();
  if (!stamp) stamp = now;
  if(screenName==='race'&&(!$('stage-dialog').open||command===1))queue += Math.min(60,now-stamp);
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
const audioKey='drag-engine/audio-v1';
const audioPrefs={enabled:true,master:100,engine:100};
try {
  const saved=JSON.parse(localStorage.getItem(audioKey));
  if(typeof saved?.enabled==='boolean')audioPrefs.enabled=saved.enabled;
  for(const key of ['master','engine'])if(Number.isInteger(saved?.[key])&&saved[key]>=0&&saved[key]<=100)audioPrefs[key]=saved[key];
} catch { /* use defaults if storage is unavailable */ }
const audioMix=()=>[.84*audioPrefs.engine/100,0];
function syncAudio(persist=false){
  if(persist)try{localStorage.setItem(audioKey,JSON.stringify(audioPrefs));}catch{}
  $('audio-enabled').checked=audioPrefs.enabled;
  for(const key of ['master','engine']){
    $('audio-'+key).value=String(audioPrefs[key]);
    setText('audio-'+key+'-value',audioPrefs[key]+' %');
  }
  if(masterGain)masterGain.gain.setTargetAtTime(audioPrefs.enabled?audioPrefs.master/100:0,context.currentTime,.012);
  if(audio)audio.port.postMessage({mix:audioMix()});
}
async function startAudio(event){
  if(!event.isTrusted||!x||!audioPrefs.enabled||soundBusy)return;
  if(audio){
    if(context.state!=='running')context.resume().catch(()=>{});
    return;
  }
  soundBusy=true;
  try {
    context=new AudioContext();
    // Request autoplay unlock inside the trusted input, before any await.
    context.resume().catch(()=>{});
    const inline=$('worklet-source');
    const url=inline?'data:text/javascript;base64,'+inline.textContent.trim():'./audio-worklet.js';
    await context.audioWorklet.addModule(url);
    masterGain=context.createGain();
    masterGain.gain.value=audioPrefs.enabled?audioPrefs.master/100:0;
    audio=new AudioWorkletNode(context,'drag-dsp',{numberOfInputs:0,numberOfOutputs:1,outputChannelCount:[1],
      processorOptions:{module:wasm,civic:true,exhaust:status(15),mix:audioMix()}});
    audio.connect(masterGain).connect(context.destination);
    setText('audio-status','');
    syncAudio();
  } catch {
    if(context)context.close().catch(()=>{});
    context=audio=masterGain=null;
    setText('audio-status','Le son n’a pas démarré. Interagis avec le jeu pour réessayer.');
  } finally {soundBusy=false;}
}
function restartRun(seed) {
  if(!slot||status(1))return;
  slot.seed=seed;slot.events=[['m',2]];passLog=[];passShown=false;
  x.de_f_configure(slot.seed,slot.difficulty,slot.assists);
  saveCheckpoint();releaseAll();seen='';queue=0;
  $('seed').value=String(slot.seed);
  if(audio)audio.port.postMessage({civicExhaust:0,silence:true});
  goView('map');render();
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
    $('race-back').onclick=()=>goView(raceOrigin);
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
    $('stage-dialog').addEventListener('cancel',e=>{e.preventDefault();goView(raceOrigin);});
    syncAudio();
    $('audio-enabled').onchange=e=>{audioPrefs.enabled=e.target.checked;syncAudio(true);startAudio(e);};
    for(const key of ['master','engine'])$('audio-'+key).oninput=e=>{audioPrefs[key]=Number(e.target.value);syncAudio(true);};
    for(const type of ['click','keydown'])window.addEventListener(type,startAudio);
    $('enter').onclick=()=>choice(2,1);
    $('enter-e').onclick=()=>choice(2,2);
    $('advance').onclick=()=>choice(16);
    $('heat').onclick=()=>choice(3);
    $('job').onclick=()=>choice(5);
    $('wait').onclick=()=>choice(11);
    $('refresh').onclick=()=>choice(12);
    $('two-step-enabled').onchange=e=>choice(17,e.target.checked?Number($('two-step-rpm').value):0);
    $('two-step-rpm').oninput=e=>setText('two-step-value',number(Number(e.target.value))+' tr/min');
    $('two-step-rpm').onchange=e=>choice(17,Number(e.target.value));
    $('exhaust').onchange=()=>{if(choice(4,Number($('exhaust').value)) && audio) audio.port.postMessage({civicExhaust:status(15)});};
    $('retry-run').onclick=()=>restartRun(slot.seed);
    $('new-run').onsubmit=e=>{e.preventDefault();restartRun(Number($('seed').value));};
    window.addEventListener('keydown',e=>{
      if(e.code==='Escape'&&(screenName==='create'||screenName==='slots')){e.preventDefault();goView('title');return;}
      if(e.code==='Escape'&&!titleScreens.has(screenName)){
        e.preventDefault();goView(screenName==='race'?raceOrigin:screenName==='map'?'hub':'title');return;
      }
      if(screenName!=='race'||e.altKey||e.ctrlKey||e.metaKey||e.target.closest?.('input,select,textarea,[contenteditable=true]'))return;
      const key=e.key.toLowerCase();
      if(e.code==='ArrowUp'||key==='w'){
        e.preventDefault();if(!e.repeat)throttleKeys.add(e.code);
      }
      if(/^[0-9]$/.test(key)){e.preventDefault();keyPedal=Number(key)/10;}
      if(key==='e'||(e.code==='Space'&&(!e.target.closest?.('button,summary,a')||e.target===$('shift')))){
        e.preventDefault();if(!e.repeat)shift();
      }
    });
    window.addEventListener('keyup',e=>throttleKeys.delete(e.code));
    window.addEventListener('blur',releaseAll);
    document.addEventListener('visibilitychange',()=>{if(document.hidden){releaseAll(); if(audio) audio.port.postMessage({silence:true});}});
    $('load').textContent='Prototype prêt.';
    render(); requestAnimationFrame(tick);
  } catch(e) { $('load').textContent='La simulation n’a pas chargé. Lancez le dossier dist avec un serveur HTTP local.'; console.error(e); }
}
boot();
