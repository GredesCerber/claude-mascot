"""Social play: two to eight pets that act and react to each other. Same rules as scenes.py: pure functions of time.

    python social.py greet-hop             GIF ../gif/soc-greet-hop.gif + sheet ../gif/check-soc-greet-hop.png
    python social.py look greet-hop [a z step k]      strip of consecutive frames -> tmp-look.png
    python social.py list | all

Clock: tracks run on the engine's own scene clock (SocialActivity::elapsed, for the tower the group clock); T0 s of idle are added
in front. Space: x forward (towards the partner), so one table serves both sides; only the stage mirrors. Every pet is drawn in its
own 280x240 window, as in the app, and pasted at the position that the engine gives it.
"""
import sys, struct, math, numpy as np
from scenes2 import *
import scenes as S, scenes2 as M2
from PIL import GifImagePlugin
R = -.55; T0 = .4
IDLE.update(run=None, stride=22.,                  # NEW run cycle: phase, ground covered by one planted foot (stance = .38 of the cycle)
            d0=0., d1=0., d2=0., d3=0.,            # NEW each foot forward, px
            soles=None)                            # NEW height of the support under a sole: f(x from the body centre) px (tilted head of the pet below)
STANCE = .38
def legs(c, b):
    p = b.p; u = b.bw / 12; row = rd(p['lean'] * 9)
    for i, k in enumerate((1, 3, 8, 10)):
        x0 = b.bx + rd(k * u); fdx, up = -row + (-1, -.4, .4, 1)[i] * p['spread'] + p[f'd{i}'], p[f'f{i}']
        if p['run'] is not None:
            f = (p['run'] + .5 * (i % 2)) % 1; s = p['stride']
            if f < STANCE: fdx += s * (.5 - f / STANCE)
            else: v = (f - STANCE) / (1 - STANCE); fdx += s * (-.5 + v * v * (3 - 2 * v)); up += 9 * sin(pi * v)
        elif p['feet'] is not None:
            f = (p['feet'] + .5 * (i % 2)) % 1; q = p['gait']
            if f < .55: fdx += q * 11 * (.5 - f / .55)
            else: v = (f - .55) / .45; fdx += q * 11 * (-.5 + v * v * (3 - 2 * v)); up += q * p['step'] * sin(pi * v)
        elif b.air: fdx += (-5, -2, 2, 5)[i] * p['tuck']
        if p['soles'] and not b.air: up += p['soles'](x0 + fdx + 2 - CX)
        y0 = b.yb + b.off(x0 + 2) - 1; y1 = GY - b.lift - rd(up) if not b.air else b.yb + b.L - (0 if i % 3 else 2) - rd(p[f'f{i}']); n = max(1, y1 - y0)
        for y in range(y0, y1): c.r(x0 + rd(fdx * (((y - y0) // 5 * 5 + 2.5) / n)), y, 5, 1, D)
M2.legs = legs
def run(p, x, x0=0., k=1.):                        # k: how much of the run is on; the hips fly between two stances
    cyc = p['stride'] / STANCE; f = (abs(x - x0) / cyc) % 1; p['run'] = f; p['crouch'] -= 5 * k * abs(sin(tau * (f - STANCE / 2))) - 1; p['sq'] += .05 * k * cos(2 * tau * (f - STANCE / 2) + pi)
# ---------------------------------------------------------------- pets
def shades(rgb):                                   # palette.rs, Palette::from_rgb
    if rgb == A: return A, B_, D, INK
    ch = [(rgb >> s) & 255 for s in (16, 8, 0)]; j = lambda f: sum(int(f(v)) << s for v, s in zip(ch, (16, 8, 0)))
    return rgb, j(lambda v: v + (255 - v) * 22 // 100), j(lambda v: v * 72 // 100), INK if (ch[0] * 299 + ch[1] * 587 + ch[2] * 114) // 1000 >= 72 else 0xF3EDE2
COL = [A, 0x609BD5, 0x63B69A, 0xD7AA48, 0xA08BCD, 0xE76F7B, 0xCF80AD, 0x565D69]      # the app's presets
class View:                                        # one drawn pet: from its own window to the stage
    def at(s, x, y): return s.X + s.F * (x - CX) + (0 if s.F > 0 else -1), s.Y - GY + y
    def hand(s, sg=1): return s.at(*(s.b.hr if sg > 0 else s.b.hl))
    def head(s, dy=0): return s.at(s.b.cx, s.b.top + dy)
    def eye(s, sg=1): x, y = s.b.eyes[sg > 0]; return s.at(x + 2, y + 5)
def paint(st, v, f):
    """Draw f(layer, geometry) in the pet's window, recolour, mirror, put on the stage."""
    l = C(); f(l, v.b); a = l.a[:, ::-1] if v.F < 0 else l.a; lut = v.lut; ys, xs = np.nonzero(a >= 0)
    if not len(ys): return
    q = a[ys, xs]; o = q.copy()
    for k, w in lut: o[q == k] = w
    ys = ys + rd(v.Y) - GY; xs = xs + rd(v.X) - CX; h, w = st.a.shape; ok = (ys >= 0) & (ys < h) & (xs >= 0) & (xs < w); st.a[ys[ok], xs[ok]] = o[ok]
def whole(l, b):
    body(l, b)
    if not b.p['rot']: front_arm(l, b, -1); front_arm(l, b, 1)
def rearm(st, v, sg=1): paint(st, v, lambda l, b: arm_(l, b, sg))       # the hand once more, over a prop
CL = {}
def clip(name, title, sub, size, dur, pets, act=None, back=None, mid=None, front=None, gy=None, z=None, k=2, t0=T0, order=None):
    """pets: [(x, colour index, side, tracks, blinks)], size: stage in px, act(s, ps) couples the pets, gy: floor."""
    CL[name] = dict(name=name, title=title, sub=sub, W=size[0], H=size[1], dur=dur, pets=pets, act=act, back=back, mid=mid, front=front, gy=gy or size[1] - 24, k=k, t0=t0, order=order)
def poses(cl, t):
    s = t - cl['t0']; ps = []
    for i, (x, col, F, tracks, blinks) in enumerate(cl['pets']):
        p = dict(IDLE); p.update(X=x, up=0., F=F, br=1.)
        for k, ks in tracks.items():
            if k in ('eye', 'F'):
                for a, v in ks:
                    if s >= a: p[k] = v
            else: p[k] = tr(s, ks)
        n = max(1, rd(cl['dur'] / (1.9 - .13 * (i % 3)))); p['breath'] = .022 * sin(tau * n * t / cl['dur']); p['open'] *= 1 - max([max(0, 1 - abs(s - a) / .08) for a in blinks] + [0]); ps.append(p)
    if cl['act']: cl['act'](s, ps)
    for p in ps: p['sq'] += p['breath'] * p['br']; p['lookx'] *= 1.4      # eye contact must read at real size
    return ps
def views(cl, t):
    out = []
    for p, (x, col, *_) in zip(poses(cl, t), cl['pets']):
        up = p['up']
        if up > 2: p['lift'] = max(p['lift'], 3); up -= 3
        v = View(); v.b = geom(p); v.p = p; v.X, v.Y, v.F = rd(p['X']), cl['gy'] - rd(up), p['F']; v.lut = [(k, w) for k, w in zip((A, B_, D, INK), shades(COL[col])) if k != w]; out.append(v)
    return out
def stage(cl, t):
    st = C(); st.a = np.full((cl['H'], cl['W']), -1, np.int32); vs = views(cl, t); s = t - cl['t0']; f = lambda k, *a: cl[k] and cl[k](st, s, vs, *a); f('back')
    for i in (cl['order'](s) if cl['order'] else range(len(vs))): paint(st, vs[i], whole); f('mid', i)
    f('front'); return st.a
# ---------------------------------------------------------------- output: frames are written one by one, nothing is kept
def check(cl):
    for t in (0., cl['dur']):
        for i, p in enumerate(poses(cl, t)):
            for k, v in p.items(): k in IDLE and k != 'br' and v != IDLE[k] and not (isinstance(v, float) and abs(v - IDLE[k]) < 1e-9) and print(f'  ! t={t:.2f} pet {i}: {k} = {v}')
    idle = dict(cl, act=None, back=None, mid=None, front=None, order=None, pets=[(x, c, F, {}, ()) for x, c, F, *_ in cl['pets']], t0=0)
    for t in (0., cl['dur']):
        a = stage(cl, t); vs = views(cl, t); i2 = dict(idle, pets=[(v.X, c, v.F, {}, ()) for v, (_, c, *_) in zip(vs, cl['pets'])]); d = int((stage(i2, 0) != a).sum()); print(f'  t={t:.2f} differs from idle in {d} px' if d else f'  t={t:.2f} = idle')
def save(name):
    cl = CL[name]; W_, H_, k = cl['W'], cl['H'], cl['k']; n = rd(cl['dur'] * 25); TW, TH = W_ * k + W_, max(H_ * k, 2 * H_)
    F, FS = ImageFont.truetype('DejaVuSans-Bold.ttf', 20), ImageFont.truetype('DejaVuSans.ttf', 14); txt = Image.new('L', (TW, TH), 0); q = ImageDraw.Draw(txt); q.text((12, 6), cl['title'], font=F, fill=255); q.text((12, 32), cl['sub'], font=FS, fill=200)
    tix = np.array([0] * 40 + [1] * 50 + [2] * 60 + [3] * 60 + [4] * 46, np.uint8)[np.asarray(txt)]; pal = list(dict.fromkeys([0xEFEAE0, 0xBDB8AF, 0x8A847D, 0x57504C, 0x281E1C] + list(BG))); seen = set(pal)
    for i in range(0, n, 1):                         # first pass: colours only
        for v in np.unique(stage(cl, i / 25)):
            if v >= 0 and int(v) not in seen: seen.add(int(v)); pal.append(int(v))
    assert len(pal) <= 256, len(pal); ks = np.array(sorted(pal)); ix = np.array([pal.index(v) for v in ks], np.uint8); P = bytes(v for c in pal + [0] * (256 - len(pal)) for v in ((c >> 16) & 255, (c >> 8) & 255, c & 255))
    ft = [rd(n * (j + .5) / 16) for j in range(16)]; ck = min(1., 420 / W_); sh = Image.new('RGB', (4 * (W_ + 2), 4 * (H_ + 2)), (150, 150, 150)); out = OUT / f'soc-{name}.gif'
    with open(out, 'wb') as fp:
        fp.write(b'GIF89a' + struct.pack('<HHBBB', TW, TH, 0xF7, 0, 0) + P + b'\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00'); last = None
        for i in range(n):
            a = stage(cl, i / 25); f = [ix[np.searchsorted(ks, np.where(a < 0, bg, a))] for bg in BG]; im = np.full((TH, TW), 0, np.uint8); im[:H_ * k, :W_ * k] = f[0].repeat(k, 0).repeat(k, 1); im[:H_, W_ * k:] = f[0]; im[H_:2 * H_, W_ * k:] = f[1]; im = np.where(tix > 0, tix, im); im[:, W_ * k - 1] = 1
            if last is None: y0, y1, x0, x1 = 0, TH, 0, TW
            else:
                d = im != last; ry, rx = np.nonzero(d.any(1))[0], np.nonzero(d.any(0))[0]; y0, y1, x0, x1 = (ry[0], ry[-1] + 1, rx[0], rx[-1] + 1) if len(ry) else (0, 1, 0, 1)
            g = Image.fromarray(im[y0:y1, x0:x1].copy(), 'P'); g.putpalette(P); fp.write(b'\x21\xf9\x04\x04' + struct.pack('<H', 4) + b'\x00\x00'); [fp.write(z) for z in GifImagePlugin.getdata(g, (int(x0), int(y0)))]; last = im
            if i in ft: j = ft.index(i); sh.paste(Image.fromarray(rgb(np.where(a < 0, BG[0], a))), (j % 4 * (W_ + 2), j // 4 * (H_ + 2)))
        fp.write(b'\x3b')
    if sh.width > 1700: sh = sh.resize((sh.width * 2 // 3, sh.height * 2 // 3), Image.LANCZOS)
    sh.save(OUT / f'check-soc-{name}.png'); print(name, n, 'frames', len(pal), 'colours', out.stat().st_size // 1024, 'KB'); check(cl)
def look(name, a=None, z=None, step=1, k=1, bg=0, crop=None):
    cl = CL[name]; a = -cl['t0'] if a is None else a; z = cl['dur'] - cl['t0'] if z is None else z; fr = range(rd((a + cl['t0']) * 25), min(rd(cl['dur'] * 25), rd((z + cl['t0']) * 25)) + 1, step); x0, y0, x1, y1 = crop or (0, 0, cl['W'], cl['H']); w, h = (x1 - x0) * k, (y1 - y0) * k; cols = max(1, 1560 // (w + 2))
    im = Image.new('RGB', (cols * (w + 2), -(-len(fr) // cols) * (h + 2)), (150, 150, 150))
    for q, i in enumerate(fr): m = stage(cl, i / 25); m = rgb(np.where(m < 0, BG[bg], m))[y0:y1, x0:x1]; f = Image.fromarray(m.repeat(k, 0).repeat(k, 1)); ImageDraw.Draw(f).text((3, 1), f'{i / 25 - cl["t0"]:.2f}', fill=(130, 130, 130)); im.paste(f, (q % cols * (w + 2), q // cols * (h + 2)))
    im.save(OUT.parent / 'proto' / 'tmp-look.png'); print(im.size); check(cl)
# ---------------------------------------------------------------- shared acting
def add(p, **k):
    for a, v in k.items(): p[a] += v
def hop(p, s, a, z, h, land=.1):                   # crouch, fly, land: a..z is the flight
    u = bump(s, a, z); p['lift'] += h * u; p['tuck'] = max(p['tuck'], u); p['sq'] += -.16 * tr(s, [(a - .16, 0), (a - .05, 1), (a, 0)]) + .1 * tr(s, [(a, 0), (a + .04, 1), (a + .16, 0)]) - .2 * tr(s, [(z - .01, 0), (z + .04, 1, 'out'), (z + .22, 0)])
def reach(p, X, UP, k=1., sg=1):                   # hand on a point of the floor plan: X px ahead of the pet's origin, UP px over the floor
    pin(p, sg, CX + X, GY - UP, k)
def spark(c, x, y, u, col=0xF2BC4B, n=6, r=26):
    if not 0 < u < 1: return
    g = EASE['out3'](u); star(c, x, y, 3 if u < .45 else 2 if u < .7 else 0, col)
    for i in range(n): a = i * tau / n + .5; star(c, x + (8 + r * g) * cos(a), y - (8 + r * g) * sin(a), 2 if u < .5 else 1, (col, 0xFFE9A8)[i % 2])
def swish(c, x, y, dx, dy, u, col=0xA9B0BC):
    if 0 < u < 1:
        for i in (-1, 0, 1): c.line(x + i * 6 - dx * (1 - u) * .2, y + 4 * i, x + i * 6 - dx * (1 - u), y + 4 * i - dy * (1 - u), col, 2)
def drop(c, x, y, u, sg=1):
    if 0 < u < 1: x += sg * 14 * u; y += -18 * u * (1 - u) * 2 + 22 * u * u; c.r(x, y, 4, 4, 0x6DB9E4); c.r(x + (0 if sg > 0 else 2), y - 2, 2, 2, 0x6DB9E4)
def heart(c, x, y, k=1., col=0): k > .1 and c.spr(x, y, TINY if k < 1.4 else BIGH, dict(X=(0xE5405E, 0xF58AA0)[col], L=0xFFB3BF, D=0xB5284A), sx=1 if k < 1.4 else k - .9, sy=1 if k < 1.4 else k - .9)

# ================================================================ greeting: 4.0 s, reply .55 s later, 104-300 px apart
def wave(p, s, a, z, amp=1., h=1.15, sg=1):
    k = tr(s, [(a, 0), (a + .16, 1, 'back'), (z - .16, 1), (z, 0)]); q = 'r' if sg > 0 else 'l'; w = sin((s - a) * 15); p[f'h{q}y'] += (h - R) * k + .22 * amp * k * w; p[f'h{q}x'] += sg * k * (.12 + .3 * amp * w); p['lean'] += .045 * amp * k * w * sg
def gh_act(s, ps):
    a, b = ps; wave(a, s, .1, 1.35); wave(b, s, .7, 1.95, 1.2, 1.3); wave(b, s, .7, 1.95, 1.2, 1.3, -1)
    hop(a, s, .16, .42, 13); hop(b, s, .72, .98, 20); hop(b, s, 1.08, 1.3, 13); hop(a, s, 2.3, 2.52, 9); hop(b, s, 2.62, 2.86, 11)
clip('greet-hop', 'Привет: с прыжком', 'один машет, другой отвечает вдвое громче', (300, 150), 4.8, [
    (75, 0, 1, dict(lookx=[(-.2, 0), (-.08, 1), (3.3, 1), (3.5, 0)], looky=[(.7, 0), (.8, .8), (1.3, .3), (1.6, 0)], eye=[(0, 'dot'), (.42, 'happy'), (.74, 'dot'), (1.4, 'happy'), (2.6, 'dot'), (2.9, 'happy'), (3.3, 'dot')], open=[(.7, 1), (.78, 1.25), (1.2, 1.2), (1.4, 1)],
        lean=[(0, 0), (.12, -.08), (.3, .1, 'out'), (.7, .05), (.85, -.07, 'out'), (1.5, 0), (2.9, 0), (3.02, .1), (3.2, 0)], sq=[(2.9, 1), (3.02, .92), (3.2, 1)]), (3.6,)),
    (225, 1, -1, dict(lookx=[(.12, 0), (.22, .9), (3.45, .9), (3.65, 0)], open=[(.2, 1), (.3, 1.3, 'out'), (.6, 1.2), (.8, 1)], sq=[(.2, 1), (.32, 1.07, 'out'), (.56, .98), (.9, 1)], eye=[(0, 'dot'), (.76, 'happy'), (2.1, 'dot'), (2.6, 'happy'), (3.35, 'dot')],
        lean=[(.2, 0), (.34, -.1, 'out'), (.6, 0), (3.1, 0), (3.22, .12), (3.42, 0)]), (.45, 3.7))], act=gh_act)
def gb_act(s, ps):
    a, b = ps
    for p in ps: p['spread'] += 14 * max(0, p['lean'] - .1)
    r = tr(s, [(2.3, 0), (2.62, 1, 'in'), (3.12, 1), (3.36, 0, 'back')]); b['rot'] = -1.5 * r; b['lift'] += 6 * bump(s, 2.62, 2.74) + 13 * bump(s, 3.1, 3.38); b['up'] -= 9 * r * (s < 3.38); b['x'] += 8 * r
    if 2.74 < s < 3.08: w = sin(s * 38); add(b, hly=.9 * w, hry=-.9 * w); b['f0'] = 6 * max(0, w); b['f3'] = 6 * max(0, -w)
def gb_front(c, s, v):
    dust(c, v[1].X - 34, GY_(c), (s - 2.62) / .35, 26, 6); bang(c, v[0].X, v[0].head(-6)[1], pop(s, 2.62, 3.0))
    for i in range(3): u = (s - 3.42 - .1 * i) / .5; 0 < u < 1 and heart(c, 148 + 14 * (i - 1), 84 - 26 * u, 1, i % 2)
def GY_(c): return c.a.shape[0] - 24
bow = lambda t, k, d=.34: [(t - .1, -.05), (t + d * .7, .16 + .1 * k), (t + d + .14, .16 + .1 * k), (t + d + .42, 0, 'back')]
clip('greet-bow', 'Привет: поклон', 'кто кому ниже', (300, 150), 4.8, [
    (75, 0, 1, dict(lookx=[(-.2, 0), (-.08, 1), (3.5, 1), (3.7, 0)], looky=[(.05, 0), (.3, -1), (.6, -1), (.76, .3), (1.2, 0), (1.5, -1.3), (1.9, -1.2), (2.1, .3), (2.55, -.6), (3.1, -.8), (3.4, 0)], lean=[(-.05, 0)] + bow(.05, .6) + bow(1.3, 2.2, .4) + [(2.6, 0), (2.7, -.13, 'out'), (3.1, -.05), (3.4, 0)],
        crouch=[(1.3, 0), (1.6, 5), (1.84, 5), (2.1, 0)], sq=[(0, 1), (.3, .93), (.5, .93), (.8, 1), (1.25, 1.04), (1.6, .84), (1.84, .84), (2.1, 1), (2.6, 1), (2.7, 1.1, 'out'), (3.1, 1.02), (3.4, 1)], rin=[(0, 0), (.22, 20), (.55, 20), (.76, 0), (1.25, 0), (1.5, 20), (1.86, 20), (2.1, 0)], hry=[(0, R), (.22, -1), (.55, -1), (.76, R), (1.25, R), (1.5, -1), (1.86, -1), (2.1, R), (2.6, R), (2.72, .7, 'out'), (3.1, .4), (3.4, R)],
        hly=[(1.25, R), (1.55, .6), (1.86, .6), (2.1, R)], eye=[(0, 'dot'), (3.36, 'happy'), (3.85, 'dot')], open=[(.2, 1), (.3, .2), (.5, .2), (.6, 1), (2.6, 1), (2.7, 1.35), (3.2, 1.2), (3.4, 1)]), ()),
    (225, 1, -1, dict(lookx=[(.1, 0), (.22, .9), (3.6, .9), (3.8, 0)], looky=[(.7, 0), (.95, -1), (1.2, -1), (1.45, 0), (2.0, 0), (2.4, -1.3), (3.2, 0)], lean=[(.5, 0)] + bow(.65, 1.4) + [(1.95, 0), (2.1, -.08), (2.45, .4)] + [(2.6, .4), (3.0, .1), (3.3, 0)], crouch=[(.65, 0), (.9, 3), (1.12, 3), (1.4, 0), (2.1, 0), (2.4, 6), (2.6, 0)],
        sq=[(.62, 1), (.92, .88), (1.12, .88), (1.4, 1.02), (2.1, 1.06), (2.45, .8), (2.62, 1.1), (2.7, .86, 'out'), (2.9, 1), (3.1, .86), (3.2, 1.1), (3.42, .84, 'out'), (3.6, 1)], rin=[(.62, 0), (.86, 20), (1.16, 20), (1.4, 0), (2.1, 0), (2.3, 20), (2.5, 0)], hry=[(.62, R), (.86, -1), (1.16, -1), (1.4, R), (2.1, R), (2.3, -1), (2.52, .9), (2.7, .3), (3.1, .2), (3.4, .5), (3.7, R)], hly=[(2.1, R), (2.4, .9), (2.7, .3), (3.1, .2), (3.4, .5), (3.7, R)],
        eye=[(0, 'dot'), (2.5, 'squeeze'), (2.86, 'dot'), (3.36, 'happy'), (3.95, 'dot')], open=[(.85, 1), (.95, .2), (1.12, .2), (1.25, 1)]), (.35, 2.95))], act=gb_act, front=gb_front)
def gs_act(s, ps):
    a, b = ps; wave(b, s, .62, 1.9, 1.1, 1.25); hop(b, s, .66, .9, 12); k = tr(s, [(2.0, 0), (2.2, 1), (3.05, 1), (3.25, 0)]); a['hry'] += .16 * k * sin(s * 17); a['hrx'] += .22 * k * sin(s * 17)
    if .62 < s < 1.5: a['x'] += .6 * sin(s * 60)
    if 2.3 < s < 3.2: a['lean'] += .05 * sin(s * 9)
def gs_front(c, s, v):
    a = v[0]
    for sg in (-1, 1):                               # blush under the eyes
        if .8 < s < 3.3: x, y = a.eye(sg); c.r(x - 5, y + 9, 9, 3, 0xF2A08C if s > .9 else 0xE8957A)
clip('greet-shy', 'Привет: застенчивый', 'хотел помахать и передумал', (300, 150), 4.8, [
    (75, 0, 1, dict(lookx=[(-.25, 0), (-.12, 1), (.3, 1), (.62, 1), (.76, -1), (1.3, -1), (1.42, .8), (1.56, .8), (1.68, -1), (1.86, -1), (2.05, .9), (3.3, .9), (3.5, 0)], looky=[(.6, 0), (.76, -.9), (1.86, -.9), (2.05, 0)], hry=[(0, R), (.3, .1), (.44, .15), (.62, -.3), (.8, -.5), (1.9, -.4), (2.15, -.1, 'back'), (3.05, -.05), (3.3, R)],
        rin=[(.6, 0), (.8, 18), (1.9, 18), (2.05, 0)], lin=[(.6, 0), (.84, 18), (1.9, 18), (2.1, 0)], hly=[(.6, R), (.84, -.75), (1.9, -.75), (2.1, R)], lean=[(0, 0), (.3, .05), (.62, .02), (.8, -.13, 'back'), (1.8, -.1), (2.05, .07), (3.2, .04), (3.4, 0)], sq=[(.6, 1), (.78, .85), (1.3, .87), (1.42, .92), (1.68, .86), (1.9, .88), (2.1, 1.05, 'back'), (2.4, 1)],
        x=[(.62, 0), (.8, -5, 'out'), (2.0, -5), (2.2, 0)], open=[(.7, 1), (.8, .8), (1.9, .8), (2.05, 1)], eye=[(0, 'dot'), (2.25, 'happy'), (3.25, 'dot')], d0=[(1.0, 0), (1.12, 5), (1.24, 0), (1.36, 5), (1.48, 0)], f0=[(1.0, 0), (1.06, 3), (1.12, 0), (1.18, 3), (1.24, 0), (1.3, 3), (1.36, 0)]), (.5, 3.7)),
    (225, 2, -1, dict(lookx=[(.2, 0), (.32, .9), (3.4, .9), (3.6, 0)], open=[(.3, 1), (.42, 1.2), (.6, 1)], eye=[(0, 'dot'), (.92, 'happy'), (1.6, 'dot'), (2.2, 'happy'), (3.3, 'dot')], lean=[(1.7, 0), (2.0, .14), (2.3, .12), (2.9, 0)], sq=[(1.8, 1), (2.0, .9), (2.5, .92), (2.8, 1.03), (3.0, 1)], hry=[(1.95, R), (2.2, -.2), (2.9, -.2), (3.1, R)], looky=[(1.8, 0), (2.0, -.4), (2.8, 0)]), (.5, 3.65))], act=gs_act, front=gs_front)

# ================================================================ high five: 2.0 s; palms meet .667-.75 s in the middle, 61 px over the floor
MEET, HIT, OFF = 61.5, 8 / 12, 9 / 12
def five(p, gap, s, k, ready=0., out=1.):          # k 0-1: hand on the meeting point (outer edge of the palm), ready: px short of it
    reach(p, gap / 2 - 5 - ready, MEET, k)
def f1_act(s, ps):
    g = ps[1]['X'] - ps[0]['X']
    for i, p in enumerate(ps):
        d = .17 * i; k = tr(s, [(.02 + d, 0), (.3 + d, 1, 'back'), (.83 + .08 * i, 1), (1.2 + .1 * i, 0)]); q = tr(s, [(.45, 9), (.56, 15), (HIT, 0, 'in'), (OFF, 0), (.95, 8, 'out')]); five(p, g - 2 * p['x'], s, k, q)
        if s < 1.8: p['hry'] += 0
        k2 = tr(s, [(2.0, 0), (2.17, 1), (2.42, 0)])
        if i: p['sq'] -= .1 * tr(s, [(2.17, 0), (2.28, 1), (2.42, 0)])
        else: p['hry'] += 1.6 * k2
def f1_front(c, s, v): spark(c, (v[0].X + v[1].X) / 2, GY_(c) - MEET, (s - HIT) / .42)
FIVE = dict(lean=[(0, 0), (.4, .03), (.56, -.13), (HIT, .13, 'in'), (OFF, .12), (.92, -.12, 'out'), (1.3, .03), (1.6, 0)], sq=[(.1, 1), (.3, .95), (.56, .9), (HIT, 1.07, 'in'), (.8, .88, 'out'), (1.05, 1.06), (1.3, 1)], hly=[(.3, R), (.56, .1), (HIT, -.8, 'in'), (.95, .7, 'out'), (1.5, R)], looky=[(.1, 0), (.25, .8), (.8, .9), (1.2, 0)])
clip('five', 'Дай пять', 'точно в ладонь', (240, 150), 3.2, [
    (74, 0, 1, dict(FIVE, lookx=[(-.2, 0), (-.08, 1), (2.3, 1), (2.5, 0)], eye=[(0, 'dot'), (HIT, 'squeeze'), (.86, 'happy'), (1.6, 'dot'), (2.02, 'happy'), (2.4, 'dot')]), ()),
    (166, 3, -1, dict(FIVE, lookx=[(.03, 0), (.12, 1), (2.4, 1), (2.55, 0)], open=[(.05, 1), (.14, 1.25), (.4, 1)], eye=[(0, 'dot'), (HIT, 'squeeze'), (.9, 'happy'), (1.7, 'dot'), (2.1, 'happy'), (2.5, 'dot')]), ())], act=f1_act, front=f1_front)
def f2_act(s, ps):
    g = ps[1]['X'] - ps[0]['X']
    for i, p in enumerate(ps):
        d = .12 * i; k = tr(s, [(.02 + d, 0), (.26 + d, 1, 'back'), (.7, 1), (.86, 0)]); h = (MEET + 12, MEET - 22)[i]; reach(p, g / 2 - 5 + tr(s, [(.46, -9), (.56, -14), (HIT, 9, 'in'), (.8, 14, 'out')]) - p['x'], h - tr(s, [(.56, 0), (.8, 26, 'in')]) * (1, -.6)[i], k)
        k = tr(s, [(1.08 + .06 * i, 0), (1.28 + .04 * i, 1), (1.56, 1), (1.8, 0)]); five(p, g - 2 * p['x'], s, k, tr(s, [(1.3, 6), (1.417, 0), (1.52, 0), (1.62, 4)]))
        if i: p['sq'] -= .1 * tr(s, [(2.17, 0), (2.28, 1), (2.42, 0)])
        else: p['hry'] += 1.6 * tr(s, [(2.0, 0), (2.17, 1), (2.42, 0)])
def f2_front(c, s, v):
    m = (v[0].X + v[1].X) / 2; swish(c, m + 12, GY_(c) - 62, 26, 14, (s - .64) / .24); swish(c, m - 12, GY_(c) - 46, -26, -10, (s - .64) / .24); u = (s - 1.417) / .3
    if 0 < u < 1: star(c, m, GY_(c) - MEET - 12 * u, 2 if u < .6 else 1, 0xF2BC4B)
clip('five-miss', 'Дай пять: мимо', 'промахнулись, потом осторожно', (240, 150), 3.2, [
    (74, 0, 1, dict(lookx=[(-.2, 0), (-.08, 1), (.7, 1), (.84, .2), (1.0, 1), (2.3, 1), (2.5, 0)], looky=[(.1, 0), (.25, .9), (.68, .5), (.8, -1), (1.0, 0), (1.2, .7), (1.6, .6), (1.8, 0)], eye=[(0, 'dot'), (.56, 'happy'), (.72, 'dot'), (1.22, 'flat'), (1.46, 'happy'), (2.4, 'dot')], open=[(.72, 1), (.8, 1.35), (1.05, 1.2), (1.2, 1)],
        lean=[(.3, 0), (.56, -.15), (.72, .3, 'in'), (.84, .34, 'out'), (1.02, -.05), (1.2, 0), (1.42, .04), (1.7, 0)], x=[(.56, 0), (.76, 5), (.95, 5), (1.1, 0)], sq=[(.3, 1), (.56, .9), (.7, 1.1), (.84, .85), (1.05, 1.03), (1.2, 1), (1.46, .97), (1.56, 1.06), (1.75, 1)], hly=[(.5, R), (.72, .9), (.86, 1.1), (1.1, R)], f0=[(.66, 0), (.78, 9), (.9, 8), (1.02, 0)], f1=[(.68, 0), (.8, 6), (.9, 5), (1.02, 0)]), ()),
    (166, 4, -1, dict(lookx=[(.03, 0), (.12, 1), (2.4, 1), (2.55, 0)], looky=[(.12, 0), (.25, .5), (.7, .5), (.8, 1.2), (.95, 0), (1.2, .7), (1.6, .6), (1.8, 0)], eye=[(0, 'dot'), (.56, 'squeeze'), (.74, 'dot'), (1.26, 'flat'), (1.5, 'happy'), (2.45, 'dot')], open=[(.74, 1), (.84, 1.35), (1.05, 1.2), (1.2, 1)],
        lean=[(.3, 0), (.56, -.1), (.72, .2, 'in'), (.86, .24), (1.06, -.05), (1.2, 0), (1.42, .04), (1.7, 0)], sq=[(.3, 1), (.56, .88), (.7, 1.06), (.88, .88), (1.08, 1.03), (1.2, 1), (1.46, .97), (1.58, 1.06), (1.8, 1)], hly=[(.5, R), (.74, .5), (.88, .7), (1.12, R)]), ())], act=f2_act, front=f2_front)
def f3_act(s, ps):
    a, b = ps; g = b['X'] - a['X']
    for i, p in enumerate(ps):
        d = .17 * i; k = tr(s, [(.02 + d, 0), (.24 + d, 1, 'back'), (.83 if not i else .8, 1), (1.15 if not i else .92, 0)]); q = tr(s, [(.4, 6), (.56, 26 if not i else 6), (HIT, 0, 'in'), (OFF, 0)]); five(p, g - 2 * p['x'], s, k, q)
    b['turn'] = tau * 2 * tr(s, [(.75, 0), (1.42, 1, 'out')]); w = tr(s, [(1.42, 0), (1.5, 1), (1.95, 0)]); b['lean'] += .16 * w * sin((s - 1.42) * 13); b['f3'] += 5 * max(0, sin((s - 1.42) * 13)) * w
    if 2.0 < s < 2.4: b['feet'] = (b['x'] / 20) % 1; b['gait'] = clamp(min(s - 2.0, 2.4 - s) / .07)
    if .75 < s < 1.42: q = abs(sin(pi * (s - .75) / .167)); b['f0'] = b['f2'] = 4 * q; b['f1'] = b['f3'] = 4 * (1 - q)
def f3_front(c, s, v):
    spark(c, (v[0].X + v[1].X) / 2, GY_(c) - MEET, (s - HIT) / .5, r=38, n=9); b = v[1]
    if .8 < s < 1.36:
        for i in range(3): a = (s * 14 + i * 2.1) % tau; x = b.X + 46 * cos(a); y = GY_(c) - 18 - 14 * i; c.r(x - 9, y + 5 * sin(a), 18, 2, 0xA9B0BC)
    dust(c, b.X, GY_(c), (s - .78) / .5, 34, 8)
    if 1.42 < s < 1.98:
        for i in range(3): a = s * 9 + i * tau / 3; x, y = b.head(-9); star(c, x + 24 * cos(a), y + 5 * sin(a), 2 if sin(a) > 0 else 1, 0xF2BC4B)
clip('five-spin', 'Дай пять: от души', 'слишком сильно', (250, 150), 3.4, [
    (74, 0, 1, dict(lookx=[(-.2, 0), (-.08, 1), (2.4, 1), (2.6, 0)], looky=[(.1, 0), (.25, .8), (.8, .5), (1.0, 0)], eye=[(0, 'dot'), (.3, 'angry'), (HIT, 'squeeze'), (.84, 'dot'), (1.98, 'happy'), (2.5, 'dot')], open=[(.84, 1), (.92, 1.35), (1.5, 1.3), (1.8, 1)], lean=[(.1, 0), (.56, -.26, 'out'), (HIT, .26, 'in'), (.8, .22), (1.05, -.06), (1.4, 0)], sq=[(.1, 1), (.54, .84), (HIT, 1.14, 'in'), (.82, .9, 'out'), (1.1, 1.05), (1.4, 1)],
        hly=[(.2, R), (.54, -.9), (HIT, 1.0, 'in'), (.95, .4), (1.1, -.2), (1.6, -.5), (1.8, R)], rin=[(1.0, 0), (1.15, 20), (1.85, 20), (2.02, 0)], hry=[(1.0, R), (1.15, -.05), (1.85, -.05), (2.0, R)], f0=[(.4, 0), (.5, 8), (HIT, 0, 'in')], spread=[(.4, 0), (.56, 5), (.9, 5), (1.2, 0)]), (1.5,)),
    (166, 5, -1, dict(lookx=[(.03, 0), (.12, 1), (.75, 1), (.8, 0), (1.42, 0), (2.0, 1), (2.5, 1), (2.7, 0)], open=[(.05, 1), (.14, 1.25), (.5, 1.25), (.8, 1.3), (1.4, 1.3), (1.5, 1)], eye=[(0, 'dot'), (HIT, 'squeeze'), (.76, 'dot'), (1.46, ('squeeze', 'dot')), (1.72, 'dot'), (2.02, 'happy'), (2.6, 'dot')], x=[(HIT, 0), (1.05, -22, 'out'), (2.0, -22), (2.4, 0)], sq=[(.2, 1), (.56, .92), (HIT, 1), (.72, .86), (.9, 1.14), (1.3, 1.1), (1.45, .84, 'out'), (1.62, 1.02), (1.8, 1)],
        lean=[(.4, 0), (HIT, .08), (.78, -.22, 'out'), (1.0, 0)], hry=[(.9, R), (.98, .1), (1.36, .1), (1.5, R)], hrx=[(.9, .62), (.98, 1.0), (1.36, 1.0), (1.5, .62)], hly=[(.7, R), (.8, .9, 'out'), (.95, .1), (1.36, .1), (1.5, R)], hlx=[(.9, -.62), (.98, -1.0), (1.36, -1.0), (1.5, -.62)]), (1.9,))], act=f3_act, front=f3_front)

if __name__ == '__main__':
    a = sys.argv[1:]
    if a[0] == 'looks':
        for k in a[2:]: look(k, step=int(a[1])); (OUT.parent / 'proto' / 'tmp-look.png').replace(OUT.parent / 'proto' / f'tmp-soc-{k}.png')
    elif a[0] == 'list': print(*CL)
    elif a[0] == 'look': look(a[1], *([float(a[2]), float(a[3])] if len(a) > 3 else []), step=int(a[4]) if len(a) > 4 else 3 if len(a) < 4 else 1, k=int(a[5]) if len(a) > 5 else 1)
    else: [save(k) for k in (CL if a[0] == 'all' else a)]
