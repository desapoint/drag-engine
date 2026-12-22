import {readFile,writeFile} from 'node:fs/promises';

const artwork=['engine','gearbox','clutch','tire','fluid','brake'];
const pictures=await Promise.all(artwork.map(async id=>[
  id+'-art','data:image/webp;base64,'+await readFile(new URL('../web/parts-art/'+id+'.webp',import.meta.url),'base64'),
]));
await writeFile(new URL('../dist/f-parts-kit.js',import.meta.url),
  'window.dragPartsArt=Object.freeze('+JSON.stringify(Object.fromEntries(pictures))+');\n');
