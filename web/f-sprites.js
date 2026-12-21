/* Canvas compositor. Wheel and rotor rotate together; caliper and exterior never do. */
(() => {
  const kit = window.dragCivicAssets;
  if (!kit) return;
  const { manifest:m, images:sources } = kit;
  const all = Object.fromEntries(Object.entries(sources).map(([key,url])=>[key,new Image()]));
  const colors = ['#22b4b6','#e07543','#b3a26b','#a786dc','#d7e1ea'];
  const angles = [0,0];
  let built = false, configuration = 0, paint = [[0,0,0],[2,0,1]], bound = false;
  const composites = new Map();
  const $ = id => document.getElementById(id);
  for (const [key,img] of Object.entries(all)) img.src=sources[key];
  const ready=Promise.all(Object.values(all).map(img=>img.decode()));
  function graphics() {
    const canv=document.createElement('canvas');
    canv.width=m.width;canv.height=m.height;
    return canv;
  }
  function edge(points,y) {
    if(y<=points[0][0])return points[0][1];
    for(let i=1;i<points.length;i++){
      const [y1,x1]=points[i], [y0,x0]=points[i-1];
      if(y<=y1)return x0+(y-y0)*(x1-x0)/(y1-y0);
    }
    return points.at(-1)[1];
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
    ctx.drawImage(all.body,0,0);
    const data=ctx.getImageData(0,0,m.width,m.height), v=data.data;
    const tints=palette.map(c=>[1,3,5].map(j=>parseInt(colors[c].slice(j,j+2),16)));
    for(let k=0;k<v.length;k+=4){
      const r=v[k],g=v[k+1],b=v[k+2];
      // The generated body is keyed with teal paint. Neutral glass and lights
      // do not pass the chroma mask. Alpha is never modified.
      if(v[k+3]===0 || g-r<24 || b-r<18 || g<b*0.80 || b<g*0.66) continue;
      const x=(k/4)%m.width, y=Math.floor(k/4/m.width);
      const panel=y<55 ? 0 : x<edge(m.paint.rearCurve,y) ? 0 : x<edge(m.paint.frontCurve,y) ? 1 : 2;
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
        for(let c=0;c<3;c++) v[k+c]=Math.min(255,pigment[c]*shade);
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
  function draw(canvas, modified, angle, colors, bench = null) {
    if(!canvas || !built) return;
    const ctx=canvas.getContext('2d');
    ctx.setTransform(canvas.width/m.width,0,0,canvas.height/m.height,0,0);
    ctx.clearRect(0,0,m.width,m.height);
    const chassis = img => {
      if(bench && (bench.pitch || bench.heave)){
        ctx.save();ctx.translate(480,220+bench.heave);ctx.rotate(bench.pitch);ctx.translate(-480,-220);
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
      const wheelAngle=bench ? (bench.wheelAngles[i]??0) : angle;
      layer(all.rotor,wheelAngle);
      layer(all.caliper,0);
      layer(modified?all.modified:all.stock,wheelAngle);
    }
    chassis(shell(colors));
  }
  function showTitleCar(){
    const host=$('title-car'), canvas=canvasAt(host);
    if(!canvas)return;
    const titlePaint=[3,0,0], inTitle=()=>document.body.dataset.ui==='title'&&!$('front-end').hidden;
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
  function bind() {
    if(bound)return;
    bound=true;
    for (let k=0;k<3;k++) {
      const picker=$('car-color-'+k);
      if(!picker)continue;
      picker.addEventListener('change',()=>{
        const index=Number(picker.value);
        if(index>=0&&index<colors.length){paint[configuration][k]=index;refreshPreview();}
      });
    }
  }
  window.dragCivicPaint=(palettes)=>{
    for(let i=0;i<paint.length;i++) for(let k=0;k<3;k++){
      const v=palettes?.[i]?.[k];
      paint[i][k]=Number.isInteger(v)&&v>=0&&v<colors.length?v:[[0,0,0],[2,0,1]][i][k];
    }
    for(let k=0;k<3;k++)if($('car-color-'+k))$('car-color-'+k).value=paint[configuration][k];
    if(built)refreshPreview();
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
  let last=[NaN,NaN,-1,''];
  window.dragCivicRender = (playerM,rivalM,mod) => {
    if(!built)return;
    if(configuration!==mod){
      configuration=mod;
      for(let k=0;k<3;k++) if($('car-color-'+k))$('car-color-'+k).value=paint[mod][k];
      refreshPreview();
    }
    const phase = meters => Math.round(meters / .29 / (2*Math.PI) * 48) % 48 * (2*Math.PI/48);
    angles[0]=phase(playerM);angles[1]=phase(rivalM);
    const colorKey=paint[mod].join(',');
    if(last[0]!==angles[0]||last[2]!==mod||last[3]!==colorKey)draw(canvasAt($('player')),Boolean(mod),angles[0],paint[mod]);
    if(last[1]!==angles[1])draw(canvasAt($('rival')),true,angles[1],[3,3,3]);
    last=[...angles,mod,colorKey];
  };
  ready.then(()=>{
    built=true;bind();
    for(let k=0;k<3;k++) if($('car-color-'+k))$('car-color-'+k).value=paint[0][k];
    document.body.classList.add('civic-art-ready');
    window.dispatchEvent(new Event('drag-civic-art-ready'));
    refreshPreview();
    showTitleCar();
    window.dragCivicRender(0,0,0);
  }).catch(()=>{ /* keep usable if a sprite fails to decode */ });
})();
