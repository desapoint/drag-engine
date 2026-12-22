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
  // Store SI/engine-RPM-referenced samples. Units are pure display settings.
  function units(prefs={}){
    return {
      torque:prefs.torque==='lbft'?{scale:.737562149,label:'lb·pi'}:{scale:1,label:'N·m'},
      power:prefs.power==='kw'?{scale:WATTS_PER_HP/1000,label:'kW'}:prefs.power==='ps'?{scale:WATTS_PER_HP/735.49875,label:'ch'}:{scale:1,label:'hp'},
      boost:prefs.boost==='bar'?{scale:.0689475729,label:'bar'}:prefs.boost==='kpa'?{scale:6.89475729,label:'kPa'}:{scale:1,label:'psi'},
    };
  }
  function sampleAtRpm(samples,rpm){
    if(!samples.length||!Number.isFinite(rpm)||rpm<samples[0].rpm||rpm>samples.at(-1).rpm)return null;
    let lo=0,hi=samples.length-1;
    while(hi-lo>1){const mid=(lo+hi)>>1;if(samples[mid].rpm<=rpm)lo=mid;else hi=mid;}
    const a=samples[lo],b=samples[hi],t=a===b?0:(rpm-a.rpm)/(b.rpm-a.rpm);
    return {rpm,nm:a.nm+(b.nm-a.nm)*t,hp:a.hp+(b.hp-a.hp)*t};
  }
  function chartMaximum(value){
    const target=Math.max(5,value*1.08/5),pow=10**Math.floor(Math.log10(target));
    return 5*Math.ceil(target/pow)*pow;
  }
  const newState = car => ({
    phase:'idle', rpm:car.idle, rollers:0, wheelAngle:0, rollerAngle:0, load:.05,
    surfaceTravel:0, pitch:0, pitchV:0, heave:0, heaveV:0, wheelNm:0, engineEqNm:0, hp:0, time:0, outcome:'', samples:[],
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
      // Wheel power is measured at the rollers. Reference the torque to
      // engine RPM, not wheel angular speed (which includes gear multiplication).
      s.engineEqNm=s.hp*WATTS_PER_HP/Math.max(1,s.rpm*RPM);
      const last = s.samples.at(-1);
      if (clutch>=1 && s.rpm>=car.firstSample && (!last || s.rpm>last.rpm+32 || s.rpm>=car.redline)) {
        s.samples.push({rpm:s.rpm, nm:s.engineEqNm, hp:s.hp});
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
      s.hp = 0;s.engineEqNm=0;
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
    s.surfaceTravel+=s.rollers*ROLLER_RADIUS*STEP;
  };
  function coast(s, finished) {
    if(s.phase!=='pull')return;
    s.phase='coast';
    s.time=0;
    s.outcome=finished?'PASSE TERMINÉE':'PASSE INTERROMPUE';
  }
  function drivenMask(explicit,mode){
    if(Array.isArray(explicit)&&explicit.length===2&&explicit.every(v=>typeof v==='boolean')&&explicit.some(Boolean))return explicit;
    switch(mode?.kind){
      case 'rwd':return [true,false];
      case 'awd':return [true,true];
      case '4wd':return mode.engaged===false?(mode.primary==='front'?[false,true]:[true,false]):[true,true];
      case 'fwd':return [false,true];
      default:return null;
    }
  }
  function fitRig(m,mode){
    const driven=drivenMask(m?.drivenAxles,mode);
    if(!m||!driven||!Array.isArray(m.axles)||!Array.isArray(m.axleY)||!Array.isArray(m.radii)||
       ![m.axles,m.axleY,m.radii].every(a=>a.length===2&&a.every(Number.isFinite))||
       !Number.isFinite(m.width)||!Number.isFinite(m.height)||m.width<=0||m.height<=0||
       !(m.axles[0]<m.axles[1])||
       m.axles.some((x,i)=>x<m.radii[i]||x>m.width-m.radii[i]||m.radii[i]<=0||m.axleY[i]<m.radii[i]||m.axleY[i]+m.radii[i]>m.height))return null;
    // Both axle wells and tie-downs have margins wider than the body.
    const span=(m.axles[1]-m.axles[0])+2.65*(m.radii[0]+m.radii[1]);
    const scale=Math.min(820/m.width,860/span,345/m.height);
    const width=m.width*scale,height=m.height*scale,x=(1100-width)/2;
    const y=492-scale*Math.max(...m.axleY.map((a,i)=>a+m.radii[i]));
    const axles=m.axles.map((a,i)=>{
      const axleX=x+a*scale,axleY=y+m.axleY[i]*scale,tireRadius=m.radii[i]*scale;
      const metres=Number.isFinite(m.tireRadiiMetres?.[i])&&m.tireRadiiMetres[i]>0?m.tireRadiiMetres[i]:TYRE_RADIUS;
      const drumRadius=tireRadius*ROLLER_RADIUS/metres;
      const separation=Math.max(drumRadius+2,.77*tireRadius);
      const depth=Math.sqrt((tireRadius+drumRadius)**2-separation**2);
      const drums=driven[i]?[-1,1].map(side=>({x:axleX+side*separation,y:axleY+depth,r:drumRadius})):null;
      return {x:axleX,y:axleY,r:tireRadius,metres,drums};
    });
    if(axles.some(a=>a.drums?.some(d=>!Number.isFinite(d.y))))return null;
    return {x,y,width,height,axles};
  }
  function rigAngles(rig,distance){
    return {wheels:rig.axles.map(a=>a.drums?distance/a.metres%TAU:0),roller:-(distance/ROLLER_RADIUS%TAU)};
  }
  // Physical conversions are testable without DOM, canvas, or audio.
  if (typeof module !== 'undefined' && module.exports) {
    module.exports={newState,stepBench,coast,fitRig,rigAngles,units,sampleAtRpm,chartMaximum};
    return;
  }
  const qs = id => document.getElementById(id);
  const nf = new Intl.NumberFormat('fr-CA',{maximumFractionDigits:0});
  const text = (el,value) => { if(el && el.textContent!==value) el.textContent=value; };
  const fmt = v => nf.format(v);
  const ids={dyno:'garage-dyno','dyno-car-art':'dyno-car-art','dyno-state':'dyno-state','dyno-chart':'dyno-chart',
    'rpm-out':'dyno-rpm-out','gas-out':'dyno-load-out','hp-out':'dyno-hp-out','tq-out':'dyno-tq-out',
    pull:'dyno-pull',stop:'dyno-stop',upgrade:'dyno-upgrade-curve',curveDialog:'dyno-curve-dialog',curveAccept:'dyno-curve-accept',curveCancel:'dyno-curve-cancel'};
  const motion=matchMedia('(prefers-reduced-motion: reduce)');
  let inputs, dom, currentCar, state, present=false, raf=0, previous=0, carry=0, lastChart=0,hoverRpm=null,plot=null,lastSweep=null;
  const n=v=>Number(v.toFixed(2));
  function drawRig(rig){
    const frame=qs('dyno-car-frame'),base=qs('dyno-rig'),chocks=qs('dyno-chocks');
    if(!rig){frame.setAttribute('width',0);base.replaceChildren();chocks.replaceChildren();return;}
    const {x,y,width,height,axles}=rig;
    for(const [key,value] of Object.entries({x,y,width,height}))frame.setAttribute(key,n(value));
    const hardware=[],blocks=[];
    hardware.push('<ellipse cx="550" cy="495" rx="'+n(width*.45)+'" ry="15" fill="#17242c" opacity=".65"/>');
    for(const [i,a] of axles.entries()){
      const cx=n(a.x),ground=n(a.y+a.r);
      if(!a.drums){
        const w=n(a.r*.96);
        hardware.push('<path d="M'+n(cx-w)+' '+(ground-10)+'h'+2*w+'l10 22h-'+(2*w+20)+'Z" fill="url(#dyno-deck)" opacity=".6"/><ellipse cx="'+cx+'" cy="'+ground+'" rx="'+n(a.r*.44)+'" ry="4" fill="#162329" opacity=".8"/>');
        // A low wedge touches the tread close to the deck. It is not a clamp
        // and does not extend over the sidewall below the hub.
        const wedge='<path d="M14 1h34l2 3H12z" fill="#1b262c" opacity=".72"/>'+
          '<path d="M16 0 35-11h12V0Z" fill="#3b4549" stroke="#202b30" stroke-width="1.4"/>'+
          '<path d="m16 0 19-11h11l-6 3h-5L22 0Z" fill="#68757a"/>'+
          '<path d="M38-8h5v6h-5z" fill="#a89558"/>';
        blocks.push('<g transform="translate('+cx+' '+ground+') scale('+n(a.r/64)+')">'+wedge+'<g transform="scale(-1 1)">'+wedge+'</g></g>');
        continue;
      }
      const first=a.drums[0],last=a.drums[1],left=n(first.x-first.r-12),right=n(last.x+last.r+24);
      const top=n(first.y-first.r-14),bottom=529,well='M'+(left+17)+' '+top+'H'+right+'L'+(right+8)+' '+bottom+'H'+(left-12)+'Z';
      hardware.push('<clipPath id="dyno-well-'+i+'"><path d="'+well+'"/></clipPath><path d="'+well+'" fill="#202d31" stroke="#7f9194" stroke-width="1.6"/><g clip-path="url(#dyno-well-'+i+')">');
      for(const [j,d] of a.drums.entries()){
        // The car sprite is almost side-on. Keep the drum axis nearly
        // perpendicular to the image, with a short, consistent foreshortening.
        const r=d.r,near=-r*.075,nearY=r*.08,far=r*.145,farY=-r*.13;
        const x1=n(near),y1=n(nearY),dx=n(far-near),dy=n(farY-nearY);
        const shell='M'+x1+' '+n(y1-r)+'l'+dx+' '+dy+'a'+n(r)+' '+n(r)+' 0 0 1 0 '+n(2*r)+'l'+(-dx)+' '+(-dy)+'Z';
        const clip='dyno-shadow-'+i+'-'+j;
        // Contact shadow is above the drum art but beneath the car. Its
        // origin is the common point on the two tangent circles.
        const contactX=(a.x-d.x)*r/(a.r+r),contactY=(a.y-d.y)*r/(a.r+r);
        hardware.push('<g transform="translate('+n(d.x)+' '+n(d.y)+')"><path d="'+shell+'" fill="url(#dyno-drum-steel)" stroke="#30424a" stroke-width="1.6"/>'+
          '<path data-drum-ribs data-r="'+n(r)+'" data-x="'+x1+'" data-y="'+y1+'" data-dx="'+dx+'" data-dy="'+dy+'" stroke="#354853" fill="none" stroke-width="1.5"/>'+
          '<circle cx="'+x1+'" cy="'+y1+'" r="'+n(r)+'" fill="url(#dyno-drum-cap)" stroke="#25363e" stroke-width="1.7"/>'+
          '<circle cx="'+x1+'" cy="'+y1+'" r="'+n(r*.76)+'" fill="#344950" stroke="#778a8d" stroke-width="1.2"/>'+
          '<path d="M'+n(x1-r*.88)+' '+n(y1-r*.18)+'a'+n(r*.9)+' '+n(r*.9)+' 0 0 1 '+n(r*1.76)+' 0" stroke="#9aabad" stroke-width="1.3" fill="none" opacity=".63"/>'+
          '<g data-drum-end data-x="'+x1+'" data-y="'+y1+'"><path d="M0-'+n(r*.35)+'v-'+n(r*.25)+' M'+n(r*.35)+' 0h'+n(r*.25)+' M0 '+n(r*.35)+'v'+n(r*.25)+'" stroke="#b3c5cc" stroke-width="2"/></g>'+
          '<clipPath id="'+clip+'"><path d="'+shell+'"/><circle cx="'+x1+'" cy="'+y1+'" r="'+n(r)+'"/></clipPath>'+
          '<ellipse data-drum-shadow cx="'+n(contactX)+'" cy="'+n(contactY+3)+'" rx="'+n(r*.53)+'" ry="'+n(r*.29)+'" fill="url(#dyno-contact-ink)" clip-path="url(#'+clip+')"/></g>');
      }
      hardware.push('</g><path d="M'+(left-12)+' '+bottom+'H'+(right+8)+'" stroke="#768b90" stroke-width="2"/>');
    }
    const left=n(x-33),right=n(x+width+33),a=n(x+width*.12),b=n(x+width*.88),mountY=n(y+height*.78);
    for(const [p,t] of [[left,a],[right,b]])hardware.push('<path d="M'+(p-9)+' 529h18v-7h-18Z" fill="#25323a" stroke="#87969f" stroke-width="2"/><path d="M'+p+' 523 '+t+' '+mountY+'" stroke="#1d2021" stroke-width="8"/><path d="M'+p+' 523 '+t+' '+mountY+'" stroke="#be9d61" stroke-width="4"/>');
    base.innerHTML=hardware.join('');chocks.innerHTML=blocks.join('');
    dom.drumEnds=[...base.querySelectorAll('[data-drum-end]')];
    dom.drumSurfaces=[...base.querySelectorAll('[data-drum-ribs]')];
    dom.dyno.querySelector('.dyno-bench').dataset.driven=axles.map(a=>a.drums?'1':'0').join('');
  }
  function drawCar(){
    if(!state||!currentCar.rig)return;
    const animate=!motion.matches;
    const {wheels,roller}=rigAngles(currentCar.rig,animate?state.surfaceTravel:0);
    window.dragCivicDyno?.(dom['dyno-car-art'],{
      modified:currentCar.modified,wheelAngles:wheels,pitch:animate?state.pitch:0,heave:animate?state.heave:0,
    });
    for(const end of dom.drumEnds)end.setAttribute('transform','translate('+end.dataset.x+' '+end.dataset.y+') rotate('+roller*180/Math.PI+')');
    for(const surface of dom.drumSurfaces){
      const {r,x,y,dx,dy}=surface.dataset;
      let ribs='';
      for(let i=0;i<12;i++){
        const phase=roller+i*TAU/12;
        if(Math.sin(phase)>=-.09)continue;
        ribs+='M'+n(+x+r*Math.cos(phase))+' '+n(+y+r*Math.sin(phase))+'l'+dx+' '+dy;
      }
      surface.setAttribute('d',ribs);
      surface.style.opacity=String(1/(1+state.rollers*.006));
    }
  }
  function setup(){
    const a=inputs.getCar();
    const redline=clamp(pick(a.redline,6900),1500,16000), idle=clamp(redline*.12,600,900);
    const reduction=clamp(pick(a.reduction,6),1,30);
    const wheelTorque=typeof a.wheelTorque==='function'?a.wheelTorque:()=>-1;
    const rig=fitRig(a.geometry,a.driveMode);
    const operable=Boolean(rig)&&a.operable!==false && wheelTorque(redline*.6)>0;
    const firstSample=Math.min(redline-50,Math.max(1500,idle+180));
    const estimates=Array.from({length:41},(_,i)=>{
      const rpm=firstSample+(redline-firstSample)*i/40,nm=Math.max(0,pick(wheelTorque(rpm),0));
      return [nm/reduction,nm*rpm*RPM/reduction/WATTS_PER_HP];
    });
    const car={redline,idle,reduction,wheelTorque,operable,rig,firstSample,engineOperable:a.engineOperable!==false,
      signature:JSON.stringify([a.key,redline,reduction,a.modified,a.torqueModel,operable,a.geometry?.drivenAxles,estimates]),
      modified:Boolean(a.modified),torqueModel:a.torqueModel??1,
      plotStart:Math.floor(Math.max(0,firstSample-80)/500)*500,
      plotEnd:Math.ceil((redline+80)/500)*500};
    // Forecast this exact fixed-step pull on an isolated state. The measured
    // graph never changes scale at the result, even with different upgrades.
    // If a sweep cannot finish, use the conservative theoretical envelope.
    const forecast=newState(car);forecast.phase='pull';
    if(operable)for(let i=0;i<7200&&forecast.phase==='pull';i++)stepBench(forecast,car,1);
    const complete=operable&&forecast.outcome==='PASSE TERMINÉE'&&forecast.samples.length>=2;
    const maximum=(key,index,min)=>chartMaximum(Math.max(min,...(complete?forecast.samples.map(p=>p[key]):estimates.map(e=>e[index]))));
    car.maxNm=maximum('nm',0,40);car.maxHp=maximum('hp',1,40);
    return car;
  }
  function setPhase(){
    dom.pull.disabled=!currentCar.operable||state.phase!=='idle';
    dom.stop.disabled=state.phase!=='pull';
    dom.upgrade.hidden=currentCar.torqueModel!==1;
    dom.upgrade.disabled=state.phase!=='idle'||!inputs.canUpgradeCurve?.();
    dom.dyno.classList.toggle('is-pulling',state.phase!=='idle');
    text(dom['dyno-state'],!currentCar.operable?'VÉHICULE INDISPONIBLE':state.phase==='pull'?'PASSE EN COURS':state.phase==='coast'?'RETOUR AU RALENTI':state.outcome||'AU RALENTI');
  }
  function chart(){
    const {maxNm,maxHp,plotStart,plotEnd} = currentCar;
    const {samples,phase,rpm,load,engineEqNm,hp}=state;
    const running=phase==='pull', has=samples.length>0;
    const u=units(inputs.getUnits?.());
    text(dom['rpm-out'],currentCar.engineOperable?fmt(rpm):'—');
    text(dom['gas-out'],currentCar.engineOperable?fmt(load*100)+' %':'—');
    text(dom['hp-out'].previousElementSibling,running||!has?'Puissance aux roues':'Puissance max. aux roues');
    text(dom['tq-out'].previousElementSibling,running||!has?'Couple équiv. moteur':'Couple max. équiv. moteur');
    const peak=key=>samples.reduce((m,p)=>Math.max(m,p[key]),0);
    text(dom['hp-out'],running?fmt(hp*u.power.scale)+' '+u.power.label:has?fmt(peak('hp')*u.power.scale)+' '+u.power.label:'—');
    text(dom['tq-out'],running?fmt(engineEqNm*u.torque.scale)+' '+u.torque.label:has?fmt(peak('nm')*u.torque.scale)+' '+u.torque.label:'—');
    const topNm=maxNm,topHp=maxHp;
    const plotX=r=>80+846*(r-plotStart)/(plotEnd-plotStart);
    const plotY=(v,max)=>417-370*v/max;
    const torqueY=nm=>plotY(nm,topNm),powerY=hp=>plotY(hp,topHp);
    plot={plotStart,plotEnd,plotX,torqueY,powerY,u};
    let grid='';
    for(let i=0;i<=5;i++){
      const y=plotY(i,5);
      grid+='<path d="M80 '+y+'H926" stroke="#304653"/><text x="66" y="'+(y+5)+'" text-anchor="end">'+fmt(topNm*u.torque.scale*i/5)+'</text><text x="940" y="'+(y+5)+'">'+fmt(topHp*u.power.scale*i/5)+'</text>';
    }
    const xTick=plotEnd-plotStart>9000?2000:1000;
    for(let r=Math.ceil(plotStart/xTick)*xTick;r<=plotEnd;r+=xTick){
      const x=plotX(r);
      grid+='<path d="M'+x+' 47V417" stroke="#293d4a"/><text x="'+x+'" y="446" text-anchor="middle">'+fmt(r)+'</text>';
    }
    const line=(key,y)=>samples.map((p,i)=>(i?'L':'M')+plotX(p.rpm).toFixed(1)+' '+y(p[key]).toFixed(1)).join(' ');
    const p=running?samples.at(-1):null;
    const marker=p?'<path d="M'+plotX(p.rpm)+' 47V417" stroke="#aabbc3" stroke-dasharray="4 5"/><circle r="5" fill="#aee2f5" cx="'+plotX(p.rpm)+'" cy="'+torqueY(p.nm)+'"/><circle r="5" fill="#d3e4aa" cx="'+plotX(p.rpm)+'" cy="'+powerY(p.hp)+'"/>':'';
    dom['dyno-chart'].innerHTML='<g fill="#acbec8" font-family="monospace" font-weight="600" font-size="19">'+grid+
      '<text x="46" y="28" fill="#aee2f5">'+u.torque.label+'</text><text x="940" y="28" fill="#d3e4aa">'+u.power.label+'</text><text x="504" y="474" text-anchor="middle">tr/min</text></g><g fill="none"><path d="'+line('nm',torqueY)+'" stroke="#aee2f5" stroke-width="4"/><path d="'+line('hp',powerY)+'" stroke="#d3e4aa" stroke-width="4"/>'+marker+'</g><g id="dyno-hover" pointer-events="none"></g>';
    dom['dyno-chart'].dataset.inspectable=String(!running&&samples.length>=2);
    dom['dyno-chart'].dataset.scale=[topNm,topHp,plotStart,plotEnd].join(',');
    drawHover();
  }
  function drawHover(){
    const svg=dom?.['dyno-chart'],g=svg?.querySelector('#dyno-hover');
    if(!g)return;
    const p=state.phase==='pull'||hoverRpm===null?null:sampleAtRpm(state.samples,hoverRpm);
    if(!p||!plot){g.replaceChildren();svg.setAttribute('aria-label','Puissance et couple en fonction du régime. Utiliser les flèches après une passe.');return;}
    const {plotX,torqueY,powerY,u}=plot,x=plotX(p.rpm),left=x+250>926?x-252:x+12;
    const torque=fmt(p.nm*u.torque.scale)+' '+u.torque.label,power=fmt(p.hp*u.power.scale)+' '+u.power.label,rpm=fmt(p.rpm)+' tr/min';
    g.innerHTML='<path d="M'+x+' 47V417" stroke="#dce7ec" stroke-width="1.5" stroke-dasharray="4 5"/>'+
      '<circle r="6" cx="'+x+'" cy="'+torqueY(p.nm)+'" fill="#aee2f5" stroke="#17242d" stroke-width="2"/>'+
      '<circle r="6" cx="'+x+'" cy="'+powerY(p.hp)+'" fill="#d3e4aa" stroke="#17242d" stroke-width="2"/>'+
      '<g transform="translate('+left+' 59)" font-family="system-ui" font-size="20" font-weight="650"><rect width="240" height="103" rx="3" fill="#101b25" stroke="#6c818d" stroke-width="1.5"/>'+
      '<text x="12" y="27" fill="#e7eef3">'+rpm+'</text><text x="12" y="58" fill="#d3e4aa">Puissance</text><text x="228" y="58" text-anchor="end" fill="#d3e4aa">'+power+'</text>'+
      '<text x="12" y="86" fill="#aee2f5">Couple</text><text x="228" y="86" text-anchor="end" fill="#aee2f5">'+torque+'</text></g>';
    svg.setAttribute('aria-label',rpm+' · '+power+' · '+torque);
  }
  function hoverAt(event){
    if(!present||!plot||state.phase==='pull'||state.samples.length<2)return;
    const svg=dom['dyno-chart'],transform=svg.getScreenCTM();
    if(!transform)return;
    const point=new DOMPoint(event.clientX,event.clientY).matrixTransform(transform.inverse());
    hoverRpm=point.x>=80&&point.x<=926&&point.y>=47&&point.y<=417?
      plot.plotStart+(point.x-80)/846*(plot.plotEnd-plot.plotStart):null;
    drawHover();
  }
  function stepHover(event){
    if(!present||state.phase==='pull'||state.samples.length<2||!['ArrowLeft','ArrowRight','Home','End','Escape'].includes(event.key))return;
    event.preventDefault();
    if(event.key==='Escape'){hoverRpm=null;drawHover();return;}
    const first=state.samples[0].rpm,last=state.samples.at(-1).rpm;
    hoverRpm=event.key==='Home'?first:event.key==='End'?last:clamp((hoverRpm??first)+(event.key==='ArrowLeft'?-100:100),first,last);
    drawHover();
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
      const throttle=1; // Standard power pull; coastdown still releases load.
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
    present=true;currentCar=setup();state=newState(currentCar);hoverRpm=null;plot=null;
    if(lastSweep?.signature===currentCar.signature){state.samples=lastSweep.samples.map(p=>({...p}));state.outcome=lastSweep.outcome;}
    else lastSweep=null;
    previous=carry=lastChart=0;
    drawRig(currentCar.rig);
    const axle=currentCar.rig?.axles;
    text(qs('dyno-layout-label'),!axle?'Banc à rouleaux':axle.every(a=>a.drums)?'Banc synchronisé · Intégrale':axle[0].drums?'Banc à rouleaux · Propulsion':'Banc à rouleaux · Traction avant');
    text(qs('dyno-name'),(currentCar.modified?'Civic EK bricolée':'Civic EK d’origine')+' · 3e rapport');
    const note=qs('dyno-audio-status');
    text(note,'Puissance aux roues · couple rapporté au régime moteur · modèle du jeu'+(currentCar.torqueModel===1?' · ancienne courbe (mise à jour facultative)':''));
    drawCar();setPhase();chart();unlock(event);
    raf=requestAnimationFrame(tick);
  }
  function leave(){
    if(!present)return;
    if(dom.curveDialog.open)dom.curveDialog.close();
    if(state?.samples.length&&state.outcome==='PASSE TERMINÉE')lastSweep={signature:currentCar.signature,samples:state.samples.map(p=>({...p})),outcome:state.outcome};
    else lastSweep=null;
    present=false;hoverRpm=null;plot=null;cancelAnimationFrame(raf);raf=0;inputs.sendAudio?.(null);
  }
  function init(options){
    if(inputs)return;
    const els=Object.fromEntries(Object.entries(ids).map(([k,id])=>[k,qs(id)]));
    if(Object.values(els).some(el=>!el))return;
    inputs=options;dom=els;
    const svg=dom['dyno-chart'];svg.setAttribute('tabindex','0');
    svg.addEventListener('pointermove',hoverAt);
    svg.addEventListener('pointerleave',()=>{hoverRpm=null;if(present)drawHover();});
    svg.addEventListener('keydown',stepHover);
    svg.addEventListener('blur',()=>{hoverRpm=null;if(present)drawHover();});
    dom.upgrade.addEventListener('click',()=>{
      if(present&&currentCar.torqueModel===1&&state.phase==='idle'&&inputs.canUpgradeCurve?.()){dom.curveDialog.showModal();dom.curveCancel.focus();}
    });
    dom.curveCancel.addEventListener('click',()=>dom.curveDialog.close());
    dom.curveAccept.addEventListener('click',()=>{
      if(present&&currentCar.torqueModel===1&&state.phase==='idle'&&inputs.canUpgradeCurve?.()&&inputs.upgradeCurve?.()){dom.curveDialog.close();leave();lastSweep=null;enter();}
    });
    dom.pull.addEventListener('click',e=>{
      if(!present||state.phase!=='idle'||!currentCar.operable)return;
      hoverRpm=null;lastSweep=null;state.phase='pull';state.time=0;state.samples=[];state.outcome='';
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
  window.dragDyno=Object.freeze({init,enter,leave,units,refreshUnits(){if(present)chart();},get active(){return present}});
})();
