from pathlib import Path
from PIL import Image
import os
src=Path(os.environ.get("DRAG_MOBILE_SPRITES",Path(__file__).parent))
dest=Path(__file__).resolve().parents[2]/'runtime/assets/touch'
dest.mkdir(parents=True,exist_ok=True)
def read(names):return [Image.open(src/(name+'.png')).convert('RGBA')for name in names]
def bounds(images):
 b=[im.getbbox() for im in images]
 return tuple([min(t[i]for t in b)-3 for i in (0,1)]+[max(t[i]for t in b)+3 for i in (2,3)])
def build(name,ims,box,cols,rows,height):
 w=round((box[2]-box[0])/(box[3]-box[1])*height);atlas=Image.new('RGBA',(w*cols,height*rows))
 for i,im in enumerate(ims):atlas.paste(im.crop(box).resize((w,height),Image.Resampling.LANCZOS),(i%cols*w,i//cols*height))
 atlas.save(dest/(name+'.png'),optimize=True);print(name,atlas.size)
styles=('round','barrel','pear');groups={style:read([f'{style}-{n:02d}'for n in range(17)])for style in styles};box=bounds(sum(groups.values(),[]))
for style in styles:build(style,groups[style],box,5,4,420)
for style in ('floor','suspended'):
 ims=read([f'{style}-{i}'for i in range(5)]);build(style,ims,bounds(ims),5,1,370)
