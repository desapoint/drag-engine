/* Canvas compositor. Wheel and rotor rotate together; caliper and exterior never do. */
(() => {
  // Presentation-only longitudinal load. Speed comes from the fixed-step race
  // and runoff; the suspension never feeds back into either physics model.
  const newRaceSuspension=()=>({speed:null,acceleration:0,pitch:0,pitchRate:0,heave:0,heaveRate:0,spinTravel:0});
  const clamp=(n,lo,hi)=>Math.max(lo,Math.min(hi,n));
  function advanceRaceSuspension(s,speed,dt){
    if(!Number.isFinite(speed)||!Number.isFinite(dt)||dt<=0)return;
    dt=Math.min(dt,1/60);
    speed=clamp(speed,0,150);
    const measured=s.speed===null?0:clamp((speed-s.speed)/dt,-12,12);
    s.speed=speed;
    // Filter the initial derivative, then respond with damped chassis pitch.
    // A torque cut can unload the suspension without an artificial shift jolt.
    s.acceleration+=(measured-s.acceleration)*-Math.expm1(-dt*15);
    const pitchTarget=clamp(-s.acceleration*.0027,-.023,.023);
    const heaveTarget=clamp(-s.acceleration*.28,-2.5,2.5);
    s.pitchRate+=(94*(pitchTarget-s.pitch)-14*s.pitchRate)*dt;
    s.heaveRate+=(118*(heaveTarget-s.heave)-15*s.heaveRate)*dt;
    s.pitch+=s.pitchRate*dt;
    s.heave+=s.heaveRate*dt;
    if(Math.abs(s.acceleration)<.003&&Math.abs(s.pitch)<.00008&&Math.abs(s.pitchRate)<.001&&
        Math.abs(s.heave)<.025&&Math.abs(s.heaveRate)<.2){
      s.pitch=s.heave=s.pitchRate=s.heaveRate=0;
    }
  }
  // The Rust alpha supplies normalized slip intensity, not a measured angular
  // tire velocity. Translate it to bounded visual excess tread travel only.
  function advanceDrivenWheelSpin(s,speed,slip,dt){
    if(!Number.isFinite(speed)||!Number.isFinite(slip)||!Number.isFinite(dt)||dt<=0)return;
    s.spinTravel+=clamp(slip,0,1)*(5+Math.min(clamp(speed,0,150),20)*.6)*Math.min(dt,1/60);
  }
  function drivenContactPoints(m,rect){
    if(!m||!rect||!(rect.width>0&&rect.height>0&&m.width>0&&m.height>0))return [];
    return m.axles.flatMap((x,i)=>m.drivenAxles?.[i]?[{
      axle:i,x:rect.left+x/m.width*rect.width,
      y:rect.top+(m.axleY[i]+m.radii[i])/m.height*rect.height,
    }]:[]);
  }
  function wheelAnglesForTravel(m,travel,spinTravel=0){
    return m.axles.map((_,i)=>{
      const radius=m.tireRadiiMetres?.[i]||.29;
      const metres=travel+(m.drivenAxles?.[i]?spinTravel:0);
      const turns=metres/(radius*2*Math.PI);
      return ((Math.round(turns*96)%96+96)%96)*(2*Math.PI/96);
    });
  }
  if(typeof module!=='undefined'&&module.exports){
    module.exports={newRaceSuspension,advanceRaceSuspension,advanceDrivenWheelSpin,drivenContactPoints,wheelAnglesForTravel};
    return;
  }
  const raceMotionPreference=matchMedia('(prefers-reduced-motion: reduce)');
  let raceSprings=[newRaceSuspension(),newRaceSuspension()];
  window.dragCivicRaceMotion=Object.freeze({
    step(playerSpeed,rivalSpeed,dt,playerSlip=0){
      advanceRaceSuspension(raceSprings[0],playerSpeed,dt);
      advanceRaceSuspension(raceSprings[1],rivalSpeed,dt);
      if(!raceMotionPreference.matches)advanceDrivenWheelSpin(raceSprings[0],playerSpeed,playerSlip,dt);
    },
    contacts(rect){return drivenContactPoints(window.dragCivicAssets?.manifest,rect);},
    reset(){raceSprings=[newRaceSuspension(),newRaceSuspension()];},
  });
  const kit = window.dragCivicAssets;
  if (!kit) return;
  const { manifest:m, images:sources } = kit;
  const all = Object.fromEntries(Object.entries(sources).map(([key,url])=>[key,new Image()]));
  const colors = ['#22b4b6','#e07543','#b3a26b','#a786dc','#d7e1ea'];
  const legacyGroups=[0,0,1,1,2,2,2,0];
  const expand=old=>legacyGroups.map(i=>old[i]);
  const defaultPaint=[expand([0,0,0]),expand([2,0,1])];
  let built=false,configuration=0,paint=defaultPaint.map(row=>row.slice());
  let paintMaterial, panelAt, originalBody;
  const panels=m.paintPanels;

  const composites = new Map();
  const $ = id => document.getElementById(id);
  for (const [key,img] of Object.entries(all)) img.src=sources[key];
  const ready=Promise.all(Object.values(all).map(img=>img.decode()));
  function graphics() {
    const canv=document.createElement('canvas');
    canv.width=m.width;canv.height=m.height;
    return canv;
  }
  function buildPanelMap(){
    const canvas=graphics(), ctx=canvas.getContext('2d',{willReadFrequently:true});
    const total=m.width*m.height;
    ctx.drawImage(all.paintMask,0,0);
    const mask=ctx.getImageData(0,0,m.width,m.height).data;
    // Authored material mask and closed Bézier paths are independent: no
    // geometric panel can tint an unpainted material such as a lamp or trim.
    paintMaterial=new Uint8Array(total);
    panelAt=new Uint8Array(total);
    panelAt.fill(panels.findIndex(p=>p.fallback));
    for(let i=0;i<total;i++)paintMaterial[i]=mask[i*4+3];
    for(const [i,panel] of panels.entries()){
      if(panel.fallback)continue;
      ctx.clearRect(0,0,m.width,m.height);
      ctx.fill(new Path2D(panel.path));
      const shape=ctx.getImageData(0,0,m.width,m.height).data;
      for(let j=0;j<total;j++)if(shape[j*4+3]>=128)panelAt[j]=i;
    }
    ctx.clearRect(0,0,m.width,m.height);
    ctx.drawImage(all.body,0,0);
    originalBody=ctx.getImageData(0,0,m.width,m.height);
    // Leave the fore- and background mix at the inked edges as drawn. The
    // same coverage gates paint, the hover preview and all vehicle scenes.
    const body=originalBody.data;
    for(let i=0;i<total;i++){
      const k=i*4,r=body[k],g=body[k+1],b=body[k+2];
      if(!body[k+3]||g-r<24||b-r<18||g<b*.80||b<g*.66)paintMaterial[i]=0;
    }
  }
  // Shared hand-lit body finish for title, garage, dyno, map and track.
  // Broad light/shadow steps read as inked shapes; a little of the master
  // value is retained to preserve metallic character and curved bodywork.
  const bodyValues=[30,52,76,105,139,174,205,234];
  const celLuma=Array.from({length:256},(_,value)=>{
    if(value<=bodyValues[0]||value>=bodyValues.at(-1))return value;
    const hi=bodyValues.findIndex(t=>t>value);
    const a=bodyValues[hi-1],b=bodyValues[hi];
    const u=Math.max(0,Math.min(1,((value-a)/(b-a)-.37)/.26));
    const band=a+(b-a)*u*u*(3-2*u);
    return value*.24+band*.76;
  });
  function shell(palette) {
    const key=palette.join(',');
    if(composites.has(key)) return composites.get(key);
    const canvas=graphics(), ctx=canvas.getContext('2d',{willReadFrequently:true});
    const data=new ImageData(new Uint8ClampedArray(originalBody.data),m.width,m.height),v=data.data;
    const tints=palette.map(c=>[1,3,5].map(j=>parseInt(colors[c].slice(j,j+2),16)));
    for(let k=0;k<v.length;k+=4){
      const r=v[k],g=v[k+1],b=v[k+2];
      const material=paintMaterial[k/4]/255;
      if(!material)continue;
      const panel=panelAt[k/4];
      const luminance=.2*r+.65*g+.15*b;
      const banded=celLuma[Math.round(luminance)];
      // Soften only the transition into linework and anti-aliased fringes.
      const saturation=Math.max(0,Math.min(1,(Math.min(g-r,b-r)-18)/24));
      const coverage=Math.min(1,v[k+3]/230)*saturation;
      const lit=luminance+(banded-luminance)*coverage;
      if(palette[panel]===0){
        const factor=lit/Math.max(1,luminance);
        for(let c=0;c<3;c++)v[k+c]=Math.min(255,v[k+c]*factor);
      }else{
        const pigment=tints[panel],shade=lit/142;
        for(let c=0;c<3;c++)v[k+c]+= (Math.min(255,pigment[c]*shade)-v[k+c])*Math.min(1,material*1.02);
      }
    }
    ctx.putImageData(data,0,0);
    if(composites.size>=16) composites.delete(composites.keys().next().value);
    composites.set(key,canvas);return canvas;
  }
  function canvasAt(host) {
    if(!host) return null;
    const existing=host.querySelector('canvas');
    if(existing)return existing;
    // The closer race camera can display the car much wider than the old
    // 288px buffer. Composite at the artwork's native resolution.
    return host.appendChild(graphics());
  }
  function draw(canvas, modified, angle, colors, pose = null) {
    if(!canvas || !built) return;
    const ctx=canvas.getContext('2d');
    ctx.setTransform(canvas.width/m.width,0,0,canvas.height/m.height,0,0);
    ctx.clearRect(0,0,m.width,m.height);
    const chassis = img => {
      if(pose && (pose.pitch || pose.heave)){
        ctx.save();ctx.translate(480,220+pose.heave);ctx.rotate(pose.pitch);ctx.translate(-480,-220);
        ctx.drawImage(img,0,0,m.width,m.height);ctx.restore();
      } else ctx.drawImage(img,0,0,m.width,m.height);
    };
    chassis(all.underlay);
    for(const [i,x] of m.axles.entries()){
      const y=m.axleY[i], r=m.radii[i];
      const layer=(asset,a)=>{
        ctx.save();ctx.translate(x,y);ctx.rotate(a);
        ctx.drawImage(asset,-r,-r,r*2,r*2);ctx.restore();
      };
      const wheelAngle=pose?.wheelAngles?.[i]??angle;
      layer(all.rotor,wheelAngle);
      layer(all.caliper,0);
      layer(modified?all.modified:all.stock,wheelAngle);
    }
    chassis(shell(colors));
  }
  function showTitleCar(){
    const host=$('title-car'), canvas=canvasAt(host);
    if(!canvas)return;
    const titlePaint=[3,3,0,3,3,3,3,3], inTitle=()=>document.body.dataset.ui==='title'&&!$('front-end').hidden;
    const motion=matchMedia('(prefers-reduced-motion: reduce)');
    const parked=()=>draw(canvas,true,0,titlePaint);
    parked(); // Decode and composite the complete sprite before it can appear.
    if(!inTitle()||motion.matches||!canvas.animate)return;
    const duration=1420;
    const start='translateX(calc(-125vw - 2rem))';
    const entrance=canvas.animate([{transform:start},{transform:'translateX(0)'}],
      {duration,easing:'cubic-bezier(.25,.54,.22,1)',fill:'both'});
    const wheelRadius=(m.radii[0]+m.radii[1])/2;
    const step=()=>{
      if(!inTitle()||motion.matches||entrance.playState==='finished'){
        parked();entrance.cancel();return;
      }
      const progress=entrance.effect.getComputedTiming().progress??0;
      const renderedWidth=canvas.offsetWidth;
      if(renderedWidth>0){
        const distance=(innerWidth*1.25+32)*(progress-1);
        draw(canvas,true,distance*m.width/renderedWidth/wheelRadius,titlePaint);
      }
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }
  function refreshPreview(){
    draw(canvasAt($('civic-preview')),Boolean(configuration),0,paint[configuration]);
  }
  window.dragCivicPaint=(palettes)=>{
    paint=defaultPaint.map((fallback,i)=>{
      const row=palettes?.[i], normalized=row?.length===3?expand(row):row;
      return fallback.map((color,j)=>{
        const v=normalized?.[j];return Number.isInteger(v)&&v>=0&&v<colors.length?v:color;
      });
    });
    if(built)refreshPreview();
  };
  window.dragCivicPanelPreview=(mod,panel)=>{
    if(!built||!Number.isInteger(panel)||!panels[panel]||!paint[mod])return null;
    const canvas=graphics();draw(canvas,Boolean(mod),0,paint[mod]);
    const ctx=canvas.getContext('2d',{willReadFrequently:true}),data=ctx.getImageData(0,0,m.width,m.height),v=data.data;
    for(let i=0;i<paintMaterial.length;i++){
      if(panelAt[i]!==panel||paintMaterial[i]<128||!v[i*4+3])continue;
      for(let c=0;c<3;c++)v[i*4+c]+=( [231,235,180][c]-v[i*4+c] )*.23*paintMaterial[i]/255;
    }
    ctx.putImageData(data,0,0);return canvas;
  };
  // Dyno shares the actual layers and paint mixer. The rig supplies each
  // axle’s angle while the chassis moves over its fixed hub centers.
  window.dragCivicDyno=(canvas,{modified,wheelAngles,pitch,heave})=>{
    draw(canvas,modified,0,paint[Number(Boolean(modified))],{pitch,heave,wheelAngles});
  };
  // Draw a snapshot from the same layered sprite as the race car without
  // moving its wheel phase or borrowing the live track canvas.
  window.dragCivicRouteCar = mod => {
    if(!built||!paint[mod])return null;
    const canvas=graphics();
    draw(canvas,Boolean(mod),0,paint[mod]);
    // Place the route under the tires, not through the middle of the image.
    const rear=m.axleY[0]+m.radii[0], front=m.axleY[1]+m.radii[1];
    canvas.style.setProperty('--route-pivot-x',((m.axles[0]+m.axles[1])/2/m.width*100)+'%');
    canvas.style.setProperty('--route-pivot-y',((rear+front)/2/m.height*100)+'%');
    canvas.style.setProperty('--route-tire-angle',(Math.atan2(front-rear,m.axles[1]-m.axles[0])*180/Math.PI)+'deg');
    return canvas;
  };
  const lastRaceDrawing=['',''];
  const rivalPaint=Array(8).fill(3);
  function racePose(i,travel){
    const spring=raceSprings[i],reduced=raceMotionPreference.matches;
    const pitch=reduced?0:Math.round(spring.pitch*10000)/10000,heave=reduced?0:Math.round(spring.heave*20)/20;
    const wheelAngles=wheelAnglesForTravel(m,travel,reduced?0:spring.spinTravel);
    return {pitch,heave,wheelAngles};
  }
  window.dragCivicRender = (playerM,rivalM,mod) => {
    if(!built)return;
    if(configuration!==mod){
      configuration=mod;
      refreshPreview();
    }
    const player=racePose(0,playerM),rival=racePose(1,rivalM);
    const keys=[
      [...player.wheelAngles,mod,...paint[mod],player.pitch,player.heave].join(':'),
      [...rival.wheelAngles,rival.pitch,rival.heave].join(':'),
    ];
    if(lastRaceDrawing[0]!==keys[0])draw(canvasAt($('player')),Boolean(mod),0,paint[mod],player);
    if(lastRaceDrawing[1]!==keys[1])draw(canvasAt($('rival')),true,0,rivalPaint,rival);
    lastRaceDrawing[0]=keys[0];lastRaceDrawing[1]=keys[1];
  };
  ready.then(()=>{
    buildPanelMap();built=true;
    document.body.classList.add('civic-art-ready');
    window.dispatchEvent(new Event('drag-civic-art-ready'));
    refreshPreview();
    showTitleCar();
    window.dragCivicRender(0,0,0);
  }).catch(()=>{ /* keep usable if a sprite fails to decode */ });
})();
