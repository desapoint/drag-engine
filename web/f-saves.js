/* Offline prototype save slots. Short deterministic input runs let Rust restore
   canonical state without copying physics, market, or bracket rules into JS. */
(() => {
  const ROUTE_MODEL=2,REWARD_MODEL=2,SAVE_VERSION=9;
  const prefix='drag-engine/f-e-save-v9/';
  const obsoletePrefixes=['drag-engine/f-e-save-v1/','drag-engine/f-e-save-v2/','drag-engine/f-e-save-v3/','drag-engine/f-e-save-v4/','drag-engine/f-e-save-v5/','drag-engine/f-e-save-v6/','drag-engine/f-e-save-v7/','drag-engine/f-e-save-v8/'];
  const hasObsolete=()=>Array.from({length:localStorage.length},(_,i)=>localStorage.key(i)).some(k=>obsoletePrefixes.some(p=>k?.startsWith(p)));
  const validId=/^[0-9a-z]+-[0-9a-z]+$/;
  const uint=(v,max)=>Number.isInteger(v)&&v>=0&&v<=max;
  // Cosmetic metadata is independent from deterministic race replays.
  // Keep the legacy triplets as a usable approximate view for older builds.
  const PANEL_PAINT_VERSION=1,PANEL_COUNT=8;
  const defaultPaint=()=>[[0,0,0],[2,0,1]];
  const legacyValid=p=>Array.isArray(p)&&p.length===2&&[0,1].every(i=>
    Array.isArray(p[i])&&p[i].length===3&&[0,1,2].every(j=>uint(p[i][j],4)));
  const panelsValid=p=>p?.version===PANEL_PAINT_VERSION&&Array.isArray(p.colors)&&p.colors.length===2&&
    [0,1].every(i=>Array.isArray(p.colors[i])&&p.colors[i].length===PANEL_COUNT&&
      Array.from({length:PANEL_COUNT},(_,j)=>j).every(j=>uint(p.colors[i][j],4)));
  function panelColors(slot) {
    if(panelsValid(slot?.panelPaint))return slot.panelPaint.colors.map(p=>p.slice());
    const legacy=legacyValid(slot?.paint)?slot.paint:defaultPaint();
    return legacy.map(([rear,door,front])=>[rear,rear,door,door,front,front,front,rear]);
  }
  function canPaintPanels(slot) {
    // Do not overwrite cosmetic data authored by a future release.
    const v=slot?.panelPaint?.version;
    return Boolean(slot)&&(v===undefined||v===PANEL_PAINT_VERSION||!Number.isInteger(v)||v<PANEL_PAINT_VERSION);
  }
  function setPanelColor(slot,trim,panel,color) {
    if(!canPaintPanels(slot)||!uint(trim,1)||!uint(panel,PANEL_COUNT-1)||!uint(color,4))return false;
    const colors=panelColors(slot);
    if(colors[trim][panel]===color)return false;
    colors[trim][panel]=color;
    slot.panelPaint={version:PANEL_PAINT_VERSION,colors};
    slot.paint=colors.map(p=>[p[0],p[2],p[6]]);
    return true;
  }
  function valid(s) {
    return s && s.version===SAVE_VERSION && typeof s.id==='string' && validId.test(s.id) &&
      typeof s.name==='string' && s.name.length>0&&s.name.length<=32 &&
      uint(s.seed,4294967295) && uint(s.difficulty,2) && uint(s.assists,3) &&
      (s.routeModel===undefined||s.routeModel===1||s.routeModel===ROUTE_MODEL) &&
      (s.rewardModel===undefined||s.rewardModel===1||s.rewardModel===REWARD_MODEL) &&
      (s.paint===undefined||legacyValid(s.paint)) &&
      uint(s.updated,Number.MAX_SAFE_INTEGER) && Array.isArray(s.events) && s.events.length<=40000;
  }
  function list() {
    const slots=[];
    for(let i=0;i<localStorage.length;i++){
      const key=localStorage.key(i);
      if(!key?.startsWith(prefix))continue;
      try {
        const save=JSON.parse(localStorage.getItem(key));
        if(valid(save) && key===prefix+save.id) slots.push(save);
      } catch { /* a damaged record doesn't hide the other slots */ }
    }
    return slots.sort((a,b)=>b.updated-a.updated || a.id.localeCompare(b.id));
  }
  function create(name,seed,difficulty,assists) {
    const time=Date.now();
    const id=time.toString(36)+'-'+Math.random().toString(36).slice(2,11);
    const s={version:SAVE_VERSION,id,name,seed,difficulty,assists,updated:time,routeModel:ROUTE_MODEL,rewardModel:REWARD_MODEL,events:[]};
    if(!valid(s))throw Error('Paramètres de sauvegarde invalides.');
    localStorage.setItem(prefix+s.id,JSON.stringify(s));return s;
  }
  function save(s) {
    s.updated=Date.now();
    if(!valid(s))throw Error('La limite de cette sauvegarde a été atteinte.');
    if(localStorage.getItem(prefix+s.id)===null)throw Error('Cette sauvegarde a été supprimée.');
    localStorage.setItem(prefix+s.id,JSON.stringify(s));
  }
  function obsoleteEntries() {
    const entries=[];
    for(let i=0;i<localStorage.length;i++){
      const key=localStorage.key(i),p=obsoletePrefixes.find(p=>key?.startsWith(p));if(!p||!validId.test(key.slice(p.length)))continue;
      try{const raw=JSON.parse(localStorage.getItem(key));entries.push({key,id:key.slice(p.length),name:typeof raw?.name==='string'&&raw.name.trim()?raw.name.slice(0,32):'Sauvegarde ancienne',obsolete:true});}catch{entries.push({key,id:key.slice(p.length),name:'Sauvegarde ancienne',obsolete:true});}
    }
    return entries;
  }
  function remove(entry) {
    if(!entry||typeof entry.id!=='string'||!validId.test(entry.id))return false;
    const key=entry.obsolete?entry.key:prefix+entry.id;
    if(entry.obsolete&&!obsoletePrefixes.some(p=>key===p+entry.id))return false;
    if(localStorage.getItem(key)===null)return false;
    localStorage.removeItem(key);return localStorage.getItem(key)===null;
  }
  function start(x,s) {
    if(!valid(s))return false;
    const model=s.routeModel??1;
    const started=x.de_f_configure_route?.(s.seed,s.difficulty,s.assists,model) ??
      (model===1&&x.de_f_configure(s.seed,s.difficulty,s.assists));
    return started&&((s.rewardModel??1)===1||x.de_f_reward_model?.(REWARD_MODEL)===1);
  }
  function replay(x,s) {
    if(!valid(s))return false;
    let total=0;
    for(const e of s.events){
      if(!Array.isArray(e))return false;
      if(e[0]==='m'&&e.length===2&&(e[1]===2||e[1]===3))continue;
      if(e[0]==='a'&&e.length===3&&uint(e[1],34)&&uint(e[2],65535))continue;
      if(e[0]!=='t'||e.length!==4||!uint(e[1],12000)||e[1]<1||!uint(e[2],2)||!uint(e[3],100))return false;
      total+=e[1];if(total>1000000)return false;
    }
    if(!start(x,s)||!x.de_f_launch_model(1))return false;
    for(const e of s.events){
      if(e[0]==='m'){if(!x.de_f_launch_model(e[1]))return false;continue;}
      if(e[0]==='a'){if(!x.de_f_action(e[1],e[2]))return false;continue;}
      for(let i=0;i<e[1];i++){
        if(!x.de_f_status(1,0))return false;
        x.de_f_tick(e[2],e[3]/100);
      }
    }
    return true;
  }
  window.dragSaves={list,hasObsolete,obsoleteEntries,create,save,remove,start,replay,panelColors,canPaintPanels,setPanelColor,routeModel:ROUTE_MODEL,rewardModel:REWARD_MODEL};
})();
