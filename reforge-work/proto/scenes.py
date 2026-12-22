"""The main reforge scenes: keyframe tables + small prop drawers. Everything is a pure function of time.

    python scenes.py sleuth            GIF + 16 frame contact sheet in ../gif
    python scenes.py sleuth 3.6 4.4    consecutive frames of that span -> ../gif/tmp-zoom.png (2x)

Canvas 280x240 px, feet at (140, 216). A pixel is a packed 0xRRGGBB or -1 (transparent), so nothing can fade.
Track = [(time, value[, ease])]; the ease shapes the way INTO that key.
"""
import math, sys, pathlib, numpy as np, clawd
from PIL import Image, ImageDraw, ImageFont
W, H, CX, GY = 280, 240, 140, 216
rd = lambda v: math.floor(v + .5)
A, B_, D, INK = 0xD97757, 0xE8957A, 0xB85C3E, 0x1B1B1B           # approved character colours
pi, tau, sin, cos = math.pi, math.tau, math.sin, math.cos
clamp = lambda v, a=0., b=1.: max(a, min(b, v))

# ---------------------------------------------------------------- time
def _bounce(u):
    if u < .5: return (u / .5) ** 2
    if u < .8: v = (u - .65) / .15; return 1 - .16 * (1 - v * v)
    v = (u - .9) / .1; return 1 - .04 * (1 - v * v)
EASE = dict(
    lin=lambda u: u, io=lambda u: u * u * (3 - 2 * u), st=lambda u: 0. if u < 1 else 1.,
    # 'in' accelerates (falls, wind-ups), 'out' brakes, 'back' overshoots once, 'el' rings, 'bo' bounces on contact
    **{'in': lambda u: u * u, 'in3': lambda u: u ** 3, 'out': lambda u: 1 - (1 - u) ** 2, 'out3': lambda u: 1 - (1 - u) ** 3},
    back=lambda u: 1 + 2.9 * (u - 1) ** 3 + 1.9 * (u - 1) ** 2,
    el=lambda u: 1 - (1 - u) * math.exp(-3.2 * u) * cos(11 * u), bo=_bounce)
def tr(t, ks):
    if t <= ks[0][0]: return ks[0][1]
    for a, b in zip(ks, ks[1:]):
        if t < b[0]: return a[1] + (b[1] - a[1]) * EASE[b[2] if len(b) > 2 else 'io']((t - a[0]) / (b[0] - a[0]))
    return ks[-1][1]
def bump(t, a, b):                       # one 0-1-0 arc between a and b (hops, throws)
    u = (t - a) / (b - a); return 4 * u * (1 - u) if 0 < u < 1 else 0.
def frac(t, a, b): return clamp((t - a) / (b - a))
def hsh(i, k=0): v = sin(i * 127.1 + k * 311.7) * 43758.5453; return v - math.floor(v)    # fixed "random" 0..1

# ---------------------------------------------------------------- canvas
class C:
    def __init__(s): s.a = np.full((H, W), -1, np.int32)
    def r(s, x, y, w, h, col):
        x, y, w, h = rd(x), rd(y), int(w), int(h)
        if w > 0 and h > 0: s.a[max(0, y):max(0, y + h), max(0, x):max(0, x + w)] = col
    def cell(s, x, y, col): s.r(x, y, 2, 2, col)
    def spr(s, x, y, rows, pal, ax=None, ay=None, rot=0., sx=1., sy=1., flip=False, col=None):
        """2 px bitmap; (ax, ay) = anchor in cells (default centre), rot counter-clockwise, col(x) = extra y per column."""
        h, w = len(rows), max(map(len, rows)); ax = w / 2 if ax is None else ax; ay = h / 2 if ay is None else ay
        if min(abs(sx), abs(sy)) < .04: return
        x, y = rd(x), rd(y)
        if not rot and sx == sy == 1:
            for j, row in enumerate(rows):
                for i, k in enumerate(row[::-1] if flip else row):
                    if k != '.': px = x + rd((i - ax) * 2); s.r(px, y + rd((j - ay) * 2) + (col(px) if col else 0), 2, 2, pal[k])
            return
        c_, s_ = cos(rot), sin(rot); R = int(math.hypot(w * max(1, abs(sx)), h * max(1, abs(sy)))) + 2
        for j in range(-R, R):
            for i in range(-R, R):
                u, v = i + .5, j + .5; a = (u * c_ - v * s_) / sx + ax; b = (u * s_ + v * c_) / sy + ay
                if 0 <= b < h and 0 <= a < w:
                    row = rows[int(b)]; a = int(a); a = w - 1 - a if flip else a
                    if a < len(row) and row[a] != '.': s.r(x + 2 * i, y + 2 * j + (col(x + 2 * i) if col else 0), 2, 2, pal[row[a]])
    def disc(s, x, y, r, col, sq=1.):
        x, y = rd(x), rd(y); n = int(r / 2) + 1
        for j in range(-n, n):
            v = (2 * j + 1) / sq
            if abs(v) <= r:
                k = int((math.sqrt(r * r - v * v) + 1) / 2); s.r(x - 2 * k, y + 2 * j, 4 * k, 2, col)
    def line(s, x0, y0, x1, y1, col, w=4):
        n = max(1, int(max(abs(x1 - x0), abs(y1 - y0)) / 2))
        for i in range(n + 1): s.r(rd((x0 + (x1 - x0) * i / n - w / 2) / 2) * 2, rd((y0 + (y1 - y0) * i / n - w / 2) / 2) * 2, w, w, col)

# ---------------------------------------------------------------- character (cur.py cell for cell, plus the channels marked NEW)
IDLE = dict(x=0., lift=0., sq=1., lean=0., hlx=-.62, hly=-.55, hrx=.62, hry=-.55, front=0., lookx=0., looky=0., open=1., brow=0., eye='dot',
            feet=None, tuck=0., br=1.,
            crouch=0.,               # NEW px the hips sink without squashing the body
            gait=1., step=6.,        # NEW how much of the walk cycle is applied, foot lift in px
            spread=0.,               # NEW stance width, px per outer foot
            f0=0., f1=0., f2=0., f3=0.,   # NEW lift of one foot, px
            lin=0., rin=0.,          # NEW hand in front of the body, px inwards from the body edge (0 = arm at the side)
            lw=1., rw=1.,            # NEW arm length factor (0.3 = hand behind the back)
            openl=1., openr=1.,      # NEW per eye lid
            soot=0.)                 # NEW 0..1 part of the body covered with soot, eyes turn light
class Body: pass
def geom(p):
    b = Body(); b.p = p; s = b.s = max(.55, p['sq']); b.bw = bw = 2 * rd(30 * s ** -.55); b.bh = bh = rd(40 * s); b.lift = lift = rd(p['lift']); b.air = lift > 2
    L = max(5, rd(15 * min(1, 1 - (1 - s) * 1.4))); L = L if not b.air else 12; L = max(3, L - rd(p['crouch']))
    b.sl = sl = -p['lean'] * (.8 if p['feet'] is None else .8 - .3 * p['gait']); b.cx = cx = CX + rd(p['x']); b.bx = bx = cx - bw // 2; b.yb = GY - L - lift; b.top = b.yb - bh; b.L = L
    b.off = off = lambda x: -rd(sl * (math.floor((x - cx) / 5) * 5 + 2.5)); b.ty = b.top + rd(15 * s); b.arm = {}
    for sg, k in ((-1, 'l'), (1, 'r')):
        inn = max(0, rd(p[k + 'in'])); w = max(6, min(14, 10 + rd((abs(p['h' + k + 'x']) - .62) * 9))); w = rd(w * p[k + 'w'])
        y = b.ty - rd((p['h' + k + 'y'] + .55) * 15) + off(bx if sg < 0 else bx + bw - 1)
        if inn: o = max(4, w - inn // 2); x0, x1 = (bx - o, bx + inn) if sg < 0 else (bx + bw - inn, bx + bw + o); tip = x1 - 5 if sg < 0 else x0 + 5
        else: x0, x1 = (bx - w, bx) if sg < 0 else (bx + bw, bx + bw + w); tip = x0 + 5 if sg < 0 else x1 - 5
        b.arm[sg] = (x0, x1, y, inn); setattr(b, 'hl' if sg < 0 else 'hr', (tip, y + 5))
    b.lx, b.ly = rd(p['lookx'] * 5), -rd(p['looky'] * 4)
    b.eyes = [((bx + rd(bw / 6) if sg < 0 else bx + bw - rd(bw / 6) - 5) + b.lx, b.top + rd(10 * s) + b.ly) for sg in (-1, 1)]; b.eyes = [(x, y + off(x + 2)) for x, y in b.eyes]
    b.head = (cx, b.top); return b
def legs(c, b):
    p = b.p; u = b.bw / 12; row = rd(p['lean'] * 9)
    for i, k in enumerate((1, 3, 8, 10)):
        x0 = b.bx + rd(k * u); fdx, up = -row + (-1, -.4, .4, 1)[i] * p['spread'], p[f'f{i}']
        if p['feet'] is not None:
            f = (p['feet'] + .5 * (i % 2)) % 1; q = p['gait']
            if f < .55: fdx += q * 11 * (.5 - f / .55)
            else: v = (f - .55) / .45; fdx += q * 11 * (-.5 + v * v * (3 - 2 * v)); up += q * p['step'] * sin(pi * v)
        elif b.air: fdx += (-5, -2, 2, 5)[i] * p['tuck']
        y0 = b.yb + b.off(x0 + 2) - 1; y1 = GY - b.lift - rd(up) if not b.air else b.yb + b.L - (0 if i % 3 else 2); n = max(1, y1 - y0)
        for y in range(y0, y1): c.r(x0 + rd(fdx * (((y - y0) // 5 * 5 + 2.5) / n)), y, 5, 1, D if p['soot'] < .9 else SOOT[1])
def side_arm(c, b, sg):
    x0, x1, y, inn = b.arm[sg]; col = A if b.p['soot'] < .7 else SOOT[0]
    if inn or x1 <= x0: return
    c.r(x0, y, x1 - x0, 10, col); e = b.bx if sg < 0 else b.bx + b.bw; q = b.ty + 6 + b.off(b.bx if sg < 0 else b.bx + b.bw - 1)
    if y + 10 < q: c.r(e - 5 if sg < 0 else e, y + 5, 5, q - y - 5, col)
def front_arm(c, b, sg):
    x0, x1, y, inn = b.arm[sg]
    if not inn: return
    c.r(x0, y, x1 - x0, 10, A); c.r(x0, y + 10, x1 - x0, 2, D); c.r(x1 if sg < 0 else x0 - 2, y, 2, 12, D)
SOOT = (0x675D63, 0x4C444A)
def torso(c, b):
    s, u, k = b.s, b.bw / 12, b.p['soot']; e = max(3, rd(5 * s))
    for i in range(b.bw):
        y = b.top + b.off(b.bx + i); x = b.bx + i; c.r(x, y, 1, b.bh, A); c.r(x, y + b.bh - e, 1, e, D)
        if u <= i < 4 * u: c.r(x, y, 1, e, B_)
        if k > 0: n = rd(b.bh * k + (hsh(i // 5) - .5) * 14 * (k < .98)); c.r(x, y + b.bh - n if n < b.bh else y, 1, min(n, b.bh), SOOT[0]); c.r(x, y + b.bh - min(e, n), 1, min(e, max(0, n)), SOOT[1])
def face(c, b):
    p = b.p; ink = INK if p['soot'] < .5 else 0xF3EDE4
    def big(x, y, rows, flip=False):
        for j, r in enumerate(rows):
            for i, k in enumerate(r[::-1] if flip else r):
                if k != '.': c.r(x + 2 * i, y + 2 * j, 2, 2, ink)
    for sg, (x, y) in zip((-1, 1), b.eyes):
        op = p['open'] * (p['openl'] if sg < 0 else p['openr']); e = p['eye']
        if isinstance(e, tuple): e = e[sg > 0]
        if e == 'happy': big(x - 3, y + 1, ["..XX..", ".XXXX.", "XX..XX"])
        elif e == 'squeeze': big(x - 3, y, ["XX...", ".XXX.", "...XX", ".XXX.", "XX..."], sg > 0)
        elif op < .3: c.r(x - 2, y + 5, 9, 2, ink)
        elif p['brow'] > .35: hh = 6 if op > .8 else 5; c.r(x, y + 9 - hh + 2, 5, hh - 1, ink); c.r(x + (2 if sg < 0 else 0), y + 9 - hh, 3, 2, ink)
        elif e == 'angry': c.r(x, y + 4, 5, 6, ink); c.r(x + (0 if sg < 0 else 2), y + 2, 3, 2, ink); c.r(x + (0 if sg < 0 else 4), y, 1, 2, ink)      # NEW cut towards the nose
        elif e == 'flat': c.r(x - 1, y + 3, 7, 4, ink)          # NEW half closed: unimpressed, focused
        else: hh = max(3, rd(10 * min(1.35, op))); c.r(x, y + 5 - hh // 2, 5, hh, ink)

# ---------------------------------------------------------------- shared effects (all flat, 2 px cells)
SMOKE = (0xB4BAC6, 0x969DAC, 0xCDD2DB)
def puff(c, x, y, u, r=16, n=7, rise=10, cols=SMOKE, seed=0, flat=.8):
    """A cloud that swells and then eats itself away; no fading."""
    if not 0 < u < 1: return
    g = EASE['out3'](min(1, u / .35)); z = 1 - EASE['in'](clamp((u - .3) / .7))
    for k in range(n):
        a = k * 2.4 + seed; d = r * (.35 + .75 * hsh(k, seed)) * g * (1 + .35 * u)
        c.disc(x + d * cos(a), y + d * sin(a) * flat - rise * u * (.5 + hsh(k, seed + 1)), r * (.42 + .3 * hsh(k, seed + 2)) * g * z, cols[k % len(cols)])
def dust(c, x, y, u, w=26, n=6, col=(0xB9AE9E, 0x9C9184)):
    if not 0 < u < 1: return
    g = EASE['out3'](u)
    for k in range(n):
        sg = -1 if k % 2 else 1; q = .4 + .6 * hsh(k, w); c.disc(x + sg * (6 + w * q * g), y - 2 - 7 * g * hsh(k, 3), 5.5 * (1 - u) * (.6 + .6 * q), col[k % 2])
def star(c, x, y, z, col, hi=0xFFF3C4):
    x, y = rd(x), rd(y)
    if z >= 3: c.spr(x, y, clawd.STAR, dict(X=col, L=hi))
    elif z == 2: c.r(x - 3, y - 1, 6, 2, col); c.r(x - 1, y - 3, 2, 6, col)
    elif z == 1: c.r(x - 1, y - 1, 2, 2, col)
def bang(c, x, y, k, col=0xE5405E):      # "!" that pops up, k = 0..1+ size
    if k <= .1: return
    h = rd(7 * k) * 2; c.r(x - 2, y - h - 6, 4, h, col); c.r(x - 2, y - 4, 4, 4, col)
QM = [".XXX.", "XX.XX", "...XX", "..XX.", "..XX.", ".....", "..XX."]

# ---------------------------------------------------------------- scenes
SC = {}
def scene(name, title, sub, dur, tracks, blinks=(), pose=None, back=None, mid=None, front=None):
    SC[name] = dict(title=title, sub=sub, dur=dur, tracks=tracks, blinks=blinks, pose=pose, back=back, mid=mid, front=front)
def pose(sc, t):
    p = dict(IDLE)
    for k, ks in sc['tracks'].items():
        if k == 'eye':
            for a, v in ks:
                if t >= a: p[k] = v
        else: p[k] = tr(t, ks)
    if sc['pose']: sc['pose'](t, p)
    n = max(1, rd(sc['dur'] / 1.9)); p['sq'] += .022 * p['br'] * sin(tau * n * t / sc['dur'])
    p['open'] *= 1 - max([max(0, 1 - abs(t - a) / .08) for a in sc['blinks']] + [0]); return p
def render(sc, t):
    p = pose(sc, t); b = geom(p); c = C(); f = lambda k: sc[k] and sc[k](c, t, p, b)
    f('back')
    if not p.get('hide'):
        legs(c, b); side_arm(c, b, -1); side_arm(c, b, 1); torso(c, b); face(c, b)
    f('mid')
    if not p.get('hide'): front_arm(c, b, -1); front_arm(c, b, 1)
    f('front'); return c.a
def walk(p, x0=0): p['feet'] = ((p['x'] - x0) / 20) % 1          # feet planted: one cycle = 20 px

def pad(rows, w): return ['.' * ((w - len(r)) // 2) + r + '.' * (w - len(r) - (w - len(r)) // 2) for r in rows]
def worn(c, b, rows, pal, dy=0, dx=0, lag=0., down=4):
    """A hat on the head: bottom row follows the tilt; `lag` shears the upper part against the motion."""
    n = len(rows)
    for j, r in enumerate(rows): c.spr(b.cx + dx + rd(-lag * (n - j) * 2), b.top + down + dy - 2 * (n - j), [r], pal, ay=0, col=b.off)

# ================================================================ 2 detective
FEDP = dict(K=0x4A3A33, H=0x7A6358, R=0xC99A4B); FEDORA = pad(clawd.FED, 42) + ['K' * 42, 'KKK' + '.' * 36 + 'KKK']; FEDORA[-1] = 'KKKK' + 'K' * 34 + 'KKKK'
FEDORA[-2] = '...' + 'K' * 36 + '...'
BUG = ["......X.X", ".GGLG.GG.", "GGGGGGGKG", "DGDGDGGG."]
BUGP = dict(X=0x3F8F4F, G=0x57B560, L=0x9BE08F, E=0xF2F6EE, K=0x1B1B1B, D=0x2F7A45)
BIGBUG = ["..X.....X..", "...X...X...", "..GGGGGGL..", ".GEEEGEEEG.", ".GEKEGEKEG.", ".GEKEGEKEG.", ".GGGGGGGGG.", "XXDDDDDDDXX", "..GGGDGGG..", ".XGGGDGGGX."]
def bug(c, x, y, t, run, flip=False):
    y = rd(y); c.spr(x, y - 2, BUG, BUGP, ay=4, flip=flip)
    for k in range(3): q = sin(t * 60 + k * 2.1) * run; c.r(x - 5 + 4 * k + rd(q), y - 2, 2, 2, BUGP['D'])
def lens(c, hx, hy, a, r=17, gap=12, see=None, b=None):
    x, y = hx + cos(a) * (r + gap), hy - sin(a) * (r + gap); c.line(hx - cos(a) * 5, hy + sin(a) * 5, x - cos(a) * r, y + sin(a) * r, 0x9A6A3F, 4)
    c.disc(x, y, r, 0x6B7A8C); c.disc(x, y, r - 4, 0xD5ECF5)
    if see: see(rd(x), rd(y))
    c.r(x - 10, y - 8, 4, 2, 0xFFFFFF); c.r(x - 12, y - 6, 2, 4, 0xFFFFFF)
S2 = dict(hat=[(.0, -190), (.42, 0, 'in'), (.5, -9, 'out'), (.6, 0, 'in')],
          la=[(.6, 3.5), (.78, 3.5), (1.0, 1.0, 'out'), (1.2, 2.42, 'back'), (2.45, 2.42), (2.85, -.95, 'back'), (3.7, -.95), (3.85, .9, 'out'), (4.2, .5), (5.1, .7), (5.35, 1.1), (5.6, 3.5, 'in')],
          bug=[(1.75, 292), (2.05, 262, 'lin'), (2.15, 262), (2.4, 226, 'lin'), (2.5, 226), (2.6, 216, 'lin')],
          esc=[(4.95, 0), (5.1, -4, 'out'), (5.95, 130, 'in')])
def s2_pose(t, p):
    walk(p); p['gait'] = tr(t, [(2.4, 0), (2.5, 1), (2.95, 1), (3.05, 0), (4.0, 0), (6.0, 0)])
    p['lift'] = 20 * bump(t, 3.72, 4.0) + 4 * bump(t, .43, .55)
    if p['lift'] > 2: p['tuck'] = 1; p['feet'] = None
def s2_lens(c, t, b):
    a = tr(t, S2['la']); hx, hy = b.hr
    def see(x, y):
        if 1.12 < t < 2.55:
            o = b.p['open']; ex = x + rd(b.p['lookx'] * 4)
            c.disc(x, y, 13, 0xF0A285)
            if o > .3: c.r(ex - 5, y - 9, 10, 18, INK); c.r(ex - 3, y - 7, 4, 4, 0xFFFFFF)
            else: c.r(ex - 8, y, 16, 4, INK)
        elif 2.75 < t < 3.72:
            blink = abs(t - 3.35) < .05; rows = [r.replace('K', 'G' if blink else 'K').replace('E', 'G' if blink else 'E') for r in BIGBUG]
            c.spr(x + (rd(sin(t * 70)) if t > 3.6 else 0), y + 1, rows, BUGP)
    lens(c, hx, hy, a, see=see, b=b)
def s2_back(c, t, p, b):
    if .6 < t < .9 or 5.4 < t < 5.6: s2_lens(c, t, b)
def s2_front(c, t, p, b):
    u = frac(t, 3.74, 4.3)
    if u >= 1:                                              # the hat has caught the bug
        x = 216 + tr(t, S2['esc']); run = t > 4.95; jig = rd(sin(t * 75)) if 4.55 < t < 4.85 else 0; hop = abs(sin(t * 32)) * 3 if run else 2 * (4.6 < t < 4.9)
        if hop: [c.r(x - 11 + 7 * k + rd(sin(t * 60 + k * 2) * 2), GY - 4, 2, 4, BUGP['G']) for k in range(4)]
        sq = tr(t, [(4.3, .7), (4.42, 1.12), (4.55, 1)]); c.spr(x + jig, GY - hop, FEDORA, FEDP, ay=12, sy=sq, rot=-.12 * run)
        if run: dust(c, x - 34, GY, ((t - 4.95) * 3.2) % 1, 12, 4)
    elif t > 1.75: bug(c, tr(t, S2['bug']), GY, t, 1 if t < 2.6 and not 2.05 < t < 2.15 else 0, True)
    if t < 3.74: worn(c, b, FEDORA, FEDP, dy=rd(tr(t, S2['hat'])), lag=(tr(t, SC['sleuth']['tracks']['lean']) - tr(t - .1, SC['sleuth']['tracks']['lean'])) * .8)
    if .9 <= t <= 5.4: s2_lens(c, t, b)
    if .9 <= t <= 5.4: side_arm(c, b, 1)
    if t >= 3.74 and u < 1:
        x0, y0 = 140 + 14, 163; x = x0 + (216 - x0) * u; y = y0 + (GY - y0) * u - 4 * 78 * u * (1 - u) * (1 - .2 * u); c.spr(x, y - 12 * (1 - abs(2 * u - 1)), FEDORA, FEDP, ay=12 - 6 * sin(pi * u), rot=-tau * EASE['io'](u))
    k = tr(t, [(3.7, 0), (3.8, 1.2, 'out'), (3.9, 1), (4.35, 1), (4.42, 0, 'in')]); bang(c, b.cx, b.top - 6, k)
scene('sleuth', 'Сыщик', 'нашёл жука, но потерял шляпу', 6.6, dict(
    sq=[(.42, 1), (.47, .8, 'out'), (.6, 1.06), (.75, 1), (.9, 1), (2.45, 1), (2.9, .9), (3.6, .9), (3.7, .78, 'out'), (3.78, 1.2, 'out'), (3.98, 1.05), (4.05, .76, 'out'), (4.25, 1.05), (4.4, 1), (5.9, 1), (6.0, 1.05), (6.2, 1)],
    x=[(2.45, 0), (3.0, 20, 'lin'), (3.72, 20), (4.0, -4, 'out'), (5.7, -4), (6.1, 0)],
    lean=[(.55, 0), (.75, -.07), (1.0, .06, 'back'), (1.2, 0), (1.35, -.06), (1.7, -.06), (1.85, .05), (2.45, .06), (2.95, .2), (3.62, .22), (3.78, -.2, 'out'), (4.1, -.06, 'back'), (4.9, 0), (5.1, .1, 'back'), (5.7, .13), (6.1, 0, 'back')],
    hry=[(.6, -.55), (.75, -.85), (1.0, .1, 'back'), (1.2, -1.15), (2.45, -1.15), (2.85, -.6), (3.68, -.6), (3.8, .7, 'out'), (4.1, -.3), (4.4, -.55), (5.35, -.55), (5.6, -.85), (5.85, -.55)],
    hrx=[(.6, .62), (1.0, 1), (1.2, .8), (2.45, .8), (2.8, 1.1), (3.7, 1.1), (4.2, .8), (5.6, .62)],
    rw=[(.55, 1), (.72, .3), (.8, .3), (.95, 1, 'back'), (5.35, 1), (5.58, .3), (5.7, .3), (5.88, 1, 'back')],
    hly=[(2.45, -.55), (2.8, -.3), (3.68, -.35), (3.78, .75, 'out'), (4.05, .2), (4.3, -.55, 'back')],
    lookx=[(.6, 0), (.7, .7), (1.0, .7), (1.2, 0), (1.35, -1, 'out'), (1.75, -1), (1.85, .9, 'out'), (2.45, .9), (3.7, 1), (3.95, 1), (5.9, 1.1), (6.1, 0)],
    looky=[(.05, 0), (.15, .9), (.38, .9), (.45, 0), (1.85, 0), (2.2, -.7), (3.7, -1), (3.8, .9), (4.05, .9), (4.3, -1, 'in'), (5.7, -.8), (6.0, 0)],
    open=[(3.68, 1), (3.76, 1.35), (4.8, 1.3), (5.0, 1)],
    eye=[(0, 'dot'), (.42, 'squeeze'), (.54, 'dot')]),
    blinks=(1.62, 1.8, 5.75, 6.15, 6.32), pose=s2_pose, back=s2_back, front=s2_front)

# ================================================================ 7 barbell
IRON, IRONL, IROND, STEEL, STEELD = 0x4E5B70, 0x74849C, 0x364152, 0xA9B4C4, 0x7C889B
def plate(c, x, y, h, w=8, col=IRON): c.r(x - w / 2, y - h / 2, w, h, col); c.r(x - w / 2, y - h / 2, w, 4, IRONL); c.r(x + w / 2 - 2, y - h / 2 + 4, 2, h - 4, IROND)
def barbell(c, x, y, tilt=0., sag=0., plates=True, half=68):
    """Seen from the front. tilt: px right end up; sag > 0: ends hang (carried), < 0: centre pulled up while the ends stay."""
    f = lambda i: rd(-tilt * i / half + sag * (i / half) ** 2)
    for i in range(-half, half, 2): c.r(x + i, y + f(i) - 2, 2, 4, STEEL if abs(i) < 40 else STEELD); c.r(x + i, y + f(i) + 1, 2, 1, STEELD)
    if plates:
        for sg in (-1, 1): plate(c, x + sg * 46, y + f(sg * 46), 36); plate(c, x + sg * 55, y + f(sg * 55), 28)
def wheel(c, x, y, r, a):                        # a plate from its flat side, rolling
    c.disc(x, y, r, IRON); c.disc(x, y, r - 4, IRONL); c.disc(x, y, r - 6, IRON); c.disc(x, y, 3, STEEL)
    for k in range(3): c.r(x + (r - 7) * cos(a + k * tau / 3) - 2, y + (r - 7) * sin(a + k * tau / 3) - 2, 4, 4, IRONL)
S7Y = [(.12, -40), (.42, 198, 'in'), (.5, 190, 'out'), (.58, 198, 'in'), (3.94, 198), (4.14, 189, 'out'), (4.5, 190), (4.68, 194), (4.86, 141, 'back'), (5.0, 144), (5.86, 147), (6.02, 198, 'in')]
def s7_strain(t): return tr(t, [(1.5, 0), (1.75, 1), (2.3, 1), (2.36, 0)]) + tr(t, [(4.9, 0), (5.1, .6), (5.8, 1), (5.88, 0)])
def s7_pose(t, p):
    s = s7_strain(t); p['x'] += s * 1.2 * sin(t * 70); p['lift'] = 9 * bump(t, .43, .62) + 12 * bump(t, 6.03, 6.3)
    if p['lift'] > 2: p['tuck'] = .5
    grip = tr(t, [(1.2, 0), (1.4, 1), (2.3, 1), (2.36, 0), (3.72, 0), (3.88, 1), (5.88, 1), (5.92, 0)])       # hands pinned to the bar
    if grip > 0:
        b = geom(p); y = tr(t, S7Y) - 2 * s * (t < 3)
        for k, sg in (('hly', -1), ('hry', 1)):
            want = p[k] + (b.arm[sg][2] + 5 - y) / 15; p[k] += (want - p[k]) * grip
def s7_front(c, t, p, b):
    s = s7_strain(t)
    if .12 < t < 6.02:
        up = tr(t, [(4.6, 0), (4.86, 1)]); wob = up * tr(t, [(4.9, 0), (5.2, 1.5), (5.8, 4)]) * sin(t * 17)
        barbell(c, CX + (0 if t < 3.9 else tr(t, [(3.9, 0), (6, 0)])), tr(t, S7Y), tilt=wob + 5 * bump(t, .43, .58), sag=(-3 * s if t < 3 else tr(t, [(3.94, -4), (4.14, 7, 'out'), (4.3, 0, 'back'), (4.7, -3), (4.88, 9, 'out'), (5.1, 3, 'back'), (5.86, 4)])))
        for sg in (-1, 1):
            if t > 1.3 and not 2.36 < t < 3.8: side_arm(c, b, sg)
    if t >= 6.02:                                  # plates come off, turn flat side on and roll away
        u = t - 6.02; y = 198 + 14 * frac(t, 6.1, 6.3) - 26 * bump(t, 6.02, 6.3) - 7 * bump(t, 6.3, 6.44)
        for sg in (-1, 1):
            for r, x0, v, d in ((18, 46, 150, .16), (14, 57, 215, .06)):
                q = max(0, u - d); x = CX + sg * (x0 + 6 * u + v * q * min(1, .5 + q)); 
                if u < d + .04: plate(c, x, GY - r - 10 * bump(t, 6.02, 6.02 + d + .1), 2 * r)
                else: wheel(c, x, GY - r, r, sg * (x - CX) / r)
        if u < .42: barbell(c, CX, y, tilt=6 * sin(u * 16) * (1 - u / .42), plates=False, half=42)
        else:                                      # one hand flips the bare bar over the shoulder
            v = frac(t, 6.72, 7.05); hx, hy = b.hr
            if t < 6.72: k = tr(t, [(6.44, 0), (6.6, 1)]); barbell(c, CX + 8 * k, 212 + (hy - 212) * tr(t, [(6.5, 0), (6.7, 1)]), plates=False, half=42)
            elif v < 1: a = -v * 9; x, y = hx - 8 - 60 * v, hy - 190 * v; c.line(x - 42 * cos(a), y - 42 * sin(a), x + 42 * cos(a), y + 42 * sin(a), STEEL)
            if t < 6.72: side_arm(c, b, 1)
    for t0, w in ((.42, 40), (.58, 24), (6.02, 56), (6.3, 30)): dust(c, CX, GY, (t - t0) / .4, w, 8)
    for t0, sg in ((1.85, 1), (2.1, -1), (2.55, 1), (5.2, -1), (5.45, 1), (5.65, -1)):   # sweat
        u = (t - t0) / .4
        if 0 < u < 1: x = b.cx + sg * (30 + 16 * u); y = b.top + 6 - 22 * u * (1 - u) * 2 + 26 * u * u; c.r(x, y, 4, 4, 0x6DB9E4); c.r(x + (0 if sg > 0 else 2), y - 2, 2, 2, 0x6DB9E4)
    for sg in (-1, 1): 
        if 2.6 < t < 3.3: u = ((t - 2.6) / .35) % 1; puff(c, b.cx + sg * (40 + 8 * u), b.top + 24, u, 6, 3, 3)
scene('barbell', 'Штанга', 'не идёт... а потом идёт', 7.6, dict(
    sq=[(.42, 1), (.48, 1.08), (.64, .84), (.8, 1.03), (.95, 1), (1.2, 1), (1.42, .8), (1.5, .78), (1.75, 1.0), (2.3, 1.04), (2.4, .7, 'out'), (2.6, .9), (2.7, 1.0), (2.8, .88), (2.97, .99), (3.1, .89), (3.3, .98), (3.55, 1.16), (3.7, 1.12), (3.88, .72), (3.96, .7), (4.14, 1.08, 'out'), (4.35, .92, 'back'), (4.5, .94), (4.7, .74), (4.86, 1.14, 'out'), (5.05, 1, 'back'), (5.86, .93), (6.02, 1.08), (6.3, 1.05), (6.36, .82, 'out'), (6.5, .92), (6.68, .98), (6.76, 1.1, 'out'), (6.95, 1)],
    lean=[(.9, 0), (1.0, -.06), (1.15, .06), (1.3, 0), (1.55, 0), (1.75, .05), (2.0, -.06), (2.3, .06), (2.4, 0), (4.9, 0), (5.15, .05), (5.4, -.06), (5.65, .07), (5.86, -.04), (6.0, 0), (6.4, 0), (6.6, .1), (6.8, -.1, 'back'), (7.05, 0)],
    spread=[(1.2, 0), (1.4, 5), (2.3, 6), (2.6, 3), (3.4, 3), (3.88, 6), (4.6, 5), (4.86, 9), (6.0, 9), (6.3, 4), (6.9, 0)],
    f0=[(3.3, 0), (3.4, 8), (3.46, 0, 'in')], f1=[(3.3, 0), (3.4, 8), (3.46, 0, 'in')], f2=[(3.5, 0), (3.6, 8), (3.66, 0, 'in')], f3=[(3.5, 0), (3.6, 8), (3.66, 0, 'in')],
    hly=[(.42, -.55), (.5, .5, 'out'), (.7, -.55), (3.35, -.55), (3.55, -.2), (3.72, -.7), (5.9, 1.2), (6.1, .6), (6.35, -.8), (6.6, -.55)],
    hry=[(.42, -.55), (.5, .5, 'out'), (.7, -.55), (3.35, -.55), (3.55, -.2), (3.72, -.7), (5.9, 1.2), (6.1, .6), (6.35, -.8), (6.5, -1.7), (6.6, -1.7), (6.72, .9, 'out'), (6.95, .5), (7.15, -.55, 'back')],
    lookx=[(.85, 0), (.92, -1), (1.05, -1), (1.13, 1), (1.27, 1), (1.35, 0), (6.35, 0), (6.4, -1), (6.5, -1), (6.56, 1), (7.0, 1), (7.15, 0)],
    looky=[(.02, 0), (.1, 1), (.3, 1), (.44, -.5, 'in'), (1.2, -.5), (1.4, -1), (2.35, -.6), (2.65, 0), (3.3, 0), (3.88, -.6), (4.14, 0), (4.7, 0), (4.9, .9), (5.3, .3), (5.9, .3), (6.05, -.8), (6.5, -.8), (6.7, 1), (7.0, 1), (7.15, 0)],
    open=[(.1, 1), (.2, 1.3), (.4, 1.3), (.5, 1), (2.45, .5), (3.1, .55), (3.3, 1), (6.05, 1.3), (6.4, 1.3), (6.5, 1)],
    eye=[(0, 'dot'), (.42, 'squeeze'), (.6, 'dot'), (1.72, 'squeeze'), (2.42, 'dot'), (3.4, 'angry'), (4.0, 'squeeze'), (4.2, 'angry'), (4.74, 'squeeze'), (4.95, 'angry'), (5.3, ('squeeze', 'angry')), (5.55, 'squeeze'), (6.05, 'dot'), (6.98, 'happy'), (7.28, 'dot')],
    br=[(1.3, 1), (1.5, 0), (2.3, 0), (2.6, 1), (3.7, 0), (6.4, 0), (7.0, 1)]),
    blinks=(.8, 2.75, 3.05), pose=s7_pose, front=s7_front)

# ================================================================ 6 angry laptop
CASE, CASEL, CASED, OK_, ERR = 0x8390A6, 0xB3BECE, 0x5D6A80, 0x4DB56A, 0xE5405E
CROSS = ["XX..XX", ".XXXX.", "..XX..", ".XXXX.", "XX..XX"]; TICK = ["......XX", ".....XX.", "XX..XX..", ".XXXX...", "..XX...."]; PROMPT = ["XX....", ".XX...", "..XX..", ".XX...", "XX.XXX"]
S6 = dict(out=[(.36, 0), (.62, 1, 'out'), (6.78, 1), (6.94, 0, 'in')], down=[(.62, 0), (.8, 1, 'in'), (6.56, 1), (6.76, 0)], lid=[(.88, 0), (1.12, 1, 'back'), (6.36, 1), (6.5, 0, 'in')], phase=[(1.3, 0), (2.0, 4, 'lin'), (2.5, 10, 'lin'), (3.02, 19, 'lin')])
def s6_pose(t, p):
    if 1.3 < t < 3.04:                                             # hands hammer in turn, always harder
        f = tr(t, S6['phase']) * pi; amp = .55 + .75 * frac(t, 1.6, 2.9); p['hly'] += amp * abs(sin(f / 2)) ** 1.5; p['hry'] += amp * abs(cos(f / 2)) ** 1.5; p['sq'] += .025 * amp * sin(f); p['lean'] += .03 * amp * sin(f / 2)
    if 3.42 < t < 3.72: p['x'] += 1.5 * sin(t * 80)
    p['lift'] = 7 * bump(t, 5.72, 5.9) + 7 * bump(t, 5.92, 6.1)
    p['f0'] = 5 * abs(sin((t - 4.25) * 13)) * (4.25 < t < 4.98)     # impatient foot
def s6_mood(t): return 'off' if t < 1.08 or t > 6.4 else 'work' if t < 3.04 else 'err' if t < 5.0 else 'dead' if t < 5.2 else 'ok'
def laptop(c, x, y, lid, mood, t):
    """Seen from behind: the lid's back carries the state lamp. (x, y) = middle of the bottom edge."""
    h = rd(12 * lid) * 2; x, y = rd(x), rd(y); c.r(x - 34, y - 6, 68, 4, CASEL); c.r(x - 32, y - 2, 64, 2, CASED)
    if h <= 4: c.r(x - 30, y - 10, 60, 4, CASE); c.r(x - 30, y - 10, 60, 2, CASEL); return
    c.r(x - 30, y - 6 - h, 60, h, CASE); c.r(x - 30, y - 6 - h, 60, 2, CASEL); c.r(x + 28, y - 4 - h, 2, h - 2, CASED); c.r(x - 30, y - 8, 60, 2, CASED)
    if h < 20: return
    q = y - 6 - h / 2; bg, rows = dict(off=(CASED, None), dead=(CASED, None), work=(0x2C3A52, PROMPT), err=(ERR, CROSS), ok=(OK_, TICK))[mood]
    if mood == 'err' and t < 4.2 and int((t - 3.04) * 9) % 2: bg = 0xA82742
    c.r(x - 12, q - 8, 24, 16, bg)
    if rows and not (mood == 'work' and t < 1.2): c.spr(x, q, rows, dict(X=0xFFFFFF if mood != 'work' else 0x8FE3A5))
def s6_place(t, b):
    o, d = tr(t, S6['out']), tr(t, S6['down']); hx, hy = b.hr
    x, y = CX + 6 + (hx + 22 - CX - 6) * o, 196 + (hy + 3 - 196) * o                       # out from behind the back, held by the hinge side
    x += (CX - x) * d; y += (GY - y) * d
    return x, y - 5 * bump(t, 3.04, 3.2) - 13 * bump(t, 3.8, 4.0) - 5 * bump(t, 4.0, 4.1) - 4 * bump(t, 5.2, 5.34)
def s6_draw(c, t, b): laptop(c, *s6_place(t, b), tr(t, S6['lid']), s6_mood(t), t)
def s6_back(c, t, p, b):
    if .36 < t < .52 or 6.86 < t < 6.94: s6_draw(c, t, b)
KEYS = [(2.3, -1, .5), (2.52, 1, .7), (2.68, -1, .8), (2.8, 1, .5), (2.9, -1, 1.), (2.98, 1, .9), (3.82, 1, 1.2), (3.82, -1, 1.1), (3.84, 1, .4), (3.84, -1, .5)]
def s6_front(c, t, p, b):
    if .52 <= t <= 6.86: s6_draw(c, t, b)
    if .4 < t < .8: side_arm(c, b, 1)
    if t > 6.55: side_arm(c, b, 1)
    if 5.95 < t < 6.5: front_arm(c, b, 1)
    x, y = s6_place(t, b)
    for i, (t0, sg, v) in enumerate(KEYS):
        u = (t - t0) / .75
        if 0 < u < 1: c.r(x + sg * (10 + 62 * v * u), y - 40 - 150 * v * u * (1 - u) * (1.2) + 45 * u * u, 6, 6, (CASEL, 0xE9EDF3, CASE)[i % 3]); c.r(x + sg * (10 + 62 * v * u), y - 36 - 150 * v * u * (1 - u) * 1.2 + 45 * u * u, 6, 2, CASED)
    bang(c, b.cx, b.top - 5, tr(t, [(3.04, 0), (3.12, 1.3, 'out'), (3.2, 1), (3.4, 1), (3.44, 0)]), ERR)
    for t0, sg in ((3.45, -1), (3.5, 1), (3.62, -1), (3.66, 1), (4.36, -1), (4.4, 1)): puff(c, b.cx + sg * (22 + 34 * frac(t, t0, t0 + .5)), b.top - 2 - 8 * frac(t, t0, t0 + .5), (t - t0) / .5, 9, 4, 8, seed=t0)
    if 5.2 < t < 5.6:                                                 # the lamp says "ding"
        u = (t - 5.2) / .4
        for k in range(5): a = pi * (k + .5) / 5; r = 22 + 16 * EASE['out'](u); c.r(CX + r * 1.5 * cos(a) - 2, y - 26 - r * sin(a) - 2, 4 if u < .6 else 2, 4 if u < .6 else 2, OK_)
    for k in range(3): 
        u = (t - 6.02 - k * .13) / .5
        if 0 < u < 1: c.spr(CX - 16 + 16 * k + 4 * sin(u * 6 + k), y - 48 - 26 * u, [".X.X.", "XXXXX", ".XXX.", "..X.."], dict(X=0xE5405E))
scene('laptop', 'Злой ноутбук', 'обиделся — и заработало', 7.4, dict(
    sq=[(.2, 1), (.34, .92), (.55, 1.05), (.8, .9), (.95, 1), (1.3, 1), (3.0, .95), (3.06, 1.14, 'out'), (3.3, 1.1), (3.42, .95), (3.66, 1.16), (3.74, 1.18), (3.82, .72, 'in'), (3.98, .84), (4.2, 1), (4.33, 1.07), (4.42, .93, 'out'), (4.6, .97), (5.2, .97), (5.3, 1.04), (5.6, .97), (5.72, 1.1), (5.9, .97), (6.1, .97), (6.3, 1), (6.9, 1), (7.0, .95), (7.15, 1)],
    x=[(4.0, 0), (4.24, -24, 'out'), (5.42, -24), (5.66, 0, 'out')],
    lean=[(.2, 0), (.34, -.08), (.6, .1), (.85, .02), (1.1, 0), (3.03, .02), (3.1, -.1, 'out'), (3.4, -.08), (3.74, -.05), (3.84, .05), (4.0, 0), (4.24, -.16, 'back'), (5.0, -.13), (5.3, -.13), (5.44, -.02), (5.6, .08, 'back'), (5.75, 0), (6.1, .05), (6.4, .05), (6.45, .05), (6.58, .12), (6.76, .08), (6.92, -.06), (7.1, 0)],
    hly=[(.6, -.55), (1.1, -.6), (1.3, -.95), (3.02, -.95), (3.1, .8, 'out'), (3.38, .6), (3.45, -.4), (3.72, 1.1, 'out'), (3.82, -.8, 'in'), (4.0, -.6), (4.24, -.8), (5.25, -.8), (5.7, .9, 'back'), (6.1, .5), (6.3, -.55)],
    hry=[(.2, -.55), (.34, -.9), (.56, -.5, 'back'), (.78, -1.6), (.95, -.9), (1.3, -.95), (3.02, -.95), (3.1, .8, 'out'), (3.38, .6), (3.45, -.4), (3.72, 1.1, 'out'), (3.82, -.8, 'in'), (4.0, -.6), (4.24, -.8), (5.25, -.8), (5.7, .9, 'back'), (5.94, .9), (6.06, -.5), (6.12, -.1), (6.2, -.5), (6.28, -.1), (6.38, -.5, 'in'), (6.48, -1.5, 'in'), (6.58, -1.7), (6.76, -.5, 'out'), (6.92, -.8), (7.15, -.55)],
    lin=[(1.1, 0), (1.3, 8), (3.02, 8), (3.1, 0), (3.72, 0), (3.8, 18), (3.98, 14), (4.1, 0)],
    rin=[(1.1, 0), (1.3, 8), (3.02, 8), (3.1, 0), (3.72, 0), (3.8, 18), (3.98, 14), (4.1, 0), (5.95, 0), (6.06, 18), (6.42, 18), (6.52, 0)],
    rw=[(.2, 1), (.36, .3), (.54, 1.2, 'back'), (.8, 1), (6.5, 1), (6.6, 1.2), (6.76, 1.2), (6.94, .3), (7.02, .3), (7.2, 1)],
    lookx=[(.12, 0), (.22, .8), (.6, .8), (.8, 0), (3.95, 0), (4.1, -1.2), (4.62, -1.2), (4.72, .6), (4.86, .6), (4.94, -1.2), (5.22, -1.2), (5.3, 1.2, 'out'), (5.6, .6), (5.72, 0), (6.5, 0), (6.6, .8), (6.95, .8), (7.1, 0)],
    looky=[(.6, 0), (.8, -.7), (1.1, -.3), (3.02, -.2), (3.08, .6), (3.35, .6), (3.45, .2), (4.0, .2), (4.2, .3), (5.2, .3), (5.3, -.5), (5.7, -.3), (6.0, 0), (6.1, -.5), (6.5, -.6), (6.7, 0)],
    open=[(3.02, 1), (3.08, 1.35, 'out'), (3.4, 1.35), (3.46, 1), (5.24, 1), (5.3, 1.35), (5.68, 1.35), (5.75, 1)],
    openl=[(5.22, 1), (5.23, 0), (5.38, 0), (5.44, 1)],
    eye=[(0, 'dot'), (1.9, 'flat'), (2.35, 'angry'), (3.03, 'dot'), (3.42, 'angry'), (3.8, 'squeeze'), (3.96, 'angry'), (4.2, 'flat'), (5.26, 'dot'), (5.7, 'happy'), (6.45, 'dot')],
    br=[(3.0, 1), (3.04, 0), (3.4, 0), (3.6, 1)]),
    blinks=(.7, 1.22, 1.7, 7.05), pose=s6_pose, back=s6_back, front=s6_front)

# ================================================================ 8 rocket
HULL, HULLL, HULLD, FIN, FIND = 0xB9C5D6, 0xE1E8F0, 0x8594AB, 0xE04B5A, 0xB2324A
ROCK = ["......RR......", ".....RRRR.....", ".....RRRR.....", "....RRRRRD....", "....RRRRRD....", "...LHHHHHHS...", "...LHHHHHHS...", "..LHHHHHHHHS..", "..LHHWWWWHHS..", "..LHWWCCWWHS..", "..LHWCCCCWHS..", "..LHWWCCWWHS..", "..LHHWWWWHHS..", "..LHHHHHHHHS..",
        "..LHHHHHHHHS..", "..LHHHHHHHHS..", "..LHHHHHHHHS..", ".RLHHHHHHHHSD.", "RRLHHHHHHHHSDD", "RRLHHHHHHHHSDD", "RR.LHHHHHHS.DD", "RR..SSSSSS..DD", "R...KKKKKK...D"]
ROCKP = dict(R=FIN, D=FIND, L=HULLL, H=HULL, S=HULLD, W=0x5D6A80, C=0x5CC3D6, K=0x4E5B70)
RX = 210; S8 = dict(rise=[(3.42, 0), (3.7, 3), (4.7, 262, 'in3')])
def flame(c, x, y, h, w, t):
    for col, k in ((0xF0642F, 1.), (0xF9A03A, .72), (0xFFE07A, .42)):
        hh = h * k * (1 + .14 * sin(t * 47 + k * 5)); n = int(hh / 2)
        for j in range(n): q = w * (1 - (j / n) ** 1.6) * (.6 + .4 * k); v = rd(q / 2); c.r(x - 2 * v + rd(sin(j * .9 + t * 38) * j / n * 1.2) * 2, y + 2 * j, 4 * v, 2, col)
def s8_place(t, b):
    hx, hy = b.hr; o = tr(t, [(.34, 0), (.62, 1, 'out')]); d = tr(t, [(.62, 0), (.82, 1, 'in')]); x = CX + 6 + (hx + 6 - CX - 6) * o; y = GY - 14 - 12 * o; x += (RX - x) * d; y += (GY - y) * d
    if t > 3.06: x += rd(sin(t * 95) * (1.6 if t < 3.7 else 1)); y -= tr(t, S8['rise'])
    return x, y
def rocket(c, t, b):
    x, y = s8_place(t, b)
    if y < -70: return
    if t > 3.06: flame(c, x, y - 2, min(tr(t, [(3.06, 0), (3.12, 8), (3.4, 14), (3.8, 54)]), GY + 4 - y), 9 if t < 3.6 else 11, t)
    c.spr(x, y, ROCK, ROCKP, ay=23, sy=tr(t, [(.8, 1), (.84, .9), (.95, 1)]) if t < .95 else 1)
    lit = sum(t > k for k in (1.3, 1.75, 2.2))                         # three count-down lamps climb the hull
    for k in range(3): c.r(x - 4, y - 14 - 6 * k + 2, 8, 4, HULLD if k >= lit else (0x54C06C if lit == 3 else 0xF6B23C))
def s8_pose(t, p):
    walk(p); p['gait'] = tr(t, [(1.32, 0), (1.4, 1), (1.95, 1), (2.05, 0), (5.95, 0), (6.05, 1), (6.55, 1), (6.68, 0)])
    if 3.08 < t < 4.1: p['x'] += 1.2 * sin(t * 90) * tr(t, [(3.08, .6), (3.4, 1), (4.1, 0)])
def s8_back(c, t, p, b):
    if .34 < t < .5: rocket(c, t, b)
def s8_front(c, t, p, b):
    if .5 <= t < 4.85: rocket(c, t, b)
    if .4 < t < .84: side_arm(c, b, 1)
    for k in range(18):                                               # exhaust hits the floor and rolls both ways
        t0 = 3.1 + k * .055; u = (t - t0) / (.75 + .25 * hsh(k)); sg = 1 if k % 3 == 0 else -1; d = (50 if sg > 0 else 165) * EASE['out'](clamp(u)) * (.45 + .55 * hsh(k, 5))
        if 0 < u < 1: r = 15 * min(1, u * 4 + .25) * (1 - EASE['in3'](u)) * (.6 + .5 * hsh(k, 2)); c.disc(RX + sg * d, GY - 6 - 16 * u * hsh(k, 3) - r * .4, r, SMOKE[k % 3])
    for k in range(9):                                                # streaks of the gust
        u = (t - 3.32 - k * .085) / .3; y = 152 + 58 * hsh(k, 9)
        if 0 < u < 1: c.r(190 - 190 * u, y, 14 + 14 * sin(pi * u), 2, SMOKE[k % 2])
    for t0 in (1.3, 1.75, 2.2):
        u = (t - t0) / .22
        if 0 < u < 1: [c.r(RX + sg * (18 + 8 * u), 178 + 8 * j, 6, 2, 0xF6B23C if t0 < 2.2 else 0x54C06C) for sg in (-1, 1) for j in (-1, 0, 1)]
    u = (t - 5.0) / .6
    if 0 < u < 1: star(c, RX, 20, 3 if .2 < u < .55 else 2 if .1 < u < .8 else 1, 0xF2BC4B)
scene('rocket', 'Ракета', 'три лампочки — и держись', 7.2, dict(
    sq=[(.2, 1), (.34, .9), (.55, 1.05), (.8, .95), (1.0, 1), (1.3, 1), (1.35, 1.06), (1.45, 1), (1.95, 1), (2.15, .8, 'out'), (2.22, .74), (2.35, .8), (2.75, .8), (2.92, .92), (3.05, .92), (3.1, .7, 'out'), (3.4, .72), (4.1, .78), (4.35, 1.1, 'back'), (4.6, 1.06), (5.6, 1.04), (5.9, 1)],
    x=[(1.32, 0), (2.05, -34, 'lin'), (3.34, -34), (3.75, -52, 'out'), (4.2, -52), (6.0, -52), (6.66, 0, 'lin')],
    lean=[(.2, 0), (.34, -.08), (.6, .14), (.82, .1), (1.0, 0), (1.32, 0), (1.45, -.14), (1.95, -.12), (2.12, .04), (2.75, 0), (2.92, .1), (3.06, .1), (3.12, -.04), (3.32, -.04), (3.5, -.36, 'out'), (4.0, -.3), (4.25, .08, 'back'), (4.6, -.1), (5.4, -.13), (5.9, 0), (6.05, .1), (6.55, .1), (6.75, -.04), (6.95, 0)],
    spread=[(2.0, 0), (2.2, 3), (3.3, 4), (3.5, 8), (4.0, 8), (4.3, 0)],
    lin=[(2.0, 0), (2.2, 20, 'out'), (2.76, 20), (4.05, 20), (4.25, 0)],
    rin=[(2.0, 0), (2.2, 20, 'out'), (2.76, 20), (2.88, 6), (3.06, 6), (3.12, 20, 'out'), (4.05, 20), (4.25, 0)],
    hly=[(1.0, -.55), (1.3, .1), (1.9, .1), (2.2, -.2), (2.35, -.15), (4.05, -.15), (4.3, -.4), (4.8, -.55)],
    hry=[(.2, -.55), (.34, -.9), (.56, -.3, 'back'), (.8, -.9), (.95, -.55), (1.3, .1), (1.9, .1), (2.2, -.2), (2.35, -.15), (2.76, -.15), (2.88, -.8), (3.06, -.8), (3.12, -.15, 'out'), (4.05, -.15), (4.3, -.4), (4.85, -.4), (5.0, 1.0, 'back'), (5.12, .6), (5.24, 1.05), (5.36, .6), (5.48, 1.05), (5.6, .7), (5.85, -.55)],
    hrx=[(4.85, .62), (5.0, .8), (5.12, 1.05), (5.24, .7), (5.36, 1.05), (5.48, .7), (5.7, .62)],
    rw=[(.2, 1), (.36, .3), (.54, 1.2, 'back'), (.85, 1.2), (1.0, 1)],
    lookx=[(.12, 0), (.22, .8), (1.32, 1), (1.42, -1), (1.9, -1), (2.02, .8), (4.1, 1), (6.0, .9), (6.1, .6), (6.7, 0)],
    looky=[(.6, 0), (.8, -.5), (1.1, .2), (2.2, 0), (4.15, 0), (4.35, .4), (4.72, 1.5, 'in'), (5.6, 1.5), (5.95, 0)],
    open=[(1.29, 1), (1.33, 1.3), (1.5, 1), (2.7, 1), (4.2, 1), (4.3, 1.35), (4.95, 1.35), (5.1, 1.1), (5.6, 1)],
    eye=[(0, 'dot'), (2.14, 'squeeze'), (2.84, ('squeeze', 'dot')), (3.1, 'squeeze'), (4.12, 'dot'), (5.0, 'happy'), (5.66, 'dot')],
    br=[(2.2, 1), (2.3, 0), (4.2, 0), (4.6, 1)]),
    blinks=(1.02, 2.97, 5.9, 6.85), pose=s8_pose, back=s8_back, front=s8_front)

# ================================================================ 10 ninja
NAVY, NAVYL, SASH, SASHD = 0x3F4A7C, 0x5A68A6, 0xE04B5A, 0xB2324A
def hood(c, b, t, lag):
    for i in range(b.bw):                                            # cloth above and below a slit for the eyes
        x = b.bx + i; y = b.top + b.off(x); c.r(x, y - 2, 1, 8, NAVY if i > 14 or i < 4 else NAVYL); c.r(x, y + 6, 1, 3, SASH); n = rd(23 * b.s); c.r(x, y + n, 1, b.bh - n, NAVY); c.r(x, y + b.bh - 4, 1, 4, 0x333C66)
    for k in range(2):                                               # sash tails trail behind the motion
        for j in range(9): f = j / 9; c.r(b.bx - 2 - 2 * j * (1 - .25 * k) - lag * j * .6, b.top + 5 + b.off(b.bx) + (4 + 9 * k) * f + 2.2 * sin(t * 7 - j * .8 + k) * f - abs(lag) * j * .5, 3, 4, SASH if not k else SASHD)
CAMX = 203
S10 = dict(drop=[(.95, -230), (1.2, 0, 'in')], face=[(1.3, 1), (1.62, .5), (1.75, 1), (1.98, 1), (2.06, -1, 'out'), (2.75, -1), (2.95, 1), (3.42, 1), (3.48, -1, 'out'), (4.05, -1), (4.2, .8, 'back'), (4.4, .8), (4.5, -1, 'back'), (5.02, -1), (5.35, 1)],
           bend=[(1.2, 0), (1.26, 9, 'out'), (1.7, 0, 'el'), (4.82, 0), (4.88, -5, 'out'), (4.98, 0), (5.04, -5, 'out'), (5.2, 0), (5.42, 0), (5.52, 14, 'out'), (5.58, 0)], up=[(5.55, 0), (5.85, 260, 'in')])
def camera(c, t):
    y = GY + tr(t, S10['drop']) - tr(t, S10['up']); f = tr(t, S10['face']); bd = tr(t, S10['bend']); h = 66 - abs(bd) * .7
    if t < .95 or y < -10: return
    red = 3.5 < t < 4.1 or t > 5.42; c.r(CAMX - 10, y - 4, 20, 4, CASED)
    for j in range(int((h - 18) / 2)): v = j / ((h - 18) / 2); c.r(CAMX - 2 + bd * v * v, y - 6 - 2 * j, 4, 2, CASE if j % 4 else CASED)     # springy post
    x = CAMX + rd(bd); q = rd(y - h); c.r(x - 14, q, 28, 18, CASE); c.r(x - 14, q, 28, 4, CASEL); c.r(x - 14, q + 16, 28, 2, CASED)
    ex = x + rd(f * 9); c.disc(ex, q + 10, 7, 0x2C3A52); c.disc(ex + rd(f), q + 10, 4, SASH if red else 0xF6C24A); c.r(x - 2, q - 4, 4, 4, SASH if red and int(t * 12) % 2 else CASED)
def s10_beam(c, t):
    f = tr(t, S10['face'])
    if f < -.6 and (2.0 < t < 2.9 or 3.44 < t < 4.1):                # what it can see: a dotted cone, never a blend
        for i in range(0, 84):
            w = 5 + i * .62; x = CAMX - 26 - 2 * i
            for j in range(-int(w / 2), int(w / 2) + 1):
                y = 160 + i * .42 + 2 * j
                if (i + 2 * j) % 4 == 0 and y < GY - 1: c.cell(x, rd(y / 2) * 2, 0xF6C24A if t < 3.4 else 0xE98A8F)
def s10_pose(t, p):
    walk(p); p['step'] = 9; sneak = tr(t, [(1.35, 0), (1.45, 1), (3.7, 1), (3.8, 0)]); p['gait'] = sneak
    if 1.98 < t < 2.75 or 3.46 < t < 3.72: p['br'] = 0; p['x'] += .8 * sin(t * 60) * (2.3 < t < 2.7)      # wobbles on two feet, does not breathe
    p['lift'] = 6 * bump(t, .36, .5) + 5 * bump(t, 6.3, 6.45); p['hide'] = .57 < t < .66 or 3.92 < t < 4.3 or 5.98 < t < 6.12
def s10_back(c, t, p, b):
    s10_beam(c, t)
def s10_mid(c, t, p, b):
    if .6 < t < 6.05 and not p['hide']:
        xs = SC['ninja']['tracks']['x']; hood(c, b, t, clamp((tr(t, xs) - tr(t - .1, xs)) * .5, -2, 3) if not 3.8 < t < 4.5 and t < 5.9 else 0)
def s10_front(c, t, p, b):
    camera(c, t)
    if t > 4.6 and t < 5.6: side_arm(c, b, -1)
    if .2 < t < .5:                                                   # smoke pellet, thrown at the feet
        hx, hy = b.hr; u = frac(t, .4, .5); c.disc(hx + 6 + (150 - hx) * u, hy - 5 + (GY - 4 - hy) * u * u, 5, NAVY); c.r(hx + 4 + (150 - hx) * u, hy - 8 + (GY - 4 - hy) * u * u, 2, 2, NAVYL)
    for t0, x, d in ((.5, CX, .75), (3.82, CX + 16, .8), (4.2, 238, .6), (5.9, 238, .6), (5.96, CX, .8)): 
        puff(c, x, 186, (t - t0) / d, 27, 10, 20, seed=x); puff(c, x, 200, (t - t0) / d, 20, 6, 8, seed=x + 3)
    if 4.24 < t < 4.8: c.spr(CAMX - 4, 132 - 4 * EASE['back'](frac(t, 4.24, 4.4)), QM, dict(X=0xF2A93B))
    bang(c, CAMX, 142, tr(t, [(3.5, 0), (3.58, 1.2, 'out'), (3.66, 1), (4.0, 1), (4.05, 0)]))
    bang(c, CAMX + 6, 138 - tr(t, S10['up']), tr(t, [(5.4, 0), (5.46, 1.3, 'out')]) if t < 5.8 else 0)
scene('ninja', 'Ниндзя', 'замри... и исчезни', 7.0, dict(
    x=[(1.38, 0), (1.55, -8), (1.65, -8), (2.0, 5.5, 'out'), (2.85, 5.5), (3.05, 9), (3.12, 10), (3.42, 15.5), (4.0, 15.5), (4.01, 98), (6.04, 98), (6.05, 0)],
    sq=[(.1, 1), (.3, 1.06), (.5, .84, 'out'), (.7, .9), (1.2, .97), (1.24, 1.03), (1.4, .9), (2.0, .9), (2.06, 1.05, 'out'), (2.7, 1.04), (2.9, .9), (3.42, .9), (3.48, 1.1, 'out'), (3.7, 1.08), (3.8, .8, 'out'), (4.3, .7), (4.6, 1.04, 'back'), (5.55, 1), (5.62, 1.08, 'out'), (5.8, 1), (5.92, .85), (6.05, .85), (6.4, 1.04), (6.6, 1)],
    lean=[(.1, 0), (.3, -.1), (.46, .12, 'in'), (.8, 0), (1.35, 0), (1.5, .14), (1.95, .16), (2.05, .02, 'out'), (2.7, 0), (2.95, .15), (3.42, .16), (3.48, -.05, 'out'), (3.7, -.05), (3.85, .1), (4.0, 0), (4.55, 0), (4.75, -.08), (5.3, -.06), (5.6, .04), (5.9, 0)],
    crouch=[(1.3, 0), (1.5, 4), (1.98, 4), (2.05, 0), (2.7, 0), (2.95, 4), (3.42, 4), (3.48, 0)],
    hlx=[(1.3, -.62), (1.5, -1), (3.5, -1), (4.0, -.62)], hrx=[(1.3, .62), (1.5, 1), (3.5, 1), (4.0, .62)],
    hly=[(1.35, -.55), (1.5, -.1), (1.62, -.4), (1.8, 0), (2.0, .4), (2.7, .4), (2.9, -.1), (3.2, -.4), (3.48, .7, 'out'), (3.72, .7), (3.85, -.7, 'in'), (4.55, -.6), (4.76, 1.5, 'back'), (4.82, 1.8), (4.88, 1.25, 'in'), (4.96, 1.8), (5.04, 1.25, 'in'), (5.25, 1.3), (5.45, -.55), (5.64, .3, 'out'), (5.85, -.55)],
    hry=[(0, -.55), (.1, -.8), (.32, 1.0, 'back'), (.38, 1.0), (.46, -.9, 'in'), (.9, -.55), (1.35, -.55), (1.5, -.4), (1.62, 0), (1.8, -.4), (2.0, .1), (2.7, .1), (2.9, -.4), (3.2, 0), (3.48, .7, 'out'), (3.72, 1.1), (3.82, -.9, 'in'), (4.0, -.55), (5.5, -.55), (5.64, .3, 'out'), (5.85, -.55)],
    rw=[(0, 1), (.12, .4), (.28, 1, 'out')],
    lookx=[(1.0, 0), (1.1, 1), (2.0, 1), (2.05, .3), (2.35, .3), (2.38, .9), (2.6, .9), (3.44, 1), (4.0, 1), (4.01, -1), (4.62, -1), (5.3, -1), (5.85, 0)],
    looky=[(.95, 0), (1.02, 1), (1.18, -.2, 'in'), (1.4, .2), (4.5, .3), (4.75, .8), (5.4, .8), (5.56, 0), (5.7, 1.2), (5.85, 0)],
    open=[(1.98, 1), (2.03, 1.3), (2.65, 1.3), (2.72, 1), (3.46, 1), (3.5, 1.35), (3.72, 1.35), (3.78, 1)],
    eye=[(0, 'dot'), (.6, 'flat'), (2.01, 'dot'), (2.72, 'flat'), (3.47, 'dot'), (3.76, 'squeeze'), (4.2, 'flat'), (5.6, 'happy'), (5.9, 'dot')]),
    blinks=(2.78, 6.25, 6.55), pose=s10_pose, back=s10_back, mid=s10_mid, front=s10_front)

# ================================================================ 3 wizard
WIZP = dict(P=0x6A56C8, Y=0xF6C24A, G=0xF2BC4B, V=0x4F3FA0); WHAT = pad(clawd.WIZ, 38) + ['V' * 38, '..' + 'V' * 34 + '..']
FLOWER = ["..PP.PP..", ".PPPPPPP.", ".PPYYYPP.", "..PYYYP..", ".PPYYYPP.", ".PPPPPPP.", "..PP.PP.."]
def burst(c, x, y, r, k=8, cols=(0xF0642F, 0xF9A03A, 0xFFE07A)):
    q = np.arange(-60, 60) * 2 + 1; yy, xx = np.meshgrid(q, q, indexing='ij'); d = np.hypot(xx, yy); a = np.arctan2(yy, xx); lim = .62 + .38 * np.abs(np.cos(a * k / 2)) ** 3
    for col, m in zip(cols, (1, .7, .4)):
        for j, i in np.argwhere(d < r * m * lim): c.cell(rd(x) + 2 * i - 120, rd(y) + 2 * j - 120, col)
S3 = dict(hat=[(0, -190), (.42, 0, 'in'), (.5, -8, 'out'), (.58, 0, 'in')], tilt=[(4.08, .2), (6.2, .2), (6.3, 0)],
          a=[(.6, 3.4), (.74, 3.2), (.95, .9, 'back'), (1.1, 1.9), (1.3, .7), (1.5, 2.2), (1.62, 2.4), (1.72, .1, 'in'), (1.8, .25, 'back'), (2.2, .1), (2.3, .9), (2.38, -.3), (2.46, .9), (2.54, -.3), (2.62, .9), (2.7, .4), (2.95, 2.55), (3.3, 2.55), (3.42, .9, 'out'), (4.5, .7), (5.0, 1.2, 'back'), (6.1, 1.2), (6.4, 3.3, 'in')])
def s3_tip(t):
    p = pose(SC['wizard'], t); b = geom(p); hx, hy = b.hr; a = tr(t, S3['a']); return hx + 28 * cos(a), hy - 28 * sin(a)
def s3_wand(c, t, b):
    hx, hy = b.hr; a = tr(t, S3['a']); x, y = hx + 26 * cos(a), hy - 26 * sin(a); c.line(hx - 6 * cos(a), hy + 6 * sin(a), x, y, 0x8A5C3C); c.r(rd(x) - 2, rd(y) - 2, 4, 4, 0xF7EBD0)
    if t > 4.72: k = tr(t, [(4.72, 0), (5.1, 1, 'el')]); c.spr(x + 4 * cos(a), y - 6 * sin(a), FLOWER, dict(P=0xEE6C9A, Y=0xF6C24A), sx=k, sy=k); c.r(x - 5, y + 4, 4, 2, 0x4DB56A)
def s3_pose(t, p):
    p['lift'] = 4 * bump(t, .43, .55) + 14 * bump(t, 3.36, 3.62) + 9 * bump(t, 5.55, 5.75) + 9 * bump(t, 5.78, 5.98)
    if 5.12 < t < 5.5: p['x'] += 4 * sin((t - 5.12) * 50)
    if 3.0 < t < 3.34: p['x'] += .8 * sin(t * 70)
def s3_back(c, t, p, b):
    if .62 < t < .8 or 6.28 < t < 6.4: s3_wand(c, t, b)
def s3_front(c, t, p, b):
    dy = 0
    if t < 3.38 or 4.08 <= t < 6.52:                                  # on the head
        tl = tr(t, S3['tilt']) if t > 4 else 0; ln = SC['wizard']['tracks']['lean']; o = b.off; dy = rd(tr(t, S3['hat'])) if t < 1 else rd(tr(t, [(4.08, 9), (4.14, 4, 'out'), (4.2, 7, 'in'), (5.1, 7), (5.3, 0), (6.6, 0)])) if t > 4 else 0
        b2 = Body(); b2.cx, b2.top = b.cx, b.top; b2.off = lambda x: o(x) + rd((x - b.cx) * tl / 2) * 2 // 2
        worn(c, b2, WHAT, WIZP, dy=dy, lag=clamp((tr(t, ln) - tr(t - .1, ln)) * 1.2, -.3, .3))
    elif t < 4.08:                                                    # blown off, comes down again
        u = frac(t, 3.38, 4.08); y = 163 + 0 * u - 4 * 118 * u * (1 - u); c.spr(CX + 10 * sin(pi * u), y, WHAT, WIZP, ay=16 - 6 * sin(pi * u), rot=-tau * EASE['io'](u) + .0)
    elif t < 6.95: u = frac(t, 6.52, 6.85); c.spr(b.cx, 160 - 230 * u, WHAT, WIZP, ay=14, rot=.5 * u)
    if .8 <= t <= 6.28: s3_wand(c, t, b); side_arm(c, b, 1)
    for i in range(22):                                               # sparkle trail left by the flourish
        t0 = .98 + i * .033; u = (t - t0) / .55
        if 0 < u < 1: x, y = s3_tip(t0); star(c, x + 6 * (hsh(i) - .5), y + 14 * u * u, 2 if u < .5 else 1, (0xF2BC4B, 0x5C9CFA, 0xEE6C9A)[i % 3])
    if t < 1.74 and t > .95: x, y = s3_tip(t); star(c, x, y, 3 if t > 1.35 and int(t * 12) % 2 or t > 1.6 else 2, 0xF2BC4B)
    if t > 1.74:
        x, y = s3_tip(1.76); puff(c, x + 6, y, (t - 1.76) / .5, 9, 4, 8); u = (t - 1.8) / .75                # pfft
        if 0 < u < 1: X, Y = x + 26 * u, y - 16 * bump(u, 0, .4) + (GY - 3 - y) * EASE['bo'](clamp((u - .15) / .6)); star(c, X, Y, 2 if u < .8 else 1, 0xF2BC4B)
    if 3.34 <= t < 3.5: x, y = 152, 176; burst(c, x, y, (34, 74, 84, 46)[min(3, int((t - 3.34) * 25 + .01))])
    puff(c, 146, 182, (t - 3.42) / .95, 34, 12, 34, (0x6F6A72, 0x57525B, 0x8D8892), seed=2)
    for k in range(3): u = (t - 4.15 - .22 * k) / .7; puff(c, b.cx - 14 + 12 * k, b.top + 14 - 30 * clamp(u), u, 6, 3, 6, seed=k)
    for i in range(26):                                               # soot shaken off
        u = (t - 5.14 - i * .013) / .42; sg = 1 if i % 2 else -1
        if 0 < u < 1: x = CX + sg * (22 + 44 * hsh(i) * u); y = 164 + 34 * hsh(i, 4) - 20 * u * (1 - u) + 40 * u * u; (y < GY - 2) and c.r(x, y, 4 if u < .6 else 2, 4 if u < .6 else 2, SOOT[i % 2])
    for i in range(7):
        u = (t - 4.76 - .02 * i) / .5
        if 0 < u < 1: x, y = s3_tip(4.8); a = i * tau / 7; star(c, x + (8 + 20 * u) * cos(a), y - (8 + 20 * u) * sin(a), 2 if u < .5 else 1, (0xF2BC4B, 0xEE6C9A)[i % 2])
scene('wizard', 'Волшебник', 'фокус почти удался', 7.4, dict(
    sq=[(.42, 1), (.47, .82, 'out'), (.6, 1.05), (.75, 1), (.95, 1.04), (1.3, 1.02), (1.6, 1.12), (1.72, .9, 'in'), (1.9, 1), (2.1, 1), (2.28, .96), (2.7, 1), (2.95, .93), (3.34, .93), (3.38, .62, 'out'), (3.5, 1.15), (3.64, 1.05), (3.7, .75, 'out'), (3.95, .98), (4.08, .98), (4.13, .85, 'out'), (4.3, 1), (4.7, .97), (4.76, 1.06, 'out'), (5.0, 1), (5.12, .85), (5.2, 1.06), (5.5, 1.04), (5.56, .85), (5.65, 1.08), (5.78, .85), (5.88, 1.08), (6.0, .88), (6.15, 1), (6.35, 1), (6.46, .74), (6.54, 1.16, 'out'), (6.7, 1)],
    lean=[(.6, 0), (.75, -.08), (.95, .05), (1.1, -.05), (1.3, .05), (1.6, -.2), (1.72, .2, 'in'), (1.85, .12, 'back'), (2.15, .1), (2.3, 0), (2.7, 0), (2.95, .1), (3.33, .13), (3.4, -.3, 'out'), (3.75, 0, 'back'), (4.7, 0), (4.95, .07), (5.12, 0), (5.2, .14), (5.28, -.14), (5.36, .12), (5.44, -.1), (5.52, 0), (5.7, .06), (5.9, -.06), (6.1, 0), (6.25, .06), (6.5, 0)],
    hry=[(.6, -.55), (.72, -.85), (.95, .9, 'back'), (1.1, 1.1), (1.3, .9), (1.6, 1.25), (1.72, -.2, 'in'), (2.2, -.2), (2.3, .2), (2.7, .1), (2.95, -.75), (3.33, -.75), (3.4, .7, 'out'), (3.8, -.6), (4.7, -.6), (4.95, .3, 'back'), (5.5, .3), (5.65, .8), (6.1, .3), (6.3, -.6), (6.6, -.55)],
    hrx=[(.6, .62), (.95, .8), (1.6, .62), (1.72, 1.1), (2.9, 1.0), (3.4, 1.1), (5.9, .9), (6.4, .62)],
    rw=[(.55, 1), (.72, .3), (.9, 1, 'back'), (6.15, 1), (6.38, .3), (6.5, .3), (6.65, 1)],
    hly=[(.95, -.55), (1.6, -.2), (1.72, -.9, 'in'), (2.0, -.55), (3.34, -.55), (3.4, .8, 'out'), (3.8, -.75), (4.7, -.75), (5.1, -.5), (5.5, -.3), (5.65, .7), (6.05, .5), (6.2, -.55), (6.35, -.55), (6.46, -.9), (6.54, .8, 'out'), (6.85, -.55)],
    lookx=[(.6, 0), (.75, .8), (1.0, .8), (1.72, 1), (2.15, 1), (2.3, .8), (2.9, .3), (3.34, .3), (3.4, 0), (4.72, 0), (4.84, 1, 'out'), (5.1, 1), (5.2, 0), (5.55, .6), (6.2, .6), (6.4, 0)],
    looky=[(.02, 0), (.1, 1), (.36, 1), (.44, 0), (.95, .8), (1.6, 1), (1.74, .2), (1.95, 0), (2.3, -1), (2.5, -1), (2.7, 0), (2.9, -.3), (3.3, -.3), (3.4, 0), (4.72, 0), (4.84, .5), (5.1, .5), (5.2, 0), (6.5, 0), (6.6, 1), (6.9, 1), (7.0, 0)],
    open=[(1.7, 1), (1.76, 1.3), (1.95, 1.3), (2.05, .6), (2.25, .6), (2.35, 1), (4.7, 1), (4.78, 1.35), (5.1, 1.2), (5.2, 1)],
    openl=[(2.96, 1), (3.0, 0), (3.36, 0), (3.4, 1)],
    soot=[(3.44, 0), (3.45, 1, 'st'), (5.14, 1), (5.5, 0)],
    eye=[(0, 'dot'), (.42, 'squeeze'), (.54, 'dot'), (3.36, 'squeeze'), (3.9, 'dot'), (5.12, 'squeeze'), (5.52, 'happy'), (6.18, 'dot'), (6.42, 'squeeze'), (6.55, 'dot')],
    br=[(2.7, 1), (2.9, 0), (3.6, 0), (4.0, .5), (4.7, 0), (5.2, 1)]),
    blinks=(.88, 2.0, 4.3, 4.46, 7.1), pose=s3_pose, back=s3_back, front=s3_front)

# ================================================================ 9 calm in the fire
def tongue(c, x, h, w, t, seed=0, base=GY):
    """One flame: three flat layers, bellied at the bottom, whipping towards the tip."""
    if h < 3: return
    for col, k, kw in ((0xEE5A2E, 1., 1.), (0xF9A03A, .74, .72), (0xFFE07A, .46, .42)):
        hh = h * k * (1 + .1 * sin(t * 13 + seed * 5) + .06 * sin(t * 23 + seed)); n = int(hh / 2)
        for j in range(n):
            v = j / n; q = w * kw * (1 - v ** 1.5) * (.72 + .4 * sin(pi * min(1, v * 1.7 + .12))); s = sin(v * 4.2 - t * 9 + seed * 2.3) * v * w * .42; k2 = max(1, rd(q / 2)); c.r(rd((x + s) / 2) * 2 - k2 * 2 + 0, base - 2 * j - 2, 4 * k2 if q > 1.4 else 2, 2, col)
FIRES = [(66, 92, 17, 1.3, 0), (34, 62, 15, 1.75, 0), (94, 66, 14, 2.1, 0), (216, 84, 17, 2.4, 0), (188, 66, 14, 2.75, 0), (248, 58, 15, 3.0, 0), (124, 96, 17, 3.35, 0), (160, 104, 18, 3.6, 0),
         (52, 34, 11, 2.0, 1), (84, 24, 9, 2.9, 1), (232, 34, 11, 2.7, 1), (200, 26, 9, 3.3, 1), (110, 16, 8, 3.9, 1), (176, 18, 8, 4.0, 1)]
def s9_fire(c, t, z):
    for i, (x, h, w, t0, lay) in enumerate(FIRES):
        if lay != z: continue
        out = 5.72 + .05 * (hsh(i) * 5); g = tr(t, [(t0, 0), (t0 + .5, .55, 'back'), (4.4, 1), (5.2, 1), (5.34, .5, 'out'), (5.44, .62), (out, .5), (out + .16, 0, 'in')]); away = tr(t, [(5.2, 0), (5.36, 1, 'out')]) * (1 if x > CX else -1) * 6
        tongue(c, x + away + rd(sin(t * 80) * (5.36 < t < out)), h * g, w * min(1, .5 + g), t, i)
        puff(c, x + away, GY - 8, (t - out - .12) / .55, 8, 3, 16, seed=i)
def s9_mug(c, t, b):
    hx, hy = b.hr; o = tr(t, [(.55, 8), (.95, 12), (1.12, -12), (6.4, -12), (6.6, 12)]); x, y = hx + o, hy - 2; tilt = tr(t, S9TILT)
    c.spr(x, y, clawd.MUG, dict(D=0x3F6E96, H=0x86B4D6, B=0x5A3422, W=0xF6F1E7), ax=5, rot=tilt, flip=o > 0)
    if tilt < .1 and (1.1 < t < 4.9 or 5.9 < t < 6.3):
        for i in range(2):
            f = (t * .7 + i / 2) % 1
            for j in range(3): yy = y - 12 - 16 * f - 2 * j; f < .85 and c.r(x - 4 + 6 * i + rd(sin(yy * .35 + t * 2)) * 2, yy, 2, 2, SMOKE[2 if j else 0])
S9TILT = [(2.0, 0), (2.25, .45), (2.95, .45), (3.15, 0), (4.05, 0), (4.3, .55), (4.75, .55), (4.95, 0)]
def s9_back(c, t, p, b):
    s9_fire(c, t, 0)
    if .5 < t < .8 or 6.62 < t < 6.8: s9_mug(c, t, b)
def s9_mid(c, t, p, b):
    if .8 <= t <= 6.62: s9_mug(c, t, b)
def s9_front(c, t, p, b):
    if .6 < t < 6.8: side_arm(c, b, 1)
    s9_fire(c, t, 1); u = (t - .85) / .5                               # one ember starts it
    if 0 < u < 1: c.r(-6 + 74 * u, 176 - 60 * u * (1 - u) + 38 * u * u, 4, 4, 0xF9A03A); c.r(-14 + 74 * u, 174 - 60 * u * (1 - u) + 36 * u * u, 4, 2, 0xEE5A2E)
    for i in range(34):
        t0 = 1.6 + i * .11; u = (t - t0) / (.9 + .5 * hsh(i)); x = 24 + 236 * hsh(i, 2)
        if 0 < u < 1 and t < 5.9: c.r(x + 8 * sin(u * 7 + i), 178 - 130 * u * (.5 + .5 * hsh(i, 3)), 4 if u < .4 else 2, 4 if u < .4 else 2, (0xF9A03A, 0xEE5A2E)[i % 2])
scene('fire', 'Спокойствие', 'один взгляд — и пожар передумал', 7.2, dict(
    sq=[(.2, 1), (.4, .94), (.7, 1.03), (.9, 1), (1.9, 1), (2.3, .97), (3.0, .97), (3.2, 1.05), (3.5, 1), (4.05, 1), (4.35, .96), (4.8, .97), (5.0, 1), (6.0, 1), (6.15, 1.05), (6.35, .98), (6.6, 1)],
    lean=[(.2, 0), (.4, -.05), (.7, .06), (1.0, 0), (2.0, 0), (2.3, -.07), (2.95, -.08), (3.2, 0), (4.05, 0), (4.3, -.08), (4.75, -.08), (5.0, 0), (6.3, 0), (6.5, .05), (6.8, 0)],
    hry=[(.2, -.55), (.4, -.9), (.75, -.5, 'back'), (1.1, -1.35), (2.0, -1.35), (2.25, -.85), (2.95, -.85), (3.15, -1.4), (4.05, -1.35), (4.3, -.85), (4.75, -.85), (4.95, -1.4), (6.3, -1.35), (6.55, -.5), (6.75, -.9), (7.0, -.55)],
    rin=[(.85, 0), (1.1, 14), (2.0, 14), (2.25, 22), (2.95, 22), (3.15, 14), (4.05, 14), (4.3, 22), (4.75, 22), (4.95, 14), (6.3, 14), (6.5, 0)],
    rw=[(.2, 1), (.42, .3), (.52, .3), (.75, 1.3, 'back'), (1.0, 1), (6.4, 1), (6.52, 1.3), (6.76, .3), (6.85, .3), (7.02, 1)],
    lookx=[(.12, 0), (.24, .7), (.8, .7), (1.0, 0), (1.45, 0), (5.1, 0), (5.2, -1.2, 'out'), (5.5, -1.2), (5.6, 1.2), (5.9, 1.2), (6.05, 0)],
    looky=[(.8, 0), (1.0, -.6), (1.4, -.4), (3.2, 0), (5.2, .1), (6.0, 0)],
    openl=[(5.08, 1), (5.09, 1)],
    eye=[(0, 'dot'), (1.15, 'flat'), (5.14, 'dot'), (6.02, 'happy'), (6.42, 'dot')],
    open=[(1.95, 1), (2.1, 0), (3.12, 0), (3.2, 1), (4.0, 1), (4.12, 0), (5.1, 0), (5.18, 1.2, 'back'), (5.95, 1)]),
    blinks=(1.1, 3.6, 5.55, 6.9), back=s9_back, mid=s9_mid, front=s9_front)

# ================================================================ 12 light bulb
BULB = ["...GGGGGG...", ".GGGGGGGGGG.", ".GHHGGGGGGG.", "GHHGGGGGGGGG", "GHGGGGGGGGGG", "GGGWGGGGWGGG", "GGGGWGGWGGGG", ".GGGWWWWGGG.", ".GGGWGGWGGG.", "..GGWGGWGG..", "...GWGGWG...", "...SSSSSS...", "...TTTTTT...", "...SSSSSS...", "....TTTT...."]
BOFF = dict(G=0xA9B8CC, H=0xE6EDF5, W=0x6B7A8C, S=0x8390A6, T=0x5D6A80); BON = dict(G=0xFFD24A, H=0xFFF6CF, W=0xF08A24, S=0x8390A6, T=0x5D6A80)
S12 = dict(rot=[(2.82, 0), (3.16, tau, 'lin'), (3.5, tau), (3.56, tau + .5), (3.64, tau - .5), (3.72, tau + .5), (3.8, tau - .5), (3.9, tau), (4.1, tau - .5), (4.22, tau + .35, 'in'), (4.4, tau, 'back')],
           inn=[(4.84, 0), (4.98, 1), (5.2, 2, 'in')])
def s12_lit(t): return 1.95 < t < 2.0 or 2.12 < t < 2.26 or 2.36 < t < 2.4 or 2.46 < t < 2.5 or t > 4.22
def s12_place(t, b):
    hx, hy = b.hr; x0, y0 = 178, 128
    if t < 2.82: return x0 + (rd(sin(t * 80)) if t > 2.6 else 0), y0 + tr(t, [(2.55, 0), (2.8, 3)])
    u = EASE['in'](frac(t, 2.82, 3.16)); x, y = x0 + (hx - x0) * u, y0 + (hy - 6 - y0) * u; k = tr(t, S12['inn'])     # (x, y) = foot of the bulb, in the hand
    x += (b.cx - x) * min(1, k); y += (b.top - 12 - y) * min(1, k) + 40 * max(0, k - 1); return x, y
def s12_bulb(c, t, b): x, y = s12_place(t, b); s = tr(t, [(1.62, 0), (1.85, 1, 'back')]); c.spr(x, y, BULB, BON if s12_lit(t) else BOFF, ay=15, rot=tr(t, S12['rot']) % tau, sx=s, sy=s)
def s12_rays(c, x, y, u, r0=26, n=9):
    if 0 < u < 1:
        for k in range(n):
            a = pi * (k / (n - 1)) * 1.2 - .1 * pi; g = EASE['out3'](u); r = r0 + 12 * g; m = 10 * (1 - u) * min(1, u * 5) + 2; c.line(x + r * cos(a), y - r * sin(a), x + (r + m) * cos(a), y - (r + m) * sin(a), 0xF6B23C, 4 if u < .6 else 2)
def s12_pose(t, p):
    p['f3'] = 6 * abs(sin((t - .55) * pi / .32)) * (.55 < t < 1.51)
    p['lift'] = 10 * bump(t, 4.26, 4.48) + 12 * bump(t, 5.26, 5.5) + 8 * bump(t, 5.54, 5.72)
def s12_back(c, t, p, b):
    if 5.0 <= t < 5.2: s12_bulb(c, t, b)
def s12_front(c, t, p, b):
    for k, (x, y, r) in enumerate(((160, 148, 3), (168, 138, 5), (176, 124, 7))):       # thoughts lead up to the bulb
        t0 = .62 + .32 * k; q = tr(t, [(t0, 0), (t0 + .16, 1, 'back'), (1.6, 1), (1.72, 0, 'in')]); v = EASE['in'](frac(t, 1.56, 1.72))
        if q > .1: c.disc(x + (178 - x) * v, y + (112 - y) * v + 1.5 * sin(t * 4 + k), r * q, 0x9FAABC)
    if 1.62 < t < 5.0: s12_bulb(c, t, b)
    if 3.1 < t < 4.9: side_arm(c, b, 1)
    for t0, d in ((2.12, .25), (2.36, .2)): 
        s12_rays(c, 178, 114, (t - t0) / d, 20, 5)
    if t > 4.22:
        x, y = s12_place(min(t, 5.0), b)
        for t0 in (4.22, 4.5, 4.78): s12_rays(c, x, y - 18, (t - t0) / .34, 20)
        for t0 in (5.2, 5.42): s12_rays(c, b.cx, b.top + 10, (t - t0) / .45, 40, 11)
    if 4.22 < t < 4.32: star(c, b.cx + 26, b.top - 2, 3, 0xE04B5A)
    for i in range(3): u = (t - 2.5 - i * .1) / .45; puff(c, 178, 104 - 8 * i, u, 5, 3, 6, seed=i)       # it burns out
scene('bulb', 'Идея', 'лампочке нужен был хороший стук', 6.6, dict(
    sq=[(.1, 1), (.4, .97), (1.5, .97), (1.95, 1.02), (2.02, 1.0), (2.14, 1.1, 'out'), (2.5, 1.08), (2.75, .9), (2.86, .88), (3.0, 1.08), (3.16, 1.05), (3.22, .88, 'out'), (3.4, 1), (3.95, 1), (4.12, 1.12), (4.22, .8, 'in'), (4.3, 1.14, 'out'), (4.5, .9), (4.62, 1), (4.95, 1.02), (5.05, 1.08), (5.2, .82), (5.3, 1.15, 'out'), (5.5, .9), (5.6, 1.1), (5.74, .88), (5.9, 1)],
    lean=[(.1, 0), (.45, .07), (1.4, .05), (1.7, 0), (2.1, .04), (2.8, .06), (3.0, .1), (3.2, .02), (3.4, .08), (3.9, .04), (4.1, .12), (4.22, -.06, 'in'), (4.4, 0), (5.3, 0), (5.45, .06), (5.62, -.06), (5.8, 0)],
    rin=[(.15, 0), (.4, 20), (1.55, 20), (1.8, 0)],
    hry=[(.15, -.55), (.4, -1.25), (1.55, -1.25), (1.85, -.55), (2.14, 0), (2.55, -.2), (2.82, -.2), (3.0, 1.1, 'back'), (3.16, 1.1), (3.24, .3, 'out'), (3.42, .5, 'back'), (3.95, .5), (4.12, 1.4), (4.22, .85, 'in'), (4.34, 1.1, 'back'), (4.78, 1.1), (4.98, 1.3), (5.18, .9), (5.3, 1.0), (5.75, .7), (5.98, -.55)],
    hrx=[(2.8, .62), (3.16, .9), (4.1, .9), (4.22, .62)],
    hly=[(1.9, -.55), (2.14, .1, 'out'), (2.55, -.3), (2.8, -.55), (4.22, -.55), (4.3, .7, 'out'), (4.6, .2), (5.0, 0), (5.2, -.6), (5.3, 1.0, 'out'), (5.75, .7), (5.98, -.55)],
    lookx=[(.12, 0), (.25, -.8), (.8, -.8), (.95, .6), (1.6, .7), (2.8, .9), (3.2, 1), (4.0, 1), (4.12, .3), (4.3, .7), (4.8, .7), (4.98, 0)],
    looky=[(.12, 0), (.25, .8), (.8, .8), (.95, 1), (2.8, 1.3), (3.2, .5), (3.9, .6), (4.05, 1), (4.75, 1), (5.02, 1.3), (5.2, .4), (5.8, 0)],
    open=[(1.6, 1), (1.7, 1.15), (2.1, 1.15), (2.14, 1.35), (2.5, 1.3), (2.62, .75), (2.8, 1), (2.9, 1.3), (3.2, 1), (4.22, 1.35), (4.8, 1.3), (5.2, 1)],
    eye=[(0, 'dot'), (3.4, 'flat'), (4.0, 'dot'), (4.18, 'squeeze'), (4.32, 'dot'), (5.18, 'squeeze'), (5.3, 'happy'), (5.95, 'dot')],
    br=[(.2, 1), (2.5, 0), (2.8, 0), (4, 1)]),
    blinks=(.86, 1.58, 3.32, 6.2), pose=s12_pose, back=s12_back, front=s12_front)

# ================================================================ 5 broken heart
BIGH = ["..XXXX...XXXX..", ".XLLXXX.XXXXXX.", "XLLXXXXXXXXXXXX", "XLXXXXXXXXXXXXX", "XXXXXXXXXXXXXXX", "XXXXXXXXXXXXXXD", ".XXXXXXXXXXXXD.", "..XXXXXXXXXXD..", "...XXXXXXXXD...", "....XXXXXXD....", ".....XXXXD.....", "......XXD......", ".......D......."]
CRACK = (7, 7, 8, 9, 7, 6, 7, 8, 7, 6, 7, 7, 7)                       # first column of the right half, row by row
HL = [r[:k] for r, k in zip(BIGH, CRACK)]; HR = ['.' * k + r[k:] for r, k in zip(BIGH, CRACK)]
HPAL = dict(X=0xE5405E, L=0xFFB3BF, D=0xB5284A); HSAD = dict(X=0xB5566E, L=0xD79AA8, D=0x8C3D55); TINY = [".X.X.", "XXXXX", ".XXX.", "..X.."]
S5 = dict(y=[(.05, -30), (.75, 188, 'out')], d=[(1.36, 0), (1.42, 1), (1.62, 1), (1.68, 2), (1.95, 3), (2.0, 5, 'in'), (2.35, 48, 'lin'), (3.72, 48), (4.12, 4), (4.3, 2), (5.02, 2), (5.06, 0)],
          fall=[(2.0, 0), (2.36, 1, 'in'), (3.72, 1), (4.0, -.15), (4.16, 0)], rot=[(1.95, 0), (2.36, -.4), (2.46, .2), (2.56, 0)],
          size=[(5.06, 1), (5.12, 1.2, 'out'), (5.3, 1), (5.5, 1), (5.56, 1.25, 'out'), (5.74, 1.05), (5.9, 1.05), (5.96, 1.35, 'out'), (6.1, 1.2), (6.2, .8, 'in'), (6.26, 1.5, 'out')])
def beat(t, a, z, T): u = ((t - a) % T) / T if a < t < z else 1; return .1 * max(0, 1 - u * 4) + .06 * max(0, 1 - abs(u - .32) * 9)
def s5_heart(c, t, b):
    if t > 6.26: return
    x = b.cx + 26 * sin(t * 6) * (1 - EASE['out'](frac(t, .05, .75))); d = tr(t, S5['d']); fl = tr(t, S5['fall']); y = min(tr(t, S5['y']), 400) + (204 - 188) * fl - 26 * bump(t, 2.0, 2.3) * .4; y += b.yb - 201 if t > .75 and not 2 < t < 3.9 else 0
    k = tr(t, S5['size']) + beat(t, .75, 1.36, .5) * 1.4; r = tr(t, S5['rot']); pal = HSAD if 1.95 < t < 5.06 else HPAL; col = b.off if t > .8 and fl < .05 else None; x0 = rd(x)
    if d < .5: c.spr(x, y, BIGH, pal, sx=k, sy=k, col=(lambda q: col(q) - col(x0)) if col and k == 1 else None)
    else:
        for sg, half, ax in ((-1, HL, 5), (1, HR, 10)): c.spr(x + sg * (d + 0) + (ax - 7.5) * 2, y - 4 * fl * (sg > 0), half, pal, ax=ax, rot=-sg * r)
    if t > 4.98: patch(c, x, y, .5, k)
def patch(c, x, y, a, k=1.):
    c.spr(x, y, ["PPPPPPPPPPPP", "PPPPWWWWPPPP", "PPPPWWWWPPPP", "PPPPPPPPPPPP"], dict(P=0xF3CF9E, W=0xFFF6E6), rot=a, sx=k, sy=k)
def s5_pose(t, p):
    p['sq'] += beat(t, .75, 1.36, .5) * .5; p['lift'] = 10 * bump(t, 5.98, 6.2) + 10 * bump(t, 6.28, 6.5)
    p['sq'] += .05 * sum(max(0, 1 - abs(t - s) / .08) for s in (2.95, 3.12, 3.4))        # sniffs
def s5_mid(c, t, p, b): s5_heart(c, t, b)
def s5_front(c, t, p, b):
    for t0, sg in ((2.62, -1), (2.95, 1), (3.22, -1)):
        u = (t - t0) / .5
        if 0 < u < 1: ex, ey = b.eyes[sg > 0]; y = ey + 11 + 44 * u * u; y < GY - 4 and (c.r(ex, y, 5, 5, 0x6DB9E4), c.r(ex + 1, y - 2, 3, 2, 0x6DB9E4), c.r(ex + 1, y + 1, 1, 2, 0xE4F5FF))
        v = (t - t0 - .45) / .2
        if 0 < v < 1: [c.r(b.eyes[sg > 0][0] + 2 + q * 8 * v, GY - 3 - 8 * v * (1 - v), 2, 2, 0x6DB9E4) for q in (-1, 1)]
    if 4.62 < t < 4.98: hx, hy = b.hr; patch(c, hx - 2, hy, tr(t, [(4.6, 1.6), (4.98, .5)])); (side_arm if not b.arm[1][3] else front_arm)(c, b, 1)
    if 1.95 < t < 2.3:                                                # splinters
        for i in range(8): u = (t - 1.95) / .35; a = i * 2.4; 188 - 24 * u * sin(a) + 20 * u * u < GY - 4 and c.r(b.cx + 30 * u * cos(a), 188 - 24 * u * sin(a) + 20 * u * u, 2 + 2 * (u < .5), 2 + 2 * (u < .5), HPAL['X' if i % 2 else 'L'])
    for i in range(3):
        for t0 in (5.12, 5.56): u = (t - t0 - .04 * i) / .55; 0 < u < 1 and c.spr(b.cx + (i - 1) * (20 + 22 * u), 176 - 46 * u + 6 * abs(i - 1), TINY, dict(X=0xE5405E if i % 2 else 0xF58AA0))
    for i in range(11):                                               # too much love for one heart
        u = (t - 6.26 - .008 * i) / (.55 + .1 * hsh(i)); a = i * tau / 11 + .2; g = EASE['out'](clamp(u))
        if 0 < u < 1: c.spr(b.cx + 78 * g * cos(a), 180 - 62 * g * sin(a) - 12 * u, TINY if u < .75 else ["X"], dict(X=(0xE5405E, 0xF58AA0, 0xFFB3BF)[i % 3]))
scene('heart', 'Разбитое сердце', 'пластырь тоже помогает', 7.0, dict(
    sq=[(.5, 1), (.72, .96), (.8, .92, 'out'), (.95, 1.02), (1.36, 1), (1.42, 1.07, 'out'), (1.95, 1.05), (2.05, 1.12, 'out'), (2.36, 1.02), (2.7, .84), (3.45, .84), (3.62, .92), (3.74, .8), (4.1, 1), (4.3, .94), (4.9, 1.04), (4.99, .86, 'in'), (5.12, 1.08, 'out'), (5.3, .97), (5.5, 1), (5.57, 1.08, 'out'), (5.8, 1), (5.92, .84), (6.02, 1.1, 'out'), (6.18, .84), (6.28, 1.16, 'out'), (6.5, .86), (6.66, 1)],
    lean=[(.8, 0), (1.05, -.05), (1.3, .05), (1.42, 0), (2.6, 0), (2.8, -.07), (3.1, .02), (3.3, .07), (3.5, 0), (3.72, 0), (4.4, 0), (4.6, .08), (4.98, 0), (5.4, -.04), (5.8, .04), (6.0, 0)],
    lin=[(.5, 0), (.72, 14, 'back'), (1.95, 14), (2.05, 0), (3.72, 0), (3.95, 14), (6.2, 14), (6.28, 0)],
    rin=[(.5, 0), (.72, 14, 'back'), (1.95, 14), (2.05, 0), (3.72, 0), (3.95, 14), (4.36, 14), (4.46, 0), (4.72, 0), (4.96, 22, 'in'), (5.08, 22), (5.25, 14), (6.2, 14), (6.28, 0)],
    rw=[(4.42, 1), (4.56, .3), (4.62, .3), (4.74, 1, 'back')],
    hly=[(.2, -.55), (.45, .3), (.72, -1.1), (1.95, -1.1), (2.05, .4, 'out'), (2.36, .2), (2.7, -.95), (3.5, -.95), (3.72, -1.9), (3.98, -1.1), (6.2, -1.1), (6.28, 1.0, 'out'), (6.55, .5), (6.75, -.55)],
    hry=[(.2, -.55), (.45, .3), (.72, -1.1), (1.95, -1.1), (2.05, .4, 'out'), (2.36, .2), (2.7, -.95), (3.5, -.95), (3.72, -1.9), (3.98, -1.1), (4.36, -1.1), (4.56, -.8), (4.76, .4, 'back'), (4.86, .5), (4.98, -.9, 'in'), (5.25, -1.1), (6.2, -1.1), (6.28, 1.0, 'out'), (6.55, .5), (6.75, -.55)],
    looky=[(.02, 0), (.12, 1.2), (.4, .8), (.75, -.5), (1.95, -.6), (2.36, -1), (3.6, -1), (3.74, -1), (4.1, -.5), (4.98, -.6), (5.3, 0), (6.26, 0), (6.34, .9), (6.6, .6), (6.75, 0)],
    lookx=[(2.36, 0), (2.5, -.8), (2.9, -.8), (3.05, .8), (3.4, .8), (3.55, 0), (4.4, 0), (4.5, .9), (4.8, .9), (4.95, 0)],
    open=[(1.36, 1), (1.42, 1.35), (2.3, 1.35), (2.5, 1), (2.6, .75), (3.5, .75), (3.6, 1)],
    brow=[(2.4, 0), (2.5, 1), (3.55, 1), (3.62, 0)],
    eye=[(0, 'dot'), (.8, 'happy'), (1.34, 'dot'), (3.6, 'angry'), (4.14, 'squeeze'), (4.4, 'dot'), (5.1, 'dot'), (5.56, 'happy'), (6.14, 'squeeze'), (6.27, 'happy'), (6.7, 'dot')],
    br=[(1.3, 1), (1.42, 0), (2.4, 0), (3.6, .5), (5, 1)]),
    blinks=(2.75, 3.12, 3.4, 4.45, 6.85), pose=s5_pose, mid=s5_mid, front=s5_front)

# ================================================================ 1 headphones
T1, DROP = .46, 1.3; bt = lambda k: DROP + T1 * k                     # beat k of the track that only the pet can hear
S1 = dict(y=[(0, -200), (.42, 0, 'in'), (.5, -8, 'out'), (.58, 0, 'in')], tilt=[(0, .3), (.42, .3), (.5, .42), (.86, .34), (.94, 0, 'back')],
          groove=[(2.0, 0), (2.7, 1), (4.2, 1), (4.45, 0), (4.95, 0), (5.02, 1.25), (5.8, 1.25), (5.92, 0)])
def s1_pose(t, p):
    g = tr(t, S1['groove']); f = (t - DROP) / T1; u = f - math.floor(f); hit = math.exp(-5 * u) if t > DROP - .02 and t < 5.95 else 0; side = 1 if math.floor(f) % 2 else -1
    sw = sin(pi * (f - .1)); p['lean'] += .17 * g * sw; p['x'] += 5 * g * sw
    p['sq'] += -.13 * g * hit + .05 * g * sin(pi * u) - (.05 * hit if t < 2.2 else 0)
    p['hly'] += 1.35 * g * max(0, sw) ** .8 + .25 * g; p['hry'] += 1.35 * g * max(0, -sw) ** .8 + .25 * g
    if g > .3 and p['lift'] < 1: q = 7 * g * sin(pi * clamp(u * 1.25)); p['f0' if side < 0 else 'f3'] = q; p['f1' if side < 0 else 'f2'] = q * .7
    if t < 2.3 and t > DROP - .16: v = (f + .35) % 1; p['f3'] = 7 * sin(pi * clamp(v / .35)) if v < .35 else 0        # one foot finds the beat first
    p['lift'] = 30 * bump(t, 4.98, 5.4) + 4 * bump(t, .43, .55) + 5 * bump(t, 6.52, 6.62)
def phones(c, x, y, off, tilt, hw, pulse=0, rot=False):
    D_, M, H_ = 0x33415A, 0x54688A, 0x8FA8CC; R = hw + 4; k = lambda i: off(x + i) + rd(-tilt * i * .5)
    for i in range(-R, R + 1, 2):
        v = 18 * math.sqrt(max(0, 1 - (i / R) ** 2)); yy = y + 6 - v + k(i); c.r(x + i, rd(yy / 1), 2, 6 if abs(i) < R - 4 else 10, M if abs(i) > R * .5 else H_)
    for sg in (-1, 1):
        e = rd(pulse); X = x + sg * (hw + 1); yy = y + 4 + k(sg * hw); c.r(X - 5 - e, yy - e, 10 + 2 * e, 20 + 2 * e, D_); c.r(X + (1 if sg > 0 else -5) - (e if sg < 0 else 0), yy + 2, 4 + e, 16, M); c.r(X + (3 if sg > 0 else -5), yy + 4, 2, 6, H_)
NOTE1 = ["..XX", "..XX", "..X.", "..X.", "XXX.", "XXX."]; NCOL = (0x5C9CFA, 0xE5405E, 0x3BAF93, 0xF2A93B)
def note(c, x, y, i, s=1.): c.spr(x, y, clawd.NOTE if i % 3 else NOTE1, dict(X=NCOL[i % 4]), sx=s, sy=s)
def s1_front(c, t, p, b):
    f = (t - DROP) / T1; u = f - math.floor(f); pulse = 2.4 * math.exp(-6 * u) if 1.29 < t < 5.95 else 0; off_y = tr(t, [(6.02, 0), (6.3, -230, 'in')])
    if t < 6.3: phones(c, b.cx, b.top + tr(t, S1['y']) + off_y + rd(p['lift'] * 0), b.off if off_y > -8 else lambda x: 0, tr(t, S1['tilt']), b.bw // 2, pulse)
    for k in range(1, 11):                                            # each beat throws notes out of the cups
        if k in (6, 7) or k == 10: continue
        for j in range(1 if k < 3 else 2):
            sg = 1 if (k + j) % 2 else -1; q = (t - bt(k) - .05 * j) / (.95 if k != 8 else 1.1)
            if 0 < q < 1: g = EASE['out'](q); note(c, CX + sg * (38 + (46 + 14 * hsh(k, j)) * g) + 4 * sin(q * 9 + k), 176 - (62 + 36 * hsh(k, j + 2)) * g + 34 * q * q, k + j, 1 if .08 < q < .86 else .55)
    if t > 4.98:
        for i in range(9): q = (t - 5.0) / .8; a = pi * (i + .5) / 9; g = EASE['out3'](clamp(q)); 0 < q < 1 and note(c, CX + (34 + 78 * g) * cos(a), 170 - (24 + 92 * g) * sin(a) + 40 * q * q, i, 1 if q < .8 else .55)
        dust(c, CX, GY, (t - 5.4) / .35, 40, 8)
    if 6.12 < t < 6.86:                                               # the last note arrives late: plink
        y = tr(t, [(6.12, -20), (6.5, b.top - 7, 'in')]); v = frac(t, 6.5, 6.86); c.spr(b.cx + 4 + 44 * v, y - 90 * v * (1 - v) + 64 * v * v, NOTE1, dict(X=NCOL[1]), rot=-5 * v, sx=1 if v < .85 else .5, sy=1 if v < .85 else .5)
scene('headphones', 'Наушники', 'сначала только нога...', 7.2, dict(
    sq=[(.42, 1), (.47, .8, 'out'), (.62, 1.05), (.8, 1), (.92, .95), (1.05, 1), (4.2, 1), (4.55, .76), (4.9, .7), (5.0, 1.22, 'out'), (5.2, 1.05), (5.38, 1.05), (5.43, .74, 'out'), (5.6, 1), (5.92, 1.1), (6.02, .86), (6.1, 1.12, 'out'), (6.3, 1), (6.5, 1), (6.55, .85, 'out'), (6.7, 1.03), (6.85, 1)],
    lean=[(.42, 0), (.5, -.1), (.85, -.08), (.95, .02), (1.05, 0), (6.5, 0), (6.6, .06), (6.8, 0)],
    tuck=[(4.9, 0), (5.1, 1), (5.4, 1)],
    hly=[(.62, -.55), (.86, .2), (.94, .05), (1.02, .05), (1.2, -.55), (4.2, -.55), (4.6, -1), (4.92, -1), (5.02, .7, 'out'), (5.4, .2), (5.55, -.55), (5.92, .6, 'back'), (6.02, .2), (6.1, 1.2, 'out'), (6.4, -.55)],
    hry=[(.62, -.55), (.86, .2), (.94, .05), (1.02, .05), (1.2, -.55), (4.2, -.55), (4.6, -1), (4.92, -1), (5.02, .7, 'out'), (5.4, .2), (5.55, -.55), (5.92, .6, 'back'), (6.02, .2), (6.1, 1.2, 'out'), (6.4, -.55)],
    lookx=[(.55, 0), (.65, -1), (.86, -1), (1.0, 0), (1.12, .8), (1.7, .8), (1.85, -.6), (2.1, -.6), (2.3, 0)],
    looky=[(.02, 0), (.1, 1), (.34, 1), (.43, 0), (.6, .8), (.86, .8), (1.0, 0), (1.12, .4), (1.7, .4), (1.85, -.8), (2.1, -.8), (2.3, 0), (6.1, 0), (6.2, 1.3), (6.4, 1.3), (6.5, .6), (6.62, .2), (6.7, -.6), (6.84, -.6), (6.95, 0)],
    eye=[(0, 'dot'), (.42, 'squeeze'), (.56, 'dot'), (2.3, 'happy'), (4.4, 'squeeze'), (5.0, 'happy'), (6.08, 'dot'), (6.5, 'squeeze'), (6.62, 'dot')]),
    blinks=(1.04, 1.76, 2.2, 6.98), pose=s1_pose, front=s1_front)

# ================================================================ 11 confetti
CONF = (0xE04B5A, 0xF2BC4B, 0x4DB56A, 0x5C9CFA, 0xB06BE0)
CONE = ["......WW......", "......WW......", ".....AAAA.....", ".....AABB.....", "....ABBBBA....", "....BBBBAA....", "...BBBAAAAB...", "...BAAAAABB...", "..AAAAABBBBA..", "..AAABBBBBAA..", ".AABBBBBAAAAB.", ".BBBBBAAAAABB.", "WWWWWWWWWWWWWW"]
CONEP = dict(W=0xF2BC4B, A=0x5C9CFA, B=0xE04B5A)
S11 = dict(hat=[(0, -190), (.4, 0, 'in'), (.48, -10, 'out'), (.58, 0, 'in')], a=[(.7, 3.4), (.86, 3.2), (1.06, 1.0, 'back'), (1.9, .9), (1.96, 1.5, 'out'), (2.3, 1.1), (3.0, 1.3), (3.2, 3.4, 'in')],
           mound=[(4.5, 0), (4.6, 1, 'out'), (5.36, 1), (5.42, 0)])
def bit(c, x, y, i, t):                                               # paper tumbles: wide, narrow, flat
    k = int(t * 11 + i * 3) % 4; w, h = ((6, 4), (4, 4), (2, 6), (4, 2))[k]; c.r(rd(x / 2) * 2, rd(y / 2) * 2, w, h, CONF[i % 5])
def popper(c, t, b):
    hx, hy = b.hr; a = tr(t, S11['a']); ca, sa = cos(a), sin(a)
    for j in range(13): w = 5 + j * .55; [c.r(rd((hx + ca * (2 * j - 6) - sa * q) / 2) * 2, rd((hy - sa * (2 * j - 6) - ca * q) / 2) * 2, 4, 4, CONF[1] if j > 10 else CONF[3] if (j // 3) % 2 else CONF[0]) for q in np.arange(-w, w + 1, 2)]
    if t < 1.96 and t > 1.2:                                          # the string, stretched by the other hand
        lx, ly = b.hl; c.line(hx - 6 * ca, hy + 6 * sa, lx, ly, 0x8A5C3C, 2)
def s11_pose(t, p):
    p['lift'] = 4 * bump(t, .41, .53) + 14 * bump(t, 3.3, 3.62) + 14 * bump(t, 3.66, 3.98) + 14 * bump(t, 4.02, 4.34)
    if 1.6 < t < 1.96: p['x'] += 1.2 * sin(t * 75)
    if 5.1 < t < 5.7: p['x'] += (2 if t < 5.36 else 5 * (1 - frac(t, 5.36, 5.7))) * sin(t * 52)
def mound(c, k, t):
    h, w = 50 * k, 56 + 6 * k
    for i in range(-int(w), int(w), 4):
        top = h * (1 - (i / w) ** 2) ** .42 + 4 * hsh(i, 1) - 3
        for j in range(0, int(top), 4): c.r(CX + i, GY - 4 - j, 4, 4, CONF[int(hsh(i * 3.1, j) * 5)])
def s11_back(c, t, p, b):
    if .74 < t < .92 or 3.08 < t < 3.2: popper(c, t, b)
def s11_front(c, t, p, b):
    if .92 <= t <= 3.08: popper(c, t, b); side_arm(c, b, 1); b.arm[-1][3] and front_arm(c, b, -1)
    k = tr(t, S11['mound']); hy = rd(tr(t, S11['hat'])); tl = tr(t, [(1.94, 0), (2.0, .25, 'out'), (3.1, .25), (4.5, .1), (5.4, -.3), (5.9, -.2), (6.0, 0)]); 
    if t > 1.96:                                                      # the shot: fast out, then paper drifts down
        for i in range(64):
            a = 1.3 + 1.5 * (hsh(i) - .5); v = 85 + 115 * hsh(i, 1); u = t - 1.97 - .03 * hsh(i, 7); 
            if u <= 0: continue
            g = 1 - math.exp(-3.2 * u); x = 176 + v * g * cos(a) - 24 * u * (hsh(i, 2) - .2) + 6 * sin(u * 5 + i) * min(1, u); y = 140 - v * .95 * g * sin(a) + 34 * u * u * (.8 + .5 * hsh(i, 3)); land = GY - 3
            if y < land: bit(c, x, y, i, t)
            elif t < 5.3 + .6 * hsh(i, 8): c.r(rd(x / 2) * 2, land, 4, 2, CONF[i % 5])
        u = (t - 1.96) / .12
        if u < 1: burst(c, 182, 142, 26, 8, (0xF2A93B, 0xFFE07A, 0xFFF6CF))
        for sg, col in ((0, CONF[0]), (1, CONF[3])):                  # two streamers unroll
            q = (t - 1.98) / 1.5
            if 0 < q < 1:
                for j in range(26):
                    f = min(1, q * 3.2) * j / 26; tail = clamp((q - .5) * 2)
                    if j / 26 >= tail: X = 180 + (74 if sg else 22) * f + 5 * sin(j * .9 + t * 7); c.r(rd(X / 2) * 2, rd((140 - (74 if sg else 104) * f * (1.5 - f * .6) + 95 * q * q * (.4 + f)) / 2) * 2, 4, 4, col)
    if t < 4.52 or t >= 5.36:
        hop = tr(t, [(6.06, 0), (6.34, -230, 'in')])
        if t < 6.36: r = -tl; b2 = CONE; (c.spr(b.cx, b.top + 4 + hy + hop + b.off(b.cx), b2, CONEP, ay=13, rot=r) if r or hop else worn(c, b, b2, CONEP, dy=hy))
    if 4.24 < t < 4.5: u = frac(t, 4.24, 4.5); [c.r(CX - 34 + 68 * hsh(i, 5), -40 + (150 + 40 * hsh(i, 6)) * u * u + 30 * hsh(i, 9), 6, 4, CONF[i % 5]) for i in range(60)]
    if k > .02:
        mound(c, k, t); c.spr(CX + rd(p['x']), GY - 4 - 48 * k, CONE, CONEP, ay=11, rot=.12 + (.06 * sin(t * 52) if t > 5.1 else 0))
        if t > 4.8: face_patch(c, b, t)
    if t > 5.36:
        for i in range(70):
            u = (t - 5.36) / (.55 + .35 * hsh(i, 1)); a = pi * hsh(i); v = 70 + 70 * hsh(i, 2)
            if 0 < u < 1: y = 186 - v * u * sin(a) * 1.1 + 78 * u * u; y < GY - 2 and bit(c, CX + 40 * cos(a) + v * 1.35 * u * cos(a), y + 16 * (hsh(i, 3) - .5), i, t)
def face_patch(c, b, t):                                              # two eyes dig themselves a window
    s = min(1, (t - 4.8) / .1); x0, x1 = CX + rd(b.p['x']) - 26, CX + rd(b.p['x']) + 26; h = rd(9 * s) * 2; c.r(x0, 184 - h // 2, x1 - x0, h, A); s > .9 and face(c, b)
scene('confetti', 'Конфетти', 'праздник накрыл с головой', 7.0, dict(
    sq=[(.4, 1), (.46, .82, 'out'), (.6, 1.05), (.8, 1), (1.2, 1), (1.6, .92), (1.94, .88), (1.98, .72, 'out'), (2.12, 1.14, 'out'), (2.4, 1), (3.2, .86), (3.32, 1.1, 'out'), (3.6, 1), (3.64, .84), (3.72, 1.1, 'out'), (3.96, 1), (4.0, .84), (4.08, 1.1, 'out'), (4.34, .95), (4.46, 1), (4.52, .75, 'in'), (4.75, .92), (5.36, .8), (5.42, 1.14, 'out'), (5.6, 1), (5.95, 1), (6.05, .8), (6.1, 1.12, 'out'), (6.3, 1)],
    x=[(1.96, 0), (2.2, -24, 'out3'), (2.7, -24), (3.1, 0)],
    lean=[(.7, 0), (.86, -.07), (1.1, .05), (1.3, -.02), (1.6, -.12), (1.94, -.17), (1.99, -.36, 'out'), (2.35, 0, 'back'), (2.7, -.04), (2.9, .08), (3.1, 0), (3.3, 0), (3.46, .13), (3.8, -.13), (4.16, .13), (4.36, 0), (5.36, 0), (5.44, .15), (5.52, -.13), (5.6, .08), (5.7, 0)],
    spread=[(1.4, 0), (1.7, 5), (1.96, 5), (2.1, 9), (2.4, 0)],
    hry=[(.7, -.55), (.84, -.85), (1.06, .4, 'back'), (1.9, .5), (1.97, 1.1, 'out'), (2.3, .5), (2.9, .5), (3.18, -.8), (3.3, .9, 'out'), (3.46, .3), (3.66, 1.0), (3.82, .3), (4.02, 1.0), (4.2, .5), (4.5, -.55), (5.36, -.55), (5.44, 1, 'out'), (5.7, .3), (5.9, -.55), (6.04, -.8), (6.12, .7, 'out'), (6.4, -.55)],
    rw=[(.68, 1), (.84, .3), (1.02, 1, 'back'), (3.02, 1), (3.18, .3), (3.3, 1)],
    lin=[(1.08, 0), (1.3, 38), (1.4, 38), (1.92, 14), (1.96, 0, 'out')],
    hly=[(1.08, -.55), (1.3, -.45), (1.92, -.9), (1.98, 1.0, 'out'), (2.3, -.1), (3.2, -.8), (3.3, .9, 'out'), (3.46, .3), (3.66, 1.0), (3.82, .3), (4.02, 1.0), (4.2, .5), (4.5, -.55), (5.36, -.55), (5.44, 1, 'out'), (5.7, .3), (5.9, -.55), (6.04, -.8), (6.12, .7, 'out'), (6.4, -.55)],
    lookx=[(.7, 0), (.84, .8), (1.9, .9), (2.0, .6), (2.4, .9), (2.7, -.4), (3.1, .6), (3.2, 0), (4.8, 0), (4.95, -1), (5.1, 1), (5.25, 0)],
    looky=[(.02, 0), (.1, 1), (.34, 1), (.42, 0), (.95, .4), (1.9, .3), (2.05, 1.2, 'out'), (3.1, 1), (3.25, 0), (4.3, 0), (4.38, 1.2), (4.5, 0), (4.8, .2), (6.0, 0), (6.14, 1.2), (6.4, 1.2), (6.55, 0)],
    open=[(1.94, 1), (2.06, 1.35), (3.0, 1.3), (3.2, 1), (4.3, 1), (4.36, 1.35), (4.52, 1.35), (4.8, 1), (6.0, 1)],
    eye=[(0, 'dot'), (.4, 'squeeze'), (.54, 'dot'), (1.55, 'squeeze'), (2.05, 'dot'), (3.26, 'happy'), (4.3, 'dot'), (5.28, 'squeeze'), (5.6, 'happy'), (6.0, 'dot')]),
    blinks=(1.28, 2.62, 4.9, 5.14, 6.7), pose=s11_pose, back=s11_back, front=s11_front)

# ---------------------------------------------------------------- output
BG = (0xEFEAE0, 0x22262E); OUT = pathlib.Path(__file__).resolve().parent.parent / 'gif'
def rgb(a): return np.stack([(a >> 16) & 255, (a >> 8) & 255, a & 255], -1).astype(np.uint8)
def check(name):
    sc = SC[name]; idle = render(dict(dur=1, tracks={}, blinks=(), pose=None, back=None, mid=None, front=None), 0)
    for t in (0., sc['dur']):
        d = int((render(sc, t) != idle).sum()); print(f'  t={t:.2f} differs from idle in {d} px' if d else f'  t={t:.2f} = idle')
def gif(name):
    sc = SC[name]; n = rd(sc['dur'] * 25); cols = set(); ims = []; shots = []
    F, FS = ImageFont.truetype('DejaVuSans-Bold.ttf', 22), ImageFont.truetype('DejaVuSans.ttf', 14)
    txt = Image.new('L', (1120, 720), 0); q = ImageDraw.Draw(txt); q.text((14, 8), sc['title'], font=F, fill=255); q.text((14, 38), sc['sub'], font=FS, fill=200); q.text((850, 490), 'реальный размер (100%)', font=FS, fill=200)
    txt = np.asarray(txt); lv = [0xEFEAE0, 0xBDB8AF, 0x8A847D, 0x57504C, 0x281E1C]; tix = np.array([0] * 40 + [1] * 50 + [2] * 60 + [3] * 60 + [4] * 46)[txt]; pal = list(dict.fromkeys(lv + list(BG))); lut = {v: i for i, v in enumerate(pal)}
    want = {rd(n * (k + .5) / 16) for k in range(16)}
    def frames():
        for i in range(n):
            a = render(sc, i / 25)
            for v in np.unique(a):
                if int(v) not in lut and v >= 0: lut[int(v)] = len(pal); pal.append(int(v))
            ks = np.array(sorted(lut)); ix = np.array([lut[k] for k in sorted(lut)], np.uint8)
            f = [ix[np.searchsorted(ks, np.where(a < 0, bg, a))] for bg in BG]
            if i in want: shots.append(f[0])
            im = np.zeros((720, 1120), np.uint8); im[:, :840] = f[0].repeat(3, 0).repeat(3, 1); im[:240, 840:] = f[0]; im[240:480, 840:] = f[1]; im = np.where(tix > 0, tix, im); im = im.astype(np.uint8); im[:, 839] = 1; im[480:481, 840:] = 1
            yield im
    raw = list(frames())                                    # palette indices, 0.8 MB each
    assert len(pal) <= 256, len(pal); P = [v for k in pal for v in ((k >> 16) & 255, (k >> 8) & 255, k & 255)]
    def img(m): im = Image.fromarray(m, 'P'); im.putpalette(P); return im
    img(raw[0]).save(OUT / f's-{name}.gif', save_all=True, append_images=(img(m) for m in raw[1:]), duration=40, loop=0, optimize=False, disposal=1)
    sh = np.ones((960 + 3, 1120 + 3), np.uint8)
    for k, m in enumerate(shots): y, x = k // 4 * 241, k % 4 * 281; sh[y:y + 240, x:x + 280] = m
    img(sh).save(OUT / f'check-s-{name}.png'); print(name, n, 'frames', len(pal), 'colours', (OUT / f's-{name}.gif').stat().st_size // 1024, 'KB'); check(name)
def zoom(name, a, z, crop=(30, 40, 250, 236), cols=4, bg=0, step=1, k=2):
    i0, i1 = rd(a * 25), rd(z * 25); x0, y0, x1, y1 = crop; w, h = (x1 - x0) * k, (y1 - y0) * k; fr = list(range(i0, i1 + 1, step)); im = Image.new('RGB', (cols * (w + 2), -(-len(fr) // cols) * (h + 2)))
    for q, i in enumerate(fr): m = render(SC[name], i / 25); m = rgb(np.where(m < 0, BG[bg], m))[y0:y1, x0:x1]; t = Image.fromarray(m.repeat(k, 0).repeat(k, 1)); ImageDraw.Draw(t).text((4, 2), f'{i/25:.2f}', fill=(120, 120, 120)); im.paste(t, (q % cols * (w + 2), q // cols * (h + 2)))
    im.save(OUT.parent / 'proto' / 'tmp-zoom.png')
def same_as_cur():
    """The body must stay pixel-identical to cur.py wherever only the old channels are used."""
    import cur, rig
    class Gx(clawd.G):
        def __init__(s, bg): s.a = np.empty((H, W, 3), np.float32); s.a[:] = bg
    cur.G, cur.N, cur.GY = Gx, W, GY; bad = 0; n = 0
    for clip in ('idle', 'walk', 'jump', 'emotion'):
        for i in range(0, rd(rig.DUR[clip] * 50), 5):
            p = rig.CLIPS[clip](i / 50); p.update(tear=None, heart=None, sparks=0)
            if p['front'] >= .5: continue
            q = dict(IDLE); q.update({k: v for k, v in p.items() if k in q}); b = geom(q); c = C(); legs(c, b); side_arm(c, b, -1); side_arm(c, b, 1); torso(c, b); face(c, b)
            d = np.abs(rgb(np.where(c.a < 0, 0x010203, c.a)).astype(int) - np.clip(cur.draw(p, clawd.hx(0x010203)), 0, 255).astype(int)).sum(); n += 1; bad += d > 0
    print('cur.py parity:', n - bad, 'of', n, 'poses identical')
if __name__ == '__main__':
    a = sys.argv[1:]
    if a[0] == 'parity': same_as_cur()
    elif len(a) >= 3 and a[1][0].isdigit(): zoom(a[0], float(a[1]), float(a[2]), step=int(a[3]) if len(a) > 3 else 1, bg=int(a[4]) if len(a) > 4 else 0, crop=(0, 0, 280, 240) if len(a) > 5 else (30, 40, 250, 236), k=1 if len(a) > 5 else 2, cols=8 if len(a) > 5 else 4)
    else: [gif(k) for k in (SC if a[0] == 'all' else a)]
