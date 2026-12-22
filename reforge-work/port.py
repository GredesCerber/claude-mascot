"""python port.py NAME SLUG FRAMEDIR            -> gif/p-NAME.gif, gif/check-p-NAME.png (same 16 moments as check-s-NAME.png)
   python port.py zoom SLUG FRAMEDIR A B [STEP] -> gif/tmp-port.png, consecutive frames at 25 fps, 2x"""
import sys, pathlib
from PIL import Image, ImageDraw
G=pathlib.Path(__file__).resolve().parent/'gif'; LIGHT,DARK=(0xEF,0xEA,0xE0),(0x22,0x26,0x2E)
def on(im,bg): b=Image.new('RGBA',im.size,bg+(255,)); b.alpha_composite(im); return b.convert('RGB')
def load(d,slug): return [Image.open(p).convert('RGBA') for p in sorted((pathlib.Path(d)/slug).glob('*.png'))]
a=sys.argv[1:]
if a[0]=='zoom':
    fr=load(a[2],a[1]); i0,i1=round(float(a[3])*25),round(float(a[4])*25); st=int(a[5]) if len(a)>5 else 1; ids=list(range(i0,min(i1,len(fr)-1)+1,st)); C=5; w,h=280,214
    im=Image.new('RGB',(C*(w+2),-(-len(ids)//C)*(h+2)))
    for q,i in enumerate(ids): f=on(fr[i],LIGHT).crop((0,26,280,240)); ImageDraw.Draw(f).text((3,2),f'{i/25:.2f}',fill=(90,90,90)); im.paste(f,(q%C*(w+2),q//C*(h+2)))
    im.save(G/'tmp-port.png')
else:
    name,slug,d=a; fr=load(d,slug); n=len(fr)-1; sh=Image.new('RGB',(1123,963),(0x33,)*3)
    for k in range(16): sh.paste(on(fr[min(n,int(n*(k+.5)/16+.5))],LIGHT),(k%4*281,k//4*241))
    sh.save(G/f'check-p-{name}.png'); out=[]
    for f in fr:
        l,k=on(f,LIGHT),on(f,DARK); im=Image.new('RGB',(1120,720),LIGHT); im.paste(l.resize((840,720),0),(0,0)); im.paste(l,(840,0)); im.paste(k,(840,240)); im.paste(l,(840,480)); out.append(im)
    out[0].save(G/f'p-{name}.gif',save_all=True,append_images=out[1:],duration=40,loop=0); print(name,n,'frames')
