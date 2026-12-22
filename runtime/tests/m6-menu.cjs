// Screenshots of real menu input modes, not a separate mockup.
const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const fs=require('node:fs');const [file,out]=process.argv.slice(2);
if(!file||!out)throw Error('Usage: node m6-menu.cjs offline.html output');
fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
 const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1800);
 const shot=async n=>{await p.waitForTimeout(700);await p.screenshot({path:path.join(out,n+'.png')});};
 await p.mouse.move(15,1040);await shot('neutral');await p.mouse.move(300,690);await shot('mouse-hover');await p.mouse.move(15,1040);await shot('mouse-exit');
 await p.keyboard.press('ArrowDown');await shot('key-first');await p.keyboard.press('ArrowDown');await shot('key-second');await p.mouse.move(20,1030);await shot('key-to-mouse');
 if(errors.length)throw Error(errors.join(';'));
}finally{await b.close();}})().catch(e=>{console.error(e);process.exit(1)});
