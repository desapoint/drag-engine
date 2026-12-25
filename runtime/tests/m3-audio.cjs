const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const assert=require('node:assert/strict');const [file]=process.argv.slice(2);if(!file)throw Error('Usage: node m3-audio.cjs offline.html');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});let errors=[];p.on('pageerror',e=>errors.push(e.message));p.on('console',m=>{if(m.type()==='error')console.log('console',m.text().slice(0,200))});
await p.addInitScript(()=>{
  const evidence=window.audioEvidence={contexts:[],nodes:[],cues:[],frames:[],errors:[]};
  const make=AudioContext.prototype.createOscillator;
  AudioContext.prototype.createOscillator=function(){const node=make.call(this);const start=node.start.bind(node);node.start=(...args)=>{evidence.cues.push(node.frequency.value);return start(...args)};return node};
  window.AudioContext=new Proxy(AudioContext,{construct(target,args){const ctx=new target(...args);evidence.contexts.push(ctx);return ctx}});
  window.AudioWorkletNode=new Proxy(AudioWorkletNode,{construct(target,args){const node=new target(...args);node.addEventListener('processorerror',()=>evidence.errors.push('processorerror'));const post=node.port.postMessage.bind(node.port);node.port.postMessage=data=>{if(data.frame)evidence.frames.push(data.frame);return post(data)};const analyser=args[0].createAnalyser();analyser.fftSize=2048;node.connect(analyser);evidence.nodes.push({node,analyser});return node}});
  evidence.read=()=>{const a=evidence.nodes[0]?.analyser;let rms=0;if(a){const data=new Float32Array(a.fftSize);a.getFloatTimeDomainData(data);rms=Math.sqrt(data.reduce((v,x)=>v+x*x,0)/data.length)}return{contexts:evidence.contexts.map(x=>x.state),nodes:evidence.nodes.length,cues:evidence.cues,frames:evidence.frames.length,rms,errors:evidence.errors}};
});
await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),{timeout:30000});await p.waitForTimeout(1700);
const click=require('./frame-click.cjs').frameClick(p,500);
await click(350,690,1000);await click(290,810,600);await p.keyboard.press('Control+a');await p.keyboard.insertText('450');await p.waitForTimeout(500);await click(210,884,700);
await p.waitForFunction(()=>audioEvidence.nodes.length===1,{timeout:30000});
await click(1845,51,700);await click(400,389,300);await click(570,505,300);console.log("settings clicked");const prefs=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-audio-v1')));assert(prefs.master<100&&prefs.master>0&&prefs.engine<100&&prefs.engine>0,JSON.stringify(prefs));
await click(74,44,700);await click(1250,51);await click(448,572,4500);await p.keyboard.press('e');await p.waitForTimeout(700);console.log('stage attempt',await p.evaluate(()=>audioEvidence.read()));await p.keyboard.down('w');await p.waitForFunction(()=>audioEvidence.cues.includes(980),null,{timeout:120000}).catch(async e=>{console.log('TIMEOUT',await p.evaluate(()=>audioEvidence.read()));await p.screenshot({path:'/tmp/drag-audio-timeout.png'});throw e;});await p.keyboard.press('e');await p.waitForTimeout(1000);
const e=await p.evaluate(()=>audioEvidence.read());console.log(JSON.stringify(e));assert(e.contexts.includes('running'));assert.equal(e.nodes,1);assert.deepEqual(e.cues.slice(0,4),[560,560,560,980]);assert(e.frames>10);assert(e.rms>0.0001,JSON.stringify(e));assert.equal(e.errors.length,0);assert.equal(errors.length,0,errors.join(';'));await p.keyboard.up('w');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
