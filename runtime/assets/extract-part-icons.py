"""Extract the approved legacy category vectors as independent SVG assets."""
from pathlib import Path
import re
base=Path(__file__).resolve().parent
source=(base.parent.parent/'web'/'f.html').read_text()
dest=base/'part-icons';dest.mkdir(exist_ok=True)
for name in ['engine','gearbox','clutch','tire','fluid','all','brake','box']:
    body=re.search(r'<symbol id="pi-'+name+r'"[^>]*>(.*?)</symbol>',source,re.S).group(1)
    (dest/(name+'.svg')).write_text("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64' fill='none' stroke='white' stroke-width='2.7' stroke-linecap='round' stroke-linejoin='round'>"+body+"</svg>\n")
