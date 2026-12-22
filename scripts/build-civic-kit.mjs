import {readFile,writeFile} from 'node:fs/promises';
const asset = name => new URL('../web/civic-sprite/'+name, import.meta.url);
const files={body:'body.png',paintMask:'paint-mask.png',underlay:'underlay.svg',stock:'wheel-stock.svg',modified:'wheel-modified.svg',rotor:'rotor.svg',caliper:'caliper.svg'};
const manifest=JSON.parse(await readFile(asset('manifest.json'),'utf8'));
const images=Object.fromEntries(await Promise.all(Object.entries(files).map(async([name,file])=>{
 const type=file.endsWith('.png')?'image/png':'image/svg+xml';
 return [name,'data:'+type+';base64,'+await readFile(asset(file),'base64')];
})));
const code=await readFile(new URL('../web/f-sprites.js', import.meta.url),'utf8');
await writeFile(new URL('../dist/f-sprite-kit.js',import.meta.url),'window.dragCivicAssets='+JSON.stringify({manifest,images})+';\n'+code);
