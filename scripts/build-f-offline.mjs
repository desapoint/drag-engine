import {readFile,writeFile} from 'node:fs/promises';
const path = name => new URL('../dist/'+name,import.meta.url);
const file = (name,encoding='utf8') => readFile(path(name),encoding);
const [html,css,js,wasm,worklet,sprites,saves,dyno,parts] = await Promise.all([
  file('f.html'),file('f-style.css'),file('f-app.js'),file('drag_engine.wasm','base64'),file('audio-worklet.js','base64'),file('f-sprite-kit.js'),file('f-saves.js'),file('f-dyno.js'),file('f-parts-kit.js'),
]);
const replace = (s,token,value) => {
  if(!s.includes(token)) throw Error('Missing placeholder '+token);
  return s.replace(token,()=>value);
};
const spriteHtml = replace(html,'<script type="module" src="./f-sprite-kit.js"></script>','<script type="module">'+sprites+'</script>');
const partsHtml = replace(spriteHtml,'<script type="module" src="./f-parts-kit.js"></script>','<script type="module">'+parts+'</script>');
const saveHtml = replace(partsHtml,'<script type="module" src="./f-saves.js"></script>','<script type="module">'+saves+'</script>');
const dynoHtml=replace(saveHtml,'<script type="module" src="./f-dyno.js"></script>','<script type="module">'+dyno+'</script>');
const style = replace(dynoHtml,'<link rel="stylesheet" href="./f-style.css">','<style>'+css+'</style>');
const result = replace(style,'<script type="module" src="./f-app.js"></script>',
  '<script id="wasm-source" type="application/octet-stream">'+wasm+'</script>'+
  '<script id="worklet-source" type="application/octet-stream">'+worklet+'</script>'+
  '<script type="module">'+js+'</script>');
await writeFile(path('Drag-Engine-F-Offline.html'),result);
