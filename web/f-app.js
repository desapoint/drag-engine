const $ = id => document.getElementById(id);
const status = (k, i = 0) => x.de_f_status(k, i);
const frame = k => x.de_f_frame(k);
const rewardCatalog=[
 null,['Mise au point légère','Commune','I','common'],['Réglage fin','Commune','I','common'],
 ['Optimisation moteur','Commune','II','common'],['Cartographie sport','Rare','II','rare'],
 ['Mise au point piste','Rare','II','rare'],['Cartographie compétition','Rare','III','rare'],
 ['Préparation de pointe','Épique','III','epic'],['Préparation maximale','Épique','III','epic'],
 ['Carto agressive','Épique','III','epic'],['Haut régime','Rare','II','rare'],['Rapports courts','Rare','II','rare'],
 ['Pneus départ','Rare','II','rare'],['Pneus route','Commune','I','common'],['Gomme tendre','Épique','III','epic'],
 ['Plaquettes endurance','Rare','II','rare'],['Plaquettes sprint','Rare','II','rare'],['Disques ventilés','Rare','II','rare'],
 ['Kit secours','Rare','II','rare'],
];
let finishView=null,rivalRunoff=null;
let draftFocus=0,resultPhase="slip",blockMode=false,draftBusy=false,draftNotice="";
const names = ['Vous', 'Pilote 1', 'Pilote 2', 'Pilote 3', 'Rival de l’arbre'];
const parts = ['Moteur', 'Boîte', 'Embrayage', 'Pneus', 'Fluides'];
const prizes = ['', 'Crédits', 'Cartes de pièces', 'Crédits + carte','Récompense aléatoire'];
const raceLevels=['','Facile','Normal','Difficile','Extrême'];
const formats = [0,1,2,3].map(d => new Intl.NumberFormat('fr-CA',{minimumFractionDigits:d, maximumFractionDigits:d}));
const number = (n, digits = 0) => formats[digits].format(n);
function setText(id, value) { const el=$(id), v=String(value); if(el.textContent!==v) el.textContent=v; }
let x, wasm, audio, context, masterGain, soundBusy = false, command = 0;
const throttleKeys = new Set();
let keyPedal=0, padPedal=0, padNeedsNeutral=true, padButtons=[false,false,false];
let garageTab='overview',titleSelection=null,saveSelection=null,createSelection=null,titleStick=0,saveStick=0,createStick=0,mapStick=0;
let screenName='title', slot=null, priorScreen='garage', passLog=[], passShown=false, raceOrigin='map';
const titleScreens=new Set(['title','create','slots']);
const difficultyNames=['Facile','Moyen','Difficile'];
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
let deleteSaveTarget=null;
function requestSaveDeletion(item){
  deleteSaveTarget=item;setText('delete-save-name',item.name);
  const dialog=$('delete-save-dialog');dialog.showModal();$('delete-save-cancel').focus({preventScroll:true});
}
function closeSaveDeletion(){deleteSaveTarget=null;if($('delete-save-dialog').open)$('delete-save-dialog').close();}
function confirmSaveDeletion(){
  const item=deleteSaveTarget;if(!item)return;
  try {
    const deleted=window.dragSaves.remove(item);
    if(deleted&&!item.obsolete&&slot?.id===item.id){
      slot=null;passShown=false;passLog=[];queue=0;releaseAll();resetResult();$('resume-session').hidden=true;
      x=new WebAssembly.Instance(wasm).exports;seen='';chrome();
    }
    closeSaveDeletion();listSlots();
    if(!deleted)setText('slots-error','Cette sauvegarde n’existe plus.');
    saveSelection?.refresh();
  } catch {closeSaveDeletion();setText('slots-error','Impossible de supprimer cette sauvegarde.');}
}
const saveTrashIcon='<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5m4-5v5"/></svg>';
function listSlots() {
  const list=$('slots-list');list.replaceChildren();setText('slots-error','');
  try {
    const entries=window.dragSaves.list(),obsolete=window.dragSaves.obsoleteEntries();
    if(!entries.length){
      const empty=document.createElement('div');empty.className='slots-empty';
      empty.innerHTML='<button type="button" class="slots-new"><span class="slot-copy"><strong>Nouvelle sauvegarde</strong></span><span class="slot-chevron" aria-hidden="true">›</span></button>';
      empty.querySelector('button').onclick=()=>goView('create');list.append(empty);
    }
    for(const item of [...entries,...obsolete]){
      const row=document.createElement('div');row.className='slot-row';
      const b=document.createElement(item.obsolete?'div':'button');b.className=item.obsolete?'slot-obsolete':'slot-entry';
      const copy=document.createElement('span');copy.className='slot-copy';
      const name=document.createElement('strong');name.textContent=item.name;copy.append(name);
      const meta=document.createElement('small');meta.textContent=item.obsolete?'Ancienne version · incompatible':difficultyNames[item.difficulty]+' · Aides : '+assistSummary(item.assists);copy.append(meta);b.append(copy);
      if(!item.obsolete){const chevron=document.createElement('span');chevron.className='slot-chevron';chevron.setAttribute('aria-hidden','true');chevron.textContent='›';b.append(chevron);}
      if(!item.obsolete){
        b.type='button';b.onclick=()=>{
          const candidate=new WebAssembly.Instance(wasm).exports;
          if(!window.dragSaves.replay(candidate,item)){setText('slots-error','Impossible d’ouvrir cette sauvegarde avec cette version.');return;}
          x=candidate;openSave(item);
        };
      }
      const remove=document.createElement('button');remove.type='button';remove.className='slot-delete';
      b.id='save-slot-'+list.childElementCount;remove.setAttribute('aria-label','Supprimer la sauvegarde');remove.setAttribute('aria-describedby',b.id);remove.title='Supprimer '+item.name;remove.innerHTML=saveTrashIcon;
      remove.onclick=()=>requestSaveDeletion(item);
      row.append(b,remove);list.append(row);
    }
  } catch {setText('slots-error','Ce navigateur ne permet pas l’accès aux sauvegardes locales.');}
}
let seedCopyTimer=0;
function newRunSeed(){
  try{return crypto.getRandomValues(new Uint32Array(1))[0];}
  catch{return Math.floor(Math.random()*4294967296);}
}
function validateCreateSeed(){
  const input=$('create-seed'),raw=input.value;
  const valid=/^[0-9]{1,10}$/.test(raw)&&Number(raw)<=4294967295;
  input.setCustomValidity(valid?'':'Seed entier entre 0 et 4294967295.');
  return valid;
}
function resetSeedCopy(){clearTimeout(seedCopyTimer);$('copy-create-seed').dataset.copied='false';setText('seed-copy-status','');}
async function copyCreateSeed(){
  const input=$('create-seed');
  if(!validateCreateSeed()){input.reportValidity();return;}
  const seed=String(Number(input.value));
  const fallback=()=>{
    // Older/offline WebViews may not expose navigator.clipboard.
    const prev=document.activeElement,field=document.createElement('textarea');
    field.value=seed;field.setAttribute('readonly','');field.style.cssText='position:fixed;left:0;top:0;opacity:0;pointer-events:none';document.body.append(field);
    field.select();let copied=false;try{copied=document.execCommand('copy');}catch{}field.remove();prev?.focus({preventScroll:true});return copied;
  };
  let copied=false;
  if(navigator.clipboard?.writeText){try{await navigator.clipboard.writeText(seed);copied=true;}catch{copied=fallback();}}
  else copied=fallback();
  resetSeedCopy();
  if(copied){$('copy-create-seed').dataset.copied='true';setText('seed-copy-status','Seed copié.');seedCopyTimer=setTimeout(resetSeedCopy,1800);}
  else{input.focus({preventScroll:true});input.select();setText('seed-copy-status','Copie indisponible. Utilise Ctrl+C.');}
}
function defaultSaveName(){
  try {
    const entries=[...window.dragSaves.list(),...window.dragSaves.obsoleteEntries()];
    const names=new Set(entries.map(s=>s.name.trim().toLocaleLowerCase('fr')));
    let n=entries.length+1;
    while(names.has(('Sauvegarde '+n).toLocaleLowerCase('fr')))n++;
    return 'Sauvegarde '+n;
  }catch{return 'Sauvegarde 1';}
}
function openSave(item) {
  passShown=Boolean(status(1)||status(23)||status(0)===5);raceOrigin=status(0)===2?'champ':'map';
  slot=item;resetPartsUI();garageTab='overview';resetPaintPreview();window.dragCivicPaint?.(window.dragSaves.panelColors(slot));selectGarageTab('overview');resetResult();passLog=[];seen='';queue=0;releaseAll();
  // Old laps use the old dynamics. A pending, not-yet-started pass can switch.
  if(slot.events.findLast(e=>e[0]==='m')?.[1]!==3)slot.events.push(['m',3]);
  x.de_f_launch_model(3);
  $('seed').value=String(item.seed);
  setText('locked-settings',item.name+' · '+difficultyNames[item.difficulty]+' · Aides : '+assistSummary(item.assists)+' (verrouillées)');
  if(audio)audio.port.postMessage({civicExhaust:status(15),silence:true});
  goView(passShown?'race':'garage');render();
}
function chrome() {
  const menu=titleScreens.has(screenName), racing=Boolean(slot&&status(1));
  const full=screenName==='race'||screenName==='map';
  $('session-masthead').hidden=menu||full;
  $('primary-nav').hidden=menu||full;
  $('return-race').hidden=!racing;
  $('map-resume-race').hidden=!racing;
  $('champ-resume-race').hidden=!racing||raceOrigin!=='champ';
}
function goView(view) {
  if(view==='race'&&!passShown) view='map';
  if (!document.querySelector('[data-screen="'+view+'"]')) return;
  const previous=screenName,wasMenu=titleScreens.has(previous);
  if(previous==='map'&&view!=='map'){cancelRouteDrive();hideMapDetail();if($('mystery-dialog').open)$('mystery-dialog').close();}
  if(previous==='garage'&&view!=='garage')window.dragDyno?.leave();
  if(titleScreens.has(view) && !wasMenu){
    priorScreen=screenName;releaseAll();queue=0;
    if(audio) audio.port.postMessage({silence:true});
  }
  if(screenName==='race' && view!=='race'){releaseAll();queue=0;if(audio)audio.port.postMessage({silence:true});}
  if(view!=='race')for(const id of ['stage-dialog','race-result','loss-dialog'])if($(id).open){$(id).close();$(id).classList.remove('route-arrival');}
  screenName=view;
  document.body.dataset.ui=view;
  chrome();
  $('front-end').hidden=!titleScreens.has(view);
  $('resume-session').hidden=!slot;
  if(view==='slots')listSlots();
  if(view==='create'&&previous!=='create'){$('save-name').value=defaultSaveName();$('create-seed').value=String(newRunSeed());validateCreateSeed();resetSeedCopy();setText('create-error','');}
  for (const panel of document.querySelectorAll('[data-screen]')) panel.hidden = panel.dataset.screen !== view;
  for (const b of document.querySelectorAll('.primary [data-view], .setup-link')) {
    if (b.dataset.view === view) b.setAttribute('aria-current','page');
    else b.removeAttribute('aria-current');
  }
  if(view==='garage'){if(previous==='map')garageTab='overview';selectGarageTab(garageTab);refreshGaragePaint();}
  if(view==='market'&&previous!=='market'){partUi.marketView='market';partUi.category='all';partUi.filter='all';partUi.selected=null;partUi.key='';}
  if(view==='market'||view==='garage')refreshPartsScreen();
  window.scrollTo(0,0);
  if(view==='create'||view==='slots') $(view+'-title').focus({preventScroll:true});
  if(view==='slots')saveSelection?.enter(titleSelection?.mode()||'pointer');
  if(view==='create')createSelection?.enter(previous==='slots'?(saveSelection?.mode()||'pointer'):(titleSelection?.mode()||'pointer'));
  if(view==='title'){if(previous==='slots')titleSelection?.setMode(saveSelection?.mode()||'pointer');if(previous==='create')titleSelection?.setMode(createSelection?.mode()||'pointer');titleSelection?.enter(previous==='create'?'open-create':previous==='slots'?'open-slots':null);}
}
let stamp = 0, queue = 0, seen = '', lastPhase = '', lastSoundTick = 0;

function pedal(){return throttleKeys.size?1:Math.max(keyPedal,padPedal);}
function pollController(){
  let pad;const controllerView=screenName;
  try{pad=Array.from(navigator.getGamepads?.()??[]).find(p=>p?.connected&&p.mapping==='standard');}catch{}
  const buttons=[0,5,1,14,15,2,3].map(i=>Boolean(pad?.buttons[i]?.pressed));
  const edge=i=>buttons[i]&&!padButtons[i];
  const raw=Math.min(1,Math.max(0,pad?.buttons[7]?.value||0));
  const axis=pad?.axes?.[1]||0,stick=axis<-.55?-1:axis>.55?1:Math.abs(axis)<.3?0:Math.sign(axis)*Math.abs(titleStick);
  if(controllerView==='title'&&document.hasFocus()){
    const direction=pad?.buttons[12]?.pressed?-1:pad?.buttons[13]?.pressed?1:stick;
    if(direction&&direction!==titleStick)titleSelection?.step(direction,'controller');
    if(edge(0))titleSelection?.confirm('controller');
    titleStick=direction;
  }else titleStick=0;
  if(controllerView==='slots'&&document.hasFocus()){
    const h=pad?.axes?.[0]||0,v=pad?.axes?.[1]||0;
    const direction=pad?.buttons[12]?.pressed||v<-.55?-1:pad?.buttons[13]?.pressed||v>.55?1:pad?.buttons[14]?.pressed||h<-.55?-2:pad?.buttons[15]?.pressed||h>.55?2:0;
    if($('delete-save-dialog').open){
      if(edge(2))closeSaveDeletion();
      else if(direction&&direction!==saveStick){(direction<0?$('delete-save-cancel'):$('delete-save-confirm')).focus({preventScroll:true});}
      else if(edge(0)){const target=document.activeElement;if(target===$('delete-save-confirm')||target===$('delete-save-cancel'))target.click();}
    }else{
      if(edge(2)){saveSelection?.setMode('controller');goView('title');}
      else if(direction&&direction!==saveStick){if(Math.abs(direction)===2)saveSelection?.side(direction,'controller');else saveSelection?.step(direction,'controller');}
      else if(edge(0))saveSelection?.confirm('controller');
    }
    saveStick=direction;
  }else saveStick=0;
  if(controllerView==='create'&&document.hasFocus()){
    const h=pad?.axes?.[0]||0,v=pad?.axes?.[1]||0;
    const direction=pad?.buttons[12]?.pressed||v<-.55?-1:pad?.buttons[13]?.pressed||v>.55?1:pad?.buttons[14]?.pressed||h<-.55?-2:pad?.buttons[15]?.pressed||h>.55?2:0;
    if(edge(2)){createSelection?.setMode('controller');goView('title');}
    else if(direction&&direction!==createStick)createSelection?.step(direction<0?-1:1);
    else if(edge(0))createSelection?.confirm();
    createStick=direction;
  }else createStick=0;
  if(controllerView==='map'&&document.hasFocus()){
    const h=pad?.axes?.[0]||0,v=pad?.axes?.[1]||0;
    const direction=pad?.buttons[12]?.pressed||v<-.55?-1:pad?.buttons[13]?.pressed||v>.55?1:pad?.buttons[14]?.pressed||h<-.55?-2:pad?.buttons[15]?.pressed||h>.55?2:0;
    if($('mystery-dialog').open){if(edge(0)||edge(2))$('mystery-dialog').close();}
    else if(edge(2))goView('garage');
    else if(direction&&direction!==mapStick)stepMapSelection(direction);
    else if(edge(0)){
      const el=document.activeElement;
      if(el?.closest('[data-screen=map]')&&el.matches('button:not(:disabled)'))el.click();
      else if(!el?.closest('[data-screen=map]'))stepMapSelection(2);
    }
    mapStick=direction;
  }else mapStick=0;
  if(controllerView==='race'&&document.hasFocus()){
    if(raw<0.06)padNeedsNeutral=false;
    padPedal=padNeedsNeutral||raw<0.06?0:raw;
    if($('loss-dialog').open){
      if(edge(0))restartRun(slot.seed);
    } else if($('race-result').open){
      if(resultPhase==='draft'){
        if(edge(3)||edge(4))stepReward(edge(3)?-1:1);
        if(edge(0))activateReward(draftFocus);
        if(edge(2)&&blockMode)toggleBlock();
        if(edge(5))toggleBlock();
        if(edge(6))rerollReward();
      } else if(edge(0)||edge(2)&&!status(23)) continueResult();
    } else if(edge(2))leaveTrack();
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
  if (status(1) && (action===1 || action===3)){
    passShown=true;raceOrigin=action===3?'champ':'map';resetResult();goView('race');
  }
  if (action===16) goView("map");
  render();
  return true;
}
function zeroPedal(){throttleKeys.clear();keyPedal=padPedal=0;padNeedsNeutral=true;}
function shift(){
  if(!x||!slot||screenName!=='race'||!status(1)||$('race-result').open||$('loss-dialog').open)return;
  const phase=frame(0),assists=status(53);
  if(phase===0)command=1;
  else if((phase===1&&!(assists&1)&&frame(9)===0)||(phase===2&&!(assists&2)))command=2;
}
function releaseAll(){zeroPedal();command=0;}
function stagePrompt(active,phase){
  const dialog=$('stage-dialog');
  const open=screenName==='race'&&Boolean(active)&&phase===0;
  if(open&&!dialog.open)dialog.showModal();
  else if(!open&&dialog.open){dialog.close();dialog.classList.remove('route-arrival');}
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
function mysteryRewardText(award){
  return award===3?'Kit secours complet':award===4?status(142,2)+' crédits':award===1||award===2?status(142,award-1)+' crédits':'';
}
function completeMapNode(node){
  if(node.kind!=='mystery')return choice(1,node.id);
  if(!choice(34,node.id))return false;
  const award=status(141,node.id),dialog=$('mystery-dialog');
  dialog.dataset.rewardTier=award>=3?'jackpot':award===2?'normal':'modest';
  setText('mystery-tier',award>=3?'JACKPOT':award===2?'RÉCOMPENSE':'PETIT BUTIN');
  setText('mystery-reward',mysteryRewardText(award));
  setText('mystery-message',award===3?'Ajouté à ton inventaire. Répare entièrement la voiture quand tu le souhaites.':'Ajoutés à ton solde.');
  dialog.querySelector('.mystery-gift').dataset.kind=award===3?'kit':'credits';
  dialog.showModal();$('mystery-continue').focus({preventScroll:true});return true;
}
let mapDetailNode=null;
function hideMapDetail(){
  if(mapDetailNode){mapDetailNode.removeAttribute('aria-describedby');mapDetailNode.removeAttribute('data-map-focus');}
  mapDetailNode=null;$('map-node-detail').hidden=true;
}
function showMapDetail(el,node,summary,focus=false){
  if(screenName!=='map'||routeDrive||node.kind==='start')return;
  hideMapDetail();mapDetailNode=el;
  if(focus)el.dataset.mapFocus='true';
  const tip=$('map-node-detail'),rank='FEDCBAS'[Math.max(0,status(44)-1)]||'F';
  tip.querySelector('strong').textContent=node.name;
  tip.querySelector('span').textContent='Rang '+rank+' · '+summary.toUpperCase()+' · '+(node.kind==='mystery'?'SANS COURSE':raceLevels[node.level].toUpperCase());
  const common='Quart de mile · ';
  tip.querySelector('p').textContent=node.kind==='mystery'?(node.state==='done'?'Butin : '+mysteryRewardText(status(141,node.id)):'Récompense aléatoire. Avance une étape, sans course ni temps de jeu.') :common+(node.rival?
    'Termine le parcours. Accessible après les étapes ou avec assez de réputation. Défaite : fin de run.':
    node.kind==='challenge'?'Défi facultatif, rival plus rapide. Récompense : crédits + carte.':
    node.kind==='credits'?'Crédits en cas de victoire.':'Choix de cartes après la victoire.');
  tip.hidden=false;
  el.setAttribute('aria-describedby','map-node-detail');
  positionMapDetail();
}
function positionMapDetail(){
  const el=mapDetailNode,tip=$('map-node-detail');
  if(!el||tip.hidden)return;
  const r=el.getBoundingClientRect(),box=tip.getBoundingClientRect();
  if(!el.isConnected||r.right<=0||r.left>=innerWidth||r.bottom<=0||r.top>=innerHeight){hideMapDetail();return;}
  const left=Math.max(12,Math.min(innerWidth-box.width-12,(r.left+r.right-box.width)/2));
  const top=r.top-box.height-9>=12?r.top-box.height-9:Math.min(innerHeight-box.height-12,r.bottom+9);
  tip.style.left=left+'px';tip.style.top=Math.max(12,top)+'px';
}
function stepMapSelection(direction){
  if(screenName!=='map'||routeDrive)return;
  const items=[...document.querySelectorAll('[data-screen=map] button:not(:disabled),#route-tree .route-node[tabindex="0"]')].filter(e=>e.getClientRects().length);
  const current=document.activeElement;
  const center=e=>{const r=e.getBoundingClientRect();return{x:(r.left+r.right)/2,y:(r.top+r.bottom)/2}};
  if(!items.includes(current)){
    const first=items.find(e=>e.matches('.route-node[data-state=open]'))||items[0];first?.focus({preventScroll:true});if(first===mapDetailNode)first.dataset.mapFocus='true';return;
  }
  const a=center(current),horizontal=Math.abs(direction)===2,sign=Math.sign(direction);
  const candidates=items.filter(e=>e!==current).map(e=>{
    const b=center(e),primary=(horizontal?b.x-a.x:b.y-a.y)*sign,secondary=Math.abs(horizontal?b.y-a.y:b.x-a.x);
    return {e,primary,score:primary+secondary*2.4};
  }).filter(c=>c.primary>8).sort((a,b)=>a.score-b.score);
  candidates[0]?.e.scrollIntoView({block:'nearest',inline:'nearest'});
  candidates[0]?.e.focus({preventScroll:true});
  if(candidates[0]?.e===mapDetailNode)mapDetailNode.dataset.mapFocus='true';
}
let routeDrive=null;
function cancelRouteDrive(){
  const drive=routeDrive;if(!drive)return;
  routeDrive=null;
  drive.resize.disconnect();drive.animation.cancel();drive.viewport.remove();drive.target.classList.remove('route-destination');
  if(drive.temporary)drive.edge.remove();else drive.edge.classList.remove('route-driving');
  drive.map.removeAttribute('aria-busy');
}
function beginMapRace(node,target){
  if(routeDrive||screenName!=='map'||!target.isConnected)return;
  hideMapDetail();
  if(matchMedia('(prefers-reduced-motion: reduce)').matches||!Element.prototype.animate){completeMapNode(node);return;}
  const carSprite=window.dragCivicRouteCar?.(status(41));
  if(!carSprite){completeMapNode(node);return;}
  const map=$('route-tree'), layer=map.querySelector('.route-edges'), column=status(5);
  const origin=column?map.querySelector('[data-node-id="'+status(54,column-1)+'"]'):map.querySelector('[data-kind=start]');
  if(!origin||!layer){completeMapNode(node);return;}
  const norm=(el,k)=>parseFloat(el.style.getPropertyValue('--node-'+k));
  const ax=norm(origin,'x'),ay=norm(origin,'y'),bx=norm(target,'x'),by=norm(target,'y');
  let edge=[...layer.querySelectorAll('path[data-to]')].find(e=>e.dataset.to===String(node.id)&&
    e.dataset.from===origin.dataset.nodeId);
  const temporary=!edge;
  if(temporary&&node.rival){completeMapNode(node);return;}
  if(temporary){
    edge=document.createElementNS(layer.namespaceURI,'path');
    const width=layer.viewBox.baseVal.width;
    edge.setAttribute('d','M '+ax*width/100+' '+ay+' L '+bx*width/100+' '+by);
    edge.setAttribute('vector-effect','non-scaling-stroke');
    layer.append(edge); // Legacy/nonstandard origin without an ordinary stage edge.
  }
  const marker=document.createElement('div');
  marker.className='route-car';marker.setAttribute('aria-hidden','true');
  const viewport=document.createElement('div');
  viewport.className='route-motion-viewport';viewport.setAttribute('aria-hidden','true');
  marker.append(carSprite);viewport.append(marker);
  map.append(viewport);map.setAttribute('aria-busy','true');
  edge.classList.add('route-driving');target.classList.add('route-destination');
  const orient=()=>{
    const matrix=edge.getScreenCTM();
    const end=edge.getTotalLength();
    if(!matrix||!end)return 0;
    const startPoint=edge.getPointAtLength(0).matrixTransform(matrix);
    const endPoint=edge.getPointAtLength(end).matrixTransform(matrix);
    const dx=endPoint.x-startPoint.x,dy=endPoint.y-startPoint.y;
    marker.style.setProperty('--route-heading',Math.atan2(dy,dx)*180/Math.PI+'deg');
    return Math.hypot(dx,dy);
  };
  const span=orient(), resize=new ResizeObserver(orient);resize.observe(map);
  // Animate a compositor transform on a map-sized layer. Percentages use
  // the map as their reference, so both endpoints stay attached on resize.
  const at=(x,y)=>'translate3d('+x+'%,'+y+'%,0)';
  const end=at(bx,by);
  const animation=marker.animate([
    {transform:at(ax,ay),opacity:0,easing:'cubic-bezier(.38,.04,.39,1)'},
    {opacity:1,offset:.15},
    {opacity:1,offset:.75},
    {transform:end,opacity:0,offset:.88},
    {transform:end,opacity:0},
  ],{duration:Math.round(Math.max(550,Math.min(920,465+span*.93))),fill:'both'});
  const drive={map,animation,viewport,edge,temporary,target,resize};routeDrive=drive;
  animation.finished.then(()=>{
    if(routeDrive!==drive)return;
    cancelRouteDrive();
    if(screenName==='map'&&target.isConnected){
      if(node.kind==='mystery'){completeMapNode(node);return;}
      const dialog=$('stage-dialog');
      dialog.classList.add('route-arrival');
      if(!completeMapNode(node))dialog.classList.remove('route-arrival');
    }
  }).catch(()=>{});
}
function raceMap(count) {
  cancelRouteDrive();hideMapDetail();
  const map=$('route-tree'), steps=status(48), current=status(5);
  const available=new Set(Array.from({length:count},(_,i)=>status(3,i)));
  const columns=[[{name:'Départ',label:'',state:'done',kind:'start',y:50}]];
  for(let i=0;i<steps;i++){
    const n=status(49,i), completed=status(54,i);
    columns.push(Array.from({length:n},(_,j)=>{
      const index=i*4+j,id=status(64,index),rewardKind=status(65,index),level=status(139,index);
      return {id,name:(rewardKind===4?'Mystère ':rewardKind===3?'Défi ':'Course ')+(i+1)+(n===1?'':'ABCD'[j]),label:prizes[rewardKind],level,
        kind:rewardKind===4?'mystery':rewardKind===3?'challenge':rewardKind===1?'credits':'cards',y:[[50],[32,68],[14,50,86],[14,38,62,86]][n-1][j],
        state:id===completed?'done':i<current?'skipped':available.has(id)?'open':'locked'};
    }));
  }
  columns.push([{id:status(47),name:'Rival '+status(47),label:'Fin du parcours',level:3,y:50,rival:true,kind:'rival',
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
      if(i>0 && i<columns.length-2 && !status(66,(i-1)*16+j*4+k))return;
      const path=document.createElementNS(svg.namespaceURI,'path');
      path.setAttribute('d','M '+x(i)+' '+from.y+' L '+x(i+1)+' '+to.y);
      path.setAttribute('vector-effect','non-scaling-stroke');
      if(from.id)path.dataset.from=from.id;
      if(to.id)path.dataset.to=to.id;
      if(from.state==='done'&&(to.state==='done'||to.state==='open'))path.classList.add(to.state==='done'?'taken':'reachable');
      svg.append(path);
    }));
  }
  map.replaceChildren(svg);
  map.dataset.columns=columns.length;
  map.dataset.routeModel=status(67);
  const summary={done:'Terminé',skipped:'Non choisie',locked:'Verrouillé',open:'Disponible'};
  columns.forEach((column,i)=>column.forEach(node=>{
    const el=document.createElement(node.state==='open'?'button':'div');
    el.className='route-node'+(node.rival?' route-rival':'');
    el.dataset.state=node.state;
    el.dataset.kind=node.kind;
    el.dataset.column=i;
    if(node.level)el.dataset.routeLevel=node.level;
    el.style.setProperty('--node-x',x(i)/width*100+'%');
    el.style.setProperty('--node-y',node.y+'%');
    if(node.id)el.dataset.nodeId=String(node.id);
    if(node.rival)el.id='challenge';
    if(node.state==='open'){
      el.type='button';
      if(node.kind==='mystery')el.dataset.mysteryId=String(node.id);
      else if(!node.rival)el.dataset.raceId=String(node.id);
      el.onclick=()=>beginMapRace(node,el);
    }
    if(node.id)el.setAttribute('aria-label',node.name+' · '+node.label+' · '+(node.kind==='mystery'?'Sans course':raceLevels[node.level])+' · '+summary[node.state]+(node.kind==='challenge'?' · Adversaire plus rapide':''));
    if(node.kind!=='start'){
      if(node.state!=='open'){el.tabIndex=0;el.setAttribute('role','group');}
      el.addEventListener('pointerenter',()=>showMapDetail(el,node,summary[node.state]));
      el.addEventListener('pointerleave',()=>{if(mapDetailNode===el&&el.dataset.mapFocus!=='true')hideMapDetail();});
      el.addEventListener('focus',()=>showMapDetail(el,node,summary[node.state],el.matches(':focus-visible')||mapStick!==0));
      el.addEventListener('blur',hideMapDetail);
    }
    const icon=document.createElementNS(svg.namespaceURI,'svg');icon.classList.add('route-icon');
    icon.setAttribute('viewBox','0 0 24 24');icon.setAttribute('aria-hidden','true');
    const mark=document.createElementNS(svg.namespaceURI,'path');
    mark.setAttribute('d',{
      start:'M8 5l10 7-10 7z',
      rival:'M4 4l15 16m1-16L5 20M4 4v7l7-3m9-4v7l-7-3',
      challenge:'M12 2l9 5v10l-9 5-9-5V7zM13 5l-5 8h4l-1 6 5-8h-4z',
      mystery:'M4 10h16v10H4zM3 6h18v4H3zM12 6v14M12 6C5 7 4 1 8 2c2 0 4 4 4 4Zm0 0c7 1 8-5 4-4-2 0-4 4-4 4Z',
      credits:'M4 8c0-2 3-4 8-4s8 2 8 4-3 4-8 4-8-2-8-4v4c0 2 3 4 8 4s8-2 8-4V8M4 12v4c0 2 3 4 8 4s8-2 8-4v-4',
      cards:'M9 4h10v15H9zM6 7l-3 1 3 13 7-1M12 9h4m-4 4h4',
    }[node.kind]);
    icon.append(mark);
    const name=document.createElement('strong');name.textContent=node.name;
    const detail=document.createElement('span');
    detail.textContent=node.state==='done'&&node.id?'✓ '+node.label:node.label;
    detail.className='route-reward';el.append(icon,name);if(node.label)el.append(detail);
    if(node.level){
      const badge=document.createElement('span');badge.className='route-level';
      badge.textContent=raceLevels[node.level];el.append(badge);
    }
    map.append(el);
  }));
}
function resetResult(){
  finishView=null;rivalRunoff=null;
  window.dragCivicRaceMotion?.reset();
  $('race-result').classList.remove('finish-receipt');
  $('finish-board').hidden=true;
  resetRaceGap();
  dressTireMarks();
  draftFocus=0;resultPhase='slip';blockMode=false;draftBusy=false;draftNotice='';
}
function timingRows(){
  const rows=[['Réaction','s'],['60 pi','s'],['330 pi','s'],['660 pi','s'],['1 000 pi','s'],
    ['1 320 pi · E.T.','s'],['Trappe · 660 pi',speedUnits()],['Trappe · 1 320 pi',speedUnits()],['Total depuis le vert','s']];
  const tbody=$('slip-rows');tbody.replaceChildren();
  rows.forEach(([label,unit],i)=>{
    const tr=tbody.insertRow();
    if(i===5)tr.className='slip-et';
    const th=document.createElement('th');th.scope='row';th.textContent=label;tr.append(th);
    for(let lane=0;lane<2;lane++){
      const value=status(8)?x.de_f_slip(i,lane):-1;
      tr.insertCell().textContent=value<0?'—':number(unit==='s'?value:speedValue(value),unit==='s'?3:1)+' '+unit;
    }
  });
}
function rewardOffer(){return Array.from({length:status(23)},(_,i)=>status(24,i));}
function rewardRank(n){return n?'FEDCBAS'[n-1]??'—':'—';}
function cardIcon(id){
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  svg.setAttribute('viewBox','0 0 48 48');svg.setAttribute('aria-hidden','true');
  const path=document.createElementNS(svg.namespaceURI,'path');
  const paths=[
    'M8 31a16 16 0 1 1 32 0H8z M15 27l-3-1 M18 18l-2-3 M24 16v-4 M30 26l7-8 M14 36h20',
    'M24 6a18 18 0 1 0 0 36 18 18 0 0 0 0-36Zm0 10a8 8 0 1 0 0 16 8 8 0 0 0 0-16Z',
    'M24 7a17 17 0 1 0 0 34 17 17 0 0 0 0-34Zm0 11a6 6 0 1 0 0 12 6 6 0 0 0 0-12ZM13 18h3m16-3h3m-3 20h3m-21-4h3',
    'M6 16h36v23H6z M17 16v-6h14v6 M24 21v13m-6-6h12',
  ];
  path.setAttribute('d',paths[id===18?3:id>=15?2:id>=12?1:0]);
  svg.append(path);return svg;
}
const stat=(id,key)=>x.de_f_vehicle_stat(id,key);
function fullCarStats(table,after=null){
  const value=(id,key)=>{
    if((key===11&&!status(74,3))||(key===12&&!status(74,2)))return -1;
    if(key==='hot')return stat(id,5)*(1-stat(id,7)*clamp01((.8-.32)/.67));
    return stat(id,key);
  };
  const groups=[
    ['Classe',[['Rang',0,rewardRank,0]]],
    ['Moteur',[['Couple',1,v=>number(v)+' % réf.',1],['Régime max.',2,v=>number(v)+' tr/min',0],['Rapports',15,v=>number(v)+' % réf.',0]]],
    ['Motricité',[['Patinage',3,v=>number(v)+' %',-1]]],
    ['Freinage',[['Freins froids',5,v=>number(v,2)+' m/s²',1],['Freins chauds','hot',v=>number(v,2)+' m/s²',1],
      ['Refroidissement',8,v=>number(v*100)+' % réf.',1]]],
    ['Usure / passe',[['Pneus',9,v=>number(v)+' pts',-1],['Embrayage',10,v=>number(v)+' pts',-1],
      ['Moteur',13,v=>number(v)+' pts',-1],['Boîte',14,v=>number(v)+' pts',-1]]],
    ['Condition',[['Pneus',11,v=>number(v)+' %',1],['Embrayage',12,v=>number(v)+' %',1],['Kits secours',16,number,1]]],
  ];
  const body=table.tBodies[0];body.replaceChildren();
  for(const [group,rows] of groups){
    const heading=document.createElement('th');heading.colSpan=after===null?2:3;heading.textContent=group;
    body.insertRow().append(heading);
    for(const [label,key,format,direction] of rows){
      const tr=body.insertRow(),a=value(0,key),b=after===null?a:value(after,key);
      const th=document.createElement('th');th.scope='row';th.textContent=label;tr.append(th);
      tr.insertCell().textContent=a<0?'—':format(a);
      if(after!==null){
        const cell=tr.insertCell();cell.textContent=b<0?'—':format(b);
        if(cell.textContent!==tr.cells[1].textContent){
          if(direction)cell.className=(b-a)*direction>0?'better':'worse';
          else cell.className='changed-value';
        }
      }
    }
  }
}
function rewardPreview(){
  const info=rewardCatalog[draftFocus];
  if(!info)return;
  $('reward-preview').dataset.rarity=info[3];
  setText('preview-title',info[0]);
  fullCarStats($('preview-stats'),draftFocus);
  for(const b of $('cards').querySelectorAll('[data-reward-id]'))b.setAttribute('aria-pressed',String(Number(b.dataset.rewardId)===draftFocus));
}
function previewReward(id,focus=false){
  if(!rewardOffer().includes(id))return;
  if(id!==draftFocus){draftFocus=id;rewardPreview();}
  if(focus)$('cards').querySelector('[data-reward-id="'+id+'"]')?.focus();
}
function stepReward(delta){
  if(resultPhase!=='draft'||draftBusy)return;
  const offer=rewardOffer();if(!offer.length)return;
  previewReward(offer[(offer.indexOf(draftFocus)+delta+offer.length)%offer.length],true);
}
const draftReduced=()=>matchMedia('(prefers-reduced-motion: reduce)').matches;
function draftControls(){
  const count=rewardOffer().length;
  $('draft-reroll').disabled=!status(26)||blockMode||draftBusy;
  $('draft-block').disabled=count<=1||!status(25)||draftBusy;
  $('draft-block').setAttribute('aria-pressed',String(blockMode));
  $('reward-area').classList.toggle('blocking',blockMode);
  setText('draft-quotas',status(26)+' relance(s) · '+status(25)+' blocage(s)');
  setText('reward-message',blockMode?'Choisis la carte à bloquer. Elle ne revient pas cette run.':draftNotice);
}
function renderRewardOffer(){
  const offer=rewardOffer(),cards=$('cards'),returnFocus=cards.contains(document.activeElement);
  const show=resultPhase==='draft'&&offer.length;
  $('reward-area').hidden=!show;
  $('race-result').classList.toggle('with-draft',Boolean(show));
  if(show)$('race-result').classList.remove('finish-receipt');
  $('race-result').setAttribute('aria-labelledby',show?'draft-title':'result-title');
  $('slip-feed').hidden=Boolean(show);
  $('result-continue').hidden=Boolean(show);
  setText('result-continue',status(8)===4?'Arbre suivant':'Continuer');
  $('race-result').scrollTop=show&&returnFocus?$('race-result').scrollTop:0;
  if(!show){cards.replaceChildren();return;}
  if(!offer.includes(draftFocus))draftFocus=offer[0];
  cards.style.setProperty('--offer-count',offer.length);
  cards.replaceChildren();
  for(const [i,id] of offer.entries()){
    const [name,rarity,level,key]=rewardCatalog[id];
    const slot=document.createElement('div');slot.className='reward-slot';slot.dataset.rarity=key;
    slot.dataset.id=String(id);
    const fanIndex=i-(offer.length-1)/2;
    slot.style.setProperty('--tilt',fanIndex*7+'deg');
    slot.style.setProperty('--drop',Math.abs(fanIndex)*15+'px');
    const choose=document.createElement('button');choose.type='button';choose.className='reward-pick';choose.dataset.rewardId=String(id);
    const top=document.createElement('span');top.className='reward-card-grade';top.textContent=rarity+' · '+level;
    const art=document.createElement('span');art.className='reward-card-art';art.append(cardIcon(id));
    const title=document.createElement('strong');title.textContent=name;
    choose.append(top,art,title);
    choose.onpointerenter=choose.onfocus=()=>{if(!draftBusy)previewReward(id);};
    choose.onclick=()=>activateReward(id);
    slot.append(choose);cards.append(slot);
  }
  draftControls();rewardPreview();
  if(returnFocus)previewReward(draftFocus,true);
}
function activateReward(id){
  if(resultPhase!=='draft'||draftBusy||!rewardOffer().includes(id))return;
  if(blockMode){blockReward(id);return;}
  if(choice(8,id))goView(raceOrigin);
}
function toggleBlock(){
  if(resultPhase!=='draft'||draftBusy||!status(25)||rewardOffer().length<2)return;
  blockMode=!blockMode;draftNotice='';draftControls();
  if(blockMode)previewReward(draftFocus,true);
}
async function blockReward(id){
  const slot=$('cards').querySelector('[data-id="'+id+'"]');
  if(!slot)return;
  draftBusy=true;slot.classList.add('discarding');draftControls();
  if(!draftReduced())await slot.animate([{translate:'0 0',opacity:1},{translate:'0 -112vh',rotate:'-18deg',opacity:0}],
    {duration:335,easing:'cubic-bezier(.32,.04,.64,.4)',fill:'forwards'}).finished.catch(()=>{});
  if(resultPhase!=='draft'||!$('race-result').open)return;
  const remaining=new Map([...$('cards').children].filter(n=>n!==slot).map(n=>[n.dataset.id,n.getBoundingClientRect().left]));
  blockMode=false;draftNotice=rewardCatalog[id][0]+' bloquée pour cette run.';
  if(!choice(9,id)){slot.classList.remove('discarding');slot.getAnimations().forEach(a=>a.cancel());}
  if(!draftReduced())await Promise.all([...$('cards').children].map(n=>{
    const from=remaining.get(n.dataset.id);if(from==null)return null;
    return n.animate([{translate:(from-n.getBoundingClientRect().left)+'px 0'},{translate:'0 0'}],{duration:240,easing:'ease-out'}).finished.catch(()=>{});
  }));
  draftBusy=false;draftControls();previewReward(draftFocus,true);
}
function rerollReward(){
  if(resultPhase!=='draft'||blockMode||draftBusy||!status(26))return;
  draftNotice='Nouvelle sélection.';
  if(choice(10,0))previewReward(draftFocus,true);
}
function runoffText(){
  if(!status(133)||frame(13))return '';
  const flags=status(126),notes=[];
  if(flags&8){
    notes.push('Entrée dans le bac de gravier à '+number(speedValue(status(129)/10))+' '+speedUnits()+'.');
    const tires=status(127),chassis=status(128);
    if(tires||chassis)notes.push('Dégâts observés : '+[tires?'pneus −'+tires+' pts':'',chassis?'châssis −'+chassis+' pts':''].filter(Boolean).join(', ')+'.');
  }else if(flags&1)notes.push('Repère dépassé, arrêt sur la piste. Aucun dégât de sortie.');
  if(flags&4)notes.push('Pédale spongieuse pendant le freinage.');
  else if(flags&2)notes.push('Freinage affaibli à chaud.');
  return notes.join(' ');
}
function pulseResult(){
  const dialog=$('race-result');
  const runoff=runoffText();setText('runoff-note',runoff);$('runoff-note').hidden=!runoff;
  const show=screenName==='race'&&passShown&&!status(1)&&resultPhase!=='loss'&&Boolean(status(8))&&
    (finishView?finishView.done:status(0)!==5);
  dialog.classList.toggle('finish-receipt',Boolean(finishView&&resultPhase==='slip'));
  if(show&&!dialog.open){
    dialog.showModal();$('result-continue').focus();
  } else if(!show&&dialog.open)dialog.close();
}
function pulseLoss(){
  const dialog=$('loss-dialog');
  const runoff=runoffText();setText('loss-runoff-note',runoff);$('loss-runoff-note').hidden=!runoff;
  const show=screenName==='race'&&status(0)===5&&(!finishView||resultPhase==='loss');
  if(show&&!dialog.open){
    releaseAll();
    if(audio)audio.port.postMessage({silence:true});
    dialog.showModal();$('loss-title').focus({preventScroll:true});
  } else if(!show&&dialog.open)dialog.close();
}
function leaveTrack(){
  if(finishView&&!finishView.done){
    for(let i=0;i<7200&&!finishView.done;i++)advanceFinish(1/120);
    render();return;
  }
  goView(raceOrigin);
}
function continueResult(){
  if(!$('race-result').open)return;
  if(status(0)===5){resultPhase='loss';pulseResult();pulseLoss();return;}
  if(status(23)){
    if(resultPhase==='slip'){resultPhase='draft';renderRewardOffer();previewReward(draftFocus,true);}
    return;
  }
  goView(raceOrigin);
}
function screen() {
  const state = status(0), active = status(1), count = status(2);
  const key = [state,active,count,status(3,0),status(3,1),status(3,2),status(3,3),status(5),status(6),status(7),status(8),status(9),status(15),status(17),status(55),status(135),status(137),status(138),status(57),status(60),status(68),status(69),status(70),status(71),status(73),...Array.from({length:3},(_,i)=>status(72,i)),...parts.map((_,i)=>status(74,i)),...rewardOffer(),...Array.from({length:6},(_,i)=>status(54,i)),...Array.from({length:10},(_,i)=>status(18+i)),
    ...parts.flatMap((_,i)=>[status(20,i),status(21,i),status(29,i),status(24,i)]),...Array.from({length:status(100)},(_,i)=>[status(101,i),status(103,i)]),status(104,0),status(104,1),status(106,0),status(106,1),status(117),status(107),status(126),status(130),status(131),
    ...Array.from({length:14},(_,i)=>status(35+i)), ...Array.from({length:4},(_,i)=>status(38,i)),
    ...Array.from({length:4},(_,i)=>[status(10,i),status(12,i),status(13,i),status(14,i)].join(':'))].join('|');
  if (key === seen) return;
  seen = key;
  chrome();
  raceMap(count);
  const tier=status(44)===2?'E':'F', edition=status(45)===2?'E':'F', medals=status(46);
  const p='Arbre '+tier+' #'+status(135)+' · '+status(5)+' / '+status(48)+' étapes · '+status(17)+' rép.';
  setText('progress','Rang '+tier);setText('run-progress',p);
  const rankPicker=$('map-rank'),highest=status(137),pref=status(138);
  const rankBusy=state!==0||Boolean(active)||Boolean(status(23));
  for(const button of rankPicker.querySelectorAll('[data-rank-pref]')){
    const rank=Number(button.dataset.rankPref);
    button.disabled=rankBusy||(rank!==0&&rank>=highest);
    button.setAttribute('aria-pressed',String(rank===pref));
    button.title=rank===0?'Auto : sélection seedée après une victoire contre un rival':
      rank===highest?'Rang maximum : accessible en mode Auto':
      rank>highest?'Rang non débloqué':'Revenir au rang '+button.textContent.trim();
  }
  $('rank-log').textContent = medals ?
    'Championnats validés : '+[medals&1?'F':'',medals&2?'E':''].filter(Boolean).join(', ') :
    'Aucun championnat validé.';
  $('edition').textContent = 'Résultats · Championnat '+edition;
  $('edition').hidden = !status(9);
  $('advance').hidden = state!==4;
  setText('advance',status(137)<2?'Ouvrir l’arbre E':'Revenir aux parcours');
  const available=state===0 && !active && status(27) && !status(23);
  $('enter').disabled = !available || status(35)!==1 || Boolean(medals&1);
  $('enter-e').disabled = !available || status(35)!==2 || Boolean(medals&2);
  $('enter').hidden = Boolean(medals&1);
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
  repairKit('champ-repair-kit',state===2&&!active);
  const foul = Math.round(frame(13));
  const foulText = ['', 'Faux départ : ta voiture a bougé avant le vert.', 'Départ manqué : tu n’as pas lancé la voiture à temps.', 'Passe non terminée : ta voiture n’a pas franchi l’arrivée.'][foul] || 'Passe non terminée.';
  const results = ['', 'Passe gagnée.', 'Passe perdue.', foulText, 'Rival battu. Nouvel arbre disponible.'];
  let message = results[status(8)] || '';
  if (status(7) === 1) message += ' Récompense : 18 crédits de test.';
  if (status(7) === 3) message += ' Défi réussi : '+status(136)+' crédits et une carte.';

  if (!status(27) && state === 0) message += ' Auto immobilisée : consulte le diagnostic au garage.';
  if (state === 3) message += ' Égalité non résolue : aucun départage arbitraire.';
  if (state === 4) message += status(137)<2 ?
    ' Championnat '+edition+' validé. Tu peux maintenant ouvrir l’arbre E.' :
    ' Championnat '+edition+' validé. Tu peux reprendre les parcours.';
  if (state === 5) {
    setText('loss-reason',foul ? foulText :
      'Ton adversaire a franchi l’arrivée en premier. '+number(frame(7),3)+' s pour toi · '+number(frame(14),3)+' s pour ton adversaire.');
    setText('loss-progress','Arbre '+tier+' #'+status(135)+' · '+status(5)+' / '+status(48)+' étapes terminées');
  }
  if (state === 0 && status(9) && status(8)) message += ' Le championnat ne termine pas la run.';
  const titles=['Passe terminée','Passe gagnée','Passe perdue','Passe invalide','Rival battu'];
  setText('result-title',titles[status(8)]||titles[0]);
  timingRows();
  setText('result',message.trim());
  renderRewardOffer();
}
function repairKit(id,usable){
  const panel=$(id);
  if(!panel)return;
  const kits=status(69);
  panel.hidden=!kits;
  panel.replaceChildren();
  if(!kits)return;
  const summary=document.createElement('div');
  const title=document.createElement('b');title.textContent='Kits secours · '+kits;
  const detail=document.createElement('small');detail.textContent='Tout à 100 % · 0 crédit · 0 temps';
  summary.append(title,detail);
  const use=document.createElement('button');use.type='button';use.textContent='Restaurer';
  use.disabled=!usable||!status(125);
  use.onclick=()=>choice(19,0);
  panel.append(summary,use);
}
const paintPanels=['Pare-chocs arrière','Coque','Porte','Bas de caisse','Aile avant','Capot','Pare-chocs avant','Aileron'];
const swatchColors=[['Sarcelle','#22b4b6'],['Orange','#e07543'],['Sable','#b3a26b'],['Mauve','#a786dc'],['Argent','#d7e1ea']];
let selectedPaintPanel=null,hoveredPaintPanel=null,focusedPaintPanel=null,paintInput='focus',paintArtKey='';
function resetPaintPreview(){
  selectedPaintPanel=hoveredPaintPanel=focusedPaintPanel=null;paintInput='focus';
  garageArtKey=paintArtKey='';
}
function paintEditable(){
  return !!slot&&window.dragSaves.canPaintPanels(slot)&&status(0)===0&&!status(1)&&!status(23);
}
const garageButtons=()=>[...document.querySelectorAll('[data-garage-tab]')];
function selectGarageTab(name,event){
  const buttons=garageButtons();
  if(!buttons.some(b=>b.dataset.garageTab===name))return;
  if(garageTab==='paint'&&name!=='paint'){
    hoveredPaintPanel=focusedPaintPanel=null;
  }
  if(name==='parts'&&garageTab!=='parts'){partUi.category='all';partUi.filter='all';partUi.selected=null;partUi.key='';}
  garageTab=name;
  for(const b of buttons){
    const selected=b.dataset.garageTab===name;
    b.setAttribute('aria-selected',selected?'true':'false');
    b.tabIndex=selected?0:-1;
    const pane=$(b.getAttribute('aria-controls'));
    if(pane)pane.hidden=!selected;
  }
  if(garageTab==='dyno'&&screenName==='garage'&&!document.hidden)window.dragDyno?.enter(event);
  else window.dragDyno?.leave();
  refreshGaragePaint();
  if(name==='parts')refreshPartsScreen();
}
let garageArtKey='';
function refreshGaragePaint(){
  if(!slot||!x||screenName!=='garage')return;
  const trim=status(41),paint=window.dragSaves.panelColors(slot)[trim];
  const editable=paintEditable();
  const transient=paintInput==='pointer'?(hoveredPaintPanel??focusedPaintPanel):(focusedPaintPanel??hoveredPaintPanel);
  const highlighted=garageTab==='paint'?(transient??selectedPaintPanel):null;
  for(const b of document.querySelectorAll('[data-paint-panel][data-paint-color]')){
    b.setAttribute('aria-pressed',String(paint[Number(b.dataset.paintPanel)]===Number(b.dataset.paintColor)));
    b.disabled=!editable;
  }
  for(const row of document.querySelectorAll('[data-paint-row]')){
    const index=Number(row.dataset.paintRow),button=row.querySelector('.garage-panel-name');
    row.classList.toggle('is-highlighted',index===highlighted);
    button.setAttribute('aria-pressed',String(index===selectedPaintPanel));
  }
  const caption=$('garage-paint-caption'),statusText=$('garage-paint-status');
  if(caption)caption.textContent=highlighted===null?'Aperçu par panneau':paintPanels[highlighted]+' · '+swatchColors[paint[highlighted]][0];
  const message=!window.dragSaves.canPaintPanels(slot)?'Peinture créée dans une version plus récente.':!editable?'Peinture indisponible pendant une épreuve.':'';
  if(statusText&&statusText.textContent!==message)statusText.textContent=message;

  const baseKey=[slot.id,trim,...paint].join(':');
  const vehicle=$('garage-vehicle-art'),preview=$('garage-paint-art');
  if(baseKey!==garageArtKey){
    const sprite=window.dragCivicRouteCar?.(trim);
    if(!sprite)return;
    const src=sprite.toDataURL();
    if(vehicle)vehicle.src=src;
    if(preview)preview.src=src;
    garageArtKey=baseKey;
    paintArtKey=baseKey;
  }
  const previewKey=highlighted===null?baseKey:baseKey+':panel:'+highlighted;
  if(preview&&previewKey!==paintArtKey){
    const sprite=highlighted===null?null:window.dragCivicPanelPreview?.(trim,highlighted);
    if(highlighted!==null&&!sprite)return;
    preview.src=sprite?sprite.toDataURL():vehicle.src;
    paintArtKey=previewKey;
  }
}
function bindPaintPanels(){
  const list=$('garage-paint-panels');
  paintPanels.forEach((name,index)=>{
    const row=document.createElement('div');
    row.dataset.paintRow=String(index);
    row.className='garage-swatches';
    row.setAttribute('role','group');row.setAttribute('aria-label',name);
    const label=document.createElement('button');
    label.type='button';label.className='garage-panel-name';
    label.textContent=name;label.setAttribute('aria-pressed','false');
    label.onclick=()=>{
      selectedPaintPanel=selectedPaintPanel===index?null:index;
      refreshGaragePaint();
    };
    const swatches=document.createElement('div');swatches.className='garage-swatch-row';
    swatchColors.forEach(([color,hex],pick)=>{
      const b=document.createElement('button');
      b.type='button';b.className='garage-swatch';b.dataset.paintPanel=String(index);b.dataset.paintColor=String(pick);
      b.style.setProperty('--paint',hex);b.title=color;
      b.setAttribute('aria-label',name+' : '+color);b.setAttribute('aria-pressed','false');
      b.onclick=()=>{
        if(!paintEditable())return;
        selectedPaintPanel=index;
        if(window.dragSaves.setPanelColor(slot,status(41),index,pick)){
          window.dragCivicPaint?.(window.dragSaves.panelColors(slot));
          saveCheckpoint();
        }
        refreshGaragePaint();
      };
      swatches.append(b);
    });
    row.onpointerenter=e=>{if(e.pointerType==='touch')return;paintInput='pointer';hoveredPaintPanel=index;refreshGaragePaint();};
    row.onpointerleave=()=>{if(hoveredPaintPanel===index){hoveredPaintPanel=null;refreshGaragePaint();}};
    row.addEventListener('focusin',()=>{paintInput='focus';focusedPaintPanel=index;refreshGaragePaint();});
    row.addEventListener('focusout',e=>{
      if(focusedPaintPanel===index&&!row.contains(e.relatedTarget)){focusedPaintPanel=null;refreshGaragePaint();}
    });
    row.append(label,swatches);list.append(row);
  });
  window.addEventListener('drag-civic-art-ready',refreshGaragePaint);
}
function bindGarage(){
  const buttons=garageButtons();
  for(const [i,b] of buttons.entries()){
    b.onclick=e=>selectGarageTab(b.dataset.garageTab,e);
    b.onkeydown=e=>{
      if(!['ArrowLeft','ArrowRight','Home','End'].includes(e.key))return;
      e.preventDefault();
      const j=e.key==='Home'?0:e.key==='End'?buttons.length-1:(i+(e.key==='ArrowLeft'?-1:1)+buttons.length)%buttons.length;
      selectGarageTab(buttons[j].dataset.garageTab,e);buttons[j].focus();
    };
  }
  bindPaintPanels();
  $('garage-open-diag').onclick=e=>{selectGarageTab('diagnostic',e);$('garage-tab-diagnostic').focus();};
  $('diag-maintenance').onclick=e=>{selectGarageTab('maintenance',e);$('garage-tab-maintenance').focus();};
  $('diag-findings').tabIndex=-1;
  selectGarageTab('overview');
}
const diagObserved=[
  'Aucun symptôme notable rapporté.',
  'Comportement dégradé signalé.',
  'Véhicule immobilisé.',
];
const diagCatalog=[
  ['Inspection des pneus','Vérifier l’état des surfaces de roulement.',
    'Aucun écart notable sur la bande de roulement.','Usure de la bande de roulement observée.'],
  ['Contrôle de la réponse moteur','Comparer la réponse du moteur à la référence d’atelier.',
    'Réponse moteur dans la plage attendue.','La réponse moteur est sous la référence. La cause de l’écart n’est pas identifiée.'],
  ['Contrôle de transmission du couple','Isoler la perte de transmission lors d’un essai statique.',
    'Aucune perte anormale mesurée dans ce contrôle.','Perte de transmission mesurée au niveau de l’embrayage.'],
];
function diagnostics() {
  const symptom=diagObserved[status(71)]||diagObserved[0];
  setText('diag-observed',symptom);setText('garage-observed',symptom);
  const panel=$('diag-tests'),oldFocus=panel.contains(document.activeElement)?document.activeElement.dataset.test:null;
  panel.replaceChildren();
  const enabled=Boolean(status(73)),day=status(30);
  diagCatalog.forEach(([title,method,ok,issue],i)=>{
    const result=status(72,i);
    const row=document.createElement('div');row.className='garage-diag-test';
    const copy=document.createElement('div'),heading=document.createElement('h4');heading.textContent=title;
    const description=document.createElement('p');description.textContent=method;
    copy.append(heading,description);
    if(result){
      const readout=document.createElement('small');readout.dataset.testResult=String(i);
      readout.textContent=result===2?issue:ok;copy.append(readout);
    }
    const test=document.createElement('button');test.type='button';test.dataset.test=String(i);
    test.textContent=result?'Mesuré':'Tester · '+status(75,i)+'/'+day+' j';
    test.disabled=!enabled||Boolean(result);
    test.onclick=()=>{if(choice(21,i))$('diag-findings').focus({preventScroll:true});};
    row.append(copy,test);panel.append(row);
  });
  const brakeRow=document.createElement('div');brakeRow.className='garage-diag-test';
  const brakeCopy=document.createElement('div'),brakeTitle=document.createElement('h4'),brakeInfo=document.createElement('p');
  brakeTitle.textContent='Inspection des freins';brakeInfo.textContent='Contrôler l’état des surfaces de freinage.';
  brakeCopy.append(brakeTitle,brakeInfo);
  const thermal=document.createElement('small');thermal.dataset.brakeThermal=String(status(130));
  thermal.textContent=status(130)===2?'Freins très chauds. Laisse refroidir avant la prochaine passe.':status(130)===1?'Freins encore chauds.':'Freins refroidis.';
  brakeCopy.append(thermal);
  const brakesKnown=Boolean(status(117)),brakeHealth=status(106,1);
  if(brakesKnown){const readout=document.createElement('small');readout.textContent='État mesuré : '+brakeHealth+' %.';brakeCopy.append(readout);}
  const brakeTest=document.createElement('button');brakeTest.type='button';brakeTest.dataset.test='brakes';
  brakeTest.disabled=!enabled||brakesKnown;brakeTest.textContent=brakesKnown?'Mesuré':'Tester · '+status(124)+'/'+day+' j';
  brakeTest.onclick=()=>{if(choice(31,0))$('diag-findings').focus({preventScroll:true});};
  brakeRow.append(brakeCopy,brakeTest);panel.append(brakeRow);
  if(oldFocus!==null)panel.querySelector('[data-test="'+oldFocus+'"]:enabled')?.focus({preventScroll:true});
  const confirmed=status(72,2)===2;
  const incomplete=status(72,0)===2||status(72,1)===2;
  const brakeIssue=brakesKnown&&brakeHealth<100;
  const tested=brakesKnown||diagCatalog.some((_,i)=>status(72,i)>0);
  setText('diag-findings',confirmed?'Embrayage en cause. Tu peux choisir de le remplacer dans Entretien. D’autres défauts ne sont pas exclus.':
    brakeIssue?'Usure des freins constatée lors du contrôle. Consulte l’entretien pour choisir un remplacement.':incomplete?'Un écart a été observé. Aucune pièce à remplacer n’a été confirmée.':
    tested?'Les contrôles effectués n’ont pas confirmé de pièce à remplacer.':'Aucune cause confirmée. Choisis un contrôle.');
  $('diag-maintenance').hidden=!(confirmed||brakeIssue);
}
function garage(free) {
  const make = (parent, label, op, arg, disabled = false) => {
    const b = document.createElement('button');
    b.type = 'button'; b.textContent = label; b.disabled = disabled;
    b.onclick = () => choice(op, arg); parent.append(b);
  };
  const credits = status(18), time = status(19), day = status(30);
  $('budget').textContent = credits + ' crédits · Jour ' + (1 + Math.floor(time/day)) + ' · ' + (time % day) + '/' + day;
  const label = status(41) ? 'Civic EK bricolée' : 'Civic EK d’origine';
  $('rating').textContent=label+' · Rang '+rewardRank(status(35));
  diagnostics();
  fullCarStats($('garage-stats'));
  for(const id of ['garage-repair-kit','garage-maint-repair-kit'])
    repairKit(id,free||status(0)===2&&!status(1)&&!status(23));
  if($('garage-vehicle-rating'))setText('garage-vehicle-rating',label+' · Rang '+rewardRank(status(35)));
  const health=$('garage-overview-health');
  if(health){
    health.replaceChildren();
    for(const i of [0,2,3,6]){
      const row=document.createElement('div');row.className='garage-health-row';
      const name=document.createElement('span');name.textContent=i===6?'Freins':parts[i];
      const meter=document.createElement('meter');meter.min=0;meter.max=100;meter.setAttribute('aria-label',i===6?'Freins':parts[i]);
      const known=Boolean(i===6?status(117):status(74,i)), condition=i===6?status(106,1):status(20,i);
      if(known)meter.value=condition;else meter.hidden=true;
      const value=document.createElement('span');value.textContent=known?condition+' %':'Non mesuré';
      row.append(name,meter,value);health.append(row);
    }
  }
  const summary=$('garage-quick-stats')?.tBodies[0];
  if(summary){
    summary.replaceChildren();
    for(const [name,value] of [['Rang',rewardRank(status(35))],['Couple',number(stat(0,1),0)+' % réf.'],['Régime max.',number(status(58))+' tr/min'],['Patinage',stat(0,3)<0?'—':number(stat(0,3))+' %'],['Température des freins',status(130)===2?'Très chauds':status(130)===1?'Chauds':'Refroidis'],['Freins froids',status(117)?number(stat(0,5),2)+' m/s²':'Non mesuré']]){
      const tr=summary.insertRow(),th=document.createElement('th');th.scope='row';th.textContent=name;tr.append(th);tr.insertCell().textContent=value;
    }
  }
  const select = $('cars'); select.replaceChildren();
  for(const [i,name] of ['D’origine','Bricolée'].entries()){
    if(i===1&&!status(40))continue;
    const selected=i===status(41),btn=document.createElement('button');
    btn.type='button';btn.className='garage-car-option';btn.setAttribute('aria-pressed',String(selected));
    btn.disabled=!free||selected;btn.onclick=()=>choice(14,i);
    const title=document.createElement('strong');title.textContent='Civic EK · '+name;
    const mark=document.createElement('small');mark.textContent=selected?'Voiture active':'Choisir cette voiture';
    btn.append(title,mark);select.append(btn);
  }
  refreshGaragePaint();
  refreshPartsScreen();
  ($('job-label')||$('job')).textContent = 'Contrat · +' + status(32) + ' cr · ' + status(31) + '/' + day + ' j';
  $('job').disabled = !free||!status(70);
  $('wait').disabled = !free;
  if($('job-hint'))setText('job-hint',status(70)?'Contrat disponible':status(432)?'Nouveau contrat demain':'Nouveau contrat après une passe');
  const body = $('parts').tBodies[0]; body.replaceChildren();
  [...parts,'Freins'].forEach((part,i)=>{
    if(i===3||i===5){
      const cat=i===5?6:3,current=installedRolling(cat),tr=body.insertRow();
      const usable=inventoryParts().filter(p=>p.rolling&&p.where==='spare'&&p.cat===cat&&isCompatible(p)&&p.health>0);
      const due=Math.min(...rollingOrders().filter(p=>p.cat===cat).map(p=>p.due));
      for(const label of [part,partHealth(current),usable.length+(Number.isFinite(due)?' · arrive dans '+due+'/'+day+' j':'')])tr.insertCell().textContent=label;
      const actions=tr.insertCell();
      make(actions,'Commander ('+status(111,current.kind)+' cr)',28,current.kind,!free||credits<status(111,current.kind));
      make(actions,'Express ('+status(112,current.kind)+' cr)',28,256+current.kind,!free||credits<status(112,current.kind));
      if(i===5&&!status(117))make(actions,'Contrôler',31,0,!free);
      const manage=document.createElement('button');manage.type='button';manage.textContent='Inventaire';manage.onclick=()=>{selectGarageTab('parts');partUi.category=String(cat);partUi.filter='all';partUi.key='';refreshPartsScreen();};actions.append(manage);
      if(i===3&&status(43)&&!status(1))for(const spare of usable)make(actions,'Aux puits · '+spare.name,spare.legacy?15:30,spare.legacy?3:spare.id);
      return;
    }
    const tr=body.insertRow(), legacyDue=status(29,i), stock=status(21,i), realCount=i===2?Array.from({length:status(80)},(_,j)=>status(82,j)!==3&&status(83,j)>0?1:0).reduce((a,b)=>a+b,0):0, realDue=i===2?Array.from({length:status(86)},(_,j)=>status(88,j)).filter(t=>t>0):[], due=Math.min(...[legacyDue,...realDue].filter(t=>t>0));
    for(const text of [part,status(74,i)?status(20,i)+' %':'Non mesuré',(stock+realCount)+(Number.isFinite(due) ? ' · arrive dans '+due+'/'+day+' j' : '')])
      tr.insertCell().textContent=text;
    const actions=tr.insertCell();
    make(actions,'Commander ('+status(22,i)+' cr)',6,i,!free||credits<status(22,i));
    make(actions,'Express ('+status(28,i)+' cr)',6,256+i,!free||credits<status(28,i));
    if(i!==2||stock||!realCount)make(actions,'Installer',i===2?23:7,i===2?0:i,!free||!stock);
    if(i===2){const manage=document.createElement('button');manage.type='button';manage.textContent='Inventaire';manage.onclick=()=>{selectGarageTab('parts');partUi.category='2';partUi.filter='all';partUi.key='';refreshPartsScreen();};actions.append(manage);}
    if (i === 4 && status(43) && !status(1)) make(actions,'Aux puits',15,i,!stock);
  });
  if(status(131)<100){
    const row=body.insertRow();row.dataset.chassis='true';
    for(const item of ['Châssis (sortie de piste)',status(131)+' %','Atelier'])row.insertCell().textContent=item;
    make(row.insertCell(),'Réparer · '+status(132)+' cr',32,0,!free||credits<status(132));
  }
}
// A presentation preference, independent of save and race simulation.
const cockpitPrefKey='drag-engine/cockpit-v1';
const cockpitLayouts=new Set(['civic','compact']);
function setCockpit(layout,persist=false){
  const chosen=cockpitLayouts.has(layout)?layout:'civic';
  document.body.dataset.cockpit=chosen;
  $('cockpit-layout').value=chosen;
  if(persist)try{localStorage.setItem(cockpitPrefKey,chosen);}catch{}
}
let savedCockpit;
try{savedCockpit=localStorage.getItem(cockpitPrefKey);}catch{}
setCockpit(savedCockpit);
$('cockpit-layout').onchange=e=>setCockpit(e.target.value,true);

// Optional fitted channels: the simulation must explicitly advertise a sensor
// (bit 0 boost, bit 1 fuel, bit 2 coolant) and supply a finite live value.
const optionalInstruments=[
  {channel:0,label:'Boost',unit:'psi',min:0,max:25},
  {channel:1,label:'Carburant',unit:'%',min:0,max:100},
  {channel:2,label:'Liquide de refroid.',unit:'°C',min:40,max:140},
];
function updateAuxInstrument(mask,read){
  const option=optionalInstruments.find(o=>mask&(1<<o.channel));
  const value=option?read(option.channel):NaN;
  const hidden=!Number.isFinite(value);
  if($('aux-gauge').hidden!==hidden)$('aux-gauge').hidden=hidden;
  if(!Number.isFinite(value))return;
  const pos=Math.max(0,Math.min(1,(value-option.min)/(option.max-option.min)));
  $('aux-needle').setAttribute('transform','rotate('+(-90+180*pos).toFixed(1)+' 44 36)');
  const boost=window.dragDyno.units(raceUnits).boost;
  setText('aux-name',option.label);setText('aux-value',option.channel===0?number(value*boost.scale,boost.label==='kPa'?0:2)+' '+boost.label:number(value,0)+' '+option.unit);
}
const stripEnd=402.336;
// Compare crossing times at the latest metre reached by both cars.
const gapTraces=[0,1].map(()=>({time:new Float64Array(Math.floor(stripEnd)+1),metres:0,position:0,elapsed:0}));
function resetRaceGap(){
  for(const trace of gapTraces){trace.metres=0;trace.position=0;trace.elapsed=0;}
}
function recordGap(){
  if(!frame(1))return;
  const elapsed=frame(7);
  [frame(5),frame(6)].forEach((position,i)=>{
    const trace=gapTraces[i],jump=position-trace.position;
    if(jump>0){
      for(let m=trace.metres+1,last=Math.min(trace.time.length-1,Math.floor(position));m<=last;m++){
        trace.time[m]=trace.elapsed+(elapsed-trace.elapsed)*(m-trace.position)/jump;
        trace.metres=m;
      }
    }
    trace.position=position;trace.elapsed=elapsed;
  });
}
function gapText(){
  if(frame(13))return '—';
  const [player,rival]=gapTraces,m=Math.min(player.metres,rival.metres);
  let delta=m?player.time[m]-rival.time[m]:null;
  if(!status(1)&&[1,2,4].includes(status(8))){
    const a=x.de_f_slip(8,0),b=x.de_f_slip(8,1);
    if(a>=0&&b>=0)delta=a-b;
  }
  if(delta===null)return '—';
  const rounded=Math.round(Math.abs(delta)*10)/10;
  return (rounded?(delta<0?'−':'+'):'')+number(rounded,1)+' s';
}
const unitKey='drag-engine/race-units-v1';
let raceUnits={distance:'metric',speed:'kmh',torque:'nm',power:'hp',boost:'psi'};
try{
  const stored=JSON.parse(localStorage.getItem(unitKey));
  if(['metric','miles','feet'].includes(stored?.distance))raceUnits.distance=stored.distance;
  if(['kmh','mph'].includes(stored?.speed))raceUnits.speed=stored.speed;
  if(['nm','lbft'].includes(stored?.torque))raceUnits.torque=stored.torque;
  if(['hp','kw','ps'].includes(stored?.power))raceUnits.power=stored.power;
  if(['psi','bar','kpa'].includes(stored?.boost))raceUnits.boost=stored.boost;
}catch{}
const speedUnits=()=>raceUnits.speed==='mph'?'mph':'km/h';
const speedValue=ms=>ms*(raceUnits.speed==='mph'?3600/1609.344:3.6);
function distanceValue(meters,finish=false){
  if(raceUnits.distance==='miles'){
    const mi=meters/1609.344;
    const fraction=finish&&[[.125,'⅛'],[.25,'¼'],[.5,'½'],[.75,'¾'],[1,'1']].find(([n])=>Math.abs(mi-n)<.00001);
    return (fraction?fraction[1]:meters===0?'0':number(mi,3))+' mi';
  }
  return raceUnits.distance==='feet'?number(meters/.3048)+' pi':number(meters,finish?1:0)+' m';
}
function syncRaceUnits(){
  $('distance-units').value=raceUnits.distance;
  $('speed-units').value=raceUnits.speed;
  for(const key of ['torque','power','boost'])$(key+'-units').value=raceUnits[key];
  window.dragDyno?.refreshUnits?.();
  setText('track-length',distanceValue(stripEnd,true));
  setText('speed-unit',speedUnits());
  document.querySelectorAll('.dial-speed svg text').forEach((e,i)=>e.textContent=i*(raceUnits.speed==='mph'?25:40));
}
const smoke=$('tire-smoke'), smokeCtx=smoke.getContext('2d');
const vapor=document.createElement('canvas');vapor.width=vapor.height=48;
const vaporCtx=vapor.getContext('2d'), plume=vaporCtx.createRadialGradient(24,24,2,24,24,24);
plume.addColorStop(0,'#d0d8d9c4');plume.addColorStop(.45,'#d5dcdf65');plume.addColorStop(1,'#bcc8d000');
vaporCtx.fillStyle=plume;vaporCtx.fillRect(0,0,48,48);
const motion=matchMedia('(prefers-reduced-motion: reduce)');
let puffs=[],puffClock=0,puffAxle=0,lastCam=0,worldMoved=0;
function tractionSlip(){
  return frame(9)>0&&status(1)?Math.min(1,frame(17)*Math.min(1,pedal()*1.5)):0;
}
function raceFeedback(dt){
  const running=screenName==='race'&&status(1)&&!document.hidden;
  const shift=Math.min(.05,Math.max(0,dt));
  const slip=running&&!motion.matches?tractionSlip():0;
  if(!running||motion.matches){puffs=[];puffClock=0;puffAxle=0;}
  if(!slip&&!puffs.length){
    if(smoke.dataset.active==='true'){smokeCtx.clearRect(0,0,smoke.width,smoke.height);smoke.dataset.active='false';}
    worldMoved=0;return;
  }
  const lane=$('lanes').getBoundingClientRect(),car=$('player').querySelector('canvas')?.getBoundingClientRect();
  const contacts=window.dragCivicRaceMotion?.contacts(car)??[];
  const w=Math.ceil(lane.width/2),h=Math.ceil(lane.height/2);
  if(!w||!h)return;
  if(smoke.width!==w||smoke.height!==h){smoke.width=w;smoke.height=h;puffs=[];}
  smoke.dataset.active='true';
  // Older puffs stay on the asphalt as the camera chases the car.
  // New puffs start at the actual driven-tire contact, not the rear
  // hard-coded fraction or the bottom of the sprite box.
  for(const p of puffs)p.x-=worldMoved/2;
  puffClock=contacts.length?puffClock+shift*slip*70:0;
  while(contacts.length&&puffClock>=1&&puffs.length<65){
    puffClock--;
    const contact=contacts[puffAxle++%contacts.length];
    puffs.push({x:(contact.x-lane.left)/2,y:(contact.y-lane.top)/2,
      age:0,life:.38+Math.random()*.42,size:3+car.width*.014,
      dx:-6-Math.random()*13,dy:-6-Math.random()*12,alpha:.22+slip*.38});
  }
  puffClock=Math.min(1,puffClock);
  smokeCtx.clearRect(0,0,w,h);
  puffs=puffs.filter(p=>p.age<p.life);
  for(const p of puffs){
    p.age+=shift;p.x+=p.dx*shift;p.y+=p.dy*shift;
    const ease=p.age/p.life,r=p.size*(1+ease*2);
    smokeCtx.globalAlpha=p.alpha*Math.max(0,1-ease);
    smokeCtx.drawImage(vapor,p.x-r,p.y-r,r*2,r*2);
  }
  smokeCtx.globalAlpha=1;worldMoved=0;
}

// Visual dressing only: the same save and race entry reproduce this rubber pattern.
function dressTireMarks(){
  const entries=(slot?.events??[]).filter(e=>e[0]==='a'&&(e[1]===1||e[1]===3));
  let seed=((slot?.seed??0)^Math.imul(entries.length+1,0x9e3779b1)^Math.imul(entries.at(-1)?.[2]??0,0x45d9f3b))>>>0;
  const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296;};
  $('rubber-start').querySelectorAll('i').forEach((e,i)=>{
    e.style.setProperty('--mark-span',(1.1+random()*(i>1?2.8:2.4)).toFixed(3));
    e.style.setProperty('--mark-start',(random()*.34).toFixed(3));
    e.style.setProperty('--mark-strength',(.36+random()*.31).toFixed(3));
    e.style.setProperty('--mark-angle',(-.7+random()*1.4).toFixed(2)+'deg');
    e.style.setProperty('--mark-break',(33+random()*50).toFixed(1)+'%');
  });
}
const asphaltAggregate=(()=> {
  let seed=42447;const rand=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296);
  const w=320,h=192,colors=['#191f23','#929a90','#b0b3a9','#263238'], stones=Array.from({length:4},()=>[]);
  for(let i=0;i<8400;i++){
    const x=Math.floor(rand()*w),y=Math.floor(rand()*h);
    const n=rand(),dx=n>.92?2:n>.55?1.3:.72,dy=.42+rand()*.82;
    const row=stones[Math.floor(rand()*4)];
    row.push('M'+x+' '+y+'l'+dx+' -.15 '+(-dx*.15).toFixed(2)+' '+dy.toFixed(2)+' '+(-dx*.85).toFixed(2)+' .1Z');
  }
  const svg='<svg xmlns="http://www.w3.org/2000/svg" width="320" height="192">'+stones.map((p,i)=>'<path fill="'+colors[i]+'" opacity="'+[.55,.37,.32,.42][i]+'" d="'+p.join('')+'"/>').join('')+'</svg>';
  return 'url("data:image/svg+xml;base64,'+btoa(svg)+'")';
})();
$('lanes').style.setProperty('--asphalt-aggregate',asphaltAggregate);
// Rival presentation-only runoff. The player follows canonical Rust samples.
const finishBoardM=stripEnd+198;
const clamp01=v=>Math.max(0,Math.min(1,v));
const paperEdges=[
  '100% 98.75%,97% 100%,94% 98.75%,91% 100%,88% 98.75%,85% 100%,82% 98.75%,79% 100%,76% 98.75%,73% 100%,70% 98.75%,67% 100%,64% 98.75%,61% 100%,58% 98.75%,55% 100%,52% 98.75%,49% 100%,46% 98.75%,43% 100%,40% 98.75%,37% 100%,34% 98.75%,31% 100%,28% 98.75%,25% 100%,22% 98.75%,19% 100%,16% 98.75%,13% 100%,10% 98.75%,7% 100%,4% 98.75%,0 100%',
  '100% 97%,88% 98%,74% 98%,60% 99%,44% 98.5%,32% 99%,17% 99%,0 100%',
  '100% 96%,95% 98.7%,88% 100%,66% 99.4%,49% 100%,23% 99.2%,7% 100%,0 98.8%',
  '100% 99%,90% 99.6%,83% 97.8%,74% 100%,59% 98.3%,50% 99.8%,41% 98.8%,32% 100%,20% 97.6%,12% 99.9%,5% 98.3%,0 100%',
];
const segmentNames=['abcdef','bc','abdeg','abcdg','bcfg','acdfg','acdefg','abc','abcdefg','abcdfg'];
const segmentPaths=['M4 1h12l2 2-2 2H4L2 3z','m17 6 2-2v11l-2 2-2-2V8z','m17 21 2-2v11l-2 2-2-2v-7z','m4 31h12l2 2-2 2H4l-2-2z','m2 19 2 2v9l-2 2-2-2v-9z','m2 4 2 2v9l-2 2-2-2V6z','m4 16h12l2 2-2 2H4l-2-2z'];
function boardDigits(id,value){
  const el=$(id);
  if(el.dataset.digits===value)return;
  el.dataset.digits=value;
  el.replaceChildren(...[...value].map(char=>{
    const ns='http://www.w3.org/2000/svg';
    const svg=document.createElementNS(ns,'svg');
    svg.setAttribute('viewBox',char==='.'?'0 0 6 36':'0 0 20 36');
    svg.classList.toggle('decimal',char==='.');
    const lit=segmentNames[Number(char)]??(char==='-'?'g':'');
    if(char==='.'){
      const dot=document.createElementNS(ns,'rect');dot.setAttribute('x','1');dot.setAttribute('y','30');
      dot.setAttribute('width','4');dot.setAttribute('height','5');dot.classList.add('lit');svg.append(dot);
    } else segmentPaths.forEach((d,i)=>{
      const p=document.createElementNS(ns,'path');p.setAttribute('d',d);
      p.classList.toggle('lit',lit.includes('abcdefg'[i]));svg.append(p);
    });
    return svg;
  }));
}
function drawFinishBoard(phase){
  setText('finish-board-units',speedUnits().toUpperCase());
  const crossedPlayer=phase===3&&frame(13)===0&&status(8)>0;
  const values=[
    ['player',crossedPlayer?x.de_f_slip(5,0):-1,crossedPlayer?x.de_f_slip(7,0):-1],
    ['rival',rivalRunoff?x.de_f_rival_timing(5):-1,rivalRunoff?x.de_f_rival_timing(7):-1],
  ];
  // Latch each lane at its own beam crossing even while the board is offscreen.
  for(const [key,et,trap] of values){
    boardDigits('finish-'+key+'-et',et>0?et.toFixed(3):'--.---');
    boardDigits('finish-'+key+'-trap',trap>0?speedValue(trap).toFixed(1):'---.-');
  }
}
const shutdownDt=1/120;
// Shorten the non-interactive end-of-pass presentation, not the simulated
// braking distance or the official timing result. Ramp in to avoid a visible
// speed jump at the finish beam. Both lanes use the same presentation clock.
const shutdownPlayback={rate:1.5,rampSeconds:.65};
function shutdownPlaybackRate(age){
  const t=clamp01(age/shutdownPlayback.rampSeconds);
  return 1+(shutdownPlayback.rate-1)*t*t*(3-2*t);
}
function shutdownCar(position,v){
  return {x:position,v,brake:0,heat:0,clock:0};
}
function shutdownStep(car,plan,dt){
  if(car.v<=0)return;
  const {coast,service,gripLimit,hardware}=plan;
  // Leave a tire grip margin. Estimated heat can only reduce the available
  // brake force. This path is only used for the rival.
  const fade=1-(plan.fade??.6)*clamp01((car.heat-.32)/.67);
  const limit=Math.min(gripLimit,hardware*fade);
  const drag=.075+.00045*car.v*car.v;
  const apply=3.8,release=5.2; // m/s³, not a percentage jump near the board.
  const demand=car.clock<coast?0:Math.min(service,limit,Math.sqrt(2*release*car.v));
  car.brake=Math.min(limit,car.brake+Math.max(-release*dt,Math.min(apply*dt,demand-car.brake)));
  const decel=drag+car.brake;
  // Integrate exactly to zero inside the last tick. No position rule or
  // correction at the parking mark, including when braking distance is longer.
  const used=Math.min(dt,car.v/decel),next=Math.max(0,car.v-decel*used);
  car.x+=(car.v+next)*.5*used;
  car.heat=Math.max(0,car.heat+used*(car.brake*car.v/2050-car.heat*(.06+car.v*.0013)*(plan.cooling??1)));
  car.v=used<dt?0:next;
  car.clock+=dt;
}
function planShutdown(car,target,grip,health,profile=null){
  const limits={gripLimit:9.81*grip*.86,hardware:8.5*(.21+.79*clamp01(health))*(profile?.bite??1),
    fade:profile?.fade??.6,cooling:profile?.cooling??1};
  const capacity=Math.min(limits.gripLimit,limits.hardware);
  const comfortable=Math.min(5.3,capacity);
  // Predict once at the start, choosing only a coast time and a brake effort.
  // Every later tick runs that same command, independent of camera/position.
  const estimate=(coast,service)=>{
    const copy={...car},plan={...limits,coast,service};
    for(let i=0;i<7200&&copy.v>0;i++)shutdownStep(copy,plan,shutdownDt);
    return copy.x;
  };
  const search=(lo,hi,wantHigher)=>{
    for(let i=0;i<13;i++){
      const mid=(lo+hi)*.5;
      if(wantHigher(mid))lo=mid;else hi=mid;
    }
    return (lo+hi)*.5;
  };
  if(estimate(0,comfortable)>target){
    // Brake from the line. If even the full safe effort cannot reach the
    // nominal stop, accept the overshoot instead of hiding it with a snap.
    const service=estimate(0,capacity)>target?capacity:
      search(comfortable,capacity,s=>estimate(0,s)>target);
    return {...limits,coast:0,service};
  }
  const coast=search(0,18,t=>estimate(t,comfortable)<target);
  return {...limits,coast,service:comfortable};
}
function rivalApproachSpeed(clock) {
  const rt=x.de_f_rival_timing(0),duration=Math.max(.001,x.de_f_rival_timing(8)-rt);
  return 1.5*stripEnd*Math.sqrt(clamp01((clock-rt)/duration))/duration;
}
function opponentAt(clock,velocity=false){
  const end=x.de_f_rival_timing(8),rt=x.de_f_rival_timing(0);
  if(clock<end){
    const duration=Math.max(.001,end-rt),p=clamp01((clock-rt)/duration);
    // Differentiate precisely the same approach drawn for the rival.
    return velocity?rivalApproachSpeed(clock):stripEnd*p*Math.sqrt(p);
  }
  if(!rivalRunoff){
    const car=shutdownCar(stripEnd,1.5*stripEnd/(end-rt));
    rivalRunoff={car,plan:planShutdown(car,finishBoardM+3.9,.81,1),tick:0};
  }
  const ticks=Math.floor((clock-end)/shutdownDt);
  while(rivalRunoff.tick<ticks&&rivalRunoff.car.v>0){
    shutdownStep(rivalRunoff.car,rivalRunoff.plan,shutdownDt);
    rivalRunoff.tick++;
  }
  return velocity?rivalRunoff.car.v:rivalRunoff.car.x;
}
function finishReceiptReady(parked,rivalCrossed){return parked&&rivalCrossed;}
function beginFinish(restored=false){
  const player=shutdownCar(stripEnd,frame(4));
  finishView={player,carry:0,playbackAge:0,clock:frame(7),runoffTick:0,
    rivalX:opponentAt(frame(7)),
    rpm:frame(2),gear:frame(9),done:false,parked:false,settle:0};
  if(restored||motion.matches){
    // Restore the completed scene or skip camera motion for reduced motion.
    for(let i=0;i<14400&&(!finishView.done||rivalRunoff?.car.v>0);i++)advanceFinish(shutdownDt);
    if(restored)window.dragCivicRaceMotion?.reset();
  }
  const index=((slot.seed^Math.imul(slot.events.length,0x9e3779b1))>>>0)%paperEdges.length;
  $('result-paper').style.setProperty('--paper-edge',paperEdges[index]);
  $('result-paper').dataset.edge=String(index);
}
function advanceFinish(dt){
  const f=finishView;
  if(!f)return;
  f.clock+=dt;
  if(!f.parked){
    f.runoffTick++;
    f.player.x=stripEnd+x.de_f_runoff(f.runoffTick,0);
    f.player.v=x.de_f_runoff(f.runoffTick,1);
  }
  f.rivalX=opponentAt(f.clock);
  window.dragCivicRaceMotion?.step(f.player.v,opponentAt(f.clock,true),dt);
  const idle=Math.max(650,Math.min(900,(status(58)||6500)*.12));
  const coupled=idle+Math.max(0,frame(2)-idle)*(f.player.v/Math.max(1,frame(4)));
  const target=f.player.v<3.5?idle:coupled;
  f.rpm+=(target-f.rpm)*Math.min(1,dt*7.5);
  if(f.player.v<3.5)f.gear=0;
  f.settle=f.player.v===0?f.settle+dt:0;
  f.parked=f.settle>=.24;
  f.done=finishReceiptReady(f.parked,Boolean(rivalRunoff));
}
const rivalLaneScale=.88;
let stripWidth=320;
const stripResize=new ResizeObserver(entries=>{
  const width=entries[0]?.contentRect.width;
  if(width>0)stripWidth=width;
});
stripResize.observe($('lanes'));
function drawTrack(player,rival,signal,ambers,phase,rollout){
  const finish=finishView;
  // Keep the exact same world-to-screen scale and anchor through the
  // finish. Scaling absolute track position with camera zoom looked like
  // the whole track suddenly accelerated toward the sign.
  const ppm=Math.max(23,Math.min(124,stripWidth*.103));
  const lane=$('lanes'), camera=player+rollout;
  lane.style.setProperty('--road-scroll', (-camera*ppm)+'px');
  lane.style.setProperty('--stands-scroll',(-camera*ppm*.56)+'px');
  lane.style.setProperty('--horizon-scroll',(-camera*ppm*.095)+'px');
  lane.style.setProperty('--barrier-scroll',(-camera*ppm*.83)+'px');
  lane.style.setProperty('--car-width', (ppm*4.35)+'px');
  lane.style.setProperty('--strip-ppm', ppm+'px');
  lane.style.setProperty('--rival-scale', rivalLaneScale);
  const position=(id,m)=>$(id).style.setProperty('--world', (m*ppm)+'px');
  const frontAxle=(774/963-.5)*4.35;
  // Place the beam one measured rollout ahead of the near front axle.
  // The near car moves that same 0.25 m in the existing Rust launch model.
  const beam=frontAxle+.25;
  // Project the far lane at the same scale for sprite width, shadow and horizontal travel.
  const rivalOffset=(rival-camera)*rivalLaneScale+frontAxle*(1-rivalLaneScale)+.14;
  const treeOffset=beam+.95-camera;
  position('player',0);position('player-ground',0);
  position('rival',rivalOffset);position('rival-ground',rivalOffset);
  position('track-start',beam-camera);position('start-tree',treeOffset);position('tree-ground',treeOffset);position('tree-island',treeOffset);
  position('rubber-start',(156/963-.5)*4.35-camera);
  worldMoved=(camera-lastCam)*ppm;lastCam=camera;
  position('track-finish',stripEnd-player);
  const limit=stripEnd+status(134),gravel=$('track-arrestor'),edge=(limit-camera)*ppm;
  gravel.style.setProperty('--arrestor-start',Math.max(0,edge+stripWidth*.34)+'px');
  gravel.hidden=edge+stripWidth*.34>=stripWidth;
  lane.dataset.surface=player>=limit?'gravel':'paved';
  const nearBoard=Math.abs(finishBoardM-player)*ppm<stripWidth;
  $('finish-board').hidden=!nearBoard;
  if(nearBoard)position('finish-board',finishBoardM-player);
  if(screenName==='race')drawFinishBoard(phase);
  const tree=$('start-tree');
  tree.dataset.amber=String(ambers);
  tree.dataset.signal=signal;
  tree.dataset.staged=String(phase===1);
  const percent=m=>Math.max(0,Math.min(100,m/stripEnd*100))+'%';
  $('progress-player').style.width=percent(player);
  $('progress-rival').style.width=percent(rival);
  setText('distance-label',gapText());
}
let lastDialRedline;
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
  if(!finishView&&screenName==='race'&&phase===3&&!active&&status(8)&&!frame(13))beginFinish(true);
  const finish=finishView;
  const assists=status(53), speed=speedValue(finish?.player.v??frame(4)), rpm=finish?.rpm??frame(2);
  stagePrompt(active,phase);
  pulseResult();
  pulseLoss();
  const raceScreen=document.querySelector('[data-screen=race]');
  raceScreen.dataset.active=String(active);
  raceScreen.dataset.finish=finish?(finish.done?'stopped':finish.parked?'waiting-for-rival':'braking'):'none';
  raceScreen.dataset.rivalRunoff=rivalRunoff?(rivalRunoff.car.v>0?'rolling':'stopped'):'approach';
  $('race-back').setAttribute('aria-label',finish&&!finish.done?'Passer le ralentissement':'Retour');
  raceScreen.dataset.shiftLocked=String(!active||(phase===1&&Boolean(assists&1))||(phase===2&&Boolean(assists&2)));
  const setNeedle=(id,value,max)=>$(id).setAttribute('transform','rotate('+(-128+256*Math.min(1,Math.max(0,value/max))).toFixed(1)+' 80 77)');
  setNeedle('needle-speed',speed,raceUnits.speed==='mph'?150:240);
  const redline=status(58)||6900;
  const rpmScale=7000;
  setNeedle('needle-rpm',rpm,rpmScale);
  if(redline!==lastDialRedline){
    lastDialRedline=redline;
    setNeedle('rpm-limit-marker',redline,rpmScale);
    const redStart=Math.max(0,(redline-380)/rpmScale), start=(-128+256*redStart)*Math.PI/180;
    $('rpm-red-arc').setAttribute('d','M '+(80+65*Math.sin(start)).toFixed(2)+' '+(77-65*Math.cos(start)).toFixed(2)+' A 65 65 0 0 1 131.2 117.0');
    setText('redline-value',number(redline));
  }
  updateAuxInstrument(x.de_f_instrument_mask?.()??0,channel=>x.de_f_instrument?.(channel));
  setText('speed',number(speed));
  setText('rpm',number(rpm));
  setText('gear',(finish?.gear??frame(9))||'N');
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
  const player=finish?.player.x??frame(5), rival=finish?.rivalX??
    (active&&phase===2?opponentAt(frame(7)):frame(6));
  drawTrack(player,rival,frame(13)===1?'red':go?'green':'idle',frame(15),phase,frame(16));
  window.dragCivicRender?.(player+frame(16),rival,status(41));
}
function tick(now) {
  pollController();
  if (!stamp) stamp = now;
  const visualDt=Math.min(60,now-stamp)/1000;
  if(screenName==='race'&&(!$('stage-dialog').open||command===1))queue += visualDt*1000;
  stamp = now;
  let stepped = false;
  while(queue >= 1000/120) {
    queue -= 1000/120;
    if (slot && status(1)) {
      const amber=frame(15), green=frame(1);
      x.de_f_tick(command,rememberTick(command,pedal())); command=0;stepped=true;
      if(screenName==='race'){
        recordGap();
        const rivalV=frame(0)>=2&&!frame(13)?rivalApproachSpeed(frame(7)):0;
        window.dragCivicRaceMotion?.step(frame(4),rivalV,1/120,tractionSlip());
      }
      if(screenName==='race'&&status(1)&&!frame(13)){
        if(!green&&frame(1))playTreeCue(true);
        else if(!frame(1)&&frame(15)>amber)playTreeCue(false);
      }
      if(!status(1)){
        for(const e of passLog)slot.events.push(e);
        passLog=[];saveCheckpoint();
        if(frame(0)===3&&!frame(13)&&status(8))beginFinish();

      }
    }
  }
  if(finishView&&screenName==='race'&&!document.hidden){
    finishView.playbackAge+=visualDt;
    finishView.carry+=visualDt*shutdownPlaybackRate(finishView.playbackAge);
    while(finishView.carry>=1/120){
      advanceFinish(1/120);finishView.carry-=1/120;
    }
  }
  const afterFinish=screenName==='race'&&finishView&&resultPhase!=='loss'&&!document.hidden;
  if (screenName==='garage'&&!garageArtKey)refreshGaragePaint();
  if ((stepped||afterFinish) && audio&&!window.dragDyno?.active && now-lastSoundTick>=12) {
    audio.port.postMessage({frame:afterFinish?[finishView.rpm,.10*clamp01(finishView.player.v/12),0,1,0,finishView.player.v]:
      [frame(2),frame(3),tractionSlip(),frame(10),0,frame(4)]});
    lastSoundTick = now;
  }
  render();
  raceFeedback(visualDt);
  requestAnimationFrame(tick);
}
const audioKey='drag-engine/audio-v1';
const audioPrefs={enabled:true,master:100,engine:100};
try {
  const saved=JSON.parse(localStorage.getItem(audioKey));
  if(typeof saved?.enabled==='boolean')audioPrefs.enabled=saved.enabled;
  for(const key of ['master','engine'])if(Number.isInteger(saved?.[key])&&saved[key]>=0&&saved[key]<=100)audioPrefs[key]=saved[key];
} catch { /* use defaults if storage is unavailable */ }
const audioMix=()=>[.84*audioPrefs.engine/100,.83];
function playTreeCue(green){
  if(!audioPrefs.enabled||!masterGain||context.state!=='running'||document.hidden)return;
  const tone=context.createOscillator(), envelope=context.createGain();
  const t=context.currentTime, duration=green ? .19 : .12;
  tone.type='triangle';
  tone.frequency.value=green?980:560;
  envelope.gain.setValueAtTime(0,t);
  envelope.gain.linearRampToValueAtTime(green ? .30 : .23,t+.004);
  envelope.gain.exponentialRampToValueAtTime(.001,t+duration);
  tone.connect(envelope).connect(masterGain);
  tone.onended=()=>{tone.disconnect();envelope.disconnect();};
  tone.start(t);tone.stop(t+duration+.005);
}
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
  if(!event.isTrusted||!x||!audioPrefs.enabled)return;
  // The timed start cues do not depend on loading the engine worklet.
  // Build and unlock their output graph during trusted keyboard or click input.
  if(!context){
    try {
      context=new AudioContext();
      masterGain=context.createGain();
      masterGain.gain.value=audioPrefs.master/100;
      masterGain.connect(context.destination);
    } catch {
      if(context)context.close().catch(()=>{});
      context=masterGain=null;
      setText('audio-status','Le son n’a pas démarré. Interagis avec le jeu pour réessayer.');
      return;
    }
  }
  if(context.state!=='running')context.resume().catch(()=>{});
  if(audio||soundBusy)return;
  soundBusy=true;
  try {
    const inline=$('worklet-source');
    const url=inline?'data:text/javascript;base64,'+inline.textContent.trim():'./audio-worklet.js';
    await context.audioWorklet.addModule(url);
    audio=new AudioWorkletNode(context,'drag-dsp',{numberOfInputs:0,numberOfOutputs:1,outputChannelCount:[1],
      processorOptions:{module:wasm,civic:true,exhaust:status(15),mix:audioMix()}});
    audio.connect(masterGain);
    setText('audio-status','');
    syncAudio();
  } catch {
    audio=null;
    setText('audio-status','Le son moteur n’a pas démarré. Les signaux de départ restent actifs.');
  } finally {soundBusy=false;}
}
function restartRun(seed) {
  if(!slot||status(1))return;
  slot.seed=seed;slot.routeModel=window.dragSaves.routeModel;slot.rewardModel=window.dragSaves.rewardModel;slot.events=[['m',3]];passLog=[];passShown=false;resetResult();
  window.dragSaves.start(x,slot);
  saveCheckpoint();releaseAll();seen='';queue=0;
  $('seed').value=String(slot.seed);
  if(audio)audio.port.postMessage({civicExhaust:0,silence:true});
  garageTab='overview';goView('garage');render();
}
// Pointer and navigation modes share stable hitboxes, not a default hover.
function bindTitleSelection(){
  const menu=document.querySelector('.title-actions'),buttons=[...menu.querySelectorAll('button')];
  let mode='pointer',current=null;
  const usable=b=>buttons.includes(b)&&!b.hidden&&!b.disabled;
  const options=()=>buttons.filter(usable);
  const select=button=>{
    current=usable(button)?button:null;
    for(const b of buttons)b.dataset.selected=String(b===current);
  };
  const focus=button=>{select(button);current?.focus({preventScroll:true});};
  const pointer=e=>{
    if(screenName!=='title'||e.pointerType==='touch')return;
    mode='pointer';
    const b=e.target.closest?.('button');
    if(document.activeElement!==b&&buttons.includes(document.activeElement))document.activeElement.blur();
    select(b);
  };
  document.addEventListener('pointermove',pointer);
  for(const button of buttons){
    button.addEventListener('pointerenter',pointer);
    button.addEventListener('pointerdown',()=>{mode='pointer';select(button);});
    button.addEventListener('focus',()=>{if(mode!=='pointer')select(button);});
  }
  menu.addEventListener('pointerleave',()=>{if(mode==='pointer')select(null);});
  document.addEventListener('keydown',e=>{
    if(screenName!=='title'||e.altKey||e.ctrlKey||e.metaKey)return;
    if(e.key==='Tab'){mode='keyboard';return;}
    if(e.key==='ArrowUp'||e.key==='ArrowDown'){
      e.preventDefault();titleSelection.step(e.key==='ArrowUp'?-1:1,'keyboard');
    }else if((e.key==='Enter'||e.key===' ')&&!buttons.includes(document.activeElement)){
      e.preventDefault();titleSelection.confirm('keyboard');
    }
  });
  // A keyboard Tab can focus a button after pointer mode; nav focus is sticky.
  document.addEventListener('focusin',e=>{
    if(screenName==='title'&&mode!=='pointer'&&usable(e.target))select(e.target);
  });
  titleSelection={
    mode:()=>mode,setMode:input=>{mode=input;},
    step(direction,input){mode=input;const items=options();if(!items.length)return;
      const i=items.indexOf(current);focus(items[i<0?0:(i+direction+items.length)%items.length]);},
    confirm(input){mode=input;if(!usable(current)){focus(options()[0]);return;}current.click();},
    enter(id){if(mode==='pointer'){select(null);if(buttons.includes(document.activeElement))document.activeElement.blur();}
      else focus(buttons.find(b=>b.id===id&&usable(b))||options()[0]);}
  };
  select(null);
}
// Save actions retain fixed hitboxes; only the content and light move.
function bindSaveSelection(){
  const list=$('slots-list'),dialog=$('delete-save-dialog');
  let mode='pointer',current=null;
  const options=()=>Array.from(list.querySelectorAll('button:not(:disabled)'));
  const rows=()=>Array.from(list.children).filter(r=>r.querySelector('button:not(:disabled)'));
  const usable=b=>options().includes(b);
  const select=b=>{current=usable(b)?b:null;for(const button of options())button.dataset.selected=String(button===current);};
  const focus=b=>{select(b);if(current){current.focus({preventScroll:true});current.scrollIntoView({block:'nearest',inline:'nearest'});}};
  const rowButton=(r,wantDelete=false)=>r?.querySelector(wantDelete?'.slot-delete:not(:disabled)':'.slot-entry:not(:disabled),.slots-new:not(:disabled)')||r?.querySelector('button:not(:disabled)');
  const pointer=e=>{
    if(screenName!=='slots'||dialog.open||e.pointerType==='touch')return;
    mode='pointer';const b=e.target.closest?.('button');
    if(document.activeElement!==b&&usable(document.activeElement))document.activeElement.blur();
    select(b);
  };
  document.addEventListener('pointermove',pointer);
  list.addEventListener('pointerover',pointer);
  list.addEventListener('pointerdown',e=>{if(!dialog.open){mode='pointer';select(e.target.closest?.('button'));}});
  list.addEventListener('pointerleave',()=>{if(mode==='pointer')select(null);});
  document.addEventListener('focusin',e=>{
    if(screenName==='slots'&&!dialog.open&&mode!=='pointer'){if(usable(e.target))select(e.target);else select(null);}
  });
  document.addEventListener('keydown',e=>{
    if(screenName!=='slots'||e.altKey||e.ctrlKey||e.metaKey)return;
    if(dialog.open){
      if(e.key==='ArrowLeft'||e.key==='ArrowRight'){e.preventDefault();(e.key==='ArrowLeft'?$('delete-save-cancel'):$('delete-save-confirm')).focus({preventScroll:true});}
      return;
    }
    if(e.key==='Tab'){mode='keyboard';return;}
    if(e.key==='Escape'){mode='keyboard';return;}
    if(e.key==='ArrowUp'||e.key==='ArrowDown'){e.preventDefault();saveSelection.step(e.key==='ArrowUp'?-1:1,'keyboard');}
    else if(e.key==='ArrowLeft'||e.key==='ArrowRight'){e.preventDefault();saveSelection.side(e.key==='ArrowLeft'?-1:1,'keyboard');}
    else if((e.key==='Enter'||e.key===' ')&&!usable(document.activeElement)&&!document.activeElement.matches('button')){
      e.preventDefault();saveSelection.confirm('keyboard');
    }
  });
  saveSelection={
    mode:()=>mode,setMode:input=>{mode=input;},
    step(direction,input){mode=input;const items=rows();if(!items.length)return;const row=current?.closest('.slot-row,.slots-empty'),i=items.indexOf(row);
      focus(rowButton(items[i<0?0:(i+direction+items.length)%items.length],false));},
    side(direction,input){mode=input;const row=current?.closest('.slot-row,.slots-empty')||rows()[0];focus(rowButton(row,direction>0));},
    confirm(input){mode=input;if(!usable(current)){focus(rowButton(rows()[0]));return;}current.click();},
    enter(input){mode=input;select(null);if(mode!=='pointer')focus(rowButton(rows()[0]));},
    refresh(){this.enter(mode);}
  };
}
// Quick Launch stays visible when idle, and uses the same input-mode contract
// as the title and save browser. Native keyboard editing/Tab is preserved.
function bindCreateSelection(){
  const form=$('create-save'),start=$('create-start'),back=document.querySelector('[data-screen=create] .back-button');
  let mode='pointer',current=null;
  const options=()=>[back,...form.querySelectorAll('input:not(:disabled),button:not(:disabled)')];
  const usable=b=>options().includes(b);
  const highlight=b=>{current=usable(b)?b:null;for(const el of options())el.dataset.navSelected=String(mode!=='pointer'&&el===current);start.dataset.selected=String(b===start);};
  const focus=b=>{highlight(b);if(current){current.focus({preventScroll:true});current.scrollIntoView({block:'nearest',inline:'nearest'});}};
  const pointer=e=>{
    if(screenName!=='create'||e.pointerType==='touch')return;
    mode='pointer';const b=e.target.closest?.('button,input');highlight(b);
  };
  document.addEventListener('pointermove',pointer);
  form.addEventListener('pointerover',pointer);form.addEventListener('pointerdown',pointer);
  start.addEventListener('pointerleave',()=>{if(mode==='pointer')highlight(null);});
  document.addEventListener('focusin',e=>{if(screenName==='create'&&mode!=='pointer')highlight(e.target);});
  document.addEventListener('keydown',e=>{
    if(screenName!=='create'||e.altKey||e.ctrlKey||e.metaKey)return;
    if(e.key==='Tab'){mode='keyboard';return;}
    if(e.key==='Escape'){mode='keyboard';return;}
    if((e.key==='ArrowUp'||e.key==='ArrowDown')&&!usable(document.activeElement)){
      e.preventDefault();mode='keyboard';focus(e.key==='ArrowUp'?start:options()[1]);
    }
  });
  createSelection={
    mode:()=>mode,setMode:input=>{mode=input;},
    enter(input){mode=input;highlight(null);if(mode==='controller')focus(start);},
    step(direction){mode='controller';const items=options(),i=items.indexOf(current);focus(i<0?start:items[(i+direction+items.length)%items.length]);},
    confirm(){mode='controller';if(!usable(current)){focus(start);return;}if(current.matches('button,input[type=radio],input[type=checkbox]'))current.click();else current.focus({preventScroll:true});}
  };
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
    bindTitleSelection();bindSaveSelection();bindCreateSelection();
    $('race-back').onclick=leaveTrack;
    $('resume-session').onclick=()=>{if(slot)goView(priorScreen);};
    $('delete-save-cancel').onclick=closeSaveDeletion;
    $('delete-save-confirm').onclick=confirmSaveDeletion;
    $('delete-save-dialog').addEventListener('cancel',e=>{e.preventDefault();closeSaveDeletion();});
    $('copy-create-seed').onclick=copyCreateSeed;
    $('create-seed').addEventListener('input',()=>{validateCreateSeed();resetSeedCopy();});
    $('create-save').onsubmit=e=>{
      e.preventDefault();
      setText('create-error','');
      const name=$('save-name').value.trim();
      if(!name){setText('create-error','Entre un nom de sauvegarde.');return;}
      if(!validateCreateSeed()){$('create-seed').reportValidity();return;}
      const seed=Number($('create-seed').value);
      const difficulty=Number(new FormData(e.currentTarget).get('difficulty'));
      const bits=Number($('assist-launch').checked)+2*Number($('assist-shift').checked);
      try {
        const item=window.dragSaves.create(name,seed,difficulty,bits);
        if(!window.dragSaves.start(x,item))throw Error("Modèle de parcours indisponible.");
        openSave(item);
      } catch {setText('create-error','Impossible d’enregistrer cette sauvegarde dans le navigateur.');}
    };
    for (const b of document.querySelectorAll('[data-view]')) b.onclick=e=>{goView(b.dataset.view);if(b.dataset.view==='garage'&&garageTab==='dyno')window.dragDyno?.enter(e);};
    $('stage-dialog').addEventListener('cancel',e=>{e.preventDefault();goView(raceOrigin);});
    $('loss-dialog').addEventListener('cancel',e=>e.preventDefault());
    $('race-result').addEventListener('cancel',e=>{e.preventDefault();if(blockMode&&!draftBusy)toggleBlock();});
    $('result-continue').onclick=continueResult;
    $('draft-reroll').onclick=rerollReward;
    $('draft-block').onclick=toggleBlock;
    syncAudio();syncRaceUnits();
    for(const key of ['distance','speed','torque','power','boost'])$(key+'-units').onchange=e=>{
      raceUnits[key]=e.target.value;
      try{localStorage.setItem(unitKey,JSON.stringify(raceUnits));}catch{}
      syncRaceUnits();render();
    };
    $('audio-enabled').onchange=e=>{audioPrefs.enabled=e.target.checked;syncAudio(true);startAudio(e);};
    for(const key of ['master','engine'])$('audio-'+key).oninput=e=>{audioPrefs[key]=Number(e.target.value);syncAudio(true);};
    for(const type of ['click','keydown'])window.addEventListener(type,startAudio);
    $('enter').onclick=()=>choice(2,1);
    $('enter-e').onclick=()=>choice(2,2);
    $('advance').onclick=()=>choice(16);
    document.querySelector('.route-scroll').addEventListener('scroll',positionMapDetail,{passive:true});
    window.addEventListener('resize',positionMapDetail,{passive:true});
    $('mystery-continue').onclick=()=>$('mystery-dialog').close();
    $('mystery-dialog').addEventListener('cancel',e=>{e.preventDefault();$('mystery-dialog').close();});
    $('map-rank').onclick=e=>{
      const button=e.target.closest('[data-rank-pref]');
      if(button&&!button.disabled)choice(33,Number(button.dataset.rankPref));
    };
    $('heat').onclick=()=>choice(3);
    window.dragDyno.init({
      getUnits:()=>raceUnits,
      getCar:()=>({
        key:slot?.id,
        redline:x.de_f_dyno(0,0),reduction:x.de_f_dyno(1,0),wheelTorque:rpm=>x.de_f_dyno(2,rpm),
        driveScale:stat(0,1)/100,spreadScale:stat(0,15)/100,modified:Boolean(status(41)),
        operable:status(0)===0&&!status(1)&&!status(23)&&Boolean(status(27)),
        engineOperable:!status(1)&&!status(23)&&status(20,0)>0,
        geometry:window.dragCivicAssets?.manifest,
      }),
      startAudio,sendAudio:frame=>audio?.port.postMessage(frame?{frame}:{silence:true}),
    });
    bindGarage();
    $('job').onclick=()=>choice(20);
    $('wait').onclick=()=>choice(11);
    bindPartsUI();
    $('two-step-enabled').onchange=e=>choice(17,e.target.checked?Number($('two-step-rpm').value):0);
    $('two-step-rpm').oninput=e=>setText('two-step-value',number(Number(e.target.value))+' tr/min');
    $('two-step-rpm').onchange=e=>choice(17,Number(e.target.value));
    $('exhaust').onchange=()=>{if(choice(4,Number($('exhaust').value)) && audio) audio.port.postMessage({civicExhaust:status(15)});};
    $('retry-run').onclick=()=>restartRun(slot.seed);
    $('new-run').onsubmit=e=>{e.preventDefault();restartRun(Number($('seed').value));};
    window.addEventListener('keydown',e=>{
      if($('delete-save-dialog').open)return;
      if($('mystery-dialog').open){if(e.code==='Escape'){e.preventDefault();$('mystery-dialog').close();}return;}
      if($('loss-dialog').open){if(e.code==='Escape')e.preventDefault();return;}
      if($('race-result').open){
        if(e.code==='Escape'){e.preventDefault();if(blockMode&&!draftBusy)toggleBlock();}
        else if(resultPhase==='draft'&&!draftBusy&&(e.code==='ArrowLeft'||e.code==='ArrowRight')){e.preventDefault();stepReward(e.code==='ArrowLeft'?-1:1);}
        else if(resultPhase==='draft'&&!draftBusy&&/^[1-9]$/.test(e.key)){e.preventDefault();previewReward(rewardOffer()[Number(e.key)-1],true);}
        return;
      }
      if(e.code==='Escape'&&(screenName==='create'||screenName==='slots')){e.preventDefault();goView('title');return;}
      if(e.code==='Escape'&&!titleScreens.has(screenName)){
        e.preventDefault();
        if(screenName==='race')leaveTrack();else goView(screenName==='map'?'garage':'title');return;
      }
      if(screenName==='map'&&!e.altKey&&!e.ctrlKey&&!e.metaKey&&['ArrowUp','ArrowDown','ArrowLeft','ArrowRight'].includes(e.code)){
        e.preventDefault();stepMapSelection({ArrowUp:-1,ArrowDown:1,ArrowLeft:-2,ArrowRight:2}[e.code]);return;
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
    document.addEventListener('visibilitychange',()=>{
      if(document.hidden){releaseAll();window.dragDyno?.leave();if(audio)audio.port.postMessage({silence:true});}
      else if(screenName==='garage'&&garageTab==='dyno')window.dragDyno?.enter();
    });
    $('load').textContent='';
    render(); requestAnimationFrame(tick);
  } catch(e) { $('load').textContent='La simulation n’a pas chargé. Lancez le dossier dist avec un serveur HTTP local.'; console.error(e); }
}
boot();

// Parts views are projections of the Rust run state. No prices, stock or
// wear are stored in the DOM or in an independent JavaScript inventory.
const partCategories=[['all','Toutes','all'],['0','Moteur','engine'],['1','Boîte','gearbox'],['2','Embrayage','clutch'],['3','Pneus','tire'],['4','Fluides','fluid'],['6','Freins','brake'],['5','Véhicules','all']];
const clutchNames=['','Embrayage origine','Embrayage renforcé','Embrayage compétition'];
const clutchTraits=[null,['Organique','Progressif'],['Organique renforcé','Plus ferme'],['Céramique · autre boîte','Brusque']];
const partUi={category:'all',filter:'all',marketView:'market',selected:null,key:'',notice:'',pending:null};
const partIcon=(cat)=>'<svg viewBox="0 0 64 64" aria-hidden="true"><use href="#pi-'+(partCategories.find(([id])=>id===String(cat))?.[2]||'all')+'"/></svg>';
const partArtSymbols=['engine-art','gearbox-art','clutch-art','tire-art','fluid-art',null,'brake-art'];
function partArt(p){
  const symbol=partArtSymbols[p.cat],image=window.dragPartsArt?.[symbol];
  if(image)return '<div class="parts-art parts-render" data-part-art="'+symbol+'"><img alt="" src="'+image+'"></div>';
  if(p.vehicle){
    const car=window.dragCivicRouteCar?.(1);
    if(car)return '<div class="parts-art parts-vehicle-art" data-part-art="vehicle"><img alt="" src="'+car.toDataURL()+'"></div>';
  }
  return '<div class="parts-art">'+partIcon(p.cat)+'</div>';
}
const clutchArt=()=>partArt({cat:2});
const partHealth=p=>p.health==null?'Non mesuré':p.health+' %';
const rollingNames=['','Pneus route','Pneus drag tendres','Pneus endurance','Pneus · jante incompatible','Freins origine','Freins sprint','Freins endurance','Freins · fixation incompatible'];
const rollingTraits=['','Gomme route · jeu complet','Gomme tendre · départs','Gomme durable · jeu complet','Diamètre de jante incompatible','Disques / plaquettes route','Mordant élevé · circuit court','Résistance thermique · longues sessions','Fixation incompatible'];
const rollingPart=kind=>({rolling:true,kind,cat:kind<5?3:6,name:rollingNames[kind],spec:rollingTraits[kind]});
const familyIndex=cat=>cat===6?1:0;
const isCompatible=p=>p.rolling?Boolean(status(116,p.kind)):p.kind!==3;
const partCompatibility=p=>isCompatible(p)?'Montage direct':'Incompatible';
function installedRolling(cat){const f=familyIndex(cat),kind=status(105,f);return {...rollingPart(kind),id:status(104,f),key:'installed-'+cat,health:(f?status(117):status(74,3))?status(106,f):null,where:'installed',loc:'Véhicule'};}
function rollingSpare(i){return {...rollingPart(status(102,i)),id:status(101,i),key:'rolling-spare-'+status(101,i),health:status(103,i),where:'spare',loc:'Atelier'};}
function rollingOrders(){return Array.from({length:status(107)},(_,i)=>({...rollingPart(status(108,i)),key:'rolling-order-'+i,where:'delivery',health:100,due:status(109,i)}));}

const dayText=t=>Math.floor(t/status(30))+' j'+(t%status(30)?' '+t%status(30)+'/'+status(30):'');
const partDay=()=>status(18)+' crédits · Jour '+(1+Math.floor(status(19)/status(30)))+' · '+status(19)%status(30)+'/'+status(30);
const partKind=(kind)=>({kind,name:clutchNames[kind],spec:clutchTraits[kind]?.[0]||'',cat:2});
function inventoryParts(){
  const installed={...partKind(status(85)),key:'fitted',health:status(74,2)?status(20,2):null,where:'installed',loc:'Véhicule'};
  const out=[installed,installedRolling(3),installedRolling(6),...Array.from({length:status(100)},(_,i)=>rollingSpare(i)),...Array.from({length:status(80)},(_,i)=>({...partKind(status(82,i)),id:status(81,i),key:'spare-'+status(81,i),health:status(83,i),where:'spare',loc:'Atelier'}))];
  for(let i=0;i<5;i++){
    if(i!==2&&i!==3)out.push({key:'installed-'+i,name:parts[i],spec:'Montage actuel',cat:i,health:status(74,i)?status(20,i):null,where:'installed',loc:'Véhicule'});
    const count=status(21,i);
    if(count&&i===3)out.push({...rollingPart(1),key:'legacy-3',id:0,legacy:true,count,where:'spare',loc:'Atelier',health:100,spec:count+' × Jeu standard neuf'});
    else if(count)out.push({key:'legacy-'+i,name:i===2?clutchNames[1]:parts[i],spec:count+' × Remplacement neuf',cat:i,kind:i===2?1:0,id:0,health:100,where:'spare',loc:'Atelier',legacy:true,count});
  }
  return out;
}
function marketParts(){
  const out=[];
  for(let i=0;i<4;i++){
    const id=status(38,i);
    if(!id)continue;
    if(id===3){
      const kind=status(76,i);
      out.push({...partKind(kind),key:'offer-'+i,where:'stock',slot:i,health:status(77,i),price:status(78,i),spec:clutchTraits[kind][0]+' · '+(status(77,i)===100?'Neuf':'Usagé')});
    }else if(id===4||id===7){
      const p=rollingPart(status(113,i)),health=status(115,i);
      out.push({...p,key:'offer-'+i,where:'stock',health,price:status(114,i),arg:i,spec:p.spec+' · '+(health===100?'Neuf':'Usagé')});
    }else out.push({key:'offer-'+i,name:parts[id-1]||'Civic EK bricolée',spec:id===6?'Véhicule complet':'Remplacement neuf',cat:id-1,health:100,where:'stock',price:status(39,i),slot:i,vehicle:id===6});
  }
  for(const cat of [3,6]){
    const p=installedRolling(cat);
    out.push({...p,key:'rolling-reorder-'+cat,where:'order',health:100,price:status(111,p.kind),express:status(112,p.kind),spec:'Même référence · Neuf'});
  }
  const kind=status(85);
  out.push({...partKind(kind),key:'order-current',where:'order',health:100,price:status(91),express:status(92),spec:'Même référence · Neuf'});
  return out;
}
function orderedParts(){
  const out=Array.from({length:status(86)},(_,i)=>({...partKind(status(87,i)),key:'delivery-'+i,where:'delivery',health:100,due:status(88,i)}));
  for(let i=0;i<5;i++)if(status(29,i))out.push({key:'legacy-order-'+i,name:parts[i],cat:i,spec:'Commande atelier · prochaine arrivée',where:'delivery',health:100,due:status(29,i)});
  return [...out,...rollingOrders()];
}
function partsView(){return screenName==='market'?partUi.marketView:'inventory';}
function allParts(v){return v==='inventory'?inventoryParts():v==='market'?marketParts():orderedParts();}
function filteredParts(v){
  return allParts(v).filter(p=>(partUi.category==='all'||String(p.cat)===partUi.category)&&
    (partUi.filter==='all'||(v==='inventory'?p.where===partUi.filter:partUi.filter==='compatible'?isCompatible(p):partUi.filter==='new'?p.health===100:partUi.filter==='used'?p.health<100:true)));
}
function resetPartsUI(){partUi.category='all';partUi.filter='all';partUi.marketView='market';partUi.selected=null;partUi.notice='';partUi.key='';partUi.pending=null;}
function navParts(view,compatible=false){
  if(view==='inventory'){goView('garage');selectGarageTab('parts');}
  else{goView('market');partUi.marketView=view;}
  partUi.category=compatible?'2':'all';partUi.filter=compatible?'compatible':'all';partUi.selected=null;partUi.notice='';partUi.key='';
  refreshPartsScreen();
}
function partsAction(label,op,arg,enabled,css=''){
  return '<button type="button" class="'+css+'" data-part-op="'+op+'" data-part-arg="'+arg+'" '+(enabled?'':'disabled')+'>'+label+'</button>';
}
function partRow(p,v){
  const loc=v==='inventory'?(p.where==='installed'?'Installée':'En réserve'):v==='orders'?'En livraison':p.where==='stock'?'En stock':'Sur commande';
  return '<button type="button" class="parts-row" data-part-key="'+p.key+'" aria-pressed="'+(p.key===partUi.selected)+'"><span class="desc">'+partIcon(p.cat)+'<span><strong>'+p.name+'</strong><small>'+p.spec+(v==='market'&&(p.cat===2||p.rolling)?' · '+partCompatibility(p):'')+'</small></span></span><span class="parts-state">'+loc+'</span><span class="'+(p.health!=null&&p.health<50?'parts-warn':'parts-state')+'">'+partHealth(p)+'</span><span class="parts-state">'+(v==='market'?p.price+' cr':v==='orders'?dayText(p.due):p.loc)+'</span></button>';
}
function clutchComparison(p){
  if(!p.kind)return '';
  const old=status(85),a=clutchTraits[old],b=clutchTraits[p.kind];
  const torque=window.dragDyno.units(raceUnits).torque,nm=k=>number(status(90,k)*torque.scale)+' '+torque.label;
  const wear=k=>k===3?'—':status(94,k)+' pts';const lag=k=>k===3?'—':status(95,k)?'+'+status(95,k)+' ms':'Origine';
  const fields=[['Couple nominal',nm(old),nm(p.kind)],['Engagement',a[1],b[1]],['Usure/passe',wear(old),wear(p.kind)],['Délai passage',lag(old),lag(p.kind)]];
  return '<div class="spec-grid spec-head"><span>Spécifications</span><span>Installée</span><span>Sélection</span></div>'+fields.map(([k,l,r])=>'<div class="spec-grid"><span>'+k+'</span><b>'+l+'</b><b '+(l===r?'':'class="parts-different"')+'>'+r+'</b></div>').join('');
}
function rollingComparison(p){
  const current=installedRolling(p.cat);
  const values=(q)=>q.cat===3?[
    ['Montage',q.kind===4?'Jantes 17 po · autre diamètre':'Jantes 15 po · 195/55 R15'],['Gomme',['','Route','Tendre','Durable','Autre dimension'][q.kind]],
    ['Adhérence nominale',isCompatible(q)?number(status(118,q.kind)/10)+' % réf.':'—'],
    ['Usure par passe',isCompatible(q)?status(119,q.kind)+' pts':'—'],
    ['Quantité','Jeu complet']
  ]:[
    ['Mordant nominal',isCompatible(q)?number(status(120,q.kind)/10)+' % réf.':'—'],
    ['Perte thermique max.',isCompatible(q)?number(status(121,q.kind)/10)+' %':'—'],
    ['Refroidissement',isCompatible(q)?number(status(122,q.kind)/10)+' % réf.':'—'],
    ['Usure réf. (162 km/h)',isCompatible(q)?status(123,q.kind)+' pts':'—'],
    ['Montage',q.kind===8?'Ø 300 mm · fixation 5 trous':'Ø 262 mm · fixation 4 trous']
  ];
  const a=values(current),b=values(p);
  return '<div class="spec-grid spec-head"><span>Caractéristiques</span><span>Installée</span><span>Sélection</span></div>'+b.map(([k,v],i)=>'<div class="spec-grid"><span>'+k+'</span><b>'+a[i][1]+'</b><b>'+v+'</b></div>').join('');
}
function genericPartDetails(p){
  const mounted=p.where==='installed';
  const details=p.cat===0?[['Architecture','I4 atmosphérique'],['Cylindrée','1,6 L'],...(mounted?[['Régime limite',number(status(58))+' tr/min'],['Usure/passe',number(stat(0,13))+' pts']]:[])]:
    p.cat===1?[['Type','Manuelle'],['Rapports','5'],['Transmission','Traction'],...(mounted?[['Usure/passe',number(stat(0,14))+' pts']]:[])]:
    p.cat===3?[['Quantité','Jeu complet'],...(mounted?[['Usure/passe',number(stat(0,9))+' pts']]:[])]:
    p.cat===4?[['Service','Entretien des fluides'],['État','Agrégé']]:
    p.vehicle?[['Architecture','I4 · 1,6 L'],['Transmission','Traction'],['Boîte','5 rapports']]:[];
  if(p.cat<5)details.push(['Temps atelier',status(93)+'/'+status(30)+' j']);
  return '<div class="parts-generic-details"><p class="garage-kicker">Caractéristiques</p>'+details.map(([label,value])=>'<div class="parts-generic-stat"><span>'+label+'</span><strong>'+value+'</strong></div>').join('')+'</div>';
}
function partsDetail(p,v){
  if(!p)return '<p class="garage-kicker">Sélection</p><p class="parts-muted">Aucune annonce ou pièce dans cette catégorie.</p>';
  const enabled=Boolean(status(73)),credits=status(18);
  let actions='';
  if(v==='inventory'){
    if(p.rolling&&p.where==='spare'){
      actions=partsAction('Installer la pièce',p.legacy?7:27,p.legacy?3:p.id,enabled&&p.health>0&&isCompatible(p),'parts-primary');
      if(!p.legacy)actions+=partsAction('Revendre · '+status(110,p.id)+' cr',29,p.id,enabled);
      if(p.cat===3&&status(43)&&!status(1))actions+=partsAction('Installer aux puits',p.legacy?15:30,p.legacy?3:p.id,isCompatible(p)&&p.health>0);
    }else if(p.rolling){
      actions='<button type="button" class="parts-primary" data-parts-nav="market" data-category="'+p.cat+'">Voir les pièces compatibles</button>';
      if(p.cat===6&&!status(117))actions+=partsAction('Contrôler les freins',31,0,enabled);
    }else if(p.where==='spare'&&p.kind){
      actions=partsAction('Installer la pièce',23,p.id,enabled&&p.health>0&&p.kind!==3,'parts-primary');
      if(p.id>0)actions+=partsAction('Revendre · '+status(89,p.id)+' cr',25,p.id,enabled);
      actions+='<button type="button" data-parts-nav="market" data-compatible>Pièces compatibles</button>';
    }else{
      actions='<button type="button" class="parts-primary" data-parts-nav="'+(p.kind?'market':'maintenance')+'" '+(p.kind?'data-compatible':'')+'>'+(p.kind?'Pièces compatibles':'Ouvrir l’entretien')+'</button>';
    }
  }else if(v==='market'){
    if(p.where==='order'){
      actions=partsAction('Commander · '+p.price+' cr',p.rolling?28:24,p.kind,enabled&&credits>=p.price,'parts-primary')+
        partsAction('Express · '+p.express+' cr',p.rolling?28:24,256+p.kind,enabled&&credits>=p.express);
    }else actions=partsAction('Acheter '+p.name+' · '+p.price+' cr',p.rolling?26:p.kind?22:13,p.rolling?p.arg:p.slot,enabled&&credits>=p.price&&!(p.vehicle&&status(40)),'parts-primary');
    actions+='<button type="button" data-parts-nav="inventory">Voir l’inventaire</button>';
  }else actions='<button type="button" data-parts-nav="overview">Aller à l’atelier</button>';
  const chip=p.kind?'<span class="parts-chip '+(!isCompatible(p)?'amber':'green')+'">'+partCompatibility(p)+'</span>':'';
  return '<div><p class="garage-kicker">Fiche / '+(p.cat===2?'Transmission':partCategories.find(([id])=>id===String(p.cat))?.[1]||'Pièce')+'</p><h3 class="garage-subhead">'+p.name+'</h3><p class="garage-subtitle">'+p.spec+'</p></div>'+
    '<div class="parts-chips">'+chip+'<span class="parts-chip">'+partHealth(p)+'</span></div>'+partArt(p)+
    '<div class="parts-detail-scroll" role="region" aria-label="Spécifications et actions" tabindex="0">'+
    (p.rolling?rollingComparison(p):p.kind?'<div>'+clutchComparison(p)+'</div>':genericPartDetails(p))+
    '<p class="parts-muted parts-summary">'+(!isCompatible(p)?'Achat possible, montage impossible sans adaptation compatible.':p.where==='delivery'?'Arrivée dans '+dayText(p.due)+'.':p.where==='order'?'Standard : '+dayText(status(33))+' · Express : '+dayText(status(34)):p.kind?'Caractéristiques nominales du modèle de jeu. Aucun chrono estimé.':p.vehicle?'Véhicule complet.':p.cat<5?'Remplacement d’entretien standard. Variantes détaillées à venir.':'')+'</p><div class="parts-actions">'+actions+'</div></div>';
}
function refreshPartsScreen(){
  if(!slot||!x||!(screenName==='market'||(screenName==='garage'&&garageTab==='parts')))return;
  const v=partsView(),root=$(v==='inventory'?'inventory-layout':'market-layout');
  if(screenName==='market'){
    setText('market-budget',partDay());
    for(const b of document.querySelectorAll('[data-parts-view]'))b.setAttribute('aria-selected',String(b.dataset.partsView===v));
  }
  const items=filteredParts(v);
  if(!items.some(p=>p.key===partUi.selected))partUi.selected=items[0]?.key??null;
  const selected=items.find(p=>p.key===partUi.selected);
  const key=JSON.stringify([v,items,partUi.selected,partUi.filter,partUi.category,status(85),status(18),status(19),status(35),status(41),status(40),status(73),status(27),status(86),status(104,0),status(104,1),status(106,0),status(106,1),status(117),raceUnits.torque,partUi.notice]);
  if(key===partUi.key&&root.childElementCount)return;
  partUi.key=key;
  const focus=root.contains(document.activeElement)?document.activeElement.dataset.partKey:null;
  const filters=v==='inventory'?[['all','Toutes'],['installed','Installées'],['spare','En réserve']]:v==='market'?[['all','Toutes'],['compatible','Compatibles'],['new','Neuves'],['used','Usagées']]:[['all','En cours']];
  const sideCats=partCategories.filter(([id])=>v!=='inventory'||id!=='5');
  const count=orderedParts().length;
  root.innerHTML='<aside class="parts-rail"><p class="garage-kicker">Véhicule actif</p><div class="parts-vehicle"><span class="parts-rank">'+rewardRank(status(35))+'</span><strong>EK · '+(status(41)?'Bricolée':'Origine')+'</strong><p class="parts-muted">1,6 L · Traction · 5 MT</p></div><h4>CATÉGORIES</h4><div class="parts-categories">'+sideCats.map(([id,n])=>'<button type="button" data-part-category="'+id+'" aria-pressed="'+(partUi.category===id)+'">'+partIcon(id)+n+'</button>').join('')+'</div><div class="sub"><h4>ATELIER</h4><button type="button" data-parts-nav="inventory">'+partIcon('all')+'Pièces possédées</button><button type="button" data-parts-nav="market">'+partIcon('all')+'Marché</button><button type="button" data-parts-nav="orders"><svg class="session-icon"><use href="#ui-clock"/></svg>Livraisons<span>'+count+'</span></button></div></aside>'+
    '<div class="parts-main"><div><p class="garage-kicker">'+(v==='inventory'?'Garage / Atelier':'Marché / Pièces')+'</p><h3 class="garage-headline">'+(v==='inventory'?'Pièces':v==='market'?'Marché':'Livraisons')+'</h3><p class="garage-subtitle">'+(v==='inventory'?'Montage actuel et pièces de rechange':v==='market'?'Stock neuf et usagé · compatibilité avec le véhicule actif':'Pièces en attente de réception')+'</p></div><div class="parts-filter">'+filters.map(([id,n])=>'<button type="button" data-part-filter="'+id+'" aria-pressed="'+(partUi.filter===id)+'">'+n+'</button>').join('')+'</div><div class="parts-table-head"><span>Pièce</span><span>Statut</span><span>État</span><span>'+(v==='inventory'?'Lieu':v==='market'?'Prix':'Arrivée')+'</span></div><div class="parts-list">'+(items.map(p=>partRow(p,v)).join('')||'<p class="parts-muted" style="padding:20px 8px">Aucune pièce dans cette catégorie.</p>')+'</div><p class="parts-status" role="status">'+partUi.notice+'</p><div class="parts-footer"><span>'+(v==='inventory'?'Les pièces déposées restent en réserve.':v==='market'?'Stock évolutif · aucun montage automatique.':'Le calendrier du jeu détermine les arrivées.')+'</span>'+(v==='market'?'<button id="refresh" type="button" '+(status(73)&&status(18)>=status(42)?'':'disabled')+'>Changer une annonce · '+status(42)+' cr</button>':'')+'</div></div><aside class="parts-detail">'+partsDetail(selected,v)+'</aside>';
  if(focus)root.querySelector('[data-part-key="'+focus+'"]')?.focus({preventScroll:true});
}
function confirmPartAction(op,arg,p){
  const dialog=$('parts-confirm'),content=$('parts-confirm-content');
  const current=p.rolling?installedRolling(p.cat):inventoryParts().find(q=>q.key==='fitted');
  let title,body,button,price=0;
  const quote=(key,value)=>'<div>'+key+'<strong>'+value+'</strong></div>';
  if(op===23||op===27||op===30||op===7||op===15){
    title=p.rolling?'Remplacer '+(p.cat===3?'les pneus':'les freins'):'Remplacer l’embrayage';button='Confirmer le montage';
    body='<div class="parts-swap"><div><p class="parts-pill">PIÈCE DÉPOSÉE</p>'+partArt(current)+'<strong>'+current.name+'</strong><p>'+partHealth(current)+' · Retour en réserve</p></div><div class="swap-arrow">→</div><div><p class="parts-pill">PIÈCE INSTALLÉE</p>'+partArt(p)+'<strong>'+p.name+'</strong><p class="parts-good">'+partHealth(p)+' · Montage direct</p></div></div><div class="parts-quote">'+quote('Coût atelier','0 cr')+quote('Temps de travail',status(93)+'/'+status(30)+' j')+quote('Outillage','Disponible')+'</div><p class="parts-muted">La pièce déposée conserve son état.</p>';
  }else if(op===25||op===29){title='Revendre la pièce';button='Revendre';price=status(op===29?110:89,arg);body='<p>'+p.name+' · '+partHealth(p)+'</p><div class="parts-quote">'+quote('Revente',price+' cr')+quote('Solde après vente',(status(18)+price)+' cr')+'</div>';}
  else if(op===31){title='Contrôler les freins';button='Effectuer le contrôle';body='<p>Inspecter les freins montés pour mesurer leur condition.</p><div class="parts-quote">'+quote('Temps de contrôle',status(124)+'/'+status(30)+' j')+'</div>';}
  else{
    const order=op===24||op===28;
    title=order?'Commander la pièce':'Acheter la pièce';button=order?'Commander':'Acheter';price=order&&arg&256?p.express:p.price;
    body='<p>'+p.name+' · '+partHealth(p)+'</p><div class="parts-quote">'+quote('Prix',price+' cr')+quote('Solde après achat',(status(18)-price)+' cr')+quote('Disponibilité',order?dayText(status(arg&256?34:33)):'Immédiate')+'</div><p class="parts-muted">'+(!isCompatible(p)?'Incompatible avec ce véhicule. La pièce reste en réserve.':p.vehicle?'Le véhicule rejoint la collection.':'Aucun montage automatique.')+'</p>';
  }
  content.innerHTML='<p class="garage-kicker">Atelier / Confirmation</p><h2 id="parts-confirm-title">'+title+'</h2>'+body;
  dialog.setAttribute('aria-labelledby','parts-confirm-title');setText('parts-accept',button);
  const view=partsView(),snapshot=JSON.stringify(p);
  partUi.pending={op,arg,view,snapshot,key:p.key};dialog.showModal();$('parts-cancel').focus();
}
function bindPartsUI(){
  window.addEventListener('drag-civic-art-ready',()=>{partUi.key='';refreshPartsScreen()});
  for(const root of [$('inventory-layout'),$('market-layout')])root.addEventListener('click',e=>{
    const b=e.target.closest('button');if(!b||b.disabled)return;
    if(b.dataset.partsNav){const to=b.dataset.partsNav;if(to==='overview'||to==='maintenance'){goView('garage');selectGarageTab(to);}else{navParts(to,b.hasAttribute('data-compatible'));if(b.dataset.category){partUi.category=b.dataset.category;partUi.filter='compatible';partUi.key='';refreshPartsScreen();}}return;}
    if(b.dataset.partCategory!==undefined){partUi.category=b.dataset.partCategory;partUi.selected=null;partUi.notice='';refreshPartsScreen();return;}
    if(b.dataset.partFilter!==undefined){partUi.filter=b.dataset.partFilter;partUi.selected=null;refreshPartsScreen();return;}
    if(b.dataset.partKey!==undefined){partUi.selected=b.dataset.partKey;refreshPartsScreen();return;}
    if(b.id==='refresh'){if(choice(12)){partUi.notice='Une annonce a changé.';refreshPartsScreen();}return;}
    if(b.dataset.partOp!==undefined){const p=filteredParts(partsView()).find(q=>q.key===partUi.selected);if(p)confirmPartAction(+b.dataset.partOp,+b.dataset.partArg,p);}
  });
  for(const b of document.querySelectorAll('[data-parts-view]'))b.onclick=()=>navParts(b.dataset.partsView);
  $('parts-cancel').onclick=()=>$('parts-confirm').close();
  $('parts-confirm').addEventListener('close',()=>partUi.pending=null);
  $('parts-accept').onclick=()=>{
    const tx=partUi.pending;if(!tx)return;
    const current=allParts(tx.view).find(q=>q.key===tx.key);
    $('parts-confirm').close();
    if(partsView()!==tx.view||JSON.stringify(current)!==tx.snapshot){partUi.notice='La sélection a changé. Vérifie la pièce.';refreshPartsScreen();return;}
    const ok=choice(tx.op,tx.arg);
    partUi.notice=ok?([7,15,23,27,30].includes(tx.op)?'Installation terminée. Pièce déposée conservée.':[25,29].includes(tx.op)?'Pièce revendue.':[24,28].includes(tx.op)?'Commande enregistrée.':tx.op===31?'Contrôle terminé.':'Achat effectué.'):'Action indisponible.';
    refreshPartsScreen();
  };
}
