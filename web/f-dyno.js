/* Garage dyno: fixed-step coupled engine/rollers. This subsystem reads the
 * current game setup through callbacks; it does not advance the save or race. */
(() => {
  'use strict';
  const STEP = 1 / 240, TAU = 2 * Math.PI, WATTS_PER_HP = 745.699872;
  const TYRE_RADIUS = .285, ROLLER_RADIUS = .193;
  const ROTOR_INERTIA = 13, ENGINE_INERTIA = .27, COAST_BRAKE_NM = 80;
  const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
  const smooth = (a,b,h) => a+(b-a)*(1-Math.exp(-h));
  const pick = (value, fallback) => Number.isFinite(value) ? value : fallback;
  const RPM = TAU / 60;
  const newState = car => ({
    phase:'idle', rpm:car.idle, rollers:0, wheelAngle:0, rollerAngle:0, load:.05,
    pitch:0, pitchV:0, heave:0, heaveV:0, wheelNm:0, hp:0, time:0, outcome:'', samples:[],
  });
  const stepBench = (s, car, throttle) => {
    const gear = car.reduction;
    const omega = s.rpm * RPM;
    const rollRatio = TYRE_RADIUS / ROLLER_RADIUS;
    const reflected = s.rollers * gear / rollRatio;
    const idleOmega = car.idle * RPM;
    if (s.phase === 'pull') {
      s.time += STEP;
      s.load = smooth(s.load, throttle, STEP * 8);
      const availableWheelNm = Math.max(0, pick(car.wheelTorque(s.rpm),0));
      const motor = availableWheelNm * s.load / gear;
      const clutch = clamp(s.time / .44, 0, 1);
      const motorCoupling = Math.min(motor, Math.max(0,(omega-reflected)*2.35)*clutch);
      const drag = s.rollers>0 ? 3.6 + .12*s.rollers : 0;
      s.rollers = Math.max(0, s.rollers+(motorCoupling*gear/rollRatio-drag)/ROTOR_INERTIA*STEP);
      s.rpm = clamp((omega+(motor-motorCoupling-3)/ENGINE_INERTIA*STEP)/RPM, car.idle, car.redline);
      s.wheelNm = motorCoupling * gear;
      s.hp = s.wheelNm * s.rollers / rollRatio / WATTS_PER_HP;
      const last = s.samples.at(-1);
      if (clutch>=1 && s.rpm>=car.firstSample && (!last || s.rpm>last.rpm+32 || s.rpm>=car.redline)) {
        s.samples.push({rpm:s.rpm, nm:s.wheelNm, hp:s.hp});
      }
      if (s.rpm>=car.redline) coast(s,true);
    } else if (s.phase==='coast') {
      // The bench gently absorbs roller energy. The driveline freewheels as
      // it releases toward idle, so the sound never snaps down with the brake.
      s.time += STEP;
      let brake = COAST_BRAKE_NM * clamp(s.time/.34,0,1) + .78*s.rollers;
      const drag = s.rollers>0 ? 3.6 + .12*s.rollers : 0;
      brake += drag;
      s.rollers = Math.max(0, s.rollers-brake/ROTOR_INERTIA*STEP);
      s.rpm = smooth(omega,Math.max(idleOmega,s.rollers*gear/rollRatio),STEP*5)/RPM;
      s.wheelNm = smooth(s.wheelNm,0,STEP*13);
      s.hp = 0;
      s.load = smooth(s.load,.05,STEP*9);
      if (s.rollers===0 && s.rpm<car.idle+2 && Math.abs(s.pitch)<.0006) {
        s.rpm=car.idle; s.wheelNm=0; s.hp=0; s.load=.05;
        s.phase='idle';
      }
    }
    // Ground force on the driven axle reacts against the straps and sprung
    // mass. Axle centres stay planted; only the body and underlay pitch/heave.
    const tractiveForce = s.wheelNm / TYRE_RADIUS;
    const pitchTarget = clamp(-tractiveForce*.0000045,-.035,0);
    const heaveTarget = clamp(-tractiveForce*.0012,-8,0);
    s.pitchV+=(pitchTarget-s.pitch)*98*STEP-s.pitchV*13*STEP;
    s.pitch+=s.pitchV*STEP;
    s.heaveV+=(heaveTarget-s.heave)*118*STEP-s.heaveV*14*STEP;
    s.heave+=s.heaveV*STEP;
    s.wheelAngle=(s.wheelAngle+s.rollers/rollRatio*STEP)%TAU;
    // Screen coordinates use clockwise-positive angles. External rolling
    // contact makes the drum counter-rotate at matching tangential speed.
    s.rollerAngle=(s.rollerAngle-s.rollers*STEP)%TAU;
  };
  function coast(s, finished) {
    if(s.phase!=='pull')return;
    s.phase='coast';
    s.time=0;
    s.outcome=finished?'PASSE TERMINÉE':'PASSE INTERROMPUE';
  }
  // Physical conversions are testable without DOM, canvas, or audio.
  if (typeof module !== 'undefined' && module.exports) {
    module.exports={newState,stepBench,coast};
    return;
  }
  const qs = id => document.getElementById(id);
  const nf = new Intl.NumberFormat('fr-CA',{maximumFractionDigits:0});
  const text = (el,value) => { if(el && el.textContent!==value) el.textContent=value; };
  const fmt = v => nf.format(v);
  const ids={dyno:'garage-dyno','dyno-car-art':'dyno-car-art','dyno-state':'dyno-state','dyno-chart':'dyno-chart',
    'rpm-out':'dyno-rpm-out','gas-out':'dyno-load-out','hp-out':'dyno-hp-out','tq-out':'dyno-tq-out',
    gas:'dyno-gas',pull:'dyno-pull',stop:'dyno-stop'};
  const motion=matchMedia('(prefers-reduced-motion: reduce)');
  let inputs, dom, currentCar, state, present=false, raf=0, previous=0, carry=0, lastChart=0;
  function drawCar(){
    if(!state)return;
    const animate=!motion.matches;
    window.dragCivicDyno?.(dom['dyno-car-art'],{
      modified:currentCar.modified,frontAngle:animate?state.wheelAngle:0,
      pitch:animate?state.pitch:0,heave:animate?state.heave:0,
    });
    const angle=animate?state.rollerAngle:0;
    // Project shallow longitudinal ribs on the exposed half of each cylinder.
    // End-cap marks use the same signed phase as the moving barrel surface.
    for(const end of dom.drumEnds)end.setAttribute('transform','translate(-15 12) rotate('+angle*180/Math.PI+')');
    let ribs='';
    for(let i=0;i<12;i++){
      const phase=angle+i*TAU/12;
      if(Math.sin(phase)>=-.09)continue;
      const x=22*Math.cos(phase),y=21*Math.sin(phase);
      ribs+='M'+(x-15).toFixed(2)+' '+(y+12).toFixed(2)+'l22 -26';
    }
    for(const surface of dom.drumSurfaces){
      surface.firstElementChild.setAttribute('d',ribs);
      surface.style.opacity=String(1/(1+state.rollers*.006));
    }
  }
  function setup(){
    const a=inputs.getCar();
    const redline=clamp(pick(a.redline,6900),1500,16000), idle=clamp(redline*.12,600,900);
    const reduction=clamp(pick(a.reduction,6),1,30);
    const wheelTorque=typeof a.wheelTorque==='function'?a.wheelTorque:()=>-1;
    const operable=a.operable!==false && wheelTorque(redline*.6)>0;
    const firstSample=Math.min(redline-50,Math.max(1500,idle+180));
    const estimates=Array.from({length:41},(_,i)=>{
      const rpm=firstSample+(redline-firstSample)*i/40,nm=Math.max(0,pick(wheelTorque(rpm),0));
      return [nm,nm*rpm*RPM/reduction/WATTS_PER_HP];
    });
    const maximum=(i,step,min)=>Math.max(min,Math.ceil(Math.max(...estimates.map(e=>e[i]))*1.06/step)*step);
    return {redline,idle,reduction,wheelTorque,operable,firstSample,engineOperable:a.engineOperable!==false,
      modified:Boolean(a.modified),maxNm:maximum(0,100,200),maxHp:maximum(1,20,40),
      plotStart:Math.floor(Math.max(0,firstSample-80)/500)*500,
      plotEnd:Math.ceil((redline+80)/500)*500};
  }
  function setPhase(){
    dom.pull.disabled=!currentCar.operable||state.phase!=='idle';
    dom.stop.disabled=state.phase!=='pull';
    dom.dyno.classList.toggle('is-pulling',state.phase!=='idle');
    text(dom['dyno-state'],!currentCar.operable?'VÉHICULE INDISPONIBLE':state.phase==='pull'?'PASSE EN COURS':state.phase==='coast'?'RETOUR AU RALENTI':state.outcome||'AU RALENTI');
  }
  function chart(){
    const {maxNm,maxHp,plotStart,plotEnd} = currentCar;
    const {samples,phase,rpm,load,wheelNm,hp}=state;
    const running=phase==='pull', parked=phase==='idle';
    text(dom['rpm-out'],currentCar.engineOperable?fmt(rpm):'—');
    text(dom['gas-out'],currentCar.engineOperable?fmt(load*100)+' %':'—');
    const peak=key=>samples.reduce((m,p)=>Math.max(m,p[key]),0);
    text(dom['hp-out'],running?fmt(hp)+' hp':parked&&samples.length?fmt(peak('hp'))+' hp':'—');
    text(dom['tq-out'],running?fmt(wheelNm)+' N·m':parked&&samples.length?fmt(peak('nm'))+' N·m':'—');
    const plotX=r=>80+846*(r-plotStart)/(plotEnd-plotStart);
    const plotY=(v,max)=>417-370*v/max;
    let grid='';
    for(let i=0;i<=5;i++){
      const y=plotY(i,5);
      grid+='<path d="M80 '+y+'H926" stroke="#304653"/><text x="66" y="'+(y+5)+'" text-anchor="end">'+fmt(maxNm*i/5)+'</text><text x="940" y="'+(y+5)+'">'+fmt(maxHp*i/5)+'</text>';
    }
    const xTick=plotEnd-plotStart>9000?2000:1000;
    for(let r=Math.ceil(plotStart/xTick)*xTick;r<=plotEnd;r+=xTick){
      const x=plotX(r);
      grid+='<path d="M'+x+' 47V417" stroke="#293d4a"/><text x="'+x+'" y="446" text-anchor="middle">'+fmt(r)+'</text>';
    }
    const line=(key,max)=>samples.map((p,i)=>(i?'L':'M')+plotX(p.rpm).toFixed(1)+' '+plotY(p[key],max).toFixed(1)).join(' ');
    const p=samples.at(-1);
    const marker=p?'<path d="M'+plotX(p.rpm)+' 47V417" stroke="#aabbc3" stroke-dasharray="4 5"/><circle r="5" fill="#aee2f5" cx="'+plotX(p.rpm)+'" cy="'+plotY(p.nm,maxNm)+'"/><circle r="5" fill="#d3e4aa" cx="'+plotX(p.rpm)+'" cy="'+plotY(p.hp,maxHp)+'"/>':'';
    dom['dyno-chart'].innerHTML='<g fill="#acbec8" font-family="monospace" font-weight="600" font-size="19">'+grid+
      '<text x="46" y="28" fill="#aee2f5">N·m</text><text x="940" y="28" fill="#d3e4aa">hp</text><text x="504" y="474" text-anchor="middle">tr/min</text></g><g fill="none"><path d="'+line('nm',maxNm)+'" stroke="#aee2f5" stroke-width="4"/><path d="'+line('hp',maxHp)+'" stroke="#d3e4aa" stroke-width="4"/>'+marker+'</g>';
  }
  function audioFrame(){
    if(present&&!document.hidden&&currentCar.engineOperable)
      inputs.sendAudio?.([state.rpm,state.load,0,1,0,state.rollers*ROLLER_RADIUS]);
  }
  function unlock(event){
    audioFrame();
    if(event?.isTrusted)Promise.resolve(inputs.startAudio?.(event)).then(()=>{if(present)audioFrame()}).catch(()=>{});
  }
  function tick(now){
    if(!present){raf=0;return}
    const elapsed=previous?clamp((now-previous)/1000,0,.045):0;
    previous=now;
    if(state.phase!=='idle'){
      const prior=state.phase;carry+=elapsed;
      const throttle=Number(dom.gas.value)/100;
      while(carry>=STEP){stepBench(state,currentCar,throttle);carry-=STEP}
      if(prior!==state.phase)setPhase();
      drawCar();
      if(now-lastChart>60||prior!==state.phase){chart();audioFrame();lastChart=now;}
    }else if(now-lastChart>250){audioFrame();lastChart=now;}
    raf=requestAnimationFrame(tick);
  }
  function enter(event){
    if(!inputs||!dom)return;
    if(present){unlock(event);return;}
    present=true;currentCar=setup();state=newState(currentCar);
    previous=carry=lastChart=0;
    text(qs('dyno-name'),(currentCar.modified?'Civic EK bricolée':'Civic EK d’origine')+' · 3e rapport');
    const note=qs('dyno-audio-status');
    text(note,'Estimations aux roues · modèle du jeu');
    drawCar();setPhase();chart();unlock(event);
    raf=requestAnimationFrame(tick);
  }
  function leave(){
    if(!present)return;
    present=false;cancelAnimationFrame(raf);raf=0;inputs.sendAudio?.(null);
  }
  function init(options){
    if(inputs)return;
    const els=Object.fromEntries(Object.entries(ids).map(([k,id])=>[k,qs(id)]));
    if(Object.values(els).some(el=>!el))return;
    inputs=options;dom=els;dom.gas.min='0';
    dom.drumEnds=[...dom.dyno.querySelectorAll('[data-dyno-drum-end]')];
    dom.drumSurfaces=[...dom.dyno.querySelectorAll('[data-dyno-drum-surface]')];
    for(const surface of dom.drumSurfaces)surface.append(document.createElementNS('http://www.w3.org/2000/svg','path'));
    dom.pull.addEventListener('click',e=>{
      if(!present||state.phase!=='idle'||!currentCar.operable)return;
      state.phase='pull';state.time=0;state.samples=[];state.outcome='';
      setPhase();chart();unlock(e);
    });
    dom.stop.addEventListener('click',()=>{
      if(!present||state.phase!=='pull')return;
      coast(state,false);setPhase();chart();
    });
    document.addEventListener('visibilitychange',()=>{
      if(!present)return;
      if(document.hidden){inputs.sendAudio?.(null);previous=carry=0;}
      else audioFrame();
    });
    motion.addEventListener?.('change',()=>{if(present)drawCar()});
    window.addEventListener('drag-civic-art-ready',()=>{if(present)drawCar()});
  }
  window.dragDyno=Object.freeze({init,enter,leave,get active(){return present}});
})();
