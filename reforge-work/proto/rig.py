"""Shared acting for the three reforge prototypes: targets per clip, then springs."""
import math
L=lambda a,b,t:a+(b-a)*max(0,min(1,t))
def ease(t): t=max(0,min(1,t)); return t*t*(3-2*t)
def key(t,ks):
    for (a,x),(b,y) in zip(ks,ks[1:]):
        if t<=b: return L(x,y,ease((t-a)/(b-a))) if t>a else x
    return ks[-1][1]
def hold(t,ks):
    v=ks[0][1]
    for a,x in ks:
        if t>=a: v=x
    return v
BASE=dict(x=0,lift=0,sq=1,lean=0,hlx=-1,hly=0,hrx=1,hry=0,front=0,lookx=0,looky=0,open=1,brow=0,browy=0,mouth=.35,mopen=0,blush=0,curl=0,
          eye='dot',feet=None,tear=None,heart=None,sparks=0,ground=0,tuck=0)
DUR=dict(idle=4.0,walk=2.56,jump=2.4,emotion=6.0)
# hands: hl/hr are offsets from the shoulder in "arm lengths"; front=1 brings them before the chest
def blink(t,at): 
    d=abs(t-at); return max(0,1-d/.07)
def idle(t):
    p=dict(BASE); w=math.sin(t*math.pi)
    p.update(sq=1+.028*w,hly=-.55+.06*w,hry=-.55+.06*w,hlx=-.62,hrx=.62)
    p['open']=1-max(blink(t,.8),blink(t,2.95),blink(t,3.2))
    p['lookx']=key(t,[(0,0),(1.15,0),(1.25,-1),(2.0,-1),(2.12,1),(2.8,1),(2.95,0)])
    p['looky']=key(t,[(0,0),(2.0,0),(2.12,.5),(2.8,.5),(2.95,0)])
    p['lean']=key(t,[(0,0),(1.2,0),(1.5,-.05),(2.0,-.05),(2.35,.06),(2.8,.06),(3.3,0)])
    p['browy']=key(t,[(0,0),(2.05,0),(2.2,.8),(2.75,.8),(2.95,0)])
    p['mouth']=.4; return p
def walk(t):
    p=dict(BASE); T=.64; f=(t/T)%1; a=2*math.pi*f
    p.update(lean=.09+.025*math.sin(2*a),lift=2.6*abs(math.sin(a)),sq=1+.055*math.cos(2*a+math.pi),
             hlx=-.45+.5*math.cos(a),hly=-.55,hrx=.45-.5*math.cos(a),hry=-.55,lookx=.9,mouth=.6,ground=t*62)
    p['open']=1-max(blink(t,1.0),0); p['feet']=f; return p
def jump(t):
    p=dict(BASE); t0,t1=.5,1.12
    p['sq']=key(t,[(0,1),(.12,1),(.38,.74),(.48,.74),(.56,1.24),(.8,1.03),(1.08,1.12),(1.14,.68),(1.24,.71),(1.42,1.08),(1.6,.98),(1.8,1)])
    if t0<t<t1: u=(t-t0)/(t1-t0); p['lift']=50*4*u*(1-u); p['tuck']=math.sin(math.pi*u)
    p['hly']=key(t,[(0,-.55),(.12,-.55),(.4,-.8),(.48,-.8),(.6,.95),(.95,.9),(1.14,.1),(1.4,-.6),(1.7,-.55)])
    p['hlx']=-key(t,[(0,.62),(.4,.85),(.6,.6),(1.0,.8),(1.2,1.0),(1.6,.62)]); p['hry']=p['hly']; p['hrx']=-p['hlx']
    p['looky']=key(t,[(0,0),(.25,1),(.8,1),(.95,-1),(1.15,-.6),(1.4,0)])
    p['mopen']=key(t,[(0,0),(.5,0),(.6,1),(1.05,1),(1.14,0)]); p['mouth']=key(t,[(0,.4),(.38,.05),(.55,.9),(1.1,.7),(1.6,.8),(2.2,.4)])
    p['eye']='squeeze' if 1.12<t<1.32 else 'dot'; p['browy']=key(t,[(0,0),(.3,-.5),(.55,1),(1.1,.8),(1.3,0)])
    p['open']=1-blink(t,1.9); return p
def emotion(t):
    p=dict(BASE); sad=key(t,[(0,0),(.35,0),(.9,1),(2.35,1),(2.6,0)]); joy=key(t,[(0,0),(3.1,0),(3.35,1),(5.1,1),(5.6,0)])
    sniff=sum(max(0,1-abs(t-s)/.09) for s in (1.35,1.55,1.95))
    awe=key(t,[(0,0),(2.35,0),(2.5,1),(3.05,1),(3.25,0)])
    hop=abs(math.sin((t-3.4)*math.pi/.42)) if 3.4<t<4.66 else 0
    p['sq']=1-.11*sad+.05*sniff+.07*awe+(.09*(hop-.45) if hop else 0); p['lift']=9*hop
    p['lean']=-.05*sad+.05*math.sin((t-3.4)*math.pi/.42)*joy
    p['looky']=-1*sad+1.0*awe; p['lookx']=.35*sad*(-1)
    p['brow']=sad*1.0+.35*awe*0; p['browy']=.9*awe+.5*joy-.2*sad
    p['mouth']=.4-1.15*sad+.6*joy; p['mopen']=.55*awe+.75*joy
    p['eye']='happy' if 3.35<t<5.0 else 'dot'; p['open']=(1-.35*sad)*(1-max(blink(t,1.35),blink(t,1.95),blink(t,5.3)))+.18*awe
    p['blush']=joy
    up=key(t,[(0,0),(2.55,0),(2.95,1),(3.2,1),(3.4,0)])
    p['hly']=p['hry']=-.55-.25*sad+1.75*up; p['hlx']=-.62+.12*sad+.2*up; p['hrx']=-p['hlx']; p['front']=joy
    p['tear']=((t-1.05)%.75)/.75 if 1.05<t<2.5 else None
    if 2.2<t<5.35:
        fall=key(t,[(2.2,1),(3.05,0)]); p['heart']=dict(fall=fall,hug=key(t,[(3.1,0),(3.35,1)]),size=key(t,[(2.2,.5),(2.5,1),(4.95,1),(5.05,1.25),(5.3,0)]),sway=math.sin(t*4.5)*fall,beat=1+.07*math.sin(t*15)*joy)
    p['sparks']=(t-5.05)/.5 if 5.05<t<5.55 else 0
    return p
K=2.6
def props(t):
    p=dict(BASE); k=min(3,int(t/K)); u=t-k*K; kind=('music','sleuth','magic','coffee')[k]
    inn=max(0,1-u/.22); drop=inn*inn+max(0,(u-2.38)/.2)**2; q=dict(drop=drop,al=1 if u<2.56 else 0,lens=0,wand=1.2,glow=0,burst=-1,sip=0)
    p['sq']=key(u,[(0,1),(.2,1),(.27,.84),(.42,1.05),(.55,1)])
    if kind=='music':
        b=2*math.pi*u/.56; on=ease((u-.4)/.2)*(1-ease((u-2.2)/.2)); p['lean']=.15*math.sin(b/2)*on; p['sq']+=.07*math.cos(b)*on; p['eye']='happy' if .5<u<2.25 else 'dot'
        p['hly']=-.55+.8*on*max(0,math.sin(b/2)); p['hry']=-.55+.8*on*max(0,-math.sin(b/2))
    if kind=='sleuth':
        q['lens']=key(u,[(.35,0),(.6,1),(2.15,1),(2.35,0)]); p['x']=key(u,[(.7,0),(1.25,14),(1.6,14),(2.2,0)]); w=.7<u<1.25 or 1.6<u<2.2
        p['feet']=(u/.36)%1*(1 if u<1.4 else -1)%1 if w else None; p['lean']=.13 if .65<u<1.5 else -.05 if u>1.6 and u<2.2 else 0; p['hry']=.15*q['lens']-.55*(1-q['lens'])
        p['lookx']=key(u,[(.4,0),(.6,1),(1.4,1),(1.55,-.8),(2.1,-.8),(2.3,0)]); p['open']=1-max(blink(u,1.42),blink(u,1.52))
    if kind=='magic':
        p['x']=-20*key(u,[(.3,0),(.8,1),(2.0,1),(2.35,0)])
        p['hry']=key(u,[(.35,-.55),(.7,.95),(.95,1.1),(1.1,.1),(1.7,.1),(2.1,-.55)]); q['wand']=key(u,[(.3,1.2),(.85,2.1),(1.08,.25),(1.8,.3),(2.2,1.2)]); q['glow']=key(u,[(.4,0),(.9,1),(1.6,1),(2,0)])
        q['burst']=(u-1.05)/.95 if u>1.05 else -1; p['lean']=key(u,[(.4,0),(.85,-.17),(1.08,.12),(1.5,.05),(1.9,0)]); p['open']=1.2 if 1.1<u<1.7 else 1; p['lookx']=key(u,[(.4,0),(.8,.8),(1.8,.8),(2.1,0)]); p['looky']=key(u,[(.4,0),(.8,1),(1.05,.4),(1.8,.4),(2.1,0)])
        if 1.08<u<1.42: v=(u-1.08)/.34; p['lift']=9*4*v*(1-v)
    if kind=='coffee':
        q['sip']=key(u,[(.7,0),(1.0,1),(1.5,1),(1.75,0)]); p['hry']=-.4; p['hrx']=.7; p['lean']=-.10*q['sip']; p['looky']=-.7*key(u,[(.3,0),(.5,1),(.8,1),(1,0)]); p['lookx']=.8*key(u,[(.3,0),(.5,1),(.8,1),(1,0)]); p['open']=1-.9*q['sip']; p['eye']='happy' if 1.75<u<2.3 else 'dot'
        p['sq']+=.05*key(u,[(1.7,0),(1.85,1),(2.1,0)])
    p['sq']+=.022*math.sin(2*math.pi*t*5/(4*K)); w=math.sin(2*math.pi*t*5/(4*K)-.7)*.07
    p['hly']+=w; p['hry']+=w if kind in('music','coffee') else 0
    if kind=='music': p['open']=1-blink(u,.35)
    if kind=='magic': p['open']=min(p['open'],1-blink(u,1.95))
    p['prop']=(kind,u,q); return p
DUR['props']=4*K
CLIPS=dict(idle=idle,walk=walk,jump=jump,emotion=emotion,props=props)
SPR=dict(sq=(1,1),lean=(.7,.9),hlx=(.7,.8),hly=(.7,.8),hrx=(.7,.8),hry=(.7,.8),lookx=(2.5,1.6),looky=(2.5,1.6),browy=(1.6,1.2),brow=(1.6,1.4),mouth=(1.8,1.4),mopen=(1.8,1.2),front=(1.5,1.5))
def simulate(clip,k=900,damp=.42,fps=50):
    """Two cycles at 400 Hz; the second one is returned, so loops close."""
    f=CLIPS[clip]; D=DUR[clip]; h=1/400; st={n:[f(0)[n],0] for n in SPR}; cu=[0,0]; hat=[24,0]; prev=0; out=[]
    N=int(round(D*400))
    for i in range(2*N):
        t=(i%N)*h; g=f(t)
        for n,(ks,ds) in SPR.items():
            v=st[n]; K=k*ks; v[1]+=(K*(g[n]-v[0])-2*damp*ds*math.sqrt(K)*v[1])*h; v[0]+=v[1]*h; 
        top=st['lean'][0]*60+g['x']; vt=(g['lift']-prev)/h if i else 0; prev=g['lift']
        cu[1]+=(260*(-st['lean'][0]*2.2-max(-3,min(3,vt/130))*.35-cu[0])-2*.16*16*cu[1])*h; cu[0]+=cu[1]*h
        head=g['lift']/2+24*st['sq'][0]; hat[1]+=(420*(head-hat[0])-2*.34*20.5*hat[1])*h; hat[0]+=hat[1]*h
        if i>=N and (i-N)%(400//fps)==0:
            p=dict(g); [p.__setitem__(n,st[n][0]) for n in SPR]; p['curl']=cu[0]; p['hat']=hat[0]-head; p['t']=t; out.append(p)
    return out
