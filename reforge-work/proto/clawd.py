"""Direction 1: flat sticker Clawd. Own frames on a 2 px grid; one Clawd cell = 4 grid cells."""
import numpy as np, math
N=75; GY=68
hx=lambda h:np.array([(h>>16)&255,(h>>8)&255,h&255],np.float32)
C,CD,INK=hx(0xD97757),hx(0xB85C40),hx(0x15110F)
rd=lambda v:math.floor(v+.5)
HEART=[".XX...XX.","XLLX.XXXX","XLXXXXXXX","XXXXXXXXX","XXXXXXXXD",".XXXXXXD.","..XXXXD..","...XXD...","....D...."]
NOTE=["..XXXX","..X..X","..X..X","XXX.XX","XX..XX"]
STAR=["...X...","...X...",".XXXXX.","XXXLXXX",".XXXXX.","...X...","...X..."]
FED=[".......KKKKK..KKKKK.......",".....KKKKKKKKKKKKKKKK.....","....KHHKKKKKKKKKKKKKKK....","....KHHKKKKKKKKKKKKKKK....","...KKHKKKKKKKKKKKKKKKKK...","...KKKKKKKKKKKKKKKKKKKK...","...KKKKKKKKKKKKKKKKKKKK...","...KKKKKKKKKKKKKKKKKKKK...","...RRRRRRRRRRRRRRRRRRRR...","...RRRRRRRRRRRRRRRRRRRR..."]
WIZ=["..................PPP.....","...............PPPPPPP....",".............PPPPPP..PP...","............PPPPPP........","...........PPPPPPP........","..........PPPPYPPPP.......",".........PPPPYYYPPPP......",".........PPPYYYYYPPP......","........PPPPPYYYPPPPP.....","........PPPPPPYPPPPPP.....",".......PPPPPPPPPPPPPPP....","......PPPPPPPPPPPPPPPPP...","......GGGGGGGGGGGGGGGGG...","......GGGGGGGGGGGGGGGGG..."]
MUG=["DBBBBBBD...","DDDDDDDDDD.","DHDDDDDD.DD","DHDWWWDD.DD","DHDWWWDD.DD","DHDDDDDDDD.","DDDDDDDD...",".DDDDDD...."]
class G:
    def __init__(s,bg): s.a=np.empty((N,N,3),np.float32); s.a[:]=bg
    def r(s,x,y,w,h,col,al=1.):
        x,y,w,h=rd(x),rd(y),int(w),int(h); q=s.a[max(0,y):max(0,y+h),max(0,x):max(0,x+w)]; q+=(col-q)*al
    def spr(s,x,y,rows,pal,flip=False,sh=0):
        x,y=rd(x),rd(y)
        for j,row in enumerate(rows):
            for i,k in enumerate(row[::-1] if flip else row):
                if k!='.': s.r(x+i,y+j-rd(sh*(i-len(row)/2)),1,1,pal[k])
    def ring(s,cx,cy,ro,ri,col,al=1.):
        yy,xx=np.mgrid[0:N,0:N]; d=(xx-cx)**2+(yy-cy)**2; m=(d<=ro*ro)&((d>ri*ri)|(ri==0)); s.a[m]+=(col-s.a[m])*al
HP=dict(X=hx(0xE5405E),L=hx(0xFFB3BF),D=hx(0xB5284A))
def draw(p,bg):
    g=G(bg); s=max(.55,p['sq']); bw=2*rd(16*s**-.55); bh=rd(24*s); lift=rd(p['lift']/2); air=lift>1
    L=max(3,rd(8*min(1,1-(1-s)*1.5))); L=L if not air else 6
    sl=-p['lean']*(.9 if p['feet'] is None else .55); cx=N//2+rd(p['x']/2); bx=cx-bw//2; yb=GY-L-lift; top=yb-bh
    off=lambda x:-rd(sl*(x-cx+.5))              # whole columns slide: a stair-step tilt, as pixel art does
    row=rd(p['lean']*5)                          # legs trail the body
    # legs
    for i,c in enumerate((0,2,5,7)):
        x0=bx+rd(c*bw/8); fdx,up=-row,0
        if p['feet'] is not None:
            f=(p['feet']+.5*(i%2))%1; A=5
            if f<.55: fdx+=A*(.5-f/.55)
            else: u=(f-.55)/.45; fdx+=A*(-.5+u*u*(3-2*u)); up=3.4*math.sin(math.pi*u)
        elif air: fdx+=(-2,-1,1,2)[i]*p['tuck']
        y0=yb+off(x0+2)-1; y1=GY-lift-rd(up) if not air else yb+L+(0 if i%3 else -1)
        for y in range(y0,y1): g.r(x0+rd(fdx*(y-y0)/max(1,y1-y0-1)),y,4,1,C)
    # arms behind the chest
    ty=top+rd(8*s)
    def arm(sg,hxv,hyv):
        rz=rd((hyv+.55)*9); ex=rd((abs(hxv)-.62)*6); w=max(5,min(11,8+ex)); x=bx-w if sg<0 else bx+bw
        return x,ty-rz+off(bx-3 if sg<0 else bx+bw+2),w
    arms=[arm(-1,p['hlx'],p['hly']),arm(1,p['hrx'],p['hry'])]
    if p['front']<.5:
        for x,y,w in arms: g.r(x,y,w,8,C)
        for (x,y,w),sg in zip(arms,(-1,1)):     # a raised arm keeps touching the shoulder
            b=top+4+off(bx if sg<0 else bx+bw)
            if y+8<b: g.r(bx-4 if sg<0 else bx+bw,y+4,4,b-y,C)
    for i in range(bw): g.r(bx+i,top+off(bx+i),1,bh,C)
    # eyes: one cell each; mood is made from the cell itself
    lx,ly=rd(p['lookx']*2.6),-rd(p['looky']*2.2); op=p['open']; E=dict(X=INK)
    for sg in (-1,1):
        x=(bx+rd(bw/8) if sg<0 else bx+bw-rd(bw/8)-4)+lx; y=top+rd(4*s)+ly+off(x+2)
        if p['eye']=='happy': g.spr(x-1,y,["..XX..",".XXXX.","XX..XX"],E)
        elif p['eye']=='squeeze': g.spr(x-(sg>0),y-1,["XX...",".XXX.","...XX",".XXX.","XX..."],E,sg>0)
        elif op<.3: g.r(x-1,y+3,6,1,INK)
        elif p['brow']>.35: g.spr(x,y+1,["..XX",".XXX","XXXX","XXXX"][0 if op>.8 else 1:],E,sg>0)
        elif op>1.1: g.r(x,y-2,4,7,INK)
        else: h=max(2,rd(4*min(1,op))); g.r(x,y+4-h,4,h,INK)
    if p['tear'] is not None:
        f=p['tear']; x=bx+rd(bw/8)+lx; y=top+10+ly+rd(f*f*17)+off(x); g.r(x,y,3,3,hx(0x5FB2E6)); g.r(x+1,y-1,1,1,hx(0x5FB2E6)); g.r(x,y+1,1,1,hx(0xD8F0FF))
    h=p['heart']; hp=None
    if h:
        hp=(cx+h['sway']*5*(1-h['hug']),(top-13-h['fall']*15)*(1-h['hug'])+(yb-9)*h['hug']); k=h['size']*h['beat']
        if k>.35: g.spr(hp[0]-4,hp[1]-(1 if h['beat']>1.03 else 0),HEART,HP)
    if p['front']>=.5:
        for sg in (-1,1):
            y=yb-9+(1 if h and h['beat']>1.03 else 0); x0,x1=(bx-3,cx-4) if sg<0 else (cx+5,bx+bw+3)
            g.r(x0,y-1,x1-x0,9,CD); g.r(x0+(0 if sg>0 else 1)-(sg>0),y,x1-x0-1+(sg>0)*1,7,C); g.r(x1-1 if sg<0 else x0,y-1,1,9,CD)
    if p['sparks']:
        k=p['sparks']
        for i in range(8): a=i*math.pi/4+.3; rr=7+17*k**.6; z=2 if k<.55 else 1; g.r(cx+rr*math.cos(a),yb-8+rr*math.sin(a),z,z,HP['X'] if i%2 else hx(0xF2BC4B))
    if p.get('prop'): prop(g,p,dict(cx=cx,bx=bx,bw=bw,top=top,yb=yb,off=off,sl=sl,arms=arms,s=s,lx=lx,ly=ly))
    return g.a
def star(g,x,y,z,col):
    if z>=3: g.spr(x-3,y-3,STAR,dict(X=col,L=hx(0xFFF3C4)))
    elif z==2: g.r(x-1,y,3,1,col); g.r(x,y-1,1,3,col)
    elif z==1: g.r(x,y,1,1,col)
def prop(g,p,b):
    kind,t,q=p['prop']; cx,top,off,bx,bw=b['cx'],b['top'],b['off'],b['bx'],b['bw']; drop=q['drop']; dy=-rd(drop*26); hl=min(3,max(0,p.get('hat',0)*1.6)) if drop<.02 else 0; hsh=b['sl']-max(-.12,min(.12,p['curl']*.55))
    if q['al']<=0: return
    if kind=='music':
        D,M,H=hx(0x27313F),hx(0x46566C),hx(0x7C93AF); R=bw/2+1
        for i in range(-int(R),int(R)+1):
            y=top+3-math.sqrt(max(0,1-(i/R)**2))*9; g.r(cx+i,y+off(cx+i)+dy,1,3,M if abs(i)>R*.5 else H); 
        for sg in (-1,1):
            x=bx-4 if sg<0 else bx+bw-1; y=top+2+off(x)+dy; g.r(x,y,5,9,D); g.r(x+(0 if sg<0 else 3),y+1,2,7,M); g.r(x+(0 if sg<0 else 4),y+2,1,2,H)
        for i,(x0,col) in enumerate(((-22,0x5C7CFA),(23,0xE5405E),(-26,0x2FA58B))):
            f=(t*.75+i*.37)%1
            if .1<f<.95 and drop<.05: g.spr(cx+x0+2*math.sin(f*9+i)-3,top+2-f*20,NOTE,dict(X=hx(col)))
    if kind=='sleuth':
        pal=dict(K=hx(0x3B2F2A),H=hx(0x65524A),R=hx(0xC99A4B)); y=top-11+off(cx)+dy+1-rd(hl); g.spr(cx-13,y,FED,pal,sh=hsh)
        for i in range(-21,21): g.r(cx+i,y+10+off(cx+i)-off(cx)-(abs(i)>18),1,2,pal['K'])
        m=q['lens']; ax,ay,aw=b['arms'][1]; ex=bx+bw-rd(bw/8)-2+b['lx']; ey=top+rd(4*b['s'])+2+b['ly']+off(ex); mx=ax+9+(ex-ax-9)*m; my=ay+2+(ey-ay-2)*m
        for k in range(9): g.r(mx+5+k*.75,my+5+k*.75,2,2,hx(0x5A3A78) if k>1 else hx(0xC99A4B))
        g.ring(mx,my,8.4,0,hx(0x4A5563)); g.ring(mx,my,6.6,0,hx(0xDDF0F7) if m<.6 else hx(0xF3B79C),.92)
        if m>.6:
            if p['open']>.3: g.r(mx-3+b['lx']*.4,my-3,7,7,INK); g.r(mx-2+b['lx']*.4,my-2,2,2,hx(0xFFFFFF))
            else: g.r(mx-4,my+1,8,2,INK)
        g.r(mx-4,my-4,2,1,hx(0xFFFFFF)); g.r(mx-5,my-3,1,2,hx(0xFFFFFF))
    if kind=='magic':
        pal=dict(P=hx(0x5140A6),Y=hx(0xF2BC4B),G=hx(0xF2BC4B)); y=top-15+off(cx)+dy+1-rd(hl); g.spr(cx-14,y,WIZ,pal,sh=hsh)
        for i in range(-19,19): g.r(cx+i,y+14+off(cx+i)-off(cx),1,2,hx(0x3D2F85))
        ax,ay,aw=b['arms'][1]; a=q['wand']; x0,y0=ax+aw-3,ay+3; vx,vy=math.cos(a),-math.sin(a)
        for k in range(13): g.r(x0+vx*k,y0+vy*k,2,2,hx(0x6B4A35) if k<11 else hx(0xF7EBD0))
        tx,tyy=x0+vx*14,y0+vy*14; star(g,rd(tx),rd(tyy),3 if q['glow']>.5 else 2 if q['glow']>.1 else 1,hx(0xF2BC4B))
        for i in range(12):
            u=q['burst']-i*.03
            if 0<u<1: ang=i*2.4; r=4+u*22; star(g,rd(tx+r*math.cos(ang)*.9),rd(tyy+r*math.sin(ang)*.8+u*u*8),2 if u<.55 else 1,hx((0xF2BC4B,0xE5405E,0x5C7CFA,0x2FA58B)[i%4]))
    if kind=='coffee':
        ax,ay,aw=b['arms'][1]; m=q['sip']; x=ax+aw-2+(cx-1-(ax+aw-2))*m; y=ay-1+(top+11-(ay-1))*m+dy
        if m>.3: g.r(x+8,y+1,max(0,ax-x-6)+4,6,C); g.r(x+8,y+7,max(0,ax-x-6)+4,1,CD)
        g.spr(x,y,MUG,dict(D=hx(0x35506B),H=hx(0x6F93B3),B=hx(0x4A2A1B),W=hx(0xF6F1E7)))
        for i in range(3):
            f=(t*.8+i/3)%1
            if m<.4: g.r(x+2+i*2+rd(math.sin(f*7+i)),y-2-f*9,1,3 if f<.6 else 2,hx(0xB9B2A8),.8*(1-f))
