"""The current 0.17.1 character, cell for cell (5 px cells), driven by the new acting rig."""
import numpy as np, math, clawd
from clawd import hx,rd,HEART,HP
A,B_,D,INK=hx(0xD97757),hx(0xE8957A),hx(0xB85C3E),hx(0x1B1B1B); N=150; GY=136
class G(clawd.G):
    """Pixel canvas; .h is a half-resolution view so the 2 px props can be reused."""
    def __init__(s,bg): s.a=np.empty((N,N,3),np.float32); s.a[:]=bg
class H(clawd.G):
    def __init__(s,g): s.g=g; s.a=g.a
    def r(s,x,y,w,h,col,al=1.): s.g.r(rd(x*2),rd(y*2),int(w)*2,int(h)*2,col,al)
    def ring(s,cx,cy,ro,ri,col,al=1.):
        q=np.arange(N)//2*2+1; yy,xx=np.meshgrid(q,q,indexing='ij'); d=(xx-cx*2)**2+(yy-cy*2)**2; m=(d<=(2*ro)**2)&((d>(2*ri)**2)|(ri==0)); s.a[m]+=(col-s.a[m])*al
def draw(p,bg):
    g=G(bg); h2=H(g); s=max(.55,p['sq']); bw=2*rd(30*s**-.55); bh=rd(40*s); lift=rd(p['lift']); air=lift>2; u=bw/12
    L=max(5,rd(15*min(1,1-(1-s)*1.4))); L=L if not air else 12
    sl=-p['lean']*(.8 if p['feet'] is None else .5); cx=N//2+rd(p['x']); bx=cx-bw//2; yb=GY-L-lift; top=yb-bh
    cell=lambda x:math.floor((x-cx)/5)*5+2.5
    off=lambda x:-rd(sl*cell(x)); row=rd(p['lean']*9)
    for i,c in enumerate((1,3,8,10)):
        x0=bx+rd(c*u); fdx,up=-row,0
        if p['feet'] is not None:
            f=(p['feet']+.5*(i%2))%1; St=11
            if f<.55: fdx+=St*(.5-f/.55)
            else: v=(f-.55)/.45; fdx+=St*(-.5+v*v*(3-2*v)); up=6*math.sin(math.pi*v)
        elif air: fdx+=(-5,-2,2,5)[i]*p['tuck']
        y0=yb+off(x0+2)-1; y1=GY-lift-rd(up) if not air else yb+L-(0 if i%3 else 2); n=max(1,y1-y0)
        for y in range(y0,y1): g.r(x0+rd(fdx*(((y-y0)//5*5+2.5)/n)),y,5,1,D)
    ty=top+rd(15*s)
    def arm(sg,hxv,hyv):
        w=max(6,min(14,10+rd((abs(hxv)-.62)*9))); return bx-w if sg<0 else bx+bw,ty-rd((hyv+.55)*15)+off(bx if sg<0 else bx+bw-1),w
    arms=[arm(-1,p['hlx'],p['hly']),arm(1,p['hrx'],p['hry'])]
    if p['front']<.5:
        for (x,y,w),sg in zip(arms,(-1,1)):
            g.r(x,y,w,10,A); b=ty+6+off(bx if sg<0 else bx+bw-1)
            if y+10<b: g.r(bx-5 if sg<0 else bx+bw,y+5,5,b-y-5,A)
    for i in range(bw):
        y=top+off(bx+i); g.r(bx+i,y,1,bh,A); g.r(bx+i,y+bh-max(3,rd(5*s)),1,max(3,rd(5*s)),D)
        if u<=i<4*u: g.r(bx+i,y,1,max(3,rd(5*s)),B_)
    lx,ly=rd(p['lookx']*5),-rd(p['looky']*4); op=p['open']; E=dict(X=INK)
    def big(x,y,rows,flip=False):
        for j,r in enumerate(rows):
            for i,k in enumerate(r[::-1] if flip else r):
                if k!='.': g.r(x+2*i,y+2*j,2,2,INK)
    for sg in (-1,1):
        x=(bx+rd(2*u) if sg<0 else bx+bw-rd(2*u)-5)+lx; y=top+rd(10*s)+ly+off(x+2)
        if p['eye']=='happy': big(x-3,y+1,["..XX..",".XXXX.","XX..XX"])
        elif p['eye']=='squeeze': big(x-3,y,["XX...",".XXX.","...XX",".XXX.","XX..."],sg>0)
        elif op<.3: g.r(x-2,y+5,9,2,INK)
        elif p['brow']>.35: hh=6 if op>.8 else 5; g.r(x,y+9-hh+2,5,hh-1,INK); g.r(x+(2 if sg<0 else 0),y+9-hh,3,2,INK)
        else: hh=max(3,rd(10*min(1.35,op))); g.r(x,y+5-hh//2,5,hh,INK)
    if p['tear'] is not None: f=p['tear']; x=bx+rd(2*u)+lx; y=top+22+ly+rd(f*f*26)+off(x); g.r(x,y,5,5,hx(0x7CC4E8)); g.r(x+1,y-2,3,2,hx(0x7CC4E8)); g.r(x+1,y+1,1,2,hx(0xE4F5FF))
    h=p['heart']
    if h:
        hp=(cx+h['sway']*9*(1-h['hug']),(top-24-h['fall']*28)*(1-h['hug'])+(yb-17)*h['hug'])
        if h['size']*h['beat']>.35: h2.spr(hp[0]/2-4.5,hp[1]/2-(.5 if h['beat']>1.03 else 0),HEART,HP)
    if p['front']>=.5:
        for sg in (-1,1):
            y=yb-15+(1 if h and h['beat']>1.03 else 0); x0,x1=(bx-5,cx-10) if sg<0 else (cx+10,bx+bw+5); g.r(x0,y,x1-x0,12,A); g.r(x0,y+10,x1-x0,2,D); g.r(x1-2 if sg<0 else x0,y,2,12,D)
    if p['sparks']:
        k=p['sparks']
        for i in range(8): a=i*math.pi/4+.3; rr=14+32*k**.6; z=5 if k<.45 else 3; g.r(cx+rr*math.cos(a)-2,yb-12+rr*math.sin(a)-2,z,z,HP['X'] if i%2 else hx(0xF2BC4B))
    if p.get('prop'):
        clawd.prop(h2,p,dict(cx=cx/2,bx=bx/2,bw=bw//2,top=top/2,yb=yb/2,off=lambda x:off(x*2)/2,sl=sl,arms=[(x/2,y/2,w/2) for x,y,w in arms],s=s,lx=lx/2,ly=ly/2+1.5))
    return g.a
