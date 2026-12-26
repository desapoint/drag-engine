const {chromium}=require('playwright');
const {pathToFileURL}=require('node:url');
const path=require('node:path');
const fs=require('node:fs');
(async()=>{
  const [file,destination]=process.argv.slice(2);if(!file||!destination)throw Error("Usage: node capture-web.cjs offline.html destination [scene[,scene...]] [width] [height]");
  const width=Number(process.argv[5]||1920),height=Number(process.argv[6]||1080),mobile=process.argv[7]==="touch";
  fs.mkdirSync(destination,{recursive:true});
  const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:["--enable-unsafe-swiftshader","--use-angle=swiftshader","--enable-webgl"]});
  const rosterScenes=["roster-garage-1",...Array.from({length:58},(_,i)=>`roster-garage-${14+i}`),...[14,52,56].flatMap(id=>["parts","dyno","hub","race","paint"].map(view=>`roster-${view}-${id}`)),"roster-race-17"];
  try{
    for(const scene of (process.argv[4]?process.argv[4].split(','):["title","create","starter","starter-fiche","starter-compare","starter-confirm","slots","delete-confirm","garage","driver","bonus","progression","paint","dyno","dyno-hub","dyno-nitrous","diagnostic","maintenance","parts","market","market-confirm","champ","settings","map","map-hover","map-hover-challenge","map-hover-mystery","race","receipt","draft","draft-expanded","draft-block","slots-empty","vehicles","deliveries","race-active","race-instruments","loss","mystery-reveal","champ-failed","ui-kit","ui-kit-variants","ui-kit-dialogs","paint-picker","reward-catalog","receipt-0","receipt-1","receipt-2","receipt-3","receipt-feed-0","receipt-feed-1","receipt-feed-2","receipt-feed-3","race-crossing","race-finish-approach","settings-reset-confirm","preparation","final-ready","final-won","history","induction-turbo","induction-blower","dyno-turbo","race-turbo","fuel-upgrades","cooling-upgrades","dyno-cooled","ecu-stock","ecu-programmable","intake-manifold","airpath","engine-service","boost-control","mazda-garage-8","mazda-garage-9","mazda-garage-10","mazda-garage-11","mazda-garage-12","mazda-garage-13","mazda-parts-8","mazda-dyno-10","mazda-hub-13","mazda-race-8",...rosterScenes])){
      const p=await b.newPage({viewport:{width,height},deviceScaleFactor:mobile?2:1,hasTouch:mobile,isMobile:mobile,offline:true});
      const errors=[];p.on("pageerror",e=>errors.push(e.message));
      const url=pathToFileURL(path.resolve(file));url.searchParams.set("parity",scene);
      await p.goto(url.href,{timeout:180000});await p.waitForFunction(()=>!document.getElementById("boot"),null,{timeout:180000});
      await p.waitForTimeout(1200);
      if(mobile)await p.waitForFunction(()=>{
        const c=document.getElementById("game"),r=c.getBoundingClientRect();
        return navigator.maxTouchPoints>0&&c.width===Math.round(r.width*devicePixelRatio)&&c.height===Math.round(r.height*devicePixelRatio);
      },null,{timeout:15000});
      const png=await p.screenshot({path:path.join(destination,scene+".png")});
      if(mobile){
        const edge=await p.evaluate(async b64=>{
          const bytes=Uint8Array.from(atob(b64),c=>c.charCodeAt(0));
          const img=await createImageBitmap(new Blob([bytes],{type:"image/png"}));
          const w=img.width,h=img.height,cn=new OffscreenCanvas(w,h),ctx=cn.getContext("2d");ctx.drawImage(img,0,0);img.close();
          const {data}=ctx.getImageData(0,0,w,h);
          const samples=x=>{let hits=0;for(let i=1;i<10;i++){let y=Math.round(h*i/10),j=4*(y*w+x);if(Math.max(data[j],data[j+1],data[j+2])>=5)hits++;}return hits;};
          return {w,h,left:samples(2),right:samples(w-3)};
        },png.toString("base64"));
        fs.writeFileSync(path.join(destination,scene+".fullscreen.json"),JSON.stringify(edge));
        if(edge.w!==width*2||edge.h!==height*2||edge.left<3||edge.right<3)throw Error("Mobile scene left a physical edge unpainted: "+scene+" "+JSON.stringify(edge));
      }
      if(errors.length)throw Error(errors.join("\n"));
      await p.close();
    }
  }finally{await b.close();}
})().catch(e=>{console.error(e);process.exit(1);});
