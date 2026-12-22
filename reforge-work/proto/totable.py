"""Write the Rust `Tracks` table of a prototype scene: python totable.py NAME [dict of extra tracks, e.g. S2]"""
import sys, scenes as S
E={'io':'Both','in':'In','out':'Out','back':'Over','lin':'Lin','st':'Step','el':'Ring','bo':'Bounce','in3':'In3','out3':'Out3'}
def n(v):
    s=f'{round(v,3):g}'
    if s=='-0': s='0'
    return s if '.' in s else s+'.0'
def track(ks,f=lambda v:v): return [f'({n(k[0])}, {n(f(k[1]))}, {E[k[2] if len(k)>2 else "io"]})' for k in ks]
def wrap(head,items,ind=4,tail=','):
    out=' '*ind+head+'&['; w=len(out)
    for i,x in enumerate(items):
        x+=', ' if i<len(items)-1 else ''
        if w+len(x)>97: out=out.rstrip()+'\n'+' '*(ind+4); w=ind+4
        out+=x; w+=len(x)
    return out+']'+tail
def main(name,extra=None):
    sc=S.SC[name]; T=sc['tracks']; up=lambda v:(v+.55)*15; ou=lambda v:(abs(v)-.62)*9
    print('#[rustfmt::skip]\nconst ACT: Tracks = Tracks {'); print(f'    end: {n(sc["dur"])},')
    for k in ('x','sq','lean','crouch','spread','tuck'):
        if k in T: print(wrap(f'{k}: ',track(T[k])))
    def pair(name,ks,f):
        if any(k in T for k in ks):
            print(f'    {name}: ['); [print(wrap('',track(T[k],g) if k in T else [],8)) for k,g in zip(ks,f if isinstance(f,tuple) else (f,)*len(ks))]; print('    ],')
    I=lambda v:v
    pair('feet',('f0','f1','f2','f3'),I); pair('out',('hlx','hrx'),ou); pair('up',('hly','hry'),up); pair('over',('lin','rin'),I); pair('arm',('lw','rw'),I); pair('look',('lookx','looky'),(lambda v:v*5,lambda v:-v*4))
    if 'open' in T: print(wrap('open: ',track(T['open'])))
    pair('lids',('openl','openr'),I)
    if 'eye' in T: print(wrap('mood: ',[f'({n(a)}, {", ".join(x.capitalize() for x in (v if isinstance(v,tuple) else (v,v)))})' for a,v in T['eye']]))
    if sc['blinks']: print(wrap('blinks: ',[n(b) for b in sc['blinks']]))
    for k,r in (('soot','soot'),('br','breath')):
        if k in T: print(wrap(f'{r}: ',track(T[k])))
    print('    ..Tracks::REST\n};')
    if extra:
        for k,v in getattr(S,extra).items(): print('#[rustfmt::skip]'); print(wrap(f'const {k.upper()}: &[Key] = ',track(v),0,';'))
if __name__=='__main__': sys.stdout.reconfigure(encoding='utf8'); main(*sys.argv[1:])
