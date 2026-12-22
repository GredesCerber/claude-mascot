"""The other reforge scenes (second part). Same rules as scenes.py: keyframe tables + small prop drawers, pure functions of time.

    python scenes2.py game             GIF ../gif/s2-game.gif + sheet ../gif/check-s2-game.png
    python scenes2.py look game [a z step]   dense strip of real-size frames -> tmp-look.png

One-line stories (each with its own joke, rhythm and use of the body)
 16 game     jumps together with the hero on the screen; the third time it jumps itself and forgets to press
 21 plant    the sprout grows only while nobody is looking
 32 sleep    the alarm clock fights for attention and loses to a nightcap
 27 banner   the hand painted on the sign starts to wave by itself; high five
 17 lab      a drop from the flask comes alive and copies every gesture
 29 book     a scary chapter: hides behind the book, turns the page with one stretched hand
 15 plug     the cord is one step too short, because the pet is standing on it
 18 blocks   the tower falls over and lands as the same tower on the other side
 24 lock     looks into the keyhole, and somebody looks back
 23 pie      one polite slice, a look around, then the whole pie; as wide as the pie
 26 flag     no wind, no wind... then the pet itself flies from the pole
 20 servers  strokes the ill server; now all the others are "ill" too
 19 pipes    three leaks for two hands and a foot; the tap was above its head
 13 code     ten lines, a long look, backspace; one line is left and it is the right one
 37 leaf     cannot catch the leaf, gives up, the leaf comes by itself
 25 shield   brave under the hail, braces for the giant one: a feather
 31 sand     broke the cup, turned the hourglass over, time ran back
 22 mushroom a trampoline: higher, higher... gone; the cap comes back as a hat
 14 duck     explains the problem to a rubber duck; the duck nods when nobody is looking
 35 error    the OK button runs away from the hand
 36 check    paints a huge tick with the whole body and rides down it
 34 dizzy    a perfect pirouette, a bow, and the floor sways
 33 tangle   pulls the loose end of a tangled thought until it becomes "!"
 30 map      follows the map around itself: the cross is under its own feet
 38 talk     talks too much, and the bubble gets too heavy to hover
 39 dash     the body has stopped, the eyes arrive a moment later
 40 costume  a ghost scares itself in the mirror
 41 globe    a tiny pet on the globe is spinning a tiny globe
 28 scales   equal weights and they still sway; both shrug
"""
import sys, scenes as S
from scenes import *
from scenes import _bounce
# ---------------------------------------------------------------- NEW pose channels
IDLE.update(rot=0., pivx=0., pivy=0.,   # NEW turn of the whole pet, radians counter-clockwise, about (cx + pivx, body centre + pivy)
            turn=0.,                     # NEW yaw: the eyes slide round the box and are hidden behind it, radians
            ex=0., ey=0.,                # NEW eyes shifted off the body, px
            quake=0.,                    # NEW whole picture shifted down, px
            fat=1.)                      # NEW width of the body on its own, without squashing it
import inspect                              # scenes.py stays untouched: same geometry with the width factor added
exec(compile(inspect.getsource(S.geom).replace("30 * s ** -.55)", "30 * s ** -.55 * p['fat'])"), 'geom', 'exec')); S.geom = geom
MINE = []
def scene2(name, *a, **k): MINE.append(name); scene(name, *a, **k); SC[name]['name'] = name
def spin_layer(c, l, x0, y0, rot):
    """Paste layer l on c, turned about (x0, y0)."""
    ys, xs = np.nonzero(l.a >= 0)
    if not len(ys): return
    R = int(max(np.hypot(xs - x0, ys - y0))) + 2; yy, xx = np.mgrid[max(0, int(y0) - R):min(H, int(y0) + R), max(0, int(x0) - R):min(W, int(x0) + R)]
    u, v = xx + .5 - x0, yy + .5 - y0; cs, sn = cos(rot), sin(rot); a = np.floor(u * cs - v * sn + x0).astype(int); b = np.floor(u * sn + v * cs + y0).astype(int)
    ok = (a >= 0) & (a < W) & (b >= 0) & (b < H); m = np.full(a.shape, -1, np.int32); m[ok] = l.a[b[ok], a[ok]]; q = m >= 0; c.a[yy[q], xx[q]] = m[q]
def rspr(c, x, y, rows, pal, rot=0., **k):
    """A bitmap turned on the 1 px grid: thin shapes survive small angles."""
    if abs(rot) < .05: c.spr(x, y, rows, pal, **k)
    else: l = C(); l.spr(x, y, rows, pal, **k); spin_layer(c, l, x, y, rot)
def pivot(b): return b.cx + b.p['pivx'], b.yb - b.bh / 2 + b.p['pivy']
def spun(b, x, y):                       # where a point of the upright body is after the turn
    x0, y0 = pivot(b); r = b.p['rot']; u, v = x - x0, y - y0; return x0 + u * cos(r) + v * sin(r), y0 - u * sin(r) + v * cos(r)
def body(c, b, arms=True):
    p = b.p; l = C() if p['rot'] else c; legs(l, b); side_arm(l, b, -1); side_arm(l, b, 1); torso(l, b)
    if p['turn']:
        R = b.bw / 2; e = []
        for x, y in b.eyes: a = math.asin(clamp((x + 2.5 - b.cx) / R, -1, 1)) + p['turn']; e.append((rd(b.cx + R * .94 * sin(a) - 2.5), y) if cos(a) > .1 else (-99, y))
        b.eyes = e
    if p['ex'] or p['ey']: b.eyes = [(x + rd(p['ex']), y + rd(p['ey'])) for x, y in b.eyes]
    if not p.get('noface'): face(l, b)
    if p['rot']: arms and (front_arm(l, b, -1), front_arm(l, b, 1)); spin_layer(c, l, *pivot(b), p['rot'])
STEPS = dict(leaf=[(6.15, 6.68)], book=[(4.74, 5.12), (6.2, 6.62)], lab=[(.64, 1.02), (1.78, 2.12), (4.9, 5.5), (6.0, 6.6)], hourglass=[(2.6, 3.04), (5.5, 6.2)], mushroom=[(6.12, 6.7)], shield=[(6.0, 6.62)],
             flag=[(6.38, 6.72)], plant=[(2.2, 2.52), (6.4, 6.9)], servers=[(5.98, 6.32)])      # small walks: the feet step while x moves, so nothing slides
def steps(sc, t, p):
    for a, z in STEPS.get(sc.get('name'), ()):
        if a < t < z and p['lift'] < 2: p['feet'] = ((p['x'] - tr(a, sc['tracks']['x'])) / 20) % 1; p['gait'] = clamp(min(t - a, z - t) / .07); p['step'] = 7
def render(sc, t):
    p = pose(sc, t); steps(sc, t, p); b = geom(p); c = C(); f = lambda k: sc[k] and sc[k](c, t, p, b); f('back')
    if not p.get('hide'): body(c, b)
    f('mid')
    if not p.get('hide') and not p['rot']: front_arm(c, b, -1); front_arm(c, b, 1)
    f('front'); q = rd(p['quake'])
    if q: a = np.full((H, W), -1, np.int32); a[max(0, q):H + min(0, q)] = c.a[max(0, -q):H - max(0, q)]; c.a = a
    return c.a
S.render = render
def pin(p, sg, x, y, k=1.):
    """Put a side hand on the point (x, y): height and arm length follow, k blends in."""
    if k <= 0: return
    s = 'l' if sg < 0 else 'r'; b = geom(p); a = b.arm[sg]; p[f'h{s}y'] += (a[2] + 5 - y) / 15 * k; e = b.bx if sg < 0 else b.bx + b.bw; w = clamp((e - x) * -sg + 5, 8, 34); p[f'h{s}x'] += (.62 * sg - p[f'h{s}x']) * k; p[s + 'w'] += (w / 10 - p[s + 'w']) * k
def arm_(c, b, sg): (front_arm if b.arm[sg][3] else side_arm)(c, b, sg)
def paste(c, l, x0, y0, x1, y1): m = l.a[y0:y1, x0:x1]; q = m >= 0; c.a[y0:y1, x0:x1][q] = m[q]     # clip rectangle
def pop(t, a, z, d=.14): return tr(t, [(a, 0), (a + d, 1, 'back'), (z - d, 1), (z, 0, 'in')])
MINI = ["AAAAAAA", "AKAAAKA", "AAAAAAA", "DDDDDDD", "D.D.D.D"]; MINIP = dict(A=A, K=INK, D=D)
def look(name, a=0, z=None, step=3, crop=(20, 60, 270, 226), k=1, bg=0):
    sc = SC[name]; z = sc['dur'] if z is None else z; fr = list(range(rd(a * 25), rd(z * 25) + 1, step)); x0, y0, x1, y1 = crop; w, h = (x1 - x0) * k, (y1 - y0) * k; cols = max(1, 1540 // (w + 2))
    im = Image.new('RGB', (cols * (w + 2), -(-len(fr) // cols) * (h + 2)), (150, 150, 150))
    for q, i in enumerate(fr): m = render(sc, i / 25); m = rgb(np.where(m < 0, BG[bg], m))[y0:y1, x0:x1]; f = Image.fromarray(m.repeat(k, 0).repeat(k, 1)); ImageDraw.Draw(f).text((3, 1), f'{i/25:.2f}', fill=(130, 130, 130)); im.paste(f, (q % cols * (w + 2), q // cols * (h + 2)))
    im.save(OUT.parent / 'proto' / 'tmp-look.png'); print(im.size); check(name)
def save(name):
    gif(name)
    for a, b in ((f's-{name}.gif', f's2-{name}.gif'), (f'check-s-{name}.png', f'check-s2-{name}.png')): (OUT / a).replace(OUT / b)

# ================================================================ 16 video game
PAD = ["..XXXXX...XXXXX..", ".XLLLLLXXXLLLLLX.", "XLLWLLLLLLLLLRLLX", "XLWWWLLLLLLLGLRLX", "XLLWLLLXXXLLLGLLX", "XLLLLXX...XXLLLLX", "XLLLX.......XLLLX", ".XXX.........XXX."]
PADP = dict(X=0x5D6A80, L=0x8F9DB4, W=0xF3EDE4, R=0xE5405E, G=0xF2BC4B)
TVX = 214; G16 = dict(tv=[(.02, -230), (.44, 0, 'in'), (.52, -8, 'out'), (.6, 0, 'in'), (5.98, 0), (6.08, 4, 'out'), (6.36, -230, 'in')],
          hop=[(1.62, 2.04, 13), (2.4, 2.86, 18)], boxes=[(1.83, 8), (2.63, 14), (3.5, 22)])
def tv(c, t):
    y = GY + tr(t, G16['tv'])
    if y < 10: return
    c.r(TVX - 26, y - 4, 52, 4, CASED); c.r(TVX - 6, y - 12, 12, 8, CASED); X, Y = TVX - 46, rd(y - 82)
    c.r(X, Y, 92, 70, CASE); c.r(X, Y, 92, 4, CASEL); c.r(X, Y + 66, 92, 4, CASED); X += 6; Y += 8; w, h = 80, 54; c.r(X, Y, w, h, 0x22304A)
    on = tr(t, [(1.0, 0), (1.12, 1, 'out'), (5.72, 1), (5.84, 0)])
    if on <= 0: return
    if on < 1: hh = rd(h * on / 4) * 4 + 2; c.r(X, Y + h / 2 - hh / 2, w, hh, 0xDDF3F7); return
    l = C(); dead = t > 3.5; fl = dead and t < 3.86 and int((t - 3.5) * 14) % 2 == 0; sky, gr = (0x7A2740, 0xE5405E) if fl else (0x2B4A78, 0x57B560) if not dead else (0x3A3550, 0x8A7F96); l.r(X, Y, w, h, sky); q = min(t, 3.5) * 44; fy = Y + h - 8
    for k in range(5): l.r(X + (k * 27 - q * .3) % (w + 20) - 14, Y + 8 + 7 * (k % 3), 12, 2, 0x4A6EA4 if not dead else 0x55506E)
    l.r(X, fy, w, 8, gr)
    for k in range(9): l.r(X + (k * 12 - q) % (w + 12) - 8, fy + 2, 4, 2, sky)
    for t0, hh in G16['boxes']: l.r(X + 24 + (t0 * 44 - q) - 5, fy - hh, 10, hh, 0xF2BC4B); l.r(X + 24 + (t0 * 44 - q) - 5, fy - hh, 10, 2, 0xFFF3C4)
    hx, hy = X + 17, fy - 10 - sum(hh * bump(t, a, z) * 1.35 for a, z, hh in G16['hop']); 
    if not dead: l.spr(hx, rd(hy / 2) * 2 + 5, MINI, MINIP)
    else: u = t - 3.5; v = clamp(u / .5); l.spr(hx - 6 * v, fy - 5 - 26 * v * (1 - v) * 4 * .6 - 10 * bump(t, 5.02, 5.28), MINI, MINIP, rot=pi * EASE['out'](v))
    for k in range(3): l.spr(X + 10 + 12 * k, Y + 7, TINY, dict(X=0xE5405E if k < (2 if dead else 3) else 0x4A3A55))
    paste(c, l, X, max(0, Y), X + w, max(0, Y + h))
def g16_pose(t, p):
    p['lift'] = 12 * bump(t, .28, .52) + 11 * bump(t, 1.62, 2.04) + 17 * bump(t, 2.4, 2.86) + 30 * bump(t, 3.28, 3.8) + 10 * bump(t, 6.08, 6.34)
    if 3.02 < t < 3.24: p['x'] += .9 * sin(t * 75)
    p['tuck'] = 1 if p['lift'] > 2 else 0
def g16_pad(c, t, b):
    k = tr(t, [(.62, 0), (.95, 1, 'back'), (5.7, 1), (5.95, 0)]); x0, y0 = b.hr; x = x0 + 4 + (b.cx - x0 - 4) * k; y = y0 + (b.yb - 9 - y0) * k - 8 * sin(pi * k) + 4 * bump(t, 4.86, 5.0); c.spr(x, y, PAD, PADP, col=(lambda q: b.off(q)) if k > .9 else None)
def g16_back(c, t, p, b):
    tv(c, t)
    if .6 < t < .72 or 5.86 < t < 5.95: g16_pad(c, t, b)
def g16_mid(c, t, p, b):
    if .72 <= t <= 5.86: g16_pad(c, t, b)
def g16_front(c, t, p, b):
    dust(c, TVX, GY, (t - .44) / .4, 50, 8); dust(c, b.cx, GY, (t - 3.8) / .35, 34, 6)
    u = (t - 5.0) / .3
    if 0 < u < 1:                                                     # one lonely click
        for k in range(3): a = -.3 + k * .6; r = 34 + 8 * EASE['out'](u); c.line(b.cx + 10 + r * cos(a), b.yb - 10 - r * sin(a), b.cx + 10 + (r + 6) * cos(a), b.yb - 10 - (r + 6) * sin(a), 0xF2BC4B, 2)
scene2('game', 'Видеоигра', 'прыгнул сам, а кнопку забыл', 6.9, dict(
    x=[(.24, 0), (.52, -40, 'out'), (6.06, -40), (6.34, 0, 'lin')],
    sq=[(.1, 1), (.24, .84), (.32, 1.1, 'out'), (.52, 1), (.57, .84, 'out'), (.75, 1.02), (.9, 1), (1.4, 1), (1.58, .86), (1.7, 1.08, 'out'), (2.0, 1), (2.08, .84, 'out'), (2.22, .97), (2.37, .8), (2.48, 1.12, 'out'), (2.8, 1), (2.9, .82, 'out'), (3.05, .9), (3.25, .68), (3.38, 1.16, 'out'), (3.76, 1), (3.84, .76, 'out'), (4.0, 1.06, 'back'), (4.2, 1.04), (4.32, 1.08), (4.5, .98), (4.84, 1), (4.96, .93), (5.1, 1), (5.4, 1.02), (5.62, .9), (5.9, .96), (6.05, .86), (6.14, 1.08, 'out'), (6.34, 1), (6.4, .86, 'out'), (6.55, 1)],
    lean=[(.2, 0), (.34, -.12), (.6, 0), (1.3, .04), (1.6, -.04), (1.85, .13), (2.1, .02), (2.38, -.06), (2.64, .15), (2.92, .05), (3.24, -.1), (3.5, .2), (3.82, 0), (4.05, 0), (4.3, .1), (4.45, .03), (4.75, .06), (5.1, .02), (5.55, 0), (6.1, .1), (6.36, 0)],
    spread=[(2.95, 0), (3.2, 5), (3.3, 0)],
    lin=[(.8, 0), (.95, 17), (5.62, 17), (5.76, 0)], rin=[(.86, 0), (.97, 17), (5.66, 17), (5.76, 0)],
    hly=[(.24, -.55), (.36, .5, 'out'), (.6, -.55), (.95, -1.05), (1.6, -1.05), (1.7, -.8), (2.0, -1.05), (2.4, -1.05), (2.5, -.7), (2.86, -1.05), (3.28, -1.1), (3.42, -.35, 'out'), (3.8, -1.05), (5.6, -1.05), (5.8, -.55)],
    hry=[(.24, -.55), (.36, .5, 'out'), (.6, -.75), (.95, -1.05), (1.6, -1.05), (1.7, -.8), (2.0, -1.05), (2.4, -1.05), (2.5, -.7), (2.86, -1.05), (3.28, -1.1), (3.42, -.35, 'out'), (3.8, -1.05), (4.82, -1.05), (4.92, -.6), (5.0, -1.25, 'in'), (5.2, -1.05), (5.66, -1.05), (5.9, -.8), (6.1, .2, 'out'), (6.36, -.55)],
    rw=[(.54, 1), (.64, .3), (.72, .3), (.86, 1), (5.7, 1), (5.88, .3), (5.98, .3), (6.1, 1)],
    lookx=[(.06, 0), (.2, .9), (.4, 1), (3.8, 1), (4.04, .5), (4.18, 1, 'out'), (4.46, 1), (4.56, 0), (4.8, 0), (4.9, .2), (5.02, 1, 'out'), (5.6, 1), (5.75, .5), (6.1, .8), (6.45, 0)],
    looky=[(0, 0), (.08, 1.2), (.24, 1.2), (.44, 0), (1.1, .3), (3.3, .3), (3.84, 0), (4.46, .3), (4.56, -1.1), (4.88, -1.1), (5.02, .2), (5.6, 0), (6.1, .8), (6.32, 1.2), (6.5, 0)],
    open=[(1.02, 1), (1.1, 1.25), (1.4, 1.1), (4.12, 1), (4.2, 1.35, 'out'), (4.5, 1.3), (4.58, 1), (5.3, 1)],
    eye=[(0, 'dot'), (2.98, 'angry'), (3.3, 'squeeze'), (3.84, 'happy'), (4.12, 'dot'), (5.36, 'flat'), (6.02, 'dot')],
    br=[(2.9, 1), (3.0, 0), (4.0, 0), (5.2, 1)]),
    blinks=(.78, 4.7, 5.62, 6.7), pose=g16_pose, back=g16_back, mid=g16_mid, front=g16_front)

# ================================================================ 21 growing a plant
CAN = ["...HHHHHH.......", "..HH....HH......", "..H......H....SS", ".BBBBBBBBB...SS.", ".BLLBBBBBB..SS..", ".BLBBBBBBBBSS...", ".BBBBBBBBBSS....", ".BBBBBBBBB......", ".DDDDDDDDD......"]
CANP = dict(H=0x3F6E96, B=0x5C9CC8, L=0xA9D8F0, D=0x3F6E96, S=0x3F6E96)
LEAF = ["..GGGG..", ".GLLGGGG", "GLLGGGGG", "GGGGGGG.", "DDDDD..."]; GREEN = dict(G=0x57B560, L=0x9BE08F, D=0x2F7A45)
PX = 208; G21 = dict(h=[(2.92, 0), (3.06, 13, 'back'), (3.84, 13), (4.02, 46, 'back'), (4.74, 46), (5.2, 118, 'back'), (6.5, 118), (6.62, 124), (6.74, 0, 'in')], leaf=[(2.94, 0), (3.08, .5, 'back'), (3.86, .5), (4.04, .9, 'back'), (4.76, .9), (5.1, 1.25)],
                     head=[(4.9, 0), (5.24, 1, 'back')], bend=[(4.74, 0), (5.3, 14), (5.42, 14), (5.72, 58, 'back'), (6.5, 56), (6.7, 0)])
def sunflower(c, x, y, k, t):
    if k < .1: return
    r = 19 * k
    for i in range(10): a = i * tau / 10 + .12 * sin(t * 3); c.disc(x + r * cos(a), y + r * sin(a), 6.5 * k, 0xF6B23C if i % 2 else 0xFFD24A)
    c.disc(x, y, r * .82, 0x7A4A2C); c.disc(x, y, r * .6, 0xB98552)
    if k > .9:
        for q in (-1, 1): c.r(x + 7 * q - 6, y - 3, 4, 8, INK)        # it has the same eyes and looks back
def g21_plant(c, t):
    h = tr(t, G21['h']); m = tr(t, [(.86, 0), (.98, 1, 'back'), (6.72, 1), (6.84, 0)]); bd = tr(t, G21['bend'])
    for i in range(3): c.disc(PX - 8 + 8 * i, GY - 2 * m, (5, 7, 5)[i] * m, 0x8A5C3C, .7)
    if h < 3: return
    f = lambda u: (PX - bd * u * u + 2 * sin(t * 2.2 + u * 2) * u, GY - 4 - h * u * (1 - .12 * bd / 58 * u)); n = int(h / 2) + 1
    for i in range(n): x, y = f(i / n); c.r(rd(x / 2) * 2 - 2, rd(y / 2) * 2, 4, 4, 0x3F9A50)
    k = tr(t, G21['leaf']); hd = tr(t, G21['head'])
    for u, sg in ((.95, 1), (.95, -1)) if h < 60 else ((.3, 1), (.42, -1), (.62, 1)): x, y = f(u); c.spr(x + sg * 2, y, LEAF, GREEN, ax=0 if sg > 0 else 8, ay=4, sx=k, sy=k, flip=sg < 0, rot=.25 * sg)
    sunflower(c, *f(1), hd, t)
def g21_can(c, t, b): hx, hy = b.hr; c.spr(hx + 8, hy, CAN, CANP, ax=5, ay=1, sx=1.4, sy=1.4, rot=tr(t, [(1.4, 0), (1.56, -.62, 'back'), (2.05, -.62), (2.2, 0)]))
def g21_back(c, t, p, b):
    if 1.06 < t < 1.24 or 2.34 < t < 2.46: g21_can(c, t, b)
def g21_front(c, t, p, b):
    g21_plant(c, t); u = frac(t, .5, .86)
    if .3 < t < .86: hx, hy = b.hr; c.spr(hx + 4 + (PX - hx - 4) * u, hy - 5 + (GY - 4 - hy + 5) * u - 150 * u * (1 - u), ["SS.", "SSS", ".SS"], dict(S=0x7A4A2C)); t < .5 and side_arm(c, b, 1)
    if 1.24 <= t <= 2.34: g21_can(c, t, b); side_arm(c, b, 1)
    for i in range(16):
        u = (t - 1.54 - i * .034) / .26; x0 = 205 + 5 * hsh(i)
        if 0 < u < 1: c.r(x0 + 3 * u, 187 + 26 * u * u, 2, 4, 0x5CB4E6 if i % 3 else 0xA9D8F0)
    dust(c, PX, GY, (t - .84) / .3, 14, 4, (0x8A5C3C, 0x6F4A30))
    for t0 in (2.94, 3.86, 4.86): u = (t - t0) / .3; dust(c, PX, GY, u, 18, 5, (0x8A5C3C, 0x6F4A30))
    dust(c, PX, GY, (t - 6.72) / .3, 26, 7, (0x8A5C3C, 0x6F4A30))
    for i in range(2): u = (t - 5.8 - .22 * i) / .7; 0 < u < 1 and c.spr(b.cx - 34 - 12 * i + 5 * sin(u * 6), b.top - 2 - 34 * u, TINY, dict(X=0xE5405E if i else 0xF58AA0))
    c.spr(b.cx + 44, 140, QM, dict(X=0xF2A93B), sx=pop(t, 3.28, 3.66), sy=pop(t, 3.28, 3.66)) if 3.28 < t < 3.66 else 0
scene2('plant', 'Росток', 'растёт, только когда не смотришь', 7.0, dict(
    sq=[(.1, 1), (.3, .94), (.5, 1.04), (.7, 1), (1.3, 1), (1.55, .97), (2.2, 1), (2.6, .9), (2.8, .92), (2.9, 1), (3.2, .96), (3.6, .93), (3.72, 1), (4.05, 1), (4.14, 1.12, 'out'), (4.4, 1.05), (4.55, .9), (5.15, .88), (5.3, 1.04, 'back'), (5.5, .94), (5.7, .86), (5.86, .92), (6.5, 1), (6.95, 1)],
    x=[(2.2, 0), (2.5, -8), (6.4, -8), (6.9, 0)],
    lean=[(.1, 0), (.32, -.1), (.5, .1, 'in'), (.75, 0), (1.35, 0), (1.55, .09), (2.1, .09), (2.3, 0), (2.6, .2), (2.84, .2), (2.94, -.12, 'out'), (3.1, -.1), (3.24, .14, 'back'), (3.66, .19), (3.78, -.16, 'out'), (3.96, -.14), (4.1, .04, 'back'), (4.4, 0), (5.2, 0), (5.35, -.06), (5.7, -.09), (6.4, 0)],
    hry=[(.1, -.55), (.3, -.8), (.5, .5, 'in'), (.7, .2), (.95, -.55), (1.05, -.8), (1.3, .5, 'back'), (2.2, .5), (2.4, -.7), (2.6, -.55), (3.2, -.55), (4.05, -.5), (4.14, .4, 'out'), (4.4, -.2), (4.56, -.08), (5.12, -.08), (5.24, .3), (5.6, -.4), (6.6, -.55)],
    hly=[(.5, -.55), (4.05, -.5), (4.14, .4, 'out'), (4.4, -.2), (4.56, -.08), (5.12, -.08), (5.24, .3), (5.6, -.4), (6.6, -.55)],
    lin=[(4.38, 0), (4.54, 23), (5.12, 23), (5.24, 0)], rin=[(4.38, 0), (4.54, 23), (4.86, 23), (4.92, 18), (5.02, 18), (5.06, 23), (5.12, 23), (5.24, 0)],
    rw=[(.05, 1), (.18, .3), (.34, 1, 'back'), (.95, 1), (1.08, .3), (1.16, .3), (1.32, 1.3, 'back'), (2.2, 1.3), (2.38, .3), (2.46, .3), (2.6, 1)],
    lookx=[(.05, 0), (.15, .7), (.5, .9), (2.84, 1.1), (2.92, -1.1, 'out'), (3.12, -1.1), (3.2, 1.1, 'out'), (3.68, 1.1), (3.76, -1.1, 'out'), (4.0, -1.1), (4.08, 1.1, 'out'), (4.4, 1), (4.56, 0), (5.2, 0), (5.3, .9), (5.6, .5), (5.75, .2), (6.6, .2), (6.95, 0)],
    looky=[(.5, 0), (.68, 1), (.86, -.6), (2.2, -.7), (2.84, -1), (2.9, .3), (3.12, .3), (3.2, -.8), (3.68, -.8), (3.76, .3), (4.0, .3), (4.08, .2), (4.4, .2), (5.2, 0), (5.32, 1.2, 'out'), (5.8, 1.3), (6.5, 1.2), (6.8, -.4), (7.0, 0)],
    open=[(4.04, 1), (4.12, 1.35, 'out'), (4.4, 1.3), (4.5, 1), (5.2, 1), (5.3, 1.35, 'out'), (5.6, 1.3), (5.8, 1), (6.74, 1), (6.8, 1.3), (6.95, 1)],
    eye=[(0, 'dot'), (3.42, 'flat'), (3.74, 'dot'), (4.5, 'squeeze'), (5.18, 'dot'), (5.86, 'happy'), (6.76, 'dot')]),
    blinks=(1.0, 2.4, 2.68, 6.9), back=g21_back, front=g21_front)

# ================================================================ 32 sound sleep
NCAP = ["...........PPPPPPP............", "........PPPPPPPPPPPPP.........", "......PPLLPPPPPPPPPPPPPP......", ".....PLLPPPPPPPPPPPPPPPPPP....", "....PPLPPPPPPPPPPPDDPPPPPPPP..", "....PPPPPPPPPPPPPPPP.DDPPPPPP.", "...PPPPPPPPPPPPPPPPPP...DPPPP.", "...PPPPPPPPPPPPPPPPPP....YYYY.", "..WWWWWWWWWWWWWWWWWWWW..YYYYYY", "..WWWWWWWWWWWWWWWWWWWW..YYYYYY", "..WWWWWWWWWWWWWWWWWWWW...YYYY."]
NCAPP = dict(P=0x5B6FC4, L=0x93A5E8, D=0x45569E, W=0xAAB8F0, Y=0xF2BC4B)
KX = 208; G32 = dict(cx=[(2.0, 310), (2.75, KX, 'lin'), (5.95, KX), (6.55, 330, 'lin')], cap=[(4.12, 0), (4.6, 1)], fly=[(5.98, 0), (6.4, 1, 'in')])
def g32_clock(c, t):
    x = tr(t, G32['cx'])
    if x > 296: return
    walkk = t < 2.75 or t > 5.95; ring = 2.95 < t < 4.6; soft = tr(t, [(4.6, 1), (5.1, 0)]) if 4.6 <= t < 5.1 else 0; y = GY - 19 - (abs(sin(t * 13)) * 8 if walkk else 0) - (rd(3 * abs(sin(t * 38))) if ring else 0); x += 2.5 * sin(t * 90) * (ring + .6 * soft); a = .12 * sin(t * 45) * ring; dz = 1 if 5.1 < t < 5.95 else 0; y += dz * 1.5 * sin(t * 4)
    for sg in (-1, 1): c.line(x + 8 * sg, y + 12, x + (11 + (2 * sin(t * 13) if walkk else 0)) * sg, y + 18, 0xB2324A, 4); c.disc(x + 11 * sg + 6 * a, y - 14 - 2 * a * sg * 6, 6, 0xF2BC4B)
    ring and c.r(x - 2 + 7 * sin(t * 60), y - 21, 4, 5, 0x7C889B); c.disc(x, y, 17, SASH); c.disc(x, y, 13, 0xF6F1E7)
    if dz or t > 4.62: [c.r(x + 5 * sg - 3 + (0 if dz else 1), y - (1 if dz else 4), 6 if dz else 4, 2 if dz else 8, INK) for sg in (-1, 1)]     # covered: it dozes off too
    else: c.line(x, y, x, y - 8, INK, 2); c.line(x, y, x + 6, y + 2, INK, 2); c.r(x - 1, y - 1, 2, 2, SASH)
    if ring:
        for sg in (-1, 1):
            for k in range(3): r = 24 + 6 * k + 6 * ((t * 5) % 1); c.line(x + sg * r * .8, y - 8 - r * .55, x + sg * (r + 3) * .8 + 2 * sg, y - 1 - r * .55, 0xF2A93B, 2)
def g32_cap(c, t, b):
    if t < .3: return
    if t < 4.12: y = b.top + 4 + rd(tr(t, [(.3, -190), (.66, 0, 'in'), (.72, -7, 'out'), (.8, 0, 'in')])); c.spr(b.cx - 6, y, NCAP, NCAPP, ax=12, ay=11, col=lambda q: b.off(q) - b.off(b.cx)); return
    u = tr(t, G32['cap']); x = b.cx - 6 + (tr(t, G32['cx']) - b.cx + 6) * u; y = b.top + 4 + (GY - 26 - b.top - 4) * u - 26 * sin(pi * u); sh = 1.6 * sin(t * 90) * tr(t, [(4.6, 1), (5.1, 0)]) * (t > 4.6)
    if t > 5.98: v = tr(t, G32['fly']); c.spr(KX - 4 - 20 * v, GY - 26 - 260 * v, NCAP, NCAPP, ax=12, ay=11, rot=2 * v); return
    c.spr(x + sh, y + (1.5 * sin(t * 4) if t > 5.1 else 0) - 5 * bump(t, 4.6, 4.75), NCAP, NCAPP, ax=12, ay=11, rot=-.25 * sin(pi * u))
def g32_breath(t): return .5 - .5 * cos(tau * (t - 1.3) / 1.5)
def bubble(c, x, y, r):
    if r > 1: c.disc(x, y, r, 0x6DB9E4); r > 4 and c.disc(x, y, r - 2, 0xD5ECF5); r > 6 and c.r(x - r * .5, y - r * .6, 4, 2, 0xFFFFFF)
def g32_pose(t, p):
    if 1.3 < t < 6.0: q = g32_breath(t); p['sq'] += .07 * (q - .5); p['br'] = 0; p['looky'] = -.3 + .3 * q
    if 2.95 < t < 4.6: p['x'] += .7 * sin(t * 90)
    if 4.0 < t < 4.62: u = tr(t, G32['cap']); k = tr(t, [(4.0, 0), (4.12, 1), (4.56, 1), (4.62, 0)]); pin(p, 1, 170 + (KX - 184) * u, 158 + 26 * u - 26 * sin(pi * u) * .6, k)
def g32_front(c, t, p, b):
    g32_clock(c, t); g32_cap(c, t, b); 4.05 < t < 4.7 and side_arm(c, b, 1)
    if 1.3 < t < 5.94: r = (3 + 8.5 * g32_breath(t)) * tr(t, [(1.3, 0), (1.9, 1)]); bubble(c, b.cx + r * .5, b.eyes[1][1] + 17 - r * .4, r)
    if 5.94 < t < 6.12: u = (t - 5.94) / .18; [c.line(b.cx + 14 + (9 + 8 * u) * cos(a), b.top + 20 - (9 + 8 * u) * sin(a), b.cx + 14 + (13 + 8 * u) * cos(a), b.top + 20 - (13 + 8 * u) * sin(a), 0x6DB9E4, 2) for a in [i * tau / 6 for i in range(6)]]
    if 5.1 < t < 5.94: r = 2 + 4 * (.5 - .5 * cos(tau * (t - 5.1) / .84)); bubble(c, KX + 14 + r * .5, GY - 14, r)
scene2('sleep', 'Крепкий сон', 'будильник сдался первым', 7.0, dict(
    sq=[(.05, 1), (.3, 1.14), (.5, 1.16), (.66, 1.02), (.72, .84, 'out'), (.9, 1), (1.3, .84), (5.9, .84), (5.98, 1.14, 'out'), (6.2, 1.04), (6.5, 1)],
    crouch=[(.9, 0), (1.3, 9, 'io'), (5.9, 9), (5.98, 0)], spread=[(.9, 0), (1.3, 6), (5.9, 6), (6.0, 0)],
    lean=[(.05, 0), (.3, -.06), (.6, .04), (.9, 0), (1.05, .06), (1.35, -.05), (4.0, -.05), (4.3, .02), (4.6, .1), (4.9, -.05), (5.9, -.05), (6.0, .04), (6.3, 0)],
    hly=[(.05, -.55), (.3, 1.0), (.52, 1.1), (.66, -.2), (.9, -.55), (1.3, -.9), (5.9, -.9), (6.0, .3, 'out'), (6.35, -.55)], hry=[(.05, -.55), (.3, 1.0), (.52, 1.1), (.66, -.2), (.9, -.55), (1.3, -.9), (4.62, -.6), (4.9, -.9), (5.9, -.9), (6.0, .3, 'out'), (6.35, -.55)],
    lookx=[(5.96, 0), (6.04, 1.1), (6.6, 1.1), (6.8, 0)], looky=[(5.94, 0), (6.05, 0), (6.6, .1), (6.8, 0)],
    open=[(.8, 1), (1.0, .55), (1.1, .7), (1.28, 0), (5.92, 0), (5.98, 1.35, 'out'), (6.4, 1.2), (6.6, 1)],
    eye=[(0, 'dot'), (.18, 'squeeze'), (.6, 'dot')]),
    blinks=(6.72,), pose=g32_pose, front=g32_front)

# ================================================================ 27 welcome sign
PALM = ["....YY.YY.....", ".YY.YY.YY.YY..", ".YY.YY.YY.YY..", ".YY.YY.YY.YY..", ".YY.YY.YY.YY..", ".YYYYYYYYYY...", ".YYYYYYYYYY.YY", ".YYYYYYYYYYYYY", ".YYYYYYYYYYYY.", "..YYYYYYYYYY..", "...YYYYYYYY...", "....YYYYYY...."]
SX = 214; G27 = dict(up=[(.28, 0), (.6, 1, 'back')], y=[(.56, 0), (.68, -12, 'out'), (.8, 6, 'in'), (5.3, 6), (5.4, 0, 'out'), (5.72, 130, 'in')],
                     a=[(.8, 0), (.84, .1, 'out'), (1.2, 0, 'el'), (4.18, 0), (4.4, -.12), (4.56, .34, 'in'), (4.72, .26), (5.1, 0, 'back')],
                     hand=[(2.62, 0), (2.8, .16), (3.0, 0), (3.12, .5), (3.32, -.4), (3.52, .5), (3.72, -.4), (3.92, .4), (4.15, 0), (5.02, 0), (5.12, .45), (5.24, -.35), (5.36, .45), (5.48, -.35), (5.6, .3)])
def g27_sign(c, t, b):
    u = tr(t, G27['up']); hx, hy = b.hr; x = 146 + (SX - 146) * u; y = GY + tr(t, G27['y']) + 62 * (1 - u); a = tr(t, G27['a']) - (1 - u) * .3; l = C(); k = 74
    q = lambda r, s=0: (x - r * sin(a) + s * cos(a), y - r * cos(a) - s * sin(a))
    l.line(*q(-4), *q(k - 18), 0xA9784A, 6); m = C(); X, Y = rd(x), rd(y - k); m.r(X - 27, Y - 24, 54, 48, 0x2A8A74); m.r(X - 25, Y - 22, 50, 44, 0x3BAF93); m.r(X - 25, Y - 22, 50, 2, 0x7FDcc4); spin_layer(l, m, X, y, a) if abs(a) > .02 else paste(l, m, 0, 0, W, H)
    big = tr(t, [(4.4, 1), (4.56, 1.25), (4.8, 1, 'back')]); rspr(l, *q(k - 13), PALM, dict(Y=0xFFF0D2), rot=a + tr(t, G27['hand']), ay=12, sx=big, sy=big); y2 = min(H, GY); paste(c, l, 0, 0, W, y2)
def g27_pose(t, p):
    p['lift'] = 8 * bump(t, .8, .96) + 9 * bump(t, 4.72, 4.95)
    if t < .8: x = tr(t, [(.36, 176), (.56, 190)]); pin(p, 1, x, 170 + tr(t, G27['y']) * .8, tr(t, [(.42, 0), (.54, 1), (.78, 1), (.84, 0)]))
def g27_back(c, t, p, b):
    if .28 < t < .44: g27_sign(c, t, b)
def g27_front(c, t, p, b):
    if .44 <= t < 5.74: g27_sign(c, t, b); (t < .86 or 4.3 < t < 4.8) and side_arm(c, b, 1)
    dust(c, SX, GY, (t - .8) / .3, 20, 6); dust(c, SX, GY, (t - 5.42) / .4, 18, 6)
    if 4.56 < t < 4.72: burst(c, 190, 146, 15 if t > 4.6 else 20, 8, (0xF2BC4B, 0xFFE07A, 0xFFF6CF))
    u = (t - 2.3) / .5; puff(c, b.cx - 38, b.top + 26 , u, 7, 4, 4)
WV = lambda a, n, T=.2, hi=1.25, lo=.45: [(a + T * k, hi if k % 2 == 0 else lo) for k in range(n)]
scene2('banner', 'Табличка', 'устал махать — рисунок помог', 6.3, dict(
    sq=[(.1, 1), (.34, .9), (.56, 1.06), (.7, 1.08), (.8, .84, 'in'), (1.0, 1.03), (1.2, 1), (2.0, .98), (2.34, .86), (2.95, .87), (3.3, 1.06, 'back'), (3.7, 1), (4.4, .9), (4.56, 1.1, 'out'), (4.7, .92), (4.8, 1.06), (5.0, .94), (5.2, 1), (6.0, 1)],
    lean=[(.1, 0), (.34, -.1), (.58, .1), (.8, .05), (1.0, 0), (1.1, -.07), (1.3, .05), (1.5, -.07), (1.7, .05), (1.9, -.06), (2.2, 0), (2.4, .06), (2.95, .05), (3.2, -.12, 'back'), (3.6, -.04), (4.1, 0), (4.4, -.12), (4.56, .1, 'in'), (4.8, 0), (5.6, 0)],
    hly=[(.98, -.55)] + WV(1.14, 5) + [(2.14, .3), (2.4, -1), (3.0, -1), (3.2, .3, 'out'), (3.6, -.3), (4.0, -.55), (4.56, -.7), (4.72, .4), (4.95, .3), (5.1, -.55)],
    hlx=[(1.0, -.62), (1.14, -.7), (1.34, -1.0), (1.54, -.7), (1.74, -1.0), (1.94, -.7), (2.2, -.62)],
    hry=[(.1, -.55), (.34, -.8), (.8, -.55), (2.2, -.55), (2.4, -.9), (3.0, -.9), (3.2, .1, 'out'), (3.6, -.55), (4.16, -.55), (4.4, -.6), (4.56, 1.6, 'in'), (4.72, 1.2)] + WV(5.0, 5, .13, 1.3, .6) + [(5.75, .6), (6.0, -.55)],
    hrx=[(4.4, .62), (4.56, 1.05), (4.72, .8), (5.6, .8), (5.9, .62)],
    rw=[(.1, 1), (.28, .3), (.4, .3), (.52, 1)],
    lookx=[(.15, 0), (.3, .8), (.95, .8), (1.05, 0), (2.0, 0), (2.1, -1), (2.24, -1), (2.36, 0), (2.9, 0), (3.02, 1.1, 'out'), (5.6, 1), (5.9, 0)],
    looky=[(.45, 0), (.6, .8), (.9, .3), (1.05, 0), (2.36, -.8), (2.9, -.8), (3.02, 1.0, 'out'), (4.7, 1), (5.4, .9), (5.65, -.8), (5.8, -.8), (6.0, 0)],
    open=[(2.2, 1), (2.4, .6), (2.9, .6), (3.0, 1.35, 'out'), (3.5, 1.35), (3.7, 1)],
    eye=[(0, 'dot'), (1.08, 'happy'), (1.98, 'dot'), (3.78, 'happy'), (4.4, 'dot'), (4.56, 'squeeze'), (4.72, 'happy'), (5.6, 'dot')]),
    blinks=(.9, 2.62, 6.1), pose=g27_pose, back=g27_back, front=g27_front)

# ================================================================ 17 laboratory
def flask(c, x, y, lev, col, hi, rot=0., eyes=None, cork=None, t=0., bub=0.):
    """Conical flask, (x, y) = middle of the bottom."""
    l = C(); X, Y = rd(x), rd(y); hw = lambda j: 6 if j > 30 else 6 + rd((30 - j) * .5 / 2) * 2       # j px above the bottom
    for j in range(0, 46, 2):
        w = hw(j); l.r(X - w, Y - j - 2, 2 * w, 2, 0x8CA3BF); 
        if j >= 2: l.r(X - w + 2, Y - j - 2, 2 * w - 4, 2, (hi if lev - 2 <= j < lev else col) if j < lev else 0xDCE8F0)
    l.r(X - 9, Y - 48, 18, 4, 0x8CA3BF); l.r(X - hw(12) + 6, Y - 22, 2, 10, 0xFFFFFF)
    for k in range(int(bub)): u = (t * 1.6 + k * .37) % 1; l.r(X - 10 + 20 * hsh(k), Y - 4 - u * (lev - 6), 4, 4, hi)
    if cork is not None: l.r(X - 6, Y - 48 - 6 * cork, 12, 8, 0xB98552); l.r(X - 6, Y - 48 - 6 * cork, 12, 2, 0xD9A873)
    if eyes is not None: [l.r(X + 6 * sg - 2 + eyes[0], Y - 16 - (4 if eyes[1] else 0), 4, 8 if eyes[1] else 2, INK) for sg in (-1, 1)]
    spin_layer(c, l, x, y, rot) if abs(rot) > .02 else paste(c, l, 0, 0, W, H)
SLM, SLMH, SLMD = 0x6CC24A, 0xB4EC8C, 0x47902F
def blob(c, x, y, h, w, lean=0., arm=0., look_=0., open_=1., eye='dot'):
    h *= 1.25; w *= 1.2; n = max(1, int(h / 2))
    for j in range(n):
        v = j / n; q = max(2, rd(w * math.sqrt(max(0, 1 - max(0, (v - .35) / .65) ** 2)) / 2) * 2); xx = rd((x + lean * v * 22) / 2) * 2; c.r(xx - q, y - 2 * j - 2, 2 * q, 2, SLMD if j < 2 else SLM); j == n - 3 and c.r(xx - q + 4, y - 2 * j - 2, 6, 2, SLMH)
    if arm: X = x + lean * 8 - w; c.r(X - 6, y - h * .5 - 10 * arm, 8, 6 + 6 * arm, SLM); c.r(X - 8, y - h * .5 - 10 * arm - 4, 8, 8, SLM)
    ey = y - h * .62
    for sg in (-1, 1):
        X = rd(x + lean * 14 + 6 * sg + look_ * 3); 
        if eye == 'happy': c.r(X - 3, ey + 2, 2, 2, INK); c.r(X - 1, ey, 2, 2, INK); c.r(X + 1, ey + 2, 2, 2, INK)
        else: hh = max(2, rd(8 * open_)); c.r(X - 2, ey + 4 - hh / 2, 4, hh, INK)
FX, BX = 190, 240
G17 = dict(sw=[(1.04, 0), (1.28, -1.95, 'back'), (1.7, -2.0), (1.88, 0)])
def g17_place(t, b):
    hx, hy = b.hr; u = tr(t, [(.24, 0), (.5, 1, 'out')]); d = tr(t, [(.5, 0), (.66, 1, 'in')]); e = tr(t, [(6.0, 0), (6.14, 1), (6.4, 2, 'in')])
    if t > 6: return FX + (hx + 12 - FX) * min(1, e) - 46 * max(0, e - 1), GY - 14 * min(1, e)
    x = 150 + (hx + 14 - 150) * u; y = 204 - 6 * sin(pi * u); return x + (FX - x) * d, y + (GY - y) * d
def g17_flask(c, t, b):
    x, y = g17_place(t, b); k = tr(t, [(1.44, 0), (1.72, 1)]); wild = tr(t, [(1.75, 0), (2.1, 1), (2.18, 0)]); inn = t > 5.42; lev = tr(t, [(1.3, 14), (1.72, 18), (2.12, 24), (2.18, 6, 'out'), (5.4, 6), (5.48, 24, 'out'), (5.7, 20, 'back')])
    col, hi = (0x4E9BD8, 0xA9D8F0) if t < 1.42 else (0x4FB5A0, 0xA8E6D2) if t < 1.6 else (SLM, SLMH)
    flask(c, x + wild * 2.4 * sin(t * 85), y - 5 * bump(t, 5.44, 5.6), lev, col, hi, rot=.16 * bump(t, 5.42, 5.6) + wild * .09 * sin(t * 40), eyes=(rd(-2 * (t < 6.0)), not 5.92 < t < 6.0) if inn else None, cork=tr(t, [(5.66, 1.4), (5.74, 0, 'in')]) if t > 5.62 else None, t=t, bub=0 if t < 1.5 or inn else 5 if t < 2.18 else 1)
def g17_blob(c, t):
    if not 2.16 < t < 5.42: return
    ea = lambda q: tr(q, SC['lab']['tracks']['lean'])
    if t < 2.56: u = frac(t, 2.16, 2.56); blob(c, FX + (BX - FX) * u, 172 + (GY - 172) * u - 150 * u * (1 - u), 20 - 4 * sin(pi * u), 9, open_=0); return
    if t > 5.02: u = frac(t, 5.02, 5.42); blob(c, BX + (FX - BX) * u, GY + (176 - GY) * u - 170 * u * (1 - u), 24 - 6 * u, 12 - 6 * u, eye='happy'); return
    h = tr(t, [(2.56, 8), (2.66, 30, 'out'), (2.86, 22, 'back'), (4.12, 22), (4.24, 13), (4.32, 32, 'out'), (4.62, 24), (4.66, 14, 'out'), (4.8, 24, 'back'), (4.92, 24), (5.02, 14)])
    q = t - .17; ln = ea(q) * 2.6 if 3.0 < q < 3.75 else 0; am = tr(t, [(3.82, 0), (3.95, 1, 'back'), (4.12, 1), (4.2, 0)])
    blob(c, BX, GY - 46 * bump(t, 4.28, 4.64), h, 14 * (22 / h) ** .5, ln, am, look_=-1 if t > 2.78 else 0, open_=0 if t < 2.72 or 2.98 < t < 3.04 else 1.25 if t < 3.0 else 1, eye='happy' if 4.3 < t < 4.9 else 'dot')
def g17_tube(c, t, b):
    hx, hy = b.hr; a = tr(t, G17['sw']); lev = tr(t, [(1.26, 14), (1.7, 3)]); sn, cs = sin(-a), cos(a); x0, y0 = hx + 3 - 9 * sn, hy + 9 * cs; q = lambda r: (x0 + r * sn, y0 - r * cs)
    c.line(*q(0), *q(28), 0x7F96B4, 10); c.line(*q(1), *q(28), 0xDCE8F0, 6); c.line(*q(1 if a > -1 else 28 - lev), *q(1 + lev if a > -1 else 28), 0xEE6C9A, 6)
def g17_back(c, t, p, b):
    if .24 < t < .38 or 6.24 < t < 6.4: g17_flask(c, t, b)
    if .8 < t < .92 or 1.96 < t < 2.06: g17_tube(c, t, b)
def g17_front(c, t, p, b):
    if .92 <= t <= 1.96: g17_tube(c, t, b); side_arm(c, b, 1)
    if .38 <= t <= 6.24: g17_flask(c, t, b)
    g17_blob(c, t)
    for t0 in (1.3, 1.44, 1.58): u = (t - t0) / .14; 0 < u < 1 and c.r(FX - 2, 158 + 16 * u * u, 4, 4, 0xEE6C9A)
    for i in range(7): u = (t - 2.16 - .01 * i) / .4; a = .5 + i * .36; 0 < u < 1 and c.r(FX + 40 * u * cos(a), 168 - 46 * u * sin(a) + 40 * u * u, 4, 4, SLMH if i % 2 else SLM)
    for i in range(6): u = (t - 5.42) / .32; a = .5 + i * .43; 0 < u < 1 and c.r(FX + 26 * u * cos(a), 168 - 34 * u * sin(a) + 30 * u * u, 4, 4, SLMH if i % 2 else SLM)
    if 5.52 < t < 6.0: (5.6 < t < 5.8) and c.r(0, 0, 0, 0, 0); side_arm(c, b, 1)
    bang(c, BX, 176, pop(t, 2.62, 2.98), 0x57B560) if 2.62 < t < 2.98 else 0
def g17_pose(t, p):
    p['lift'] = 12 * bump(t, 4.1, 4.42) + 5 * bump(t, 2.6, 2.74)
    if 1.8 < t < 2.16: p['x'] += .8 * sin(t * 80)
    pin(p, 1, 170, 154, tr(t, [(1.0, 0), (1.2, 1), (1.74, 1), (1.86, 0)])); pin(p, 1, FX - 8, 166, tr(t, [(5.5, 0), (5.62, 1), (5.8, 1), (5.95, 0)]))
scene2('lab', 'Лаборатория', 'опыт ожил и передразнивает', 6.9, dict(
    x=[(.66, 0), (1.0, -10), (1.78, -10), (2.1, -24), (4.9, -24), (5.5, -10), (6.0, -10), (6.6, 0)],
    sq=[(.05, 1), (.22, .92), (.45, 1.04), (.66, .9), (.85, 1), (1.7, 1), (2.1, .84), (2.18, 1.1, 'out'), (2.5, 1.05), (2.56, .95), (2.64, 1.12, 'out'), (2.95, 1.03), (3.65, 1), (4.06, .82), (4.16, 1.1, 'out'), (4.4, 1.02), (4.46, .84, 'out'), (4.62, 1), (5.62, 1.02), (5.76, .9, 'in'), (5.95, 1), (6.3, .96), (6.6, 1)],
    lean=[(.05, 0), (.22, -.07), (.5, .08), (.66, .12), (.85, 0), (1.2, .07), (1.7, .07), (1.95, -.1), (2.14, -.14), (2.5, -.04), (2.95, 0), (3.04, 0), (3.18, -.2, 'back'), (3.32, -.2), (3.46, .2, 'back'), (3.6, .2), (3.72, 0), (4.9, 0), (5.1, .08), (5.45, .02), (5.7, .08), (5.95, 0)],
    hly=[(1.8, -.55), (2.1, -.2), (2.18, .5, 'out'), (2.5, -.3), (2.62, .3, 'out'), (3.0, -.55), (4.1, -.7), (4.2, .9, 'out'), (4.5, .3), (4.85, -.55)],
    hry=[(.05, -.55), (.24, -.9), (.5, -.7), (.66, -1.4), (.8, -.7), (1.0, -.2), (1.9, -.3), (2.02, -.8), (2.18, .5, 'out'), (2.5, -.3), (2.62, .3, 'out'), (3.0, -.55), (3.64, -.55), (3.78, 1.3, 'back'), (4.0, 1.2), (4.1, .4), (4.2, .9, 'out'), (4.5, .3), (4.8, -.55), (6.0, -.7), (6.4, -.8), (6.6, -.55)],
    rw=[(.05, 1), (.2, .3), (.28, .3), (.5, 1), (.7, 1), (.82, .3), (.88, .3), (1.0, 1), (1.88, 1), (2.0, .3), (2.06, .3), (2.18, 1), (6.14, 1), (6.38, .3), (6.44, .3), (6.6, 1)],
    lookx=[(.08, 0), (.18, .8), (2.16, .9), (2.5, 1.1), (4.6, 1), (4.96, 1), (5.08, .6), (6.0, .7), (6.4, .7), (6.6, 0)],
    looky=[(.5, 0), (.7, -.5), (1.1, .4), (1.8, 0), (2.16, 0), (2.36, 1.2, 'out'), (2.56, -.4, 'in'), (3.1, -.6), (4.3, -.5), (4.48, .6), (4.7, -.5), (5.02, -.6), (5.2, .8), (5.42, 0), (6.3, -.3), (6.5, 0)],
    open=[(2.12, 1), (2.2, 1.3, 'out'), (2.95, 1.35), (3.05, 1)],
    eye=[(0, 'dot'), (1.2, 'flat'), (1.62, 'dot'), (4.14, 'happy'), (4.9, 'dot'), (5.84, 'happy'), (6.2, 'dot')]),
    blinks=(.95, 1.94, 3.0, 6.72), pose=g17_pose, back=g17_back, front=g17_front)

# ================================================================ 29 the pop-up book
BKX = 214; PAGE, PAGED, COVER, COVERD = 0xFFF8E6, 0xDCCFB0, 0x3F6E96, 0x2C5274
MONSTER = ["....X..........X....", "...XX..X....X..XX...", "...XXXXXXXXXXXXXX...", "..XXXXXXXXXXXXXXXX..", ".XXWWWWXXXXXXWWWWXX.", ".XXWWKKXXXXXXKKWWXX.", "XXXWWKKXXXXXXKKWWXXX", "XXXXXXXXXXXXXXXXXXXX", "XXWWWWWWWWWWWWWWWWXX", "XXRWRRWRRWRRWRRWRRXX", "XXRRRRRRRRRRRRRRRRXX", "XXWRRWRRWRRWRRWRRWXX", "XXWWWWWWWWWWWWWWWWXX", ".XXXXXXXXXXXXXXXXXX.", "..XXXXXXXXXXXXXXXX.."]
KITTY = ["..Y......Y....", "..YY....YY....", "..YYYYYYYY....", "..YKYYYYKY..Y.", "..YYYPPYYY..YY", "..YYYYYYYY...Y", "...YYYYYY...YY", "..YYYYYYYYYYY.", "..YYYYYYYYYY..", "..YY.YY.YYYY..", "..YY.YY.YY.YY."]
G29 = dict(m=[(2.36, 0), (2.5, 1.15, 'out'), (2.62, 1), (4.36, 1), (4.5, 0, 'in')], k=[(4.56, 0), (4.8, 1, 'el'), (5.52, 1), (5.66, 0, 'in')], turn1=(2.12, 2.44), turn2=(4.24, 4.6), close=[(5.6, 0), (5.76, 1, 'in')])
def shut(c, x, y): c.r(x - 22, y - 18, 44, 18, COVER); c.r(x - 14, y - 14, 36, 10, PAGE); c.r(x - 14, y - 10, 36, 2, PAGED); c.r(x - 22, y - 18, 44, 2, 0x6F9CC4); c.r(x - 22, y - 2, 44, 2, COVERD)
def g29_book(c, t, b):
    if t < .62: u = tr(t, [(.2, 0), (.42, 1, 'out'), (.6, 2, 'in')]); hx, hy = b.hr; x = 146 + (hx + 16 - 146) * min(1, u) + (BKX - hx - 16) * max(0, u - 1); y = 208 - 30 * min(1, u) + (GY - 178) * max(0, u - 1); shut(c, x, y); return
    if t > 5.76: u = tr(t, [(5.76, 0), (5.96, 1, 'out'), (6.2, 2, 'in')]); hx, hy = b.hr; x = BKX - 20 * (1 - 0) + (hx + 16 - BKX + 20) * min(1, u) - 46 * max(0, u - 1); y = GY - 26 * min(1, u) + 14 * max(0, u - 1); shut(c, x, y); return
    o = tr(t, [(.72, 0), (.92, 1, 'back')]) - tr(t, G29['close']); x, y = BKX, GY; w = 42                       # two halves, seen from the reader's side and a little above
    for sg in (-1, 1):
        ww = w * (o if sg > 0 else 1) if 1 else w
        if sg > 0 and o < .06: continue
        c.r(x if sg > 0 else x - ww - 2, y - 4, ww + 2, 4, COVERD)
        for i in range(0, int(ww), 2): v = i / w; h = 5 + rd(3 * sin(pi * min(1, v * 1.1))) ; X = x + sg * i - (2 if sg < 0 else 0); c.r(X, y - 6 - h - 8 + rd(v * 2), 2, h + 10 - rd(v * 2), PAGED); c.r(X, y - 8 - h - 8 + rd(v * 2), 2, 14, PAGE)
        for k in range(3): c.r(x + (8 if sg > 0 else -ww + 6), y - 18 + 4 * k, max(0, ww - 16 - 6 * (k == 2)), 2, 0xB9AE9E)
    c.r(x - 1, y - 22, 2, 18, 0xB9AE9E)
    if o < .98: a = pi * clamp(o); c.line(x, y - 12, x - 42 * cos(a), y - 12 - 42 * sin(a), COVER, 6)
    for a, z in (G29['turn1'], G29['turn2']):                          # the page goes over in an arc
        u = frac(t, a, z)
        if 0 < u < 1: g = pi * (1 - EASE['io'](u)); [c.line(x + 40 * f * cos(g) , y - 18 - 40 * f * sin(g) - 8 * sin(pi * f) * sin(g), x + 40 * f * cos(g), y - 10 - 40 * f * sin(g) - 8 * sin(pi * f) * sin(g), PAGE if f < .9 else PAGED, 4) for f in [i / 20 for i in range(21)]]
    m, q = tr(t, G29['m']), tr(t, G29['k']); jig = .07 * sin(t * 30) * (2.5 < t < 4.3)
    if m > .05: c.spr(x, y - 20, MONSTER, dict(X=0x7A5BC0, W=0xFFFFFF, K=INK, R=0xB2324A), ay=15, sx=1.35 * (.5 + .5 * m), sy=1.35 * m, rot=jig)
    if q > .05: c.spr(x + 2, y - 20, KITTY, dict(Y=0xF2A93B, K=INK, P=0xEE6C9A), ay=11, sx=2 * (.5 + .5 * min(1, q)), sy=2 * q); (t > 4.9) and c.spr(x + 34, 142 + 2 * sin(t * 5), TINY, dict(X=0xE5405E), sx=min(1, q), sy=min(1, q))
def g29_glasses(c, t, b):
    y0 = tr(t, [(.9, -170), (1.12, 0, 'in'), (1.18, -5, 'out'), (1.24, 0, 'in'), (5.94, 0), (6.14, -190, 'in')]); 
    if not .9 < t < 6.14 or cos(b.p['turn']) < .2: return
    sx = [x + 2 for x, y in b.eyes]; ys = [y + 5 for x, y in b.eyes]; R = 9
    if min(sx) < 0: return
    for x, y in zip(sx, ys):
        x = rd(x - b.lx * .5); y = rd(y + b.ly * -.5 + y0)
        for q in range(-R, R + 1, 2):
            h = math.sqrt(R * R - q * q * .8); c.r(x + q - 1, y - h - 1, 3, 3, 0x33415A); c.r(x + q - 1, y + h - 2, 3, 3, 0x33415A); c.r(x - h - 1, y + q - 1, 3, 3, 0x33415A); c.r(x + h - 1, y + q - 1, 3, 3, 0x33415A)
    x0, x1 = sorted(sx); c.r(x0 + 9 - b.lx * .5, (ys[0] + ys[1]) / 2 + y0 - 2, x1 - x0 - 18, 3, 0x33415A)
def g29_pose(t, p):
    if 2.6 < t < 4.2: p['x'] += 1.2 * sin(t * 85)
    p['lift'] = 16 * bump(t, 2.44, 2.72)
    if 1.3 < t < 2.0: p['lookx'] += .35 * (((t - 1.3) / .35) % 1) * 2 - .35                  # line after line
    pin(p, 1, BKX - 24, 190, tr(t, [(1.98, 0), (2.1, 1), (2.2, 1), (2.34, 0)]))
    k = tr(t, [(3.72, 0), (3.98, .75), (4.08, .7), (4.22, 1), (4.36, 1), (4.5, 0)]); pin(p, 1, 176 + 26 * k, 190, k)
def g29_back(c, t, p, b):
    if .2 < t < .32 or 6.06 < t < 6.2: g29_book(c, t, b)
def g29_front(c, t, p, b):
    if .32 <= t <= 6.06: g29_book(c, t, b); side_arm(c, b, 1)
    g29_glasses(c, t, b); dust(c, BKX, GY, (t - .6) / .35, 46, 8)
    for i, t0 in enumerate((2.75, 3.05, 3.35)): u = (t - t0) / .4; 0 < u < 1 and c.r(b.cx - 34 - 14 * u, b.top + 4 - 30 * u * (1 - u) + 24 * u * u, 4, 5, 0x6DB9E4)
scene2('book', 'Книга в очках', 'страшную страницу — не глядя', 6.9, dict(
    x=[(2.44, 0), (2.72, -26, 'out'), (4.75, -26), (5.1, -6), (6.2, -6), (6.6, 0)],
    sq=[(.05, 1), (.2, .92), (.42, 1.05), (.6, .9, 'in'), (.8, 1), (1.12, 1), (1.18, .92, 'out'), (1.3, .97), (1.9, .95), (2.3, .94), (2.42, .9), (2.5, 1.16, 'out'), (2.7, 1), (2.76, .8, 'out'), (4.1, .82), (4.5, .84), (4.72, .9), (4.86, 1.1, 'out'), (5.1, 1), (5.6, .97), (5.76, 1), (6.6, 1)],
    crouch=[(2.72, 0), (2.8, 3), (4.4, 3), (4.7, 0)],
    lean=[(.05, 0), (.2, -.08), (.42, .05), (.6, .14, 'in'), (.8, .04), (1.3, .13), (2.35, .18), (2.45, -.2, 'out'), (2.75, -.06), (3.7, -.06), (4.0, -.12), (4.4, -.12), (4.7, 0), (4.95, .1, 'back'), (5.6, .1), (5.8, .04), (6.2, 0)],
    turn=[(2.72, 0), (2.92, -2.7, 'out'), (3.78, -2.7), (4.36, -2.7), (4.5, -2.7), (4.76, 0, 'back')],
    hry=[(.05, -.55), (.2, -.8), (.42, 0), (.6, -1.2, 'in'), (.8, -.55), (2.4, -.6), (2.5, .9, 'out'), (2.75, -.3), (3.0, -.7), (4.5, -.9), (4.8, .3, 'back'), (5.1, -.55), (5.6, -.8), (5.76, -1.2), (5.96, -.5), (6.2, -.8), (6.5, -.55)],
    hly=[(2.4, -.55), (2.5, .9, 'out'), (2.75, -.3), (3.0, -.7), (4.5, -.9), (4.8, .3, 'back'), (5.1, -.55), (6.05, -.55)],
    rw=[(.04, 1), (.16, .3), (.24, .3), (.42, 1), (5.96, 1), (6.18, .3), (6.26, .3), (6.45, 1)],
    lookx=[(.05, 0), (.15, .8), (.8, .9), (.92, 0), (1.2, 0), (1.32, .9), (2.6, 1), (2.74, 0), (4.6, 0), (4.8, .9), (5.6, .9), (6.0, .7), (6.3, 0)],
    looky=[(.05, 0), (.6, -.6), (.8, -.6), (.92, 1), (1.02, 1), (1.12, 0), (1.32, -.9), (2.35, -.9), (2.46, .4, 'out'), (2.7, 0), (4.7, 0), (4.85, -.1), (5.5, -.2), (5.95, 0), (6.05, 1.1), (6.2, 1.1), (6.35, 0)],
    open=[(1.9, 1), (2.1, 1.1), (2.4, 1.1), (2.46, 1.35, 'out'), (2.9, 1.35), (4.6, 1.3), (5.0, 1.2), (5.2, 1)],
    eye=[(0, 'dot'), (1.12, 'squeeze'), (1.2, 'dot'), (5.05, 'happy'), (5.6, 'dot')]),
    blinks=(.85, 1.65, 6.4, 6.6), pose=g29_pose, back=g29_back, front=g29_front)

# ================================================================ 15 plug and socket
SOX = 246; PLUG = ["...KKKK...", ".KKKKKKKSS", "KKKKKKKK..", "KKLLLLKK..", "KKKKKKKK..", ".KKKKKKKSS", "...KKKK..."]; PLUGP = dict(K=0xF0803C, L=0xFFD0A0, S=0x5D6A80)
CABLE, CABLEL = 0x74849C, 0x8FA0B8
G15 = dict(sock=[(.02, -230), (.38, 0, 'in'), (.46, -7, 'out'), (.54, 0, 'in'), (6.1, 0), (6.18, 5, 'out'), (6.42, -230, 'in')], tug=[(1.86, 0), (2.0, 1, 'out'), (2.6, 1), (3.18, 1), (3.24, 0), (3.36, 1, 'out'), (3.5, 0)])
def g15_socket(c, t):
    y = GY + tr(t, G15['sock']); on = 5.16 < t < 5.98; x = SOX
    if y < 5: return
    c.r(x - 12, y - 4, 24, 4, CASED); c.r(x - 3, y - 26, 6, 22, CASE); bx = x + (rd(2 * sin(t * 90)) if 5.14 < t < 5.34 else 0)
    c.r(bx - 15, y - 54, 30, 30, 0xE1E8F0); c.r(bx - 15, y - 54, 30, 2, 0xFFFFFF); c.r(bx - 15, y - 26, 30, 2, 0x8594AB); c.r(bx + 13, y - 52, 2, 26, 0xB9C5D6); c.disc(bx, y - 39, 11, 0xB9C5D6)
    if not on:
        for sg in (-1, 1): c.r(bx + 5 * sg - 2, y - 42, 4, 6 if not 2.9 < t % 3.1 < 3.0 else 2, INK)
    c.disc(bx, y - 58, 9, 0xFFD24A if on else 0xA9B8CC); c.r(bx - 9, y - 58, 18, 4, 0x5D6A80); on and c.r(bx - 4, y - 65, 4, 2, 0xFFF6CF)
    if on:
        for t0 in (5.16, 5.46, 5.76): s12_rays(c, bx, y - 58, (t - t0) / .32, 14, 7)
def g15_hand(t, b):
    hx, hy = b.hr; return hx + 8, hy
def g15_cable(c, t, b):
    if t < .5 or t > 6.36: return
    out = tr(t, [(6.02, 0), (6.36, 1, 'in')]); inn = tr(t, [(.5, 0), (.84, 1, 'out')])
    if t < .84: px, py = -16 + 176 * inn + 0, GY - 8 - 12 * bump(t, .5, .84)                       # the plug comes hopping along the floor
    elif t < 1.1: hx, hy = g15_hand(t, b); u = EASE['back'](frac(t, .86, 1.06)); px, py = 160 + (hx + 9 - 160) * u, GY - 8 + (hy - GY + 8) * u
    else: hx, hy = g15_hand(t, b); px, py = hx + 9, hy
    if t > 5.14: px, py = SOX - 26, GY - 39
    if t > 6.02: v = out; px, py = SOX - 26 - 300 * v, GY - 39 + 36 * min(1, v * 6)
    tight = tr(t, G15['tug']) if t < 4.5 else 0; foot = 1.32 < t < 4.46; fx = 128; tail = px - 16
    seg = []
    if foot:                                                       # everything left of the foot lies slack, right of it is a string
        for i in range(0, fx + 1, 2): seg.append((i, GY - 3 - (5 + 5 * sin(i * .11 + .6)) * clamp((fx - i) / 26)))
        for i in range(fx, int(tail) + 1, 2): v = (i - fx) / max(1, tail - fx); seg.append((i, GY - 3 + (py - GY + 3) * v ** (1 + 1.6 * (1 - tight)) + tight * 1.3 * sin(t * 110) * sin(pi * v)))
    else:
        wv = tr(t, [(4.46, 1), (5.1, 0)]) if t > 4.4 else 0
        for i in range(-2, int(tail) + 1, 2): v = clamp((i - tail + 60) / 60); w = clamp(i / 20) * (1 - v); seg.append((i, GY - 3 + (py - GY + 3) * v * v * (3 - 2 * v) - w * (3 + 3 * sin(i * .1 + .6)) * (t > 1) - wv * 16 * w * max(0, sin(i * .05 - t * 14))))
    for x, y in seg: c.r(rd(x / 2) * 2, rd(y / 2) * 2, 4, 4, CABLE)
    c.spr(px, py, PLUG, PLUGP, sx=1.4, sy=1.4, rot=0 if t > 1.1 else -.3 * bump(t, .5, .84))
def g15_pose(t, p):
    walk(p); p['gait'] = tr(t, [(1.1, 0), (1.18, 1), (1.76, 1), (1.84, 0), (3.02, 0), (3.06, 1), (3.18, 1), (3.24, 0), (4.72, 0), (4.8, 1), (5.02, 1), (5.12, 0), (6.24, 0), (6.32, 1), (6.86, 1), (6.94, 0)])
    if 1.95 < t < 2.6: p['x'] += .9 * sin(t * 80); q = (t - 1.95) * 22; p['f3'] = 5 * max(0, sin(q)); p['f2'] = 5 * max(0, -sin(q))   # the front feet scrabble
    pin(p, 1, SOX - 41, GY - 39, tr(t, [(5.0, 0), (5.14, 1), (5.3, 1), (5.42, 0)]))
def g15_back(c, t, p, b): g15_socket(c, t)
def g15_front(c, t, p, b):
    g15_cable(c, t, b); 1.0 < t < 5.42 and side_arm(c, b, 1); dust(c, SOX, GY, (t - .38) / .35, 26, 6)
    if 1.3 < t < 4.44: x = b.bx + rd(b.bw / 12) ; f = clamp(p['f0'] / 5); c.r(145 - 3, GY - 6 - 8 * f * 0, 0, 0, D)
    for t0, sg in ((2.05, -1), (2.3, 1), (2.5, -1)): u = (t - t0) / .4; 0 < u < 1 and c.r(b.cx + sg * (32 + 14 * u), b.top + 6 - 40 * u * (1 - u) + 24 * u * u, 4, 5, 0x6DB9E4)
    if 5.14 < t < 5.3: burst(c, SOX - 14, GY - 39, 18 if t < 5.22 else 12, 8, (0xF2BC4B, 0xFFE07A, 0xFFF6CF))
    bang(c, b.cx, b.top - 6, pop(t, 4.2, 4.6), 0xF2A93B) if 4.2 < t < 4.6 else 0
    dust(c, 152, GY, (t - 3.28) / .4, 20, 6)
scene2('plug', 'Вилка и розетка', 'не хватает одного шага... или одной ноги', 7.0, dict(
    x=[(1.12, 0), (1.8, 12, 'lin'), (1.86, 12), (2.02, 16, 'out'), (2.6, 16), (2.76, 12), (3.02, 4), (3.2, 18, 'in'), (3.26, 19, 'out'), (3.44, 4, 'out'), (4.7, 4), (5.08, 22, 'lin'), (6.26, 22), (6.9, 0, 'lin')],
    sq=[(.36, 1), (.42, .92, 'out'), (.6, 1), (.86, .9), (1.06, 1.03), (1.8, 1), (1.9, 1.05), (2.05, .92), (2.55, .9), (2.7, .8), (2.85, .97), (3.02, .84), (3.2, 1.05), (3.27, .9, 'out'), (3.46, .7, 'out'), (3.62, .92, 'back'), (3.8, .9), (4.15, .92), (4.24, 1.1, 'out'), (4.5, 1.02), (4.7, .95), (5.1, 1), (5.18, 1.1, 'out'), (5.4, .97), (5.6, 1.05), (5.8, .97), (6.0, 1.02), (6.2, 1)],
    lean=[(.8, 0), (.9, .08), (1.08, -.03), (1.2, .06), (1.78, .06), (1.86, -.04, 'out'), (2.02, .26, 'back'), (2.58, .29), (2.74, 0), (2.98, -.14), (3.18, .3, 'in'), (3.26, .1), (3.4, -.28, 'out'), (3.62, 0, 'back'), (3.8, -.05), (4.1, -.14), (4.4, -.1), (4.7, 0), (4.95, .08), (5.14, .16, 'in'), (5.4, 0), (6.2, 0), (6.34, -.1), (6.8, -.1), (7.0, 0)],
    f0=[(4.3, 0), (4.44, 11, 'back'), (4.6, 11), (4.7, 0, 'in')],
    hry=[(.8, -.55), (.88, -1.6), (1.08, -.4, 'back'), (1.8, -.4), (2.02, 0), (2.6, 0), (2.74, -.8), (3.0, -.7), (3.2, .1, 'in'), (3.44, -.9, 'out'), (3.7, -.7), (4.24, -.3), (4.8, -.2), (5.4, .2), (5.55, 1.1), (5.7, .6), (5.85, 1.1), (6.05, -.55)],
    hrx=[(1.86, .62), (2.02, 1.05), (2.6, 1.05), (2.74, .62), (3.0, .62), (3.2, 1.05), (3.4, .62)],
    hly=[(1.86, -.55), (2.05, .4), (2.6, .5), (2.74, -.8), (3.0, .2), (3.2, -.8), (3.36, .9, 'out'), (3.6, -.8), (4.2, -.6), (4.26, .4, 'out'), (4.6, -.55), (5.4, .2), (5.55, .6), (5.7, 1.1), (5.85, .6), (6.05, -.55)],
    lookx=[(.06, 0), (.16, .8), (.44, .9), (.52, -1, 'out'), (.7, -.6), (.84, .8), (1.86, 1), (2.7, .8), (3.0, 1), (3.5, .9), (3.72, .9), (3.86, .5), (4.1, -.9), (4.6, -.8), (4.72, .9), (6.0, 1), (6.16, 1), (6.3, -.6), (6.85, -.6), (7.0, 0)],
    looky=[(.02, 0), (.1, 1.1), (.24, 1), (.4, 0), (.6, -.8), (.9, -.8), (1.1, .3), (1.8, 0), (3.5, -.1), (3.72, -.4), (3.86, -.9), (4.6, -1), (4.74, .2), (6.1, 0), (6.2, .9), (6.36, 1.1), (6.5, 0)],
    open=[(1.84, 1), (1.9, 1.3, 'out'), (2.0, 1), (4.18, 1), (4.26, 1.35, 'out'), (4.5, 1.2), (4.7, 1)],
    eye=[(0, 'dot'), (2.0, 'squeeze'), (2.66, 'flat'), (2.98, 'angry'), (3.24, 'squeeze'), (3.56, 'dot'), (4.52, 'flat'), (4.74, 'dot'), (5.24, 'happy'), (6.06, 'dot')]),
    blinks=(1.3, 3.72, 5.0, 6.9), pose=g15_pose, back=g15_back, front=g15_front)

# ================================================================ 18 building blocks
BLKC = ((0xE5405E, 0xF58AA0), (0xF2BC4B, 0xFFE59A), (0x4DB56A, 0x9BE08F), (0x5C9CFA, 0xA9CBFF), (0xB06BE0, 0xD6ACF5)); BLKD = (0xB2324A, 0xC98F2A, 0x35864C, 0x3F74C4, 0x8448B0); BW = 26
SHAPE = (["..XX..", ".XXXX.", "XXXXXX", "XXXXXX", ".XXXX.", "..XX.."], ["XXXXXX", "XX..XX", "XX..XX", "XX..XX", "XX..XX", "XXXXXX"], ["..XX..", "..XX..", "XXXXXX", "XXXXXX", "..XX..", "..XX.."], ["..XX..", "..XX..", ".XXXX.", ".XXXX.", "XXXXXX", "XXXXXX"])
def block(c, x, y, i, rot=0.):                                       # (x, y) = centre
    if i == 5: c.spr(x, y, ["......RR......", ".....RRRR.....", "....RRLRRR....", "...RRLRRRRR...", "..RRLRRRRRRR..", ".RRRRRRRRRRRR.", "RRRRRRRRRRRRRR", "DDDDDDDDDDDDDD"], dict(R=0xF0803C, L=0xF9B27A, D=0xB4551F), rot=rot); return
    col, hi = BLKC[i]; rows = ["L" * 13] + ["L" + "X" * 11 + "D"] * 11 + ["D" * 13]; sh = SHAPE[i % 4]
    rows = [r if not 3 <= j < 9 else r[:3] + ''.join('W' if q == 'X' else r[3] for q in sh[j - 3]) + r[9:] for j, r in enumerate(rows)]; c.spr(x, y, rows, dict(X=col, L=hi, D=BLKD[i], W=0xFFF6E6), rot=rot)
PUT = (.52, .9, 1.22, 1.5, 1.76, 2.5); TX, TX2 = 214, 62; FALL = 3.62
def g18_sway(t): return tr(t, [(2.5, 0), (2.62, .05, 'out'), (2.9, -.05), (3.2, .035), (3.42, -.03), (3.5, -.03), (3.66, .1, 'in')])
def g18_front(c, t, p, b):
    for i in range(6):
        t0 = PUT[i]; hh = GY - BW * i - (BW / 2 if i < 5 else 8); fl = FALL + .03 * i; ld = fl + .46 + .1 * i
        if t < t0 - .3: continue
        if t < t0:                                                    # out from behind the back, tossed on top
            u = (t - t0 + .3) / .3; x0, y0 = 168, 196
            if i == 5: x0, y0 = b.hr[0] + 6, b.hr[1] - 10; u = frac(t, 2.36, 2.5)
            if u < .12 and i < 5: continue
            x, y = x0 + (TX - x0) * u, y0 + (hh - y0) * u - (90 - 6 * i if i < 5 else 24) * u * (1 - u); block(c, x, y, i, -.5 * sin(pi * u) if i < 5 else 0)
        elif t < fl: a = g18_sway(t); q = BW * i + (13 if i < 5 else 8); wob = .06 * math.exp(-9 * (t - t0)) * sin((t - t0) * 40); a += sum(.03 * math.exp(-8 * (t - s)) * sin((t - s) * 36) for s in PUT if t > s and s != t0) * i / 5; block(c, TX - q * sin(a) * (.4 + .6 * i / 5), GY - q * cos(a), i, a + wob if abs(a + wob) > .11 else 0)
        elif t < ld: u = (t - fl) / (ld - fl); a0 = 0; x0 = TX - (BW * i + 13) * .1 * (.4 + .6 * i / 5); block(c, x0 + (TX2 - x0) * u, hh - 4 * (hh - (112, 92, 72, 52, 32, 18)[i]) * u * (1 - u), i, a0 + (tau - a0) * EASE['io'](u))
        else:
            q = 2.4 * math.exp(-8 * (t - ld)) * abs(sin((t - ld) * 26)); y = hh - q; go = tr(t, [(6.0, 0), (6.1, -8, 'out'), (6.5, 190, 'in')]); l = C(); block(l, TX2 + 5 * math.exp(-7 * (t - ld)) * sin((t - ld) * 34), y + go, i); paste(c, l, 0, 0, W, GY)
            dust(c, TX2, GY - BW * i, (t - ld) / .25, 16, 4)
    if 2.2 < t < 2.52: side_arm(c, b, 1)
    puff(c, b.cx + 40, b.top + 24, (t - 3.02) / .5, 8, 4, 2, seed=1); dust(c, TX2, GY, (t - 6.1) / .4, 26, 7)
    for k in range(5): u = (t - 5.2 - .06 * k) / .5; a = pi * (k + .5) / 5; 0 < u < 1 and star(c, TX2 + (24 + 26 * u) * cos(a), 70 - (10 + 22 * u) * sin(a) + 14 * u * u, 2 if u < .6 else 1, 0xF2BC4B)
def g18_pose(t, p):
    p['lift'] = 26 * bump(t, 2.26, 2.68)
    for q in PUT[:5]: p['hry'] += 1.5 * bump(t, q - .3, q + .08); p['sq'] += .08 * bump(t, q - .2, q + .06) - .07 * bump(t, q - .42, q - .2); p['rw'] *= 1 - .65 * bump(t, q - .42, q - .24)
    if FALL + .1 < t < 4.7: p['x'] += .8 * sin(t * 70)
scene2('blocks', 'Кубики', 'рухнуло... аккуратно', 6.9, dict(
    sq=[(1.9, 1), (2.24, .74), (2.34, 1.18, 'out'), (2.62, 1), (2.7, .84, 'out'), (2.86, 1), (3.0, 1.06), (3.2, .9), (3.5, .95), (3.6, 1.1, 'out'), (3.8, .72, 'out'), (4.8, .74), (5.0, .82), (5.24, 1.1, 'back'), (5.5, .95), (5.65, 1.05), (5.8, .96), (6.0, 1)],
    lean=[(.2, 0), (.5, .05), (1.8, .07), (2.1, 0), (2.36, .06), (2.7, 0), (2.8, .14), (3.0, -.14), (3.24, .1), (3.42, -.06), (3.6, -.1, 'out'), (3.8, .03), (4.8, .03), (5.05, -.1), (5.3, -.08), (6.1, -.06), (6.4, 0)],
    lin=[(3.62, 0), (3.78, 24, 'out'), (4.86, 24), (5.0, 0)], rin=[(3.62, 0), (3.78, 24, 'out'), (4.86, 24), (5.0, 0)],
    hry=[(2.0, -.55), (2.1, -.8), (2.24, -.2), (2.4, 1.5, 'back'), (2.55, .9), (2.75, .3), (2.9, .6), (3.2, -.4), (3.5, -.5), (3.6, .9, 'out'), (3.78, .35), (4.86, .35), (5.05, -.4), (5.22, .8, 'out'), (5.4, .2), (5.58, .9), (5.76, .2), (6.0, -.55)],
    hly=[(2.24, -.55), (2.4, .3), (2.75, .3), (2.9, .6), (3.2, -.4), (3.5, -.5), (3.6, .9, 'out'), (3.78, .35), (4.86, .35), (5.05, -.4), (5.22, .8, 'out'), (5.4, .2), (5.58, .9), (5.76, .2), (6.0, -.55)],
    rw=[(1.95, 1), (2.08, .3), (2.16, .3), (2.28, 1), (2.36, 1.3), (2.6, 1)],
    lookx=[(.05, 0), (.14, .9), (3.5, 1), (3.7, .5), (3.78, 0), (4.98, 0), (5.08, -1.1, 'out'), (6.3, -1.1), (6.5, 0)],
    looky=[(.1, 0), (.5, -.2), (.9, .2), (1.22, .5), (1.5, .8), (1.76, 1.1), (3.5, 1.1), (3.7, 1.2), (3.8, 0), (5.0, 0), (5.1, .6), (6.05, .6), (6.35, -.8), (6.55, 0)],
    open=[(3.44, 1), (3.54, 1.35, 'out'), (3.7, 1.3), (3.8, 1), (5.0, 1), (5.1, 1.35, 'out'), (5.2, 1.3), (5.5, 1)],
    eye=[(0, 'dot'), (3.04, 'happy'), (3.4, 'dot'), (3.72, 'squeeze'), (4.78, ('dot', 'squeeze')), (5.04, 'dot'), (5.24, 'happy'), (6.02, 'dot')]),
    blinks=(.7, 2.02, 4.96, 6.62), pose=g18_pose, front=g18_front)

# ================================================================ 24 padlock and key
LX = 208; GOLD, GOLDL, GOLDD = 0xF2BC4B, 0xFFE59A, 0xC98F2A
G24 = dict(y=[(.02, -230), (.4, 0, 'in'), (.48, -8, 'out'), (.56, 0, 'in'), (6.0, 0), (6.1, 4, 'out')], sh=[(4.14, 0), (4.24, 16, 'back'), (5.36, 16), (5.44, 0, 'in')], door=[(4.36, 0), (4.6, 1, 'back'), (5.24, 1), (5.36, 0, 'in')], key=[(3.62, 0), (3.78, .4), (3.84, .25), (4.1, 3.3, 'io')])
def g24_lock(c, t):
    hop = abs(sin((t - 6.1) * 11)) * 14 if t > 6.1 else 0; x = LX + (tr(t, [(6.1, 0), (6.62, 110, 'in')])) + (rd(1.5 * sin(t * 90)) if 5.4 < t < 5.6 else 0); y = GY + tr(t, G24['y']) - hop
    if y < 0 or x > 320: return
    sh = tr(t, G24['sh']); X, Y = rd(x), rd(y); top = Y - 48
    for j in range(0, 34, 2):                                        # shackle
        w = 20 if j > 14 else rd(math.sqrt(max(0, 1 - ((14 - j) / 15) ** 2)) * 20 / 2) * 2; yy = top - 26 + j - sh; q = 6 if j > 5 else w
        for sg in (-1, 1):
            if sg > 0 and sh > 3 and yy > top - 2 - sh * .2: continue
            c.r(X + (sg * w - (0 if sg < 0 else q)), yy, q, 2, 0xA9B4C4 if j < 26 else 0x7C889B)
    c.r(X - 32, top, 64, 48, GOLD); c.r(X - 32, top, 64, 4, GOLDL); c.r(X - 32, top, 4, 48, GOLDL); c.r(X + 28, top + 4, 4, 44, GOLDD); c.r(X - 32, Y - 4, 64, 4, GOLDD); d = tr(t, G24['door']); cy = top + 25
    if d > .05:                                                       # somebody lives here
        c.r(X - 24, top + 8, 48, 34, 0x7A4A2C); c.r(X - 22, top + 10, 44, 30, 0xFFE7B0); c.r(X - 22, top + 34, 44, 6, 0xB98552); c.r(X + 10, top + 12, 8, 8, 0x5C9CFA); c.r(X + 13, top + 12, 2, 8, 0xFFF6E6)
        up = 3 * abs(sin(t * 26)) if 4.72 < t < 5.2 else 0; c.spr(X - 3, top + 25 - up, BIGBUG, BUGP); (4.72 < t < 5.2) and c.r(X + 9, top + 16 - 5 * abs(sin(t * 22)), 5, 5, BUGP['G'])
        w = max(4, 48 * abs(1 - d * 1.1)); c.r(X - 26 - (w - 4 if d > .92 else 0), top + 8, w, 34, GOLD if d < .9 else GOLDD); return
    c.r(X - 24, top + 8, 48, 34, GOLDD); c.r(X - 22, top + 10, 44, 30, GOLD)
    c.disc(X, cy - 2, 11, 0x5A4320); c.r(X - 4, cy + 4, 8, 12, 0x5A4320)
    if 1.62 < t < 3.05 or 5.7 < t < 6.0:                              # the eye behind the keyhole
        o = tr(t, [(1.62, 0), (1.7, 1), (2.02, 1), (2.06, 0), (2.12, 1), (2.16, 0), (2.24, 1), (2.96, 1), (3.03, 0)]) if t < 4 else tr(t, [(5.7, 0), (5.76, 1), (5.92, 1), (6.0, 0)]); h = rd(6 * o) * 2; lx = -2 if t < 2.5 else -4; h and (c.r(X - 7, cy - 2 - h / 2, 14, h, 0xF2F6EE), c.r(X - 2 + lx / 2, cy - 2 - h / 4 - 1, 4, max(2, h / 2 + 2), INK))
def key(c, x, y, a, front=False):
    if front: s_, c_ = sin(a), cos(a); c.line(x - 14 * s_, y - 14 * c_, x + 14 * s_, y + 14 * c_, 0x6B7A8C, 10); c.disc(x, y, 10, 0x8CA3BF); c.line(x - 11 * s_, y - 11 * c_, x + 11 * s_, y + 11 * c_, 0xE1E8F0, 4); return
    c.spr(x, y, ["..KKKK............", ".KLKKKK...........", "KLK..KKKKKKKKKKKKK", "KKK..KKDDDDDDDDKDK", ".KKKKKK........K.K", "..KKKK.........K.."], dict(K=0x8CA3BF, L=0xE1E8F0, D=0x6B7A8C), ax=3, ay=3, rot=a, sx=1.3, sy=1.3)
def g24_back(c, t, p, b):
    if t > 6.0 or t < .6: g24_lock(c, t)
    if 2.98 < t < 3.12: key(c, *b.hr, .6)
def g24_front(c, t, p, b):
    if .6 <= t <= 6.0: g24_lock(c, t)
    if 3.12 <= t < 3.6: hx, hy = b.hr; key(c, hx, hy, tr(t, [(3.12, .6), (3.3, 0, 'back')])); side_arm(c, b, 1)
    elif 3.6 <= t < 4.36: key(c, LX, GY - 25, -tr(t, G24['key']), True); t < 4.18 and side_arm(c, b, 1)
    elif 4.36 <= t < 4.8: u = (t - 4.36) / .44; key(c, LX - 40 * u, GY - 30 - 60 * u * (1 - u) + 50 * u * u, -3.3 + 4 * u, True) if u < .8 else 0
    dust(c, LX, GY, (t - .4) / .4, 44, 8); dust(c, LX, GY, (t - 6.62) / .3, 20, 4)
    for t0 in (4.14, 5.44): u = (t - t0) / .28; [c.line(LX + (36 + 10 * u) * cos(a), GY - 40 - (36 + 10 * u) * sin(a), LX + (42 + 10 * u) * cos(a), GY - 40 - (42 + 10 * u) * sin(a), 0xF6B23C, 4 if u < .5 else 2) for a in [.35 + .4 * k for k in range(7)]] if 0 < u < 1 else 0
    bang(c, b.cx, b.top - 6, pop(t, 2.28, 2.7)) if 2.28 < t < 2.7 else 0
    if 4.74 < t < 5.2: c.spr(LX + 30 + rd(sin(t * 50)), 146, ["X.X.X", ".XXX.", "XXXXX", ".XXX.", "X.X.X"], dict(X=SASH))
    for k, t0 in enumerate((5.52, 5.7)): u = (t - t0) / .5; 0 < u < 1 and c.r(b.cx - 26, b.top + 2 + 30 * u * u, 4, 5, 0x6DB9E4)
def g24_pose(t, p):
    walk(p); p['gait'] = tr(t, [(3.2, 0), (3.26, 1), (3.46, 1), (3.54, 0), (5.66, 0), (5.72, 1), (6.3, 1), (6.36, 0)]); p['step'] = 8
    p['lift'] = 9 * bump(t, .41, .56) + 18 * bump(t, 2.26, 2.56) + 7 * bump(t, 5.36, 5.5)
    a = tr(t, G24['key']); pin(p, 1, LX - 8 + 9 * sin(a), GY - 27 - 9 * cos(a), tr(t, [(3.5, 0), (3.6, 1), (4.12, 1), (4.2, 0)]))
scene2('lock', 'Замок и ключ', 'занято!', 7.0, dict(
    x=[(.9, 0), (1.14, 2, 'lin'), (2.26, 2), (2.56, -30, 'out'), (3.22, -30), (3.52, -6, 'lin'), (4.16, -6), (4.3, -14, 'out'), (5.36, -14), (5.5, -24, 'out'), (5.68, -24), (6.34, 0, 'lin')],
    sq=[(.36, 1), (.42, 1.05), (.58, .88, 'out'), (.75, 1), (1.0, 1), (1.25, .88), (2.2, .86), (2.27, 1.18, 'out'), (2.5, 1), (2.58, .82, 'out'), (2.75, 1), (3.5, .97), (3.7, .9), (4.08, 1.04), (4.16, .95), (4.26, 1.06, 'out'), (4.7, 1), (4.8, .9), (5.3, .86), (5.38, 1.1, 'out'), (5.52, .84, 'out'), (5.7, 1), (6.5, 1)],
    lean=[(.8, 0), (1.0, -.05), (1.26, .2, 'back'), (1.6, .22), (2.22, .24), (2.3, -.24, 'out'), (2.6, 0, 'back'), (2.8, .05), (3.05, -.06), (3.24, .08), (3.5, .05), (3.8, -.05), (4.1, .12), (4.24, -.12, 'out'), (4.6, .04), (4.8, -.16, 'out'), (5.3, -.18), (5.42, -.25, 'out'), (5.6, 0), (5.72, -.03), (6.3, -.03), (6.45, 0)],
    openl=[(1.2, 1), (1.24, 0), (2.18, 0), (2.24, 1)],
    hry=[(.4, -.55), (.48, .4, 'out'), (.7, -.55), (1.0, -.55), (1.25, -.1), (2.2, -.1), (2.28, 1, 'out'), (2.6, -.5), (2.9, -.6), (3.0, -.85), (3.2, .1, 'back'), (3.5, .1), (4.2, .6), (4.4, .1), (4.72, -.3), (4.82, .5, 'out'), (5.3, .2), (5.6, -.55)],
    hly=[(.4, -.55), (.48, .4, 'out'), (.7, -.55), (2.2, -.55), (2.28, 1, 'out'), (2.6, -.5), (4.14, -.5), (4.24, .6, 'out'), (4.5, -.2), (4.72, -.3), (4.82, .5, 'out'), (5.3, .2), (5.6, -.55)],
    rw=[(2.85, 1), (2.98, .3), (3.06, .3), (3.2, 1)],
    lookx=[(.05, 0), (.15, .8), (1.0, 1), (4.2, 1), (5.5, 1), (5.64, 1), (5.76, -.6), (5.9, -.6), (5.98, 1), (6.4, 1), (6.55, 0)],
    looky=[(.02, 0), (.1, 1.1), (.3, .8), (.42, 0), (1.0, 0), (1.26, -.4), (2.2, -.4), (2.3, .2), (3.5, 0), (4.14, .4), (4.24, .9), (4.4, 0), (4.8, -.2), (5.4, 0), (6.4, 0)],
    open=[(1.0, 1), (1.3, 1.1), (2.2, 1.1), (2.27, 1.35, 'out'), (2.8, 1.3), (3.0, 1), (4.36, 1), (4.5, 1.35, 'out'), (5.36, 1.3), (5.5, 1)],
    eye=[(0, 'dot'), (3.24, 'flat'), (3.62, 'angry'), (4.14, 'dot'), (5.36, 'squeeze'), (5.5, 'dot'), (5.68, 'flat'), (6.36, 'dot')]),
    blinks=(.85, 2.9, 6.6, 6.8), pose=g24_pose, back=g24_back, front=g24_front)

# ================================================================ 23 pie
PIEX = 216; CR, CRL, CRD, FILL = 0xE0A048, 0xF6CC7E, 0xA96A2A, 0xC43C5A
def pie(c, x, y, u=0., slice_=False, l=None):
    """Side view on a dish; u = how much has been bitten off from the left, slice_ = one piece is missing on the left."""
    l = C(); x, y = rd(x), rd(y)
    for j in range(0, 16, 2): w = 26 + j * .75; w = rd(w / 2) * 2; l.r(x - w, y - 4 - j, 2 * w, 2, CRD if j < 2 else CR if j < 10 else CRL if j > 12 else FILL)
    for i in range(-38, 38, 8): l.r(x + i, y - 22 - (2 if i % 16 else 0), 6, 4, CRL if i % 16 else CR)
    for i in range(-30, 30, 2): h = rd(6 * math.sqrt(1 - (i / 31) ** 2)) * 2; l.r(x + i, y - 20 - h, 2, h, CRL if h > 9 and i < 0 else CR)
    for i in (-16, 0, 16): l.r(x + i - 1, y - 28 - (2 if not i else 0), 4, 6, FILL)
    for i in range(-30, 32, 12): l.r(x + i, y - 14, 4, 6, CR)
    if slice_: l.r(x - 60, y - 60, 40, 60, -1); l.r(x - 20, y - 24, 4, 20, FILL); l.r(x - 20, y - 26, 4, 4, CRL)
    for bx, by in ((0, -34), (-16, -30), (16, -30), (-4, -16), (10, -14), (-30, -20), (30, -20), (-22, -6), (24, -6))[:int(u)]: l.disc(x + bx, y + by, 13, -1)
    q = l.a >= 0; c.a[q] = l.a[q]
def dish(c, x, y, k=1.): c.r(x - 40, y - 4, 80, 2, 0xE1E8F0); c.r(x - 30, y - 2, 60, 2, 0x8CA3BF)
SLICE = ["......LLLL", "...LLLLCCC", "LLLCCCCCCC", "FFFFFFFFFC", ".FFFFFFFFC", "..CCCCCCCC", "...DDDDDDD"]
G23 = dict(dy=[(.02, -230), (.4, 0, 'in'), (.47, -5, 'out'), (.54, 0, 'in')])
def g23_lift(t): return tr(t, [(3.86, 0), (4.06, 1, 'back')])
def g23_front(c, t, p, b):
    y = GY + tr(t, G23['dy']); hop = tr(t, [(5.9, 0), (6.0, -6, 'out'), (6.3, 60, 'in')]); l = C()
    if t < 6.4: dish(l, PIEX, y + hop); paste(c, l, 0, 0, W, GY)
    if t < 3.86: pie(c, PIEX, y, slice_=t > 1.98)
    elif t < 4.84:
        k = g23_lift(t); u = 9 * frac(t, 4.12, 4.8); x = PIEX + (b.cx - PIEX) * k; pie(c, x + rd(1.5 * sin(t * 60)) * (k > .9), GY + (b.yb + 10 - GY) * k - 20 * sin(pi * clamp(k)), u)
        arm_(c, b, 1); arm_(c, b, -1)
        for i in range(14): t0 = 4.12 + .05 * i; v = (t - t0) / .35; 0 < v < 1 and c.r(b.cx + (hsh(i) - .3) * 60 + 40 * (hsh(i, 1) - .5) * v, b.yb - 22 - 30 * v * (1 - v) + 40 * v * v, 4, 4, (CR, FILL, CRL)[i % 3])
    if .62 < t < 1.84:                                                # the smell reaches out and beckons with a finger
        a, z = tr(t, [(.62, 0), (.95, 1, 'out')]), tr(t, [(1.6, 0), (1.84, 1, 'in')]); ex, ey = b.cx + 36, b.top + 14
        for k in range(48):
            v = k / 47
            if z <= v <= a: x = PIEX - 8 + (ex - PIEX + 8) * v; y = GY - 40 + (ey - GY + 40) * v - 34 * sin(pi * v) + 4 * sin(v * 11 - t * 9); w = 6 if v < .8 else 8; c.r(rd(x / 2) * 2, rd(y / 2) * 2, w, w - 2, 0xF0A85A if k % 6 > 1 else 0xF9D09A)
        if a >= .98 and z < .3: q = .5 + .5 * sin(t * 13); c.line(ex + 2, ey, ex + 2 + 5 * q, ey - 9 + 3 * q, 0xF0A85A, 6)
    if 1.98 < t < 3.05:
        u = tr(t, [(2.3, 0), (2.42, .34, 'st'), (2.6, .67, 'st'), (2.78, 1, 'st')]); hx, hy = b.hr; x0 = PIEX - 32; g = tr(t, [(1.98, 0), (2.24, 1)]); x, y = x0 + (b.cx + 8 - x0) * g, GY - 14 + (b.top + 27 - GY + 14) * g - 12 * sin(pi * g); n = int(10 * u)
        arm_(c, b, 1)
        if u < 1: c.spr(x, y, [('.' * n + r[n:]) for r in SLICE], dict(L=CRL, C=CR, F=FILL, D=CRD), sx=1.5, sy=1.5)
        for i in range(6): v = (t - 2.42 - .09 * i) / .3; 0 < v < 1 and c.r(b.cx + 6 + 14 * (hsh(i) - .5) * 2 * v, b.top + 30 + 26 * v * v, 2, 2, CR)
    for t0, r in ((5.42, 8), (5.74, 13)): u = (t - t0) / .45; puff(c, b.cx + 6, b.top + 16 - 26 * clamp(u), u, r, 4, 8)
    dust(c, PIEX, GY, (t - .4) / .35, 44, 8)
def g23_pose(t, p):
    if 1.0 < t < 1.72: p['lift'] = 7 * tr(t, [(1.0, 0), (1.2, 1), (1.6, 1), (1.72, 0, 'in')]) + 2 * sin(t * 9) * (1.2 < t < 1.6); p['tuck'] = .4
    for q in (2.42, 2.6, 2.78): p['sq'] += .035 * sin(clamp((t - q + .04) / .16) * tau)
    for q in (4.22, 4.36, 4.5, 4.64, 4.78): p['sq'] += .08 * sin(clamp((t - q + .03) / .14) * tau)
    for q in (5.42, 5.74): p['lift'] += 6 * bump(t, q, q + .16)
    pin(p, 1, PIEX - 34, GY - 14, tr(t, [(1.8, 0), (1.94, 1), (1.98, 1), (2.14, 0)])); k = tr(t, [(3.72, 0), (3.84, 1), (3.9, 1), (4.04, 0)]); pin(p, 1, PIEX - 32, GY - 10, k)
scene2('pie', 'Пирог', 'только один кусочек', 6.9, dict(
    x=[(1.0, 0), (1.7, 5), (3.4, 5), (3.7, 8), (4.1, 8), (4.4, 0), (6.3, 0)],
    sq=[(.36, 1), (.42, .92, 'out'), (.6, 1), (.9, 1.06), (1.7, 1.04), (1.78, .88, 'out'), (1.95, 1), (3.1, 1), (3.3, 1.04), (3.6, .84), (3.82, .8), (4.0, 1.08, 'out'), (4.8, 1), (5.0, .98), (5.3, .94), (5.41, .9), (5.48, 1.12, 'out'), (5.62, .96), (5.73, .88), (5.8, 1.16, 'out'), (6.0, .96), (6.2, 1)],
    fat=[(2.42, 1), (2.8, 1.05), (4.2, 1.05), (4.84, 1.5), (5.42, 1.52), (5.5, 1.28, 'back'), (5.74, 1.28), (5.84, 1, 'back')],
    crouch=[(4.3, 0), (4.8, 6), (5.42, 6), (5.8, 0)], spread=[(4.3, 0), (4.8, 3), (5.42, 3), (5.8, 0)],
    lean=[(.8, 0), (1.05, .16), (1.6, .2), (1.75, 0), (1.94, .12), (2.2, 0), (3.0, 0), (3.6, .16), (3.84, .2), (4.04, -.05, 'back'), (4.4, 0), (4.9, 0), (5.1, -.04), (5.3, .03), (5.6, 0)],
    rin=[(2.1, 0), (2.26, 24), (2.86, 24), (3.0, 0), (3.94, 0), (4.08, 14), (4.8, 14), (4.95, 10), (5.4, 10), (5.6, 0)], lin=[(3.94, 0), (4.08, 14), (4.8, 14), (4.95, 10), (5.4, 10), (5.6, 0)],
    hry=[(.8, -.55), (1.1, -.2), (1.7, -.2), (2.2, -.95), (2.9, -.9), (3.05, -.55), (4.06, -.95), (4.8, -.95), (4.96, -1.1), (5.12, -.85), (5.28, -1.1), (5.42, -.4), (5.8, .3, 'out'), (6.1, -.55)],
    hly=[(3.8, -.55), (4.06, -.95), (4.8, -.95), (4.96, -.85), (5.12, -1.1), (5.28, -.85), (5.42, -.4), (5.8, .3, 'out'), (6.1, -.55)],
    lookx=[(.05, 0), (.15, .8), (2.1, .9), (2.24, .1), (2.9, 0), (3.06, -1.1, 'out'), (3.26, -1.1), (3.34, 1.1, 'out'), (3.5, 1.1), (3.58, 0), (3.72, 1, 'out'), (4.0, .6), (4.1, 0), (6.0, .8), (6.3, .8), (6.45, 0)],
    looky=[(.02, 0), (.1, 1), (.3, .7), (.42, 0), (1.0, .4), (1.7, .2), (1.9, -.5), (2.24, -.2), (2.9, 0), (3.72, -.5), (4.1, 0), (6.0, -.6), (6.3, -.6), (6.45, 0)],
    open=[(.78, 1), (.9, .4), (1.0, 0), (1.7, 0), (1.78, 1.2, 'back'), (2.0, 1), (5.44, 1), (5.52, 1.3), (5.66, 1), (5.76, 1), (5.82, 1.35), (6.05, 1)],
    eye=[(0, 'dot'), (2.3, 'happy'), (2.9, 'dot'), (3.72, 'angry'), (4.1, 'squeeze'), (4.84, 'happy'), (5.4, 'dot')]),
    blinks=(3.62, 5.6, 6.2, 6.6), pose=g23_pose, front=g23_front)

# ================================================================ 26 flag
PLX = 98; TEAL, TEALL, TEALD = 0x3BAF93, 0x7FDCC4, 0x2A8A74
G26 = dict(y=[(.02, -230), (.38, 0, 'in'), (6.3, 0), (6.4, -6, 'out'), (6.72, 200, 'in')], wind=[(2.86, 0), (3.2, .75, 'back'), (3.6, .7), (4.0, 1), (5.1, 1), (5.36, 0)], puff=[(1.72, 0), (1.82, .22, 'out'), (2.05, 0)])
def g26_flag(c, t):
    y0 = GY + tr(t, G26['y']); l = C(); w = tr(t, G26['wind']) + tr(t, G26['puff']); sw = .1 * math.exp(-5 * max(0, t - .38)) * sin(t * 40) if t > .38 else 0
    if y0 < 0: return
    l.r(PLX - 2, y0 - 152, 4, 152, 0xA9784A); l.r(PLX - 2, y0 - 152, 2, 152, 0xC99A6A); l.disc(PLX, y0 - 154, 5, 0xF2BC4B); t > .3 and [l.disc(PLX + 7 * k, y0, 6, 0x8A5C3C, .8) for k in (-1, 0, 1)]
    for i in range(0, 58, 2):                                        # cloth column by column: limp it folds down along the pole, in the wind it streams
        v = i / 58; x = PLX + 2 + i * (.32 + .68 * w); hang = (1 - w) * 34 * v ** .7; wave = (3 + 5 * v) * sin(v * 8 - t * (10 + 12 * w)) * (min(1, w * 1.6) * min(1, v * 3)) + (1 - w) * 2 * sin(v * 9) + sw * 60 * v
        yy = rd((y0 - 146 + hang + wave) / 2) * 2; hh = 34; sh = sin(v * 8 - t * (10 + 12 * w)) if w > .3 else sin(i * .9); l.r(rd(x / 2) * 2, yy, 2 if w > .85 else 4, hh, TEALD if sh > .6 else TEAL); l.r(rd(x / 2) * 2, yy, 2 if w > .85 else 4, 2, TEALL)
        if w > .5 and 20 <= i < 42: d = abs(i - 30); q = 10 - d; q > 0 and l.r(rd(x / 2) * 2, yy + 17 - q, 2, 2 * q, 0xFFF0D2)
    paste(c, l, 0, 0, W, GY)
def g26_pose(t, p):
    k = tr(t, [(3.86, 0), (3.98, 1), (6.02, 1), (6.1, 0)]); fly = tr(t, [(4.14, 0), (4.4, 1, 'back'), (5.86, 1), (6.02, 0, 'in')])
    if 3.9 < t < 4.2: p['x'] += .9 * sin(t * 80); pin(p, -1, PLX + 2, 176, k)
    if fly > 0:
        w = tr(t, G26['wind']); f = min(1, w); p['rot'] = fly * (pi / 2 - .12) + f * fly * .16 * sin(t * 15); p['lift'] = fly * (18 + 5 * f * sin(t * 15 - 1)) ; p['tuck'] = 0; p['hlx'], p['hrx'] = -.62, .62
        for n in range(4): p[f'f{n}'] = 0
        p['lean'] = .14 * f * sin(t * 24)
def g26_back(c, t, p, b): g26_flag(c, t)
def g26_front(c, t, p, b):
    dust(c, PLX, GY, (t - .38) / .35, 26, 6)
    if t > 3.9 and t < 4.2: side_arm(c, b, -1)
    for i in range(26):                                               # streaks of wind
        t0 = 2.7 + i * .095; u = (t - t0) / .42; y = 60 + 150 * hsh(i, 9)
        if 0 < u < 1: L = 20 + 26 * sin(pi * u); c.r(-20 + 310 * u, y, L, 2, SMOKE[i % 2]); i % 4 == 0 and c.r(-20 + 310 * u + L, y - 2, 4, 2, SMOKE[i % 2])
    u = (t - 1.66) / .4                                               # its own breath
    if 0 < u < 1: [c.disc(b.cx - 8 - 30 * u - 5 * k, b.top + 2 - 40 * u - 5 * k, (6 - k) * (1 - u) + 2, SMOKE[k]) for k in range(3)]
    dust(c, 150, GY, (t - 6.03) / .4, 44, 8)
    bang(c, b.cx + 10, 118, pop(t, 5.52, 5.84)) if 5.52 < t < 5.84 else 0
scene2('flag', 'Флаг', 'просил ветра — получил', 7.0, dict(
    x=[(.3, 0), (.44, 4, 'out'), (3.2, 4), (3.7, 4), (4.0, 14, 'in'), (4.14, 16), (4.4, 6), (5.86, 6), (6.02, 10), (6.4, 10), (6.7, 0)],
    sq=[(.34, 1), (.4, .92, 'out'), (.6, 1), (1.2, .98), (1.6, 1.16), (1.68, .84, 'out'), (2.0, .92), (2.2, 1), (2.45, .88), (2.8, .88), (3.1, 1.06, 'back'), (3.6, 1), (3.84, .92), (4.1, .96), (4.3, 1.08), (5.1, 1.08), (5.4, 1), (5.86, 1), (6.02, 1.12), (6.06, .66, 'out'), (6.3, .92), (6.45, 1)],
    lean=[(.6, 0), (.8, -.1), (1.2, -.1), (1.6, .1), (1.68, -.18, 'out'), (2.0, -.1), (2.3, 0), (2.5, .05), (2.86, .05), (3.0, .12, 'out'), (3.3, -.08), (3.7, -.1), (3.86, -.2), (4.14, -.26), (6.02, 0)],
    spread=[(3.6, 0), (3.84, 6), (4.14, 6), (4.3, 0)],
    hly=[(.36, -.55), (.44, .4, 'out'), (.7, -.55), (1.0, -.3), (1.6, -.1), (1.7, .1), (2.1, -.55), (2.5, -.9), (2.86, -.9), (3.05, .8, 'out'), (3.2, .3), (3.35, .9), (3.5, .3), (3.66, .9), (3.84, 0), (4.14, .3), (4.36, 1.55), (5.9, 1.6), (6.06, .9), (6.3, -.7), (6.6, -.55)],
    hry=[(.36, -.55), (.44, .4, 'out'), (.7, -.55), (1.0, -.3), (1.6, -.1), (1.7, .1), (2.1, -.55), (2.5, -.9), (2.86, -.9), (3.05, .8, 'out'), (3.2, .3), (3.35, .9), (3.5, .3), (3.66, .9), (3.84, .5), (4.14, 1), (4.36, 1.55), (5.9, 1.6), (6.06, .9), (6.3, -.7), (6.6, -.55)],
    lookx=[(.05, 0), (.15, -.9), (2.2, -.9), (2.4, 0), (2.84, 0), (2.92, -1, 'out'), (3.7, -.9), (4.2, -.6), (4.4, 0), (5.44, 0), (5.52, -1.2, 'out'), (5.86, -1.2), (6.0, 0)],
    looky=[(.02, 0), (.1, 1.1), (1.6, 1.2), (2.1, 1.1), (2.4, -.7), (2.84, -.7), (2.96, 1), (3.7, 1), (4.2, .3), (6.3, 0)],
    open=[(1.3, 1), (1.6, 1.2), (2.4, .7), (2.84, .7), (2.92, 1.35, 'out'), (3.1, 1.2), (3.84, 1), (4.4, .7), (5.8, .7), (6.1, 1)],
    eye=[(0, 'dot'), (1.62, 'squeeze'), (2.0, 'dot'), (3.14, 'happy'), (3.74, 'dot'), (3.92, 'squeeze'), (5.36, 'dot'), (6.02, 'squeeze'), (6.2, 'flat'), (6.62, 'dot')]),
    blinks=(.95, 2.62, 5.5, 6.9), pose=g26_pose, back=g26_back, front=g26_front)

# ================================================================ 20 server stack
RX2, UH = 212, 24; G20 = dict(pat=((1.3, 1), (2.75, 2)))
def g20_red(t):                                                      # which units are "ill": index from the bottom -> 'r'ed or red but 'p'eeking
    s = {}
    if .95 < t < 2.05: s[1] = 1
    if 2.3 < t < 3.5: s[2] = 1
    if 3.72 < t < 5.0: s[0] = s[3] = 1
    if 3.86 < t < 5.0: s[1] = 1
    if 4.0 < t < 5.0: s[2] = 1
    return s
def g20_unit(c, i, x, y, red, t, happy):
    x, y = rd(x), rd(y); c.r(x - 34, y - UH, 68, UH - 2, 0x4E5B70); c.r(x - 34, y - UH, 68, 2, 0x8FA0B8); c.r(x - 34, y - 4, 68, 2, 0x364152); c.r(x - 30, y - UH + 5, 60, 12, 0x2C3646)
    for k in range(5): c.r(x + 6 + 5 * k, y - UH + 7, 2, 8, 0x5D6A80)
    col = ERR if red else 0x5CD07F; hi = 0xFFB3BF if red else 0xC9F7D3; bl = (t * 1.3 + i * .37) % 1 < .07
    for sg in (0, 1):
        X = x - 24 + 13 * sg
        if happy: c.r(X, y - UH + 11, 2, 2, col); c.r(X + 2, y - UH + 9, 3, 2, col); c.r(X + 5, y - UH + 11, 2, 2, col)
        elif red: c.r(X + (2 if sg else 0), y - UH + 8, 4, 2, col); c.r(X, y - UH + 10, 6, 4, col); c.r(X, y - UH + 10, 2, 2, hi)
        elif bl: c.r(X, y - UH + 11, 6, 2, col)
        else: c.r(X, y - UH + 7, 6, 8, col); c.r(X, y - UH + 7, 2, 2, hi)
def g20_rack(c, t):
    y0 = GY + tr(t, [(6.0, 0), (6.1, 4, 'out'), (6.42, -240, 'in')]); red = g20_red(t)
    for i in range(4):
        d = tr(t, [(.04 + .07 * i, -230), (.36 + .09 * i, 0, 'in'), (.42 + .09 * i, -5, 'out'), (.5 + .09 * i, 0, 'in')]); y = y0 - UH * i + d
        if y < -4: continue
        r = i in red; pat = {1: (1.3, 2.05), 2: (2.75, 3.5)}.get(i); pt = pat and pat[0] < t < pat[1]; jx = rd(1.6 * sin(t * 70 + i)) if r and not pt else rd(1.2 * sin(t * 40)) if pt else 0
        if 4.7 < t < 5.9: jx = rd(1.2 * sin(t * 40 + i))
        g20_unit(c, i, RX2 + jx, y, r and not (pt and t > pat[0] + .45), t, (pat and pat[1] - .3 < t < pat[1] + .5) or 5.0 < t < 5.95)
def g20_pose(t, p):
    p['lift'] = 5 * bump(t, .66, .8) + 26 * tr(t, [(4.36, 0), (4.62, 1, 'out'), (5.7, 1), (5.92, 0, 'in')]) + 10 * bump(t, 4.36, 4.66); p['tuck'] = .5
    for a, i in G20['pat']:
        u = t - a
        if -.2 < u < .85: k = tr(u, [(-.2, 0), (0, 1), (.7, 1), (.85, 0)]); pin(p, 1, RX2 - 20 + 12 * sin(u * 17), GY - UH * i - 12, k)
    if 4.62 < t < 5.7: p['x'] += 1.2 * sin(t * 40) * .6
def g20_back(c, t, p, b): g20_rack(c, t)
def g20_front(c, t, p, b):
    for a, i in G20['pat']: -.2 < t - a < .85 and side_arm(c, b, 1)
    dust(c, RX2, GY, (t - .36) / .3, 40, 6)
    for a, z, y in ((1.7, 2.6, GY - UH - 26), (3.15, 4.0, GY - 2 * UH - 26)): u = (t - a) / (z - a); 0 < u < 1 and c.spr(RX2 + 40 + 4 * sin(u * 8), y - 34 * u, TINY, dict(X=0xE5405E))
    for a in (.98, 2.33, 3.75, 3.95, 4.15): u = (t - a) / .5; puff(c, RX2 + (30 if a != 3.95 else -30), GY - UH * 4 - 2 if a > 3 else GY - UH * (2 if a < 2 else 3) + 6, u, 7, 4, 12, seed=a)
    for i in range(7): u = (t - 5.02 - .07 * i) / .8; 0 < u < 1 and c.spr(RX2 + (i - 3) * 13 + 4 * sin(u * 7 + i), GY - 100 - 40 * u - 6 * (i % 2), TINY, dict(X=0xE5405E if i % 2 else 0xF58AA0))
    bang(c, b.cx, b.top - 6, pop(t, 4.04, 4.32)) if 4.04 < t < 4.32 else 0
scene2('servers', 'Стойка серверов', 'погладь и меня', 7.0, dict(
    x=[(1.0, 0), (1.2, 4), (4.1, 4), (4.3, -2), (4.38, -2), (4.66, 72, 'out'), (5.7, 72), (5.96, 8, 'io'), (6.3, 0)],
    sq=[(.62, 1), (.66, .95), (.82, .93, 'out'), (.95, 1), (1.02, 1.05, 'out'), (1.3, 1), (2.0, .98), (2.3, 1), (2.38, 1.08, 'out'), (2.7, 1.04), (3.5, 1), (3.74, 1), (3.82, 1.06, 'out'), (4.02, 1.02), (4.1, 1.12, 'out'), (4.35, .78), (4.46, 1.12, 'out'), (4.7, .98), (5.0, 1.02), (5.2, .97), (5.4, 1.02), (5.7, 1), (5.92, 1.04), (5.98, .82, 'out'), (6.2, 1)],
    lean=[(.95, 0), (1.1, .08), (2.0, .1), (2.2, 0), (2.34, -.05, 'out'), (2.7, .06), (3.45, .05), (3.7, 0), (3.8, -.06, 'out'), (4.06, -.12, 'out'), (4.3, .16), (4.6, .1), (4.75, 0), (4.95, -.07), (5.2, .07), (5.45, -.07), (5.7, 0), (5.84, -.1), (6.0, 0)],
    lw=[(4.44, 1), (4.62, 1.9, 'back'), (5.62, 1.9), (5.8, 1)], rw=[(4.44, 1), (4.62, 1.9, 'back'), (5.62, 1.9), (5.8, 1)],
    hly=[(.95, -.55), (3.74, -.55), (3.82, 0, 'out'), (4.04, 0), (4.12, .9, 'out'), (4.35, -.8), (4.48, .7, 'out'), (4.66, .1), (5.65, .1), (5.96, -.55)],
    hry=[(.95, -.55), (2.3, -.55), (2.4, 0), (2.7, -.55), (3.74, -.55), (3.82, 0, 'out'), (4.04, 0), (4.12, .9, 'out'), (4.35, -.8), (4.48, .7, 'out'), (4.66, .1), (5.65, .1), (5.96, -.55)],
    lookx=[(.05, 0), (.15, .8), (1.0, 1), (2.05, 1), (2.15, .5), (2.32, .5), (2.4, 1, 'out'), (3.5, 1), (4.3, 1), (4.7, 0), (5.7, 0), (6.0, .9), (6.4, .9), (6.55, 0)],
    looky=[(.02, 0), (.1, 1.1), (.5, .8), (.7, .2), (1.0, -.5), (2.3, -.4), (2.42, .3), (3.5, .3), (3.74, .9), (3.84, -.6, 'out'), (3.98, .2), (4.1, .9), (4.4, .4), (4.7, 0), (6.0, .2), (6.36, 1.2), (6.55, 0)],
    open=[(.95, 1), (1.02, 1.3, 'out'), (1.3, 1), (2.3, 1), (2.38, 1.3, 'out'), (2.7, 1), (3.72, 1), (3.8, 1.3, 'out'), (4.3, 1.35), (4.6, 1)],
    eye=[(0, 'dot'), (1.66, 'happy'), (2.06, 'dot'), (3.1, 'happy'), (3.52, 'dot'), (4.34, 'squeeze'), (4.72, 'happy'), (5.74, 'dot')]),
    blinks=(.8, 2.2, 6.0, 6.75), pose=g20_pose, back=g20_back, front=g20_front)

# ================================================================ 19 repair: leaking pipes
PIPE, PIPEL, PIPED, WATER, WATERL = 0x8C9BB0, 0xC3CEDC, 0x5F6E84, 0x5CB4E6, 0xC4E8FA
PXL, PXR, PYT, VX = 86, 200, 132, 176
LEAKS = dict(r=((.62, 1.52), (2.45, 2.76), (4.36, 5.02)), l=((1.9, 2.24), (4.36, 5.0)), t=((2.98, 3.36), (4.36, 5.04)))
def g19_pipes(c, t):
    y0 = tr(t, [(.02, -250), (.4, 0, 'in'), (.47, -6, 'out'), (.54, 0, 'in'), (6.1, 0), (6.2, 5, 'out'), (6.5, -260, 'in')]); j = rd(1.4 * sin(t * 85)) if 3.5 < t < 5.0 else 0; T = PYT + y0; B = GY + y0
    if B < 0: return
    for x in (PXL, PXR): c.r(x - 6 + j, T, 12, B - T, PIPE); c.r(x - 6 + j, T, 4, B - T, PIPEL); c.r(x + 4 + j, T, 2, B - T, PIPED); c.r(x - 10, B - 4, 20, 4, PIPED)
    c.r(PXL - 6, T - 6 + j, PXR - PXL + 12, 12, PIPE); c.r(PXL - 6, T - 6 + j, PXR - PXL + 12, 4, PIPEL); c.r(PXL - 2, T + 4 + j, PXR - PXL + 4, 2, PIPED)
    for x, y in ((PXL, 180), (PXR, 180)): c.r(x - 9 + j, y + y0 - 8, 18, 16, PIPED); c.r(x - 9 + j, y + y0 - 8, 18, 4, PIPEL); c.r(x - 9 + j, y + y0 - 4, 14, 8, PIPE)
    c.r(CX - 9, T - 9 + j, 18, 18, PIPED); c.r(CX - 9, T - 9 + j, 14, 14, PIPE); c.r(CX - 9, T - 9 + j, 18, 4, PIPEL)
    if 3.5 < t < 4.36: u = ((t - 3.5) * 2.4) % 1; x = PXL + (PXR - PXL) * u; c.r(x - 8, T - 9, 16, 18, PIPE); c.r(x - 8, T - 9, 16, 4, PIPEL)      # the pressure looks for a way out
    a = tr(t, [(4.6, 0), (4.96, 2.4 * pi, 'lin'), (5.06, 2.4 * pi)]); vy = T + 18; c.r(VX - 3, T + 4, 6, 12, PIPED); w = 13 * (.55 + .45 * abs(cos(a))); c.r(VX - w, vy - 3, 2 * w, 7, 0xE5405E); c.r(VX - w, vy - 3, 2 * w, 2, 0xF58AA0); c.r(VX - w + (2 * w - 4) * (.5 + .5 * sin(a)), vy - 3, 4, 7, 0xB2324A)
def jet(c, t, wins, x, y, vx, vy, n=22, end=GY):
    for a, z in wins:
        for i in range(int((z - a) / .022) + 1):
            t0 = a + i * .022; u = (t - t0) / .42
            if 0 < u < 1 and t0 < z:
                k = min(1, (t0 - a) / .1); X = x + (vx * (.75 + .5 * hsh(i)) * k) * u; Y = y + vy * (.7 + .6 * hsh(i, 1)) * k * u + 90 * u * u; Y < end - 2 and c.r(rd(X / 2) * 2, rd(Y / 2) * 2, 4, 4, WATER if i % 3 else WATERL)
def wrench(c, x, y, a): c.spr(x, y, [".XX..XX.", "XXL..XXX", "XXL..XXX", "XXXLXXXX", ".XXLXXX.", "..XLXX..", "..XLXX..", "..XLXX..", "..XLXX..", "..XLXX..", "..XXXX..", "...XX..."], dict(X=0xE98A3A, L=0xF9C48A), ay=9, rot=a, sx=1.2, sy=1.2)
def g19_a(t): return tr(t, [(.8, .5), (.98, 0), (1.06, 0), (1.18, -.6), (1.24, 0), (1.36, -.6), (1.42, 0), (1.54, -.7), (1.7, .2)])
def g19_back(c, t, p, b):
    g19_pipes(c, t)
    if .74 < t < .84: wrench(c, *b.hr, .6)
def g19_front(c, t, p, b):
    jet(c, t, LEAKS['r'], PXR - 8, 178, -46, -30); jet(c, t, LEAKS['l'], PXL + 8, 176, 46, -30); 
    for sg in (-1, 1): jet(c, t, LEAKS['t'], CX, PYT + 6, 34 * sg, -8, end=b.top if t < 3.4 else GY)
    if .84 <= t < 2.6: wrench(c, b.hr[0] + 2, b.hr[1], g19_a(t)); side_arm(c, b, 1)
    elif 2.6 <= t < 3.2: u = (t - 2.6) / .6; y = min(GY - 14, 180 + 160 * u * u); wrench(c, 182 + 10 * u, y, -4 * min(1, u * 1.6)) if u < .95 else 0
    if t > 2.0 and t < 4.5: side_arm(c, b, -1); t > 2.6 and side_arm(c, b, 1)
    if 4.5 < t < 5.1: side_arm(c, b, 1)
    dust(c, 90, GY, (t - .4) / .35, 26, 5); dust(c, 200, GY, (t - .4) / .35, 26, 5)
    for i in range(12): u = (t - 5.36 - .015 * i) / .4; sg = 1 if i % 2 else -1; 0 < u < 1 and c.r(b.cx + sg * (24 + 40 * hsh(i) * u), 164 + 26 * hsh(i, 1) - 20 * u + 50 * u * u, 4 if u < .6 else 2, 4 if u < .6 else 2, WATER)
    y = tr(t, [(5.62, PYT + 8), (5.72, PYT + 12), (5.92, b.top, 'in')])
    if 5.62 < t < 5.92: c.r(CX - 3, y, 5, 6, WATER); c.r(CX - 2, y - 2, 3, 2, WATER)
    u = (t - 5.92) / .22; 0 < u < 1 and [c.r(CX + 14 * u * k, b.top - 8 * u * (1 - u) * 4, 4, 4, WATER) for k in (-1, 1)]
    bang(c, VX + 24, 156, pop(t, 4.12, 4.5), 0xE5405E) if 4.12 < t < 4.5 else 0
def g19_pose(t, p):
    p['lift'] = 8 * bump(t, .41, .58) + 9 * bump(t, 4.46, 4.62)
    if 3.4 < t < 4.4: p['x'] += .9 * sin(t * 90)
    if 5.32 < t < 5.6: p['x'] += 3 * sin(t * 60)
    a = g19_a(t); pin(p, 1, 186 + 3 * sin(-a), 186 - 4 * a, tr(t, [(.9, 0), (1.0, 1), (1.56, 1), (1.7, 0)])); pin(p, 1, PXR - 6, 180, tr(t, [(2.6, 0), (2.76, 1), (4.36, 1), (4.42, 0)])); pin(p, -1, PXL + 6, 180, tr(t, [(2.08, 0), (2.24, 1), (4.36, 1), (4.42, 0)]))
    pin(p, 1, VX + 8 * sin(t * 40), 156, tr(t, [(4.48, 0), (4.58, 1), (5.0, 1), (5.12, 0)]))
scene2('pipes', 'Ремонт', 'три течи, две руки и голова', 7.0, dict(
    x=[(.7, 0), (1.0, 6), (1.7, 6), (2.0, 0), (2.2, -8, 'out'), (2.6, -8), (2.74, 0, 'out'), (4.44, 0), (4.58, 2), (5.1, 2), (5.6, 0)],
    sq=[(.36, 1), (.41, .94), (.6, .9, 'out'), (.75, 1), (1.12, .95), (1.2, 1.02), (1.3, .95), (1.38, 1.02), (1.46, .93), (1.56, 1.05), (1.9, 1), (1.96, 1.07, 'out'), (2.2, .95), (2.45, 1), (2.76, .94), (3.02, .9), (3.16, .82), (3.36, 1.42, 'back'), (4.36, 1.42), (4.46, .85, 'in'), (4.6, 1.08), (5.0, 1), (5.2, .94), (5.5, 1.02), (5.9, 1), (5.94, .92, 'out'), (6.1, 1)],
    lean=[(.8, 0), (1.0, .08), (1.18, .02), (1.24, .1), (1.36, .02), (1.42, .1), (1.54, 0), (1.9, 0), (2.0, .1, 'out'), (2.22, -.14, 'back'), (2.44, -.08), (2.52, -.14), (2.74, .08, 'back'), (3.0, 0), (4.36, 0), (4.5, -.05), (4.64, .05), (5.1, 0)],
    hry=[(.55, -.55), (.72, -.8), (.9, -.3, 'back'), (1.7, .2), (1.85, .1), (1.96, .7, 'out'), (2.4, -.3), (4.36, -.4), (4.5, .5), (5.1, -.3), (5.4, -.4), (5.7, -.55)], hly=[(1.6, -.55), (1.72, .3), (1.88, -.3), (1.96, .7, 'out'), (2.2, -.4), (4.36, -.4), (4.5, .4, 'out'), (5.1, -.55)],
    rw=[(.58, 1), (.74, .3), (.8, .3), (.92, 1)],
    lookx=[(.05, 0), (.15, .8), (.6, 1), (1.6, 1), (1.7, 0), (1.92, 0), (1.98, -1.1, 'out'), (2.4, -1.1), (2.5, 1.1, 'out'), (2.92, 1), (3.02, 0), (3.5, 0), (3.6, -1, 'out'), (3.8, -1), (3.88, 1, 'out'), (4.3, .9), (4.6, .9), (5.05, .5), (5.3, 0)],
    looky=[(.02, 0), (.1, 1.1), (.3, .8), (.42, 0), (.7, -.4), (1.6, -.3), (1.75, 0), (2.94, 0), (3.02, 1.2, 'out'), (3.2, .9), (3.36, 0), (3.88, 0), (4.08, 1.1, 'out'), (4.95, 1.1), (5.2, 0), (5.6, 0), (5.7, 1), (5.9, 1), (5.98, 0), (6.2, .3), (6.4, 0)],
    open=[(1.9, 1), (1.97, 1.35, 'out'), (2.3, 1.1), (2.46, 1), (2.52, 1.35, 'out'), (2.8, 1.1), (3.0, 1.35), (3.2, 1), (4.04, 1), (4.12, 1.35, 'out'), (4.5, 1)],
    eye=[(0, 'dot'), (1.0, 'flat'), (1.6, 'happy'), (1.9, 'dot'), (3.12, 'squeeze'), (3.52, 'dot'), (4.44, 'squeeze'), (4.56, 'angry'), (5.02, 'flat'), (5.32, 'squeeze'), (5.6, 'dot'), (5.9, 'squeeze'), (6.04, 'flat'), (6.36, 'dot')],
    br=[(3.3, 1), (3.4, 0), (4.4, 0), (5, 1)]),
    blinks=(.88, 3.72, 6.7), pose=g19_pose, back=g19_back, front=g19_front)

# ================================================================ 13 writing code
MX = 208; SYN = (0xE98A6A, 0x8FD3A5, 0xE8C56A, 0x8FB4F0, 0xC79BF0, 0xC3CEDC)
LINES = [(0, (18, 26)), (2, (10, 22, 14)), (2, (26, 12)), (4, (14, 8, 24)), (4, (20, 30)), (6, (12, 18, 10)), (4, (30, 10)), (2, (8, 24, 16)), (0, (6,)), (0, (22, 14))]
G13 = dict(y=[(.02, -230), (.4, 0, 'in'), (.47, -7, 'out'), (.54, 0, 'in'), (6.2, 0), (6.28, 4, 'out'), (6.54, -240, 'in')], typed=[(1.0, 0), (1.5, 1.6, 'lin'), (1.9, 4, 'lin'), (2.7, 10, 'lin')])
def g13_screen(c, t):
    y0 = GY + tr(t, G13['y'])
    if y0 < 0: return
    c.r(MX - 22, y0 - 4, 44, 4, CASED); c.r(MX - 5, y0 - 16, 10, 12, CASED); X, Y = MX - 58, rd(y0 - 122); c.r(X, Y, 116, 108, CASE); c.r(X, Y, 116, 3, CASEL); c.r(X + 4, Y + 4, 108, 98, 0x232C3F); c.r(X + 4, Y + 4, 108, 8, 0x35425C)
    for k in range(3): c.r(X + 8 + 7 * k, Y + 6, 4, 4, (0xE5405E, 0xF2BC4B, 0x4DB56A)[k])
    if t < .7 or t > 6.12: return
    n = tr(t, G13['typed']); sel = tr(t, [(3.98, 0), (4.26, 10, 'lin')]); caret = None
    if t < 4.56:
        for i, (ind, segs) in enumerate(LINES):
            f = clamp(n - i); x = X + 16 + ind * 2; y = Y + 17 + 8 * i; tot = sum(segs) + 4 * (len(segs) - 1); rem = tot * f
            if f <= 0: break
            if sel > i: c.r(X + 12, y - 2, 96, 8, 0x4666A8)
            for k, w in enumerate(segs): ww = min(w, rem); ww > 0 and c.r(x, y, rd(ww / 2) * 2, 4, SYN[(i * 2 + k) % 6]); x += w + 4; rem -= w + 4
            caret = (X + 18 + ind * 2 + tot * f, y)
    else:
        f = tr(t, [(4.98, 0), (5.1, .3, 'lin'), (5.2, .3), (5.34, .7, 'lin'), (5.42, .7), (5.52, 1, 'lin')]); x, y = X + 18, Y + 50; rem = 74 * f
        for k, w in enumerate((18, 30, 18)): ww = min(w, rem); ww > 0 and c.r(x, y, rd(ww / 2) * 2, 6, SYN[(3, 2, 1)[k]]); x += w + 4; rem -= w + 4
        caret = (X + 20 + 74 * f, y)
    if caret is None: caret = (X + 18, Y + 17)
    if (1.0 < t < 2.72 or 4.98 < t < 5.52 or int(t * 3.4) % 2 == 0): c.r(*caret[:1], caret[1] - 2, 2, 10 if t > 4.56 else 8, 0xF6F1E7)
    if t > 5.66: k = tr(t, [(5.66, 0), (5.84, 1, 'back')]); c.disc(MX, Y + 78, 13 * k, OK_); k > .6 and c.spr(MX, Y + 78, TICK, dict(X=0xFFFFFF), sx=k, sy=k)
def g13_keys(c, t, b):
    k = tr(t, [(.6, 0), (.92, 1, 'back'), (6.0, 1), (6.2, 0)]); x0, y0 = b.hr; x = x0 + 4 + (b.cx - x0 - 4) * k; y = y0 + (b.yb + 1 - y0) * k; o = lambda q: b.off(q) if k > .9 else 0
    for i in range(-32, 32): c.r(x + i, y - 5 + o(x + i), 1, 13, CASED); c.r(x + i, y - 5 + o(x + i), 1, 2, CASE); c.r(x + i, y + 6 + o(x + i), 1, 2, 0x35425C)
    for i in range(9): hit = (1.0 < t < 2.7 or 4.98 < t < 5.5) and hsh(int(t * 14), i) > .72; c.r(x - 28 + 6 * i + (i > 6) * 2, y - 1 + o(x - 28 + 6 * i) + hit, 4, 2, 0x8FB4F0 if hit else 0xA9B4C4)
    c.r(x - 12, y + 3 + o(x), 24, 2, 0xA9B4C4)
def g13_pose(t, p):
    if 1.0 < t < 2.72: q = tr(t, [(1.0, 0), (1.5, 5, 'lin'), (2.7, 22, 'lin')]) * pi; p['hly'] += .5 * abs(sin(q / 2)); p['hry'] += .5 * abs(cos(q / 2)); p['sq'] += .018 * sin(q)
    if 4.98 < t < 5.1 or 5.2 < t < 5.34 or 5.42 < t < 5.52: p['hly'] += .4 * abs(sin(t * 30)); p['hry'] += .4 * abs(cos(t * 30))
def g13_back(c, t, p, b):
    g13_screen(c, t)
    if .6 < t < .72 or 6.1 < t < 6.2: g13_keys(c, t, b)
def g13_mid(c, t, p, b):
    if .72 <= t <= 6.1: g13_keys(c, t, b)
def g13_front(c, t, p, b):
    dust(c, MX, GY, (t - .4) / .35, 36, 7)
    for i in range(20):                                               # ten lines fall apart
        u = (t - 4.56 - .012 * (i % 10)) / .5; x = MX - 44 + 84 * hsh(i); y = GY - 105 + 8 * (i % 10)
        if 0 < u < 1: c.r(x + 20 * (hsh(i, 1) - .5) * u, y + 60 * u * u - 12 * u, 6 if u < .5 else 2, 4 if u < .5 else 2, SYN[i % 6])
    for i in range(3): t0 = 3.0 + .24 * i; q = pop(t, t0, 3.86); t0 < t < 3.86 and c.disc(b.cx + 4 + 11 * i, b.top - 12 - 3 * i, 3.6 * q, 0x9FAABC)
scene2('code', 'Пишет код', 'десять строк, и одна верная', 6.9, dict(
    x=[(.24, 0), (.5, -42, 'out'), (2.86, -42), (3.05, -46), (3.9, -46), (4.1, -42), (6.3, -42), (6.62, 0, 'io')],
    sq=[(.1, 1), (.24, .86), (.32, 1.08, 'out'), (.52, .9, 'out'), (.7, 1), (2.7, .96), (2.78, 1.08, 'out'), (3.0, 1), (3.5, .97), (3.9, 1.03), (4.3, 1), (4.46, 1.06), (4.56, .84, 'in'), (4.7, 1), (4.95, 1.02), (5.55, 1), (5.7, .92), (5.84, 1.08, 'out'), (6.0, 1), (6.28, .9), (6.4, 1.06), (6.62, .94), (6.75, 1)],
    lean=[(.2, 0), (.34, -.12), (.56, 0), (1.0, .05), (1.8, .09), (2.7, .14), (2.8, -.08, 'out'), (3.05, -.05), (3.3, -.13), (3.6, .1), (3.86, .1), (4.0, 0), (4.4, .02), (4.56, .1, 'in'), (4.72, 0), (5.0, .05), (5.6, .05), (5.84, -.08, 'out'), (6.2, 0), (6.3, .1), (6.6, 0)],
    lin=[(.74, 0), (.92, 14), (2.72, 14), (2.82, 8), (3.9, 8), (4.0, 14), (5.7, 14), (6.0, 10), (6.1, 0)], rin=[(.8, 0), (.94, 14), (2.76, 14), (2.9, 8), (3.9, 8), (4.0, 14), (5.7, 14), (6.0, 10), (6.1, 0)],
    hly=[(.24, -.55), (.36, .4, 'out'), (.6, -.55), (.92, -1.25), (6.0, -1.25), (6.2, -.55)],
    hry=[(.24, -.55), (.36, .4, 'out'), (.6, -.7), (.94, -1.25), (4.3, -1.25), (4.44, .1), (4.56, -1.4, 'in'), (4.8, -1.25), (6.0, -1.25), (6.24, -.7), (6.5, -.55)],
    rw=[(.5, 1), (.62, .3), (.7, .3), (.84, 1), (6.02, 1), (6.14, .3), (6.24, .3), (6.4, 1)],
    lookx=[(.06, 0), (.2, .9), (.6, 1), (3.1, 1), (6.2, 1), (6.5, .8), (6.75, 0)],
    looky=[(.02, 0), (.12, 1.2), (.4, .6), (1.0, .9), (2.7, .1), (2.86, .2), (3.0, 1.1), (3.7, .1), (3.96, .3), (4.4, .3), (4.6, .6), (5.5, .5), (6.2, .5), (6.42, 1.2), (6.7, 0)],
    openl=[(3.24, 1), (3.3, .55), (3.6, .55), (3.68, 1)], openr=[(3.6, 1), (3.68, .55), (3.9, .55), (3.98, 1)],
    eye=[(0, 'dot'), (1.5, 'flat'), (1.95, 'angry'), (2.74, 'dot'), (4.4, 'angry'), (4.6, 'dot'), (5.7, 'happy'), (6.16, 'dot')]),
    blinks=(.78, 1.4, 2.96, 4.82, 6.74), pose=g13_pose, back=g13_back, mid=g13_mid, front=g13_front)

# ================================================================ 37 leaf in the wind
MAPLE = ["......R......", "..R..RRR..R..", "..RR.RLR.RR..", "R..RRRLRRR..R", "RRRRLRLRLRRRR", ".RRRRLLLRRRR.", "..RRRRLRRRR..", ".RRRRLLLRRRR.", "...RRRLRRR...", "......D......", "......D......"]
MAPP = dict(R=0xC9472F, L=0xEE9A62, D=0x7A3A22)
LX37 = [(.05, 262), (.5, 226), (.9, 246), (1.3, 212), (1.6, 206), (1.74, 236, 'out'), (2.1, 214), (2.36, 176), (2.56, 96, 'io'), (2.8, 74), (3.1, 92), (3.3, 96), (3.5, 66, 'out'), (3.95, 96), (4.4, 140), (4.85, 98), (5.2, 112), (5.95, 112), (6.1, 104), (6.7, -30, 'in')]
LY37 = [(.05, -20), (.5, 92), (.9, 118), (1.3, 150), (1.6, 156), (1.74, 116, 'out'), (2.1, 130), (2.36, 148), (2.5, 118), (2.8, 132), (3.1, 146), (3.3, 134), (3.5, 78, 'out'), (3.95, 96), (4.4, 122), (4.85, 140), (5.2, 158, 'in')]
def g37_leaf(c, t, p, b):
    if t < .05 or t > 6.7: return
    x, y = tr(t, LX37), tr(t, LY37); a = clamp((tr(t + .06, LX37) - tr(t - .06, LX37)) * -.05, -.9, .9)
    if t >= 5.2: k = tr(t, [(5.2, 1), (5.95, 1), (6.1, 0)]); y = (b.top - 5 + b.off(b.cx)) * k + (1 - k) * (148 - 70 * EASE['out'](frac(t, 6.1, 6.7))); a = -.2 * math.exp(-5 * (t - 5.2)) * cos((t - 5.2) * 16) if t < 5.95 else 1.2 * frac(t, 5.95, 6.4)
    w = 1 if t > 5.0 and t < 6 else .55 + .45 * abs(cos(t * 5.3)); rspr(c, x, y, MAPLE, MAPP, rot=a, ay=8, sx=1.5 * w, sy=1.5)
def g37_look(t, p):                                                  # the eyes never leave the leaf
    k = tr(t, [(.05, 0), (.25, 1), (3.5, 1), (3.62, 0)]); x, y = tr(t, LX37), tr(t, LY37); p['lookx'] += k * clamp((x - CX - p['x']) / 60, -1.1, 1.1); p['looky'] += k * clamp((165 - y) / 45, -1, 1.2)
def g37_pose(t, p):
    p['lift'] = 12 * bump(t, 1.52, 1.84) + 16 * bump(t, 2.32, 2.7) + 34 * bump(t, 3.2, 3.62); p['tuck'] = 1 if p['lift'] > 2 else 0; g37_look(t, p)
def g37_front(c, t, p, b):
    g37_leaf(c, t, p, b); dust(c, b.cx, GY, (t - 3.62) / .4, 44, 8); puff(c, b.cx + 40, b.top + 20, (t - 4.06) / .55, 8, 4, 3)
    for i in range(16):
        t0 = .1 + i * .1 if i < 6 else 5.7 + (i - 6) * .07; u = (t - t0) / .5; y = 50 + 130 * hsh(i, 4); sg = -1
        if 0 < u < 1: L = 14 + 18 * sin(pi * u); c.r(290 - 320 * u, y + 6 * sin(u * 5), L, 2, SMOKE[i % 2])
scene2('leaf', 'Лист на ветру', 'перестал ловить — прилетел сам', 7.0, dict(
    x=[(1.5, 0), (1.84, 16, 'lin'), (2.3, 16), (2.7, -22, 'lin'), (3.2, -22), (3.62, -28, 'lin'), (6.15, -28), (6.68, 0, 'lin')],
    sq=[(1.2, 1), (1.48, .8), (1.58, 1.14, 'out'), (1.84, 1), (1.9, .84, 'out'), (2.05, .98), (2.28, .8), (2.4, 1.14, 'out'), (2.7, 1), (2.76, .82, 'out'), (2.92, .95), (3.14, .66), (3.26, 1.24, 'out'), (3.58, 1.05), (3.66, .56, 'out'), (3.9, .7), (4.06, .9), (4.2, .78), (4.8, .84), (5.18, .85), (5.24, .8, 'out'), (5.4, .87, 'back'), (5.9, .92), (6.2, 1), (6.4, 1.03), (6.6, 1)],
    crouch=[(3.8, 0), (4.2, 5), (5.6, 5), (6.1, 0)], spread=[(3.6, 0), (3.68, 8, 'out'), (4.0, 5), (5.6, 4), (6.1, 0)],
    lean=[(.3, 0), (.5, .05), (.9, -.03), (1.3, .08), (1.5, .16), (1.7, .06), (2.0, .02), (2.28, .1), (2.46, -.16), (2.7, -.06), (3.14, -.06), (3.4, -.16), (3.64, 0), (4.1, 0), (4.3, .05), (4.7, 0), (5.95, 0), (6.15, -.09), (6.5, 0)],
    hry=[(1.3, -.55), (1.48, -.8), (1.6, .7, 'out'), (1.72, .2, 'in'), (1.9, -.4), (2.28, -.7), (2.44, .6, 'out'), (2.6, .1, 'in'), (2.8, -.55), (3.14, -.9), (3.28, 1.5, 'out'), (3.5, 1.5), (3.64, .4), (3.9, -.9), (5.6, -.95), (6.0, -.55), (6.2, .7, 'back'), (6.34, .4), (6.46, .8), (6.75, -.55)],
    hrx=[(1.48, .62), (1.6, 1.05), (1.8, .62), (6.1, .62), (6.2, .75), (6.7, .62)],
    hly=[(2.28, -.55), (2.44, .9, 'out'), (2.56, .2, 'in'), (2.8, -.55), (3.14, -.9), (3.28, 1.5, 'out'), (3.5, 1.5), (3.64, .4), (3.9, -.9), (5.6, -.95), (6.1, -.55)],
    hlx=[(2.28, -.62), (2.44, -1.05), (2.7, -.62)],
    lookx=[(5.95, 0), (6.2, -.9), (6.6, -.9), (6.8, 0)],
    looky=[(3.62, 0), (3.8, -.9), (4.5, -.9), (4.8, -.5), (5.22, -.2), (5.32, 1.2, 'out'), (5.9, 1.2), (6.2, .7), (6.6, .5), (6.8, 0)],
    open=[(1.7, 1), (1.76, 1.3, 'out'), (2.0, 1), (3.5, 1), (3.76, .6), (5.18, .6), (5.28, 1.35, 'out'), (5.55, 1.2), (5.9, 1)],
    eye=[(0, 'dot'), (3.58, 'squeeze'), (3.8, 'dot'), (4.1, 'flat'), (5.2, 'dot'), (5.6, 'happy'), (5.98, 'dot')]),
    blinks=(1.1, 2.06, 4.0, 6.85), pose=g37_pose, front=g37_front)

# ================================================================ 25 shield
SHB, SHL, SHD, SHY = 0x4A7FD0, 0x8FB8F4, 0x345C9C, 0xF2BC4B
HITS = (1.3, 1.62, 1.9)
def shield(c, x, y, a=0., sx=1., sy=1.):
    """(x, y) = centre; a kite of 48x60 px."""
    l = C() if a else c
    for j in range(0, 60, 2):
        w = 24 if j < 30 else 24 * math.sqrt(max(0, 1 - ((j - 30) / 31) ** 1.8)); w = max(2, rd(w * sx / 2) * 2); yy = y + 30 - (60 - j) * sy
        l.r(x - w, yy, 2 * w, 2, SHY if j < 4 else 0xE1A33A if w <= 6 else SHB)
        if j >= 4 and w > 6: l.r(x - w, yy, 4, 2, SHY); l.r(x + w - 4, yy, 4, 2, 0xE1A33A); l.r(x, yy, w - 4, 2, SHD)
    l.spr(x, y + 30 - 36 * sy, BIGH, dict(X=0xFFF6E6, L=0xFFF6E6, D=0xDCCFB0), sx=sx, sy=sy) if sy > .3 else 0
    if a: spin_layer(c, l, x, y + 26, a)
def g25_push(t): return sum(-8 * (1 - math.exp(-14 * (t - h))) for h in HITS if t > h)
def g25_place(t, b):
    hx, hy = b.hr; k = tr(t, [(.3, 0), (.6, 1, 'back')]); return 146 + (hx + 15 - 146) * k, min(GY - 30, hy + 4 - 6 * sin(pi * min(1, k)))
def g25_shield(c, t, b):
    x, y = g25_place(min(t, 5.66), b); a = -sum(.12 * math.exp(-9 * (t - h)) * cos((t - h) * 30) for h in HITS if t > h) if t < 3 else 0
    if t > 5.62: u = tr(t, [(5.62, 0), (5.96, .87, 'in'), (6.02, .8, 'out'), (6.1, .87, 'in')]); y = tr(t, [(5.62, y), (5.74, GY - 30, 'in'), (6.3, GY - 30), (6.4, GY - 34, 'out'), (6.6, GY + 40, 'in')]); l = C(); shield(l, x + 6 * u, y, 0, 1, 1 - u); paste(c, l, 0, 0, W, GY); return
    shield(c, x, y, a if abs(a) > .03 else 0)
def snowball(c, x, y, r=9): c.disc(x, y, r, 0xC4D6EA); c.disc(x - 1, y - 1, r - 2, 0xF7FBFF)
def splat(c, x, y, u, sg=1, n=12):
    if 0 < u < 1:
        for i in range(n): a = pi * (i + .5) / n - pi / 2; X = x + sg * 44 * cos(a) * u; Y = y - 40 * sin(a) * u * (.6 + .5 * hsh(i)) + 56 * u * u; Y < GY - 3 and c.disc(X, Y, 5.5 * (1 - u) + 1, 0xF7FBFF if i % 3 else 0xB9CDE4)
def g25_front(c, t, p, b):
    if .42 <= t < 6.66: g25_shield(c, t, b)
    for h in HITS + (2.84,):
        u = (t - h + .34) / .34; x1, y1 = (b.cx + 38 + 43, 178) if h < 2.8 else (b.cx + 22, 172)
        if 0 < u < 1: snowball(c, 292 + (x1 - 292) * u, 120 + (y1 - 120) * u - 60 * u * (1 - u))
        splat(c, x1, y1, (t - h) / .45)
    if 2.84 < t < 3.62:                                               # full in the face
        for i in range(-24, 25, 2): x = b.cx + i + b.lx; k = math.sqrt(1 - (i / 26) ** 2); y = b.top + 14; t < 3.4 and c.r(x, y - 11 * k + b.off(x), 2, 22 * k + 5 * hsh(i, 7) * k, 0xF7FBFF if hsh(i, 3) < .8 else 0xC4D6EA)
        if 3.14 < t < 3.4: [c.r(x_ + b.lx, y_ + 1, 5, 9, INK) for x_, y_ in b.eyes]
    for i in range(22): u = (t - 3.4 - .012 * i) / .45; sg = 1 if i % 2 else -1; y = 168 + 16 * hsh(i, 2) - 24 * u + 60 * u * u; 0 < u < 1 and y < GY - 3 and c.r(b.cx + sg * (14 + 50 * hsh(i) * u), y, 4, 4, 0xF7FBFF if i % 3 else 0xB9CDE4)
    if t > 4.72 and t < 5.75:                                         # the giant one
        u = frac(t, 4.72, 5.56); sx, sy = g25_place(5.5, b)[:2]; x = 262 + (sx + 4 - 262) * EASE['io'](u) + 12 * sin(u * 9) * (1 - u); y = 70 + (sy - 34 - 70) * u; c.spr(x, y, ["..X..", "X.X.X", ".XXX.", "XXXXX", ".XXX.", "X.X.X", "..X.."], dict(X=0x7FA8E0), sx=1.5, sy=1.5) if t < 5.66 else 0
    u = (t - 5.56) / .16; 0 < u < 1 and [c.r(g25_place(5.5, b)[0] + 4 + 9 * k * (1 + u), g25_place(5.5, b)[1] - 40 - 6 * u - (0 if k else 4), 2, 4, 0x8FB8E8) for k in (-1, 0, 1)]
    dust(c, 200, GY, (t - 5.96) / .4, 40, 8)
def g25_pose(t, p):
    p['x'] += g25_push(t) * tr(t, [(5.9, 1), (6.6, 0)]); p['sq'] -= sum(.1 * math.exp(-9 * (t - h)) * abs(cos((t - h) * 12)) for h in HITS if t > h)
    if 3.4 < t < 3.64: p['x'] += 4 * sin((t - 3.4) * 60)
    q = tr(t, [(3.86, 0), (4.6, 1, 'in'), (4.66, 0)]); p['quake'] = 2.6 * q * (1 if int(t * 25) % 2 else -1) if q > .1 else 0
    if 3.9 < t < 5.3: p['x'] += .7 * sin(t * 80)
def g25_back(c, t, p, b):
    if .3 < t < .42: g25_shield(c, t, b)
scene2('shield', 'Щит', 'приготовился к худшему', 7.0, dict(
    x=[(.6, 0), (.9, -10), (6.0, -10), (6.6, 0)],
    sq=[(.1, 1), (.28, .92), (.55, 1.05), (.8, .96), (1.1, .84), (2.1, .84), (2.3, .82), (2.56, 1.12, 'back'), (2.82, 1.12), (2.88, .96, 'out'), (3.1, 1), (3.38, .92), (3.7, 1), (3.86, 1), (4.0, 1.06, 'out'), (4.2, .8), (4.7, .7), (5.3, .72), (5.5, .8), (5.8, .84), (6.0, 1.08, 'out'), (6.2, 1)],
    lean=[(.1, 0), (.28, -.08), (.55, .06), (.9, .03), (1.15, .13), (2.1, .15), (2.4, .06), (2.58, .14), (2.83, .12), (2.9, -.24, 'out'), (3.2, -.05), (3.42, .1), (3.5, -.1), (3.58, .08), (3.7, 0), (4.0, 0), (4.3, .2), (5.3, .22), (5.6, .14), (5.9, 0), (6.1, .08), (6.4, 0)],
    spread=[(.9, 0), (1.15, 5), (2.2, 5), (2.5, 2), (3.8, 2), (4.2, 8), (5.4, 8), (5.9, 0)],
    lin=[(4.05, 0), (4.3, 18), (5.3, 18), (5.6, 0)],
    hry=[(.1, -.55), (.28, -.8), (.58, -.5, 'back'), (1.1, -.55), (2.4, -.7), (2.56, -1.3), (2.84, -1.3), (2.94, -.8), (3.7, -.6), (4.2, -.3), (5.4, -.3), (5.66, -.5), (5.9, -.55)],
    hly=[(1.2, -.55), (2.84, -.6), (2.92, .5, 'out'), (3.2, -.55), (4.0, -.4), (4.3, -.2), (5.3, -.2), (5.9, -.4), (6.0, .3, 'out'), (6.3, -.55)],
    rw=[(.1, 1), (.26, .3), (.36, .3), (.54, 1.1)] + [(5.7, 1.1), (5.9, 1)],
    lookx=[(.08, 0), (.2, .8), (1.0, 1), (2.3, 1), (3.0, 1), (3.1, 0), (3.36, 0), (3.6, 0), (3.76, 1), (5.3, .8), (5.6, .9), (6.4, 1), (6.6, 0)],
    looky=[(1.0, 0), (2.4, 0), (2.56, .6), (2.84, .6), (3.0, 0), (3.72, .2), (4.1, .7), (4.4, 0), (5.36, .2), (5.6, .2), (5.98, -1, 'in'), (6.4, -1), (6.6, 0)],
    open=[(1.0, 1), (2.5, 1), (2.6, 1.2), (3.6, 1), (3.88, 1), (3.98, 1.35, 'out'), (4.2, 1.2), (5.4, 1), (5.98, 1), (6.02, 1.2), (6.5, 1)],
    eye=[(0, 'dot'), (1.12, 'angry'), (1.28, 'squeeze'), (2.16, 'dot'), (2.84, 'squeeze'), (3.12, 'dot'), (3.38, 'squeeze'), (3.64, 'dot'), (4.24, 'squeeze'), (5.32, ('dot', 'squeeze')), (5.52, 'dot'), (6.06, 'flat'), (6.5, 'dot')],
    br=[(3.8, 1), (4.0, 0), (5.4, 0), (6.2, 1)]),
    blinks=(.9, 3.28, 5.8, 6.8), pose=g25_pose, back=g25_back, front=g25_front)

# ================================================================ 31 hourglass
HGX, CUPX = 224, 62; SAND, SANDL = 0xF0C060, 0xFFE7A8
G31 = dict(rew=(3.62, 4.62), map=(2.62, .98))                        # between these moments the picture is that of an earlier time, played backwards
def g31_tau(t):
    a, z = G31['rew']; b, e = G31['map']; return t if t < a else tr(t, [(a, b), (a + .16, b - .1, 'in'), (z - .16, e + .1, 'lin'), (z, e, 'out')]) if t < z else None
def hourglass(c, t):
    y0 = GY + tr(t, [(.02, -230), (.38, 0, 'in'), (.45, -6, 'out'), (.52, 0, 'in'), (6.2, 0), (6.28, 4, 'out'), (6.54, -240, 'in')]); x = HGX
    if y0 < 4: return
    l = C(); H2 = 34; cy = y0 - H2 - 2; a = tr(t, [(3.14, 0), (3.3, -.35, 'out'), (3.56, pi, 'io')]); up = 1 - frac(t, .5, 9) if t < 3.3 else 1 - (1 - (1 - frac(3.3, .5, 9))) ; top = 1 - .55 * frac(t, .5, 3.3)          # share of sand above the neck
    rw = G31['rew'][0] < t < G31['rew'][1]
    if t > 3.56: a = 0; top = 1 - (1 - .55) ; top = .55 + .35 * frac(t, 3.62, 4.62)
    w = lambda d: 3 + 17 * min(1, d / 22) ** .8                       # half width at distance d from the neck
    for d in range(0, 28, 2):
        k = rd(w(d) / 2) * 2
        for sg in (-1, 1): l.r(x - k, cy + sg * d - (0 if sg > 0 else 2), 2 * k, 2, 0x9FB4CC); l.r(x - k + 2, cy + sg * d - (0 if sg > 0 else 2), 2 * k - 4, 2, 0xE3EEF5)
    ht = 22 * top; hb = 22 * (1.25 - top)
    for d in range(2, 26, 2):
        k = max(0, rd(w(d) / 2) * 2 - 2)
        if d < ht: l.r(x - k, cy - d, 2 * k, 2, SANDL if d + 2 >= ht else SAND)
        if d > 27 - hb: q = min(k, rd((d - 27 + hb) * 1.6 / 2) * 2 + 2); l.r(x - q, cy + d, 2 * q, 2, SAND)
    if .5 < t < 6.2 and not 3.14 < t < 3.6: [l.r(x - 1, cy + 2 * i, 2, 2, SAND if (i + int(t * (-30 if rw else 25))) % 3 else SANDL) for i in range(12)]
    for sg in (-1, 1): yy = cy + sg * 31; l.r(x - 26, yy - 4, 52, 8, 0x8A5C3C); l.r(x - 26, yy - 4, 52, 2, 0xB98552); [l.r(x + 22 * q - 2, cy - 28, 4, 56, 0xA9784A) for q in (-1, 1)] if sg < 0 else 0
    spin_layer(c, l, x, cy - 10 * sin(clamp(a, 0, pi)), a) if a else paste(c, l, 0, 0, W, H)
    if rw: q = 2 * sin(t * 25); [c.spr(x - 8 + 12 * k + q, y0 - 84, ["...X", "..XX", ".XXX", "XXXX", ".XXX", "..XX", "...X"], dict(X=0x5C9CFA)) for k in (0, 1)]
VASE = ["..BBBBBB..", "...BLBB...", "...BLBB...", "..BBLBBB..", ".BBLBBBBB.", "BBLBBBBBBB", "WWWWWWWWWW", "BWBWBWBWBW", "WWWWWWWWWW", "BBBBBBBBBD", ".BBBBBBBD.", "..BBBBBD..", "..DDDDDD.."]; VASEP = dict(B=0x4A7FD0, L=0xA9CBFF, W=0xFFF6E6, D=0x345C9C)
def g31_vase(c, t, y0, last):
    x, y = CUPX, GY - 40 + y0
    if last: x += tr(t, [(5.02, 0), (5.3, -12, 'out')]); c.spr(x, y, VASE, VASEP, ay=13, sx=1.2, sy=1.2); return
    if t < 1.36: c.spr(x, y, VASE, VASEP, ay=13, sx=1.2, sy=1.2); return
    if t < 1.86:                                                     # rocks on the edge, then goes over it
        r = tr(t, [(1.36, 0), (1.46, .3, 'out'), (1.56, -.1), (1.66, .55), (1.86, 1.8, 'in')]); u = frac(t, 1.6, 1.86); rspr(c, x - 24 * u, y - 14 * (1 - u) + (GY - y) * u * u - 0, VASE, VASEP, rot=r, ay=7, sx=1.2, sy=1.2); return
    u = min(1, (t - 1.86) / .36); 
    for i in range(12):
        a = pi * (i + .5) / 12; X = x - 26 + (16 + 26 * hsh(i)) * u * cos(a) * 1.2; Y = GY - 4 - (14 + 34 * hsh(i, 2)) * 4 * u * (1 - u) * sin(a) * .8; k = i % 4; c.spr(X, Y, (["BB.", "BBB", ".DD"], ["WB", "BB"], ["BBBB", ".BD."], [".W", "WW", "BD"])[k], VASEP, sx=1.2, sy=1.2)
def g31_back(c, t, p, b):
    y0 = tr(t, [(.02, -230), (.34, 0, 'in'), (.41, -5, 'out'), (.48, 0, 'in'), (6.14, 0), (6.22, 4, 'out'), (6.48, -240, 'in')]); 
    if GY + y0 > 4: x = CUPX; c.r(x - 20, GY - 40 + y0, 40, 6, 0xB98552); c.r(x - 20, GY - 36 + y0, 40, 2, 0x8A5C3C); [c.r(x + 14 * q - 2, GY - 34 + y0, 4, 34, 0x8A5C3C) for q in (-1, 1)]; q = g31_tau(t); g31_vase(c, q if q is not None else t, y0, q is None)
    hourglass(c, t)
def g31_front(c, t, p, b):
    if 3.02 < t < 3.62: side_arm(c, b, 1)
    q = g31_tau(t); dust(c, CUPX, GY, (t - .34) / .35, 24, 5); dust(c, HGX, GY, (t - .38) / .35, 30, 6)
    if q is not None: bang(c, b.cx, b.top - 6, pop(q, 1.9, 2.3)) if 1.9 < q < 2.3 else 0; k = (q - 1.86) / .3; dust(c, CUPX - 24, GY, k, 34, 7, (0xA9CBFF, 0x8FB8F4))
    if t > 5.3:
        for i in range(2): u = (t - 5.34 - .2 * i) / .6; 0 < u < 1 and star(c, CUPX - 12 + 22 * (i - .5), 134 - 18 * u, 2 if u < .7 else 1, 0xF2BC4B)
def g31_pose(t, p):
    q = g31_tau(t)
    if q is None: pass
    elif q != t: p.update(pose(SC['hourglass'], q)); p['br'] = 0; return
    if t < 1.3: g = tr(t, [(.6, 0), (.76, 1), (1.2, 1), (1.32, 0)]); p['lean'] += .12 * g * sin(t * 13); p['f0'] = 6 * g * max(0, sin(t * 13)); p['f3'] = 6 * g * max(0, -sin(t * 13))
    k = tr(t, [(3.0, 0), (3.14, 1), (3.56, 1), (3.62, 0)]); a = tr(t, [(3.14, 0), (3.3, -.35, 'out'), (3.56, pi, 'io')]); pin(p, 1, HGX - 24 - 4 * sin(a), GY - 38 - 26 * cos(a), k)
def g31_seq(base, after): return base + after
scene2('hourglass', 'Песочные часы', 'отмотал назад и подвинул вазу', 7.0, dict(
    x=[(.6, 0), (1.2, -6), (2.6, -6), (3.02, 14, 'io'), (3.62, 14), (4.62, -6), (5.4, -6), (6.2, 0)],
    sq=[(.3, 1), (.36, .93, 'out'), (.55, 1), (1.2, 1), (1.32, 1.06), (1.44, 1), (1.84, 1.02), (1.9, 1.14, 'out'), (2.15, 1.04), (2.45, .88), (2.7, .9), (2.82, 1.08, 'out'), (3.02, 1), (3.28, 1.06), (3.54, .9), (4.62, 1), (4.7, 1.1, 'out'), (4.9, 1.02), (5.35, .96), (5.5, 1.05), (5.7, .97), (6.0, 1)],
    lean=[(1.2, 0), (1.3, .12), (1.38, -.14, 'in'), (1.55, 0), (1.7, -.08), (1.86, -.16), (2.1, -.12), (2.6, -.08), (2.84, 0), (3.1, .1), (3.3, .02), (3.56, .14), (4.62, 0), (4.72, .1, 'out'), (4.95, -.05), (5.04, -.14), (5.3, -.18), (5.45, 0), (6.0, 0)],
    hly=[(.62, -.55), (.76, .5), (.94, -.2), (1.12, .6), (1.26, .3), (1.32, .1), (1.38, -.1, 'in'), (1.6, .2), (1.86, .2), (1.92, .9, 'out'), (2.2, -.3), (2.46, -.9), (2.7, -.8), (3.0, -.55), (4.62, .6), (4.7, .9, 'out'), (4.92, .4), (5.04, -.5), (5.3, -.5), (5.5, .3), (5.8, -.55)],
    hlx=[(1.26, -.62), (1.38, -1.05, 'in'), (1.7, -.62)], lw=[(1.26, 1), (1.38, 1.7, 'in'), (1.6, 1), (4.9, 1), (5.04, 1.7), (5.3, 2.3, 'out'), (5.46, 1)],
    hry=[(.62, -.55), (.76, -.2), (.94, .5), (1.12, -.2), (1.4, .3), (1.86, .2), (1.92, .9, 'out'), (2.2, -.3), (2.46, -.9), (2.7, -.8), (3.0, 0), (3.62, -.6), (4.62, -.2), (4.7, .9, 'out'), (4.92, .2), (5.3, -.55)],
    lookx=[(.05, 0), (.14, .8), (.3, .8), (.4, -.8), (.55, 0), (1.42, .3), (1.5, -1, 'out'), (2.5, -1), (2.68, -.8), (2.78, 1, 'out'), (3.62, 1), (4.62, 0), (4.72, -1, 'out'), (5.7, -1), (5.9, .2), (6.05, .9), (6.3, .6), (6.5, 0)],
    looky=[(.02, 0), (.1, 1.1), (.3, .8), (.42, 0), (1.5, .2), (1.66, .2), (1.86, -1, 'in'), (2.6, -1), (2.8, .2), (4.62, 0), (6.05, .2), (6.36, 1.1), (6.55, 0)],
    open=[(1.48, 1), (1.54, 1.35, 'out'), (2.3, 1.3), (2.45, .7), (2.7, .7), (2.8, 1.35, 'out'), (3.1, 1), (4.62, 1), (4.7, 1.35, 'out'), (5.1, 1)],
    eye=[(0, 'dot'), (.66, 'happy'), (1.46, 'dot'), (3.12, 'angry'), (3.6, 'dot'), (4.62, 'happy'), (4.68, 'dot'), (5.36, 'happy'), (5.95, 'dot')]),
    blinks=(2.4, 5.0, 6.75), pose=g31_pose, back=g31_back, front=g31_front)

# ================================================================ 22 mushroom trampoline
MUX = 204; CAPR, CAPL, CAPD, SPOT = 0xE0483E, 0xF4877C, 0xB02F34, 0xFFF3DC
G22 = dict(hops=((.72, 1.12, 44, 0, 44), (1.2, 1.74, 44, 44, 74), (1.82, 2.62, 44, 44, 118), (2.72, 3.12, 0, 44, 0)), fall=4.36)
def cap(c, x, y, w=36, h=28, a=0., spots=True):
    """Half dome, (x, y) = middle of its lower edge."""
    l = C()
    for j in range(0, rd(h / 2) * 2, 2):
        k = rd(w * math.sqrt(max(0, 1 - ((j + 1) / h) ** 2)) / 2) * 2; l.r(x - k, y - j - 2, 2 * k, 2, CAPD if j < 4 else CAPR); j > h * .6 and l.r(x - k * .7, y - j - 2, k * .6, 2, CAPL)
    for sx_, sy_, r in ((-.52, .42, 5), (.08, .66, 6), (.56, .36, 5)): spots and l.disc(x + sx_ * w, y - 2 - sy_ * h, r * min(1, h / 24), SPOT, min(1, h / 28))
    spin_layer(c, l, x, y, a) if abs(a) > .03 else paste(c, l, 0, 0, W, H)
def g22_squash(t):
    s = tr(t, [(.1, 0), (.3, 1, 'back')])
    for a, z, *_ in G22['hops'][:3]: u = t - z; s -= (.5 * sin(pi * u / .1) if u < .1 else -.22 * math.exp(-5 * (u - .1)) * sin((u - .1) * 26)) if u > 0 else 0
    return s
def g22_back(c, t, p, b):
    if t < .1 or t >= G22['fall']: return
    s = max(.05, g22_squash(t)); h = 22 * s; c.r(MUX - 9, GY - h, 18, h, 0xFFF0D2); c.r(MUX + 5, GY - h, 4, h, 0xDCC9A0); c.r(MUX - 12, GY - 4, 24, 4, 0xDCC9A0); cap(c, MUX, GY - h + 2, 36 * (1 + .45 * (1 - s) if s < 1 else 1 - .3 * (s - 1)) * min(1, s * 1.6), 28 * s)
def g22_front(c, t, p, b):
    dust(c, MUX, GY, (t - .1) / .35, 30, 6, (0x8A5C3C, 0x6F4A30))
    f = G22['fall']
    if t >= f:                                                       # the pet comes back wearing it
        dy = tr(t, [(f, 12), (f + .1, 16), (5.0, 16), (5.2, 0, 'back'), (6.02, 0), (6.1, 3), (6.4, -260, 'in')]); h = tr(t, [(f, 12), (f + .12, 28, 'back')]); a = tr(t, [(5.1, .16), (5.3, .16), (5.4, 0, 'back')]); cap(c, b.cx, b.top + 6 + dy + b.off(b.cx), 38, h, a + b.sl * .8)
        for i in range(18): u = (t - f - .01 * (i % 4)) / (.8 + .5 * hsh(i)); sg = 1 if i % 2 else -1; y = GY - 10 - 60 * u * (1 - u) * hsh(i, 2) - 8 * hsh(i, 1); 0 < u < 1 and c.r(b.cx + sg * (30 + 76 * EASE['out'](u) * (.4 + .6 * hsh(i, 3))), y, 4 if u < .6 else 2, 4 if u < .6 else 2, (SPOT, 0xF3CF9E, CAPL)[i % 3])
        dust(c, b.cx, GY, (t - f) / .5, 62, 12)
    for a, z, *_ in G22['hops'][:3]:
        u = (t - z - .06) / .3
        if 0 < u < 1: [c.line(MUX + sg * (40 + 10 * u), GY - 34 - 12 * k - 10 * u, MUX + sg * (46 + 12 * u), GY - 38 - 14 * k - 12 * u, 0xF2A93B, 2) for sg in (-1, 1) for k in (0, 1)]
    if 3.0 < t < 3.3: u = (t - 3.0) / .3; star(c, MUX, 14, 3 if .2 < u < .7 else 2, 0xF2BC4B)
    if 4.0 < t < 4.34: u = (t - 4.0) / .34; [c.r(MUX - 20 + 20 * k, GY - 150 * u - 20 * (k == 1), 2, 0, INK) for k in range(3)]; w = 8 + 30 * u; c.r(MUX - w, GY - 2, 2 * w, 2, 0xB9AE9E)      # a shadow grows on the ground
def g22_pose(t, p):
    f = G22['fall']
    if t < 2.72:
        for a, z, y1, y0, h in G22['hops'][:3]:
            if a <= t < z: u = (t - a) / (z - a); p['lift'] = y0 + (y1 - y0) * u + 4 * (h - (0 if y0 else 20)) * u * (1 - u); p['tuck'] = 1
        for a, z, *_ in G22['hops'][:3]:
            if z <= t < z + (.1 if z < 2.6 else .1): p['lift'] = 44 - 26 * sin(pi * (t - z) / .1); p['tuck'] = .3
    elif t < 3.2: p['lift'] = 44 + 330 * EASE['lin'](frac(t, 2.72, 3.1)); p['tuck'] = -.6
    elif t < f: p['lift'] = 300 * (1 - EASE['in'](frac(t, 4.12, f))) if t > 4.12 else 400
    if t > 5.85: p['lift'] = max(p['lift'], 26 * bump(t, 5.72, 6.14) if t > 6.2 else 0)
    p['rot'] = -tau * EASE['io'](frac(t, 1.92, 2.56)) if 1.92 < t < 2.56 else 0
scene2('mushroom', 'Гриб-батут', 'выше... ещё выше... а где он?', 6.9, dict(
    x=[(.72, 0), (1.12, MUX - CX, 'lin'), (5.78, MUX - CX), (5.8, MUX - CX), (6.7, 0, 'io')],
    sq=[(.1, 1), (.16, 1.08, 'out'), (.4, 1), (.6, .74), (.74, 1.18, 'out'), (1.08, 1), (1.17, .72, 'out'), (1.24, 1.2, 'out'), (1.74, 1), (1.83, .66, 'out'), (1.9, 1.22, 'out'), (2.56, 1), (2.67, .58, 'out'), (2.74, 1.3, 'out'), (3.2, 1.25), (4.1, 1.1), (4.36, 1.2), (4.4, .55, 'out'), (4.7, .72, 'back'), (4.95, .74), (5.15, 1.08, 'back'), (5.4, 1), (5.7, 1), (5.98, .84), (6.06, 1.1, 'out'), (6.3, 1)],
    lean=[(.4, 0), (.6, .14), (.8, .1), (1.1, 0), (4.36, 0), (4.85, 0), (5.3, .06), (5.5, -.06), (5.65, .05), (5.8, 0), (6.1, -.12), (6.5, -.1), (6.7, 0)],
    spread=[(4.34, 0), (4.4, 9, 'out'), (4.9, 7), (5.15, 0)],
    hly=[(.4, -.55), (.6, -.9), (.76, .9, 'out'), (1.1, 0), (1.17, -.8), (1.26, 1.1, 'out'), (1.7, .2), (1.83, -.9), (1.94, .9, 'out'), (2.5, .5), (2.67, -1), (2.76, 1.6, 'out'), (4.1, 1.3), (4.36, 1.6), (4.42, -.6, 'out'), (4.9, -.8), (5.05, .5), (5.2, -.3, 'in'), (5.45, -.55), (6.0, -.8), (6.08, .8, 'out'), (6.4, -.55)],
    hry=[(.4, -.55), (.6, -.9), (.76, .9, 'out'), (1.1, 0), (1.17, -.8), (1.26, 1.1, 'out'), (1.7, .2), (1.83, -.9), (1.94, .9, 'out'), (2.5, .5), (2.67, -1), (2.76, 1.6, 'out'), (4.1, 1.3), (4.36, 1.6), (4.42, -.6, 'out'), (4.9, -.8), (5.05, .9), (5.2, .6, 'in'), (5.45, -.55), (6.0, -.8), (6.08, .8, 'out'), (6.4, -.55)],
    lookx=[(.12, 0), (.22, 1), (.9, .8), (1.1, 0), (5.36, 0), (5.44, -1), (5.56, 1), (5.7, 0), (6.1, .2), (6.6, 0)],
    looky=[(.12, 0), (.22, -.3), (.6, .3), (1.2, .5), (2.6, .6), (2.76, 1.2), (4.2, -1), (4.4, 0), (5.15, .8), (5.4, .9), (5.7, .2), (6.06, 0), (6.16, 1.2), (6.4, 1.1), (6.6, 0)],
    open=[(.12, 1), (.2, 1.3, 'out'), (.5, 1), (4.36, 1), (5.02, 1), (5.2, 1.3, 'back'), (5.5, 1)],
    eye=[(0, 'dot'), (1.2, 'happy'), (4.0, 'squeeze'), (5.1, 'dot'), (5.66, 'happy'), (5.98, 'dot')],
    br=[(.5, 1), (.7, 0), (4.6, 0), (5.4, 1)]),
    blinks=(.52, 5.3, 6.75), pose=g22_pose, back=g22_back, front=g22_front)

# ================================================================ 14 pair programming with a rubber duck
DUCK = ["......YYYYYY..........", ".....YYYYYYYY.........", "....YYEEYYYYYY........", "....YYEEYYYYYY........", "OOOOYYYYYYYYYY........", ".OOOOYYYYYYYYY......Y.", "....YYYYYYYYY......YY.", ".....YYYYYYY......YYY.", "....YYYYYYYYYYYYYYYYY.", "...YYYYYYYYLLLLLLYYYYY", "..YYYYYYYYLYYYYYYLYYYY", "..YYYYYYYYLYYYYYYLYYYY", "..YYYYYYYYYLLLLLLYYYY.", "..YYYYYYYYYYYYYYYYYYY.", "...YYYYYYYYYYYYYYYYY..", "....LLLLLLLLLLLLLLL..."]
DKX = 212
def g14_duck(c, t):
    y = GY + tr(t, [(.02, -230), (.38, 0, 'in'), (6.24, 0), (6.32, 3, 'out'), (6.56, -240, 'in')]); 
    if y < 4: return
    sq = 1 - .3 * math.exp(-7 * (t - .38)) * cos((t - .38) * 26) * (t > .38) - .22 * (bump(t, 4.3, 4.5) + bump(t, 4.52, 4.72)); nod = 4 * bump(t, 5.5, 5.72); blink = 5.08 < t < 5.16
    c.r(DKX - 26, y - 14, 56, 14, 0xB98552); c.r(DKX - 26, y - 14, 56, 2, 0xD9A873); c.r(DKX - 26, y - 4, 56, 2, 0x8A5C3C); c.r(DKX - 2, y - 14, 4, 14, 0x8A5C3C)
    pal = dict(Y=0xFFCF3F, L=0xE0A020, O=0xF0803C, E=INK if not blink else 0xE0A020); head = [r if j < 8 else '.' * 22 for j, r in enumerate(DUCK)]; bod = [r if j >= 8 else '.' * 22 for j, r in enumerate(DUCK)]
    c.spr(DKX, y - 14, bod, pal, ax=11, ay=16, sx=1.25 * (2 - sq), sy=1.25 * sq); c.spr(DKX, y - 14 + nod, head, pal, ax=11, ay=16, sx=1.25 * (2 - sq), sy=1.25 * sq)
    g = tr(t, [(5.16, -150), (5.36, 0, 'in'), (5.4, -5, 'out'), (5.46, 0, 'in'), (5.86, 0), (6.0, -190, 'in')])
    if 5.16 < t < 6.0: X, Y = DKX - 20, y - 47 + g + nod; c.r(X, Y, 30, 3, INK); c.r(X + 1, Y, 12, 9, INK); c.r(X + 17, Y, 10, 9, INK); c.r(X + 3, Y + 2, 4, 2, 0xFFFFFF); c.r(X + 19, Y + 2, 4, 2, 0xFFFFFF)
def g14_bubble(c, t, b):
    k = pop(t, .78, 4.86); x, y = 84, 108 + 1.5 * sin(t * 3)
    if k < .1: return
    w, h = rd(43 * k) * 2, rd(27 * k) * 2; X, Y = x - w / 2, y - h / 2; ok_ = t > 3.62; ed = OK_ if ok_ else 0x9FAABC; c.r(X + 2, Y, w - 4, h, ed); c.r(X, Y + 2, w, h - 4, ed); [c.r(x + 22 - 0 * j, Y + h - 2 + 2 * j, 10 - 2 * j, 2, ed) for j in range(5)]; c.r(X + 2, Y + 2, w - 4, h - 4, 0x232C3F)
    if k < .9: return
    done = (t > 1.55) + (t > 2.15) + ok_
    for i, segs in enumerate(((16, 24), (24, 10), (12, 22))):
        xx = X + 18; yy = Y + 10 + 14 * i; cur = i == done and t > 1.0 and not ok_; cur and c.r(X + 4, yy - 4, w - 8, 12, 0x35425C)
        for q, ww in enumerate(segs): c.r(xx, yy, ww, 4, SYN[(i * 2 + q) % 6]); xx += ww + 4
        if i < done: c.r(X + 8, yy, 2, 4, OK_); c.r(X + 10, yy + 2, 2, 4, OK_); c.r(X + 12, yy - 2, 2, 4, OK_)
        if i == 2 and not ok_: [c.r(X + 18 + 2 * q, yy + 6 + (q // 2 % 2) * 2, 2, 2, ERR) for q in range(19)]
def g14_front(c, t, p, b):
    g14_duck(c, t); g14_bubble(c, t, b); 4.2 < t < 4.8 and side_arm(c, b, 1); dust(c, DKX, GY, (t - .38) / .35, 30, 6)
    bang(c, b.cx + 8, b.top - 6, pop(t, 3.58, 4.05), 0xF2A93B) if 3.58 < t < 4.05 else 0
    for i in range(3): u = (t - 4.4 - .12 * i) / .5; 0 < u < 1 and c.spr(DKX + 14 * (i - 1), 138 - 26 * u, TINY, dict(X=0xE5405E if i % 2 else 0xF58AA0))
def g14_pose(t, p):
    p['lift'] = 14 * bump(t, 3.74, 4.0); pin(p, 1, DKX - 18, 160 + 5 * (bump(t, 4.3, 4.5) + bump(t, 4.52, 4.72)), tr(t, [(4.14, 0), (4.28, 1), (4.72, 1), (4.86, 0)]))
    if 1.0 < t < 3.05: p['sq'] += .035 * abs(sin(t * 9))
scene2('duck', 'Парное программирование', 'утка всё поняла первой', 6.9, dict(
    x=[(3.98, 0), (4.24, 6), (4.8, 6), (5.0, 0)],
    sq=[(.34, 1), (.4, .94, 'out'), (.6, 1), (.8, 1.05), (3.05, 1), (3.12, 1.06, 'out'), (3.56, 1.05), (3.62, 1.13, 'out'), (3.7, .85), (3.78, 1.1, 'out'), (3.98, 1), (4.04, .86, 'out'), (4.2, 1), (4.8, 1), (5.4, .97), (6.0, 1)],
    lean=[(.6, 0), (.95, .1), (1.5, .07), (1.62, -.06), (2.1, -.04), (2.22, .12), (2.5, -.03), (2.74, .13), (3.0, .05), (3.12, 0), (3.58, 0), (3.66, -.08, 'out'), (4.0, 0), (4.24, .08), (4.8, .06), (5.0, -.06), (5.8, -.08), (5.92, .1, 'back'), (6.2, .08), (6.5, 0)],
    hry=[(.7, -.55), (.95, .3, 'back'), (1.12, -.1), (1.3, .4), (1.46, 0), (1.62, -.3), (2.1, -.3), (2.24, .9), (2.4, .1), (2.56, 1), (2.72, .2), (2.88, 1.1), (3.02, .9), (3.56, .8), (3.64, 1.5, 'out'), (4.0, .5), (4.9, -.55), (5.7, -.55)],
    hrx=[(.95, .62), (1.1, 1.05), (1.3, .8), (1.46, 1.05), (1.62, .62)],
    hly=[(1.5, -.55), (1.68, .5, 'back'), (1.84, 0), (2.0, .5), (2.14, 0), (2.3, 0), (2.4, .9), (2.56, .1), (2.72, 1), (2.88, .2), (3.02, .4), (3.56, .4), (3.64, 1.5, 'out'), (4.0, .3), (4.3, -.55)],
    lookx=[(.05, 0), (.15, .8), (.8, 1), (1.5, 1), (1.62, -.6), (1.8, 1), (3.05, 1), (3.3, .3), (3.56, 0), (4.05, 1), (4.86, 1), (5.0, -1.1, 'out'), (5.84, -1.1), (5.92, 1.1, 'out'), (6.4, 1), (6.6, 0)],
    looky=[(.02, 0), (.1, 1.1), (.3, .6), (.42, 0), (1.62, .6), (1.8, 0), (3.1, .5), (3.56, .9), (3.8, .6), (4.05, .2), (5.0, .3), (5.9, .2), (6.24, .2), (6.44, 1.2), (6.6, 0)],
    open=[(3.5, 1), (3.58, 1.35, 'out'), (3.76, 1), (5.88, 1), (5.94, 1.2)],
    eye=[(0, 'dot'), (3.72, 'happy'), (4.9, 'dot'), (6.0, 'flat'), (6.3, 'dot')],
    br=[(3.0, 1), (3.1, 0), (3.6, 0), (4.2, 1)]),
    blinks=(.7, 2.2, 3.34, 5.1, 6.7), pose=g14_pose, front=g14_front)
SC['duck']['tracks']['open'].append((6.4, 1))

# ================================================================ 35 error card
CDX, CDY = 214, 122
G35 = dict(bx=[(1.14, 214), (1.3, 232, 'out'), (1.86, 232), (1.98, 214), (2.1, 188), (2.6, 188), (2.98, 84), (3.42, 84), (3.7, 122, 'lin'), (3.74, 140)], by=[(1.14, 150), (1.3, 96, 'out3'), (1.86, 96), (1.98, 72), (2.1, 86), (2.6, 86), (2.98, 208, 'in')])
def button(c, x, y, press=0., legs_=0., t=0.):
    x, y = rd(x), rd(y); 
    if legs_: [c.r(x + 8 * q - 2 + rd(3 * sin(t * 50 + q)), y + 4, 4, 6, 0xB2324A) for q in (-1, 1)]
    c.r(x - 18, y - 8 + press, 36, 16 - press, 0xB2324A); c.r(x - 18, y - 9 + press, 36, 13, ERR); c.r(x - 18, y - 9 + press, 36, 2, 0xF58AA0)
    c.spr(x, y - 2 + press, TICK, dict(X=0xFFFFFF))
def g35_card(c, t):
    k = tr(t, [(5.02, 1), (5.1, 1.12, 'out'), (5.26, 0, 'in')]); y = CDY + tr(t, [(.02, -210), (.36, 6, 'in'), (.44, -5, 'out'), (.54, 0)]) + 1.5 * sin(t * 2.6)
    if k < .06 or y < -60: return
    jx = rd(3 * sin(t * 70)) if .36 < t < .6 else 0; w, h = rd(49 * k) * 2, rd(39 * k) * 2; X, Y = CDX - w / 2 + jx, y - h / 2; c.r(X, Y, w, h, 0x8CA3BF); c.r(X + 2, Y + 2, w - 4, h - 4, 0xFFF8EE)
    if h > 24: c.r(X, Y, w, 14, ERR); c.r(X, Y, w, 2, 0xF58AA0); c.spr(X + w - 9, Y + 7, ["X..X", ".XX.", ".XX.", "X..X"], dict(X=0xFFFFFF))
    if k > .95: c.disc(X + 20, Y + 32, 11, ERR); c.spr(X + 20, Y + 32, CROSS, dict(X=0xFFFFFF)); [c.r(X + 38, Y + 24 + 8 * i, (50, 40, 46)[i], 4, 0xC3CEDC) for i in range(3)]; c.r(CDX - 19 + jx, y + 19, 38, 17, 0xDDE3EC)
def g35_btn(c, t, b):
    if t < .3 or t > 5.2: return
    x, y = tr(t, G35['bx']), tr(t, G35['by']); 
    if t < 1.14: y = CDY + 28 + tr(t, [(.02, -210), (.36, 6, 'in'), (.44, -5, 'out'), (.54, 0)]) + 1.5 * sin(t * 2.6)
    if t > 3.42: u = frac(t, 3.42, 3.72); y = 208 + (b.top - 8 - 208) * u - 50 * 4 * u * (1 - u) * .8
    if t > 3.72: x = b.cx; y = b.top - 8 + b.off(b.cx) - 4 * bump(t, 3.72, 3.86)
    pr = tr(t, [(4.88, 0), (4.92, 7, 'st'), (5.04, 7)]); (t < 5.06) and button(c, x, y, pr, 2.1 < t < 2.98 or 3.1 < t < 3.42 or t < 2.1 and t > 1.3, t)
    if 5.06 <= t < 5.2: burst(c, x, y, 16, 8, (0x4DB56A, 0x9BE08F, 0xFFFFFF))
def g35_pose(t, p):
    p['lift'] = 20 * bump(t, 1.66, 2.0) + 13 * bump(t, 3.2, 3.42) + 9 * bump(t, 5.36, 5.6)
    pin(p, 1, 206, 152, tr(t, [(.98, 0), (1.14, 1, 'in'), (1.34, 1), (1.5, 0)])); pin(p, 1, 186, 94, 0)
    k = tr(t, [(4.62, 0), (4.74, 1)]) * (t < 5.3)
def g35_back(c, t, p, b): g35_card(c, t); t < 2.6 and g35_btn(c, t, b)
def g35_front(c, t, p, b):
    t >= 2.6 and g35_btn(c, t, b); (.98 < t < 1.5) and side_arm(c, b, 1)
    if 4.56 < t < 5.16: hx, hy = b.hr; y = tr(t, [(4.56, hy), (4.76, b.top - 34, 'out'), (4.82, b.top - 34), (4.9, b.top - 14, 'in'), (5.04, b.top - 14), (5.16, hy)]); x = tr(t, [(4.56, hx), (4.76, b.cx + 16, 'out'), (5.04, b.cx + 14), (5.16, hx)]); e = b.bx + b.bw; yy = b.ty + b.off(e - 1); c.r(e, min(y, yy), 6, abs(yy - y) + 8, A); c.r(x - 6, y - 3, e + 6 - x + 6, 8, A); c.r(x - 6, y - 4, 10, 10, A)
    for t0, x, y in ((1.14, 210, 152), (1.84, 226, 100)): u = (t - t0) / .25; 0 < u < 1 and [c.line(x + (10 + 8 * u) * cos(a), y - (10 + 8 * u) * sin(a), x + (15 + 8 * u) * cos(a), y - (15 + 8 * u) * sin(a), 0x9FAABC, 2) for a in (.6, 1.6, 2.6, 3.7, 5.2)]
    dust(c, 84, GY, (t - 3.42) / .3, 30, 6)
    if 5.1 < t < 5.7:
        for i in range(12): u = (t - 5.12) / .5; a = i * tau / 12; 0 < u < 1 and c.r(CDX + (20 + 46 * EASE['out'](u)) * cos(a), CDY + (16 + 36 * EASE['out'](u)) * sin(a), 6 if u < .5 else 2, 4 if u < .5 else 2, (ERR, 0xFFF8EE, 0x8CA3BF)[i % 3])
    if 4.0 < t < 4.34: k = pop(t, 3.94, 4.4); c.spr(b.cx + 44, b.top - 6, QM, dict(X=0xF2A93B), sx=k, sy=k)
scene2('error', 'Ошибка', 'где же эта кнопка?', 6.6, dict(
    x=[(.7, 0), (.96, 8), (1.5, 8), (1.64, 16), (2.0, 26, 'lin'), (2.7, 26), (3.0, -2), (3.18, -8), (3.42, -30, 'lin'), (5.6, -30), (6.2, 0, 'lin')],
    sq=[(.32, 1), (.38, .94, 'out'), (.6, 1), (.96, .95), (1.14, 1.04), (1.3, 1), (1.6, .78), (1.72, 1.14, 'out'), (1.96, 1), (2.04, .86, 'out'), (2.2, 1), (3.0, 1), (3.18, .8), (3.26, 1.1, 'out'), (3.42, 1), (3.48, .72, 'out'), (3.68, .98), (3.74, .86, 'out'), (3.9, 1), (4.6, 1.02), (4.86, 1.02), (4.92, .7, 'in'), (5.08, .84), (5.3, .84), (5.42, 1.08, 'out'), (5.6, 1), (5.66, .9, 'out'), (5.8, 1)],
    lean=[(.7, 0), (.96, -.05), (1.14, .12, 'in'), (1.36, 0), (1.7, .14), (2.0, .16), (2.2, 0), (2.46, .06), (2.6, 0), (2.8, -.14), (3.16, -.16), (3.4, -.05), (3.56, 0), (3.82, -.1), (4.02, .1), (4.24, 0), (5.2, 0)],
    hry=[(.7, -.55), (.96, -.8), (1.14, 0, 'in'), (1.4, -.2), (1.62, -.7), (1.78, 1.6, 'out'), (1.92, .8, 'in'), (2.1, -.55), (3.2, .3), (3.42, .5), (3.5, -.6, 'out'), (3.9, -.55), (3.98, .1), (4.2, .1), (4.3, -.55), (5.16, -.55), (5.36, -.7), (5.44, 1, 'out'), (5.7, -.55)],
    hly=[(1.62, -.55), (1.78, .5, 'out'), (2.1, -.55), (3.16, .2), (3.3, .9, 'out'), (3.42, -.9, 'in'), (3.7, -.55), (3.8, .1), (4.2, .1), (4.3, -.55), (5.36, -.7), (5.44, 1, 'out'), (5.7, -.55)],
    lookx=[(.05, 0), (.15, .8), (1.3, 1), (2.2, 1), (2.6, .9), (2.96, -1, 'lin'), (3.5, -1), (3.72, 0), (3.8, -1.1, 'out'), (3.94, -1.1), (4.0, 1.1, 'out'), (4.2, 1.1), (4.3, 0), (5.1, 0), (5.2, 1, 'out'), (5.5, 1), (5.7, .3), (6.2, 0)],
    looky=[(.02, 0), (.1, 1.1), (.3, .8), (.42, .2), (1.1, 0), (1.3, 1), (1.6, 1), (1.9, 1.2), (2.4, .9), (2.96, -.8), (3.5, -.8), (3.72, 0), (4.3, 0), (4.42, 1.2, 'back'), (4.8, 1.2), (4.92, 0), (5.2, .6), (5.5, .4), (5.7, 0)],
    open=[(1.14, 1), (1.24, 1.35, 'out'), (1.5, 1), (2.06, 1), (2.14, 1.35, 'out'), (2.5, 1.2), (3.0, 1), (3.7, 1), (3.76, 1.25, 'out'), (4.4, 1)],
    eye=[(0, 'dot'), (1.54, 'angry'), (2.04, 'dot'), (3.02, 'angry'), (3.42, 'squeeze'), (3.56, 'dot'), (4.52, 'angry'), (4.88, 'squeeze'), (5.1, 'dot'), (5.36, 'happy'), (5.8, 'dot')]),
    blinks=(.76, 2.4, 4.28, 6.35), pose=g35_pose, back=g35_back, front=g35_front)
STEPS['error'] = [(2.62, 3.12), (5.66, 6.2)]

# ================================================================ 36 the big tick
P0, P1, P2 = (100, 170), (142, 204), (238, 92); GRN, GRNL, GRND = 0x4DB56A, 0x8FE0A4, 0x35864C
G36 = dict(s1=(1.0, 1.24), s2=(1.34, 1.8), slide=(2.2, 2.74), up=(2.74, 2.94), fly=(2.94, 3.42))
def g36_line(x): return P1[1] + (x - P1[0]) * ((P2[1] - P1[1]) / (P2[0] - P1[0]) if x > P1[0] else (P0[1] - P1[1]) / (P0[0] - P1[0]))
def g36_tip(t):
    if t < 1.0: return None
    u = frac(t, *G36['s1']); v = EASE['out'](frac(t, *G36['s2'])); return (P0[0] + (P1[0] - P0[0]) * u, P0[1] + (P1[1] - P0[1]) * u) if t < 1.34 else (P1[0] + (P2[0] - P1[0]) * v, P1[1] + (P2[1] - P1[1]) * v)
def g36_tick(c, t):
    if t < 1.0 or t > 5.75: return
    tip = g36_tip(t); k = tr(t, [(5.3, 1), (5.42, 1.12, 'out'), (5.7, 0, 'in')]); jig = 3 * math.exp(-5 * (t - 1.8)) * sin((t - 1.8) * 40) if t > 1.8 else 0; w = 17
    def seg(a, b_):
        n = int(math.hypot(b_[0] - a[0], b_[1] - a[1]) / 2) + 1
        for i in range(n + 1): yield a[0] + (b_[0] - a[0]) * i / n, a[1] + (b_[1] - a[1]) * i / n
    pts = [(P0, P1 if t >= 1.24 else tip)] + ([(P1, tip)] if t > 1.34 else []); mx, my = 165, 150
    for col, dy, ww in ((GRND, 5, w), (GRN, 0, w), (GRNL, -5, 5)):
        for a, b_ in pts:
            for x, y in seg(a, b_): x, y = mx + (x - mx) * k, my + (y - my) * k + jig; q = max(2, ww * k); c.r(rd((x - q / 2) / 2) * 2, rd((y - q / 2 + dy * k) / 2) * 2, q, q, col)
def g36_brush(c, t, b):
    hx, hy = b.hr; tip = g36_tip(t)
    if t < 1.0 or t > 1.8: a = tr(t, [(.3, -1.2), (.56, .5, 'back'), (.8, .3), (1.0, -.7), (1.8, -.5), (2.05, 2.4, 'out')]); tx, ty = hx + 26 * cos(a), hy - 26 * sin(a)
    else: tx, ty = tip
    if t > 1.86: u = (t - 1.86) / .5; hx += 40 * u; hy += -50 * u + 190 * u * u; a = 1 - 9 * u; tx, ty = hx + 26 * cos(a), hy - 26 * sin(a)
    dx, dy = tx - hx, ty - hy; n = max(1, math.hypot(dx, dy)); dx, dy = dx / n, dy / n; c.line(hx - 10 * dx, hy - 10 * dy, tx - 12 * dx, ty - 12 * dy, 0xC99A6A, 5); c.line(tx - 14 * dx, ty - 14 * dy, tx - 9 * dx, ty - 9 * dy, STEEL, 10); c.line(tx - 8 * dx, ty - 8 * dy, tx, ty, GRN, 11)
def g36_xy(t):
    """Where the pet is: brushing, hanging at the top, riding down, up the short side and off it."""
    if t < .62: return 0, 0
    if t < 1.0: return tr(t, [(.62, 0), (.96, -82, 'lin')]), 0
    if t < 1.8: tx, ty = g36_tip(t); return tx - 42 - CX, max(0, 178 - ty) * 1.0 * (t > 1.34)
    x1 = P2[0] - 42 - CX
    if t < 2.2: g = g36_line(CX + x1 + 4) - 9; L0, L1 = 178 - P2[1], GY - g; return x1 + 4 * frac(t, 1.8, 2.0), tr(t, [(1.8, L0), (1.94, L0 + 9, 'out'), (2.12, L1, 'in')])
    if t < 2.94: x = tr(t, [(2.2, x1 + 4), (2.74, 4, 'in'), (2.94, -36, 'lin')]); return x, GY - (g36_line(CX + x) - 9)
    if t < 3.42: u = frac(t, 2.94, 3.42); L = GY - (g36_line(CX - 36) - 9); return -36 - 40 * u, L * (1 - u) + 4 * 46 * u * (1 - u)
    return tr(t, [(3.42, -76), (3.6, -84, 'out'), (4.2, -84), (4.9, -84)]), 11 * bump(t, 4.3, 4.58) + 8 * bump(t, 4.62, 4.86)
def g36_pose(t, p):
    if t < 5.5: p['x'], p['lift'] = g36_xy(t)
    else: p['x'] = tr(t, [(5.5, -84), (6.35, 0, 'lin')])
    on = 2.12 < t < 2.94; p['tuck'] = 0 if on else 1 if p['lift'] > 2 else 0
    if .62 < t < .98 or 5.5 < t < 6.35: p['feet'] = (p['x'] / 20) % 1; p['step'] = 9; p['gait'] = clamp(min(t - .62, .98 - t) / .06) if t < 1 else clamp(min(t - 5.5, 6.35 - t) / .07)
    if 2.94 < t < 3.42: p['rot'] = tau * EASE['io'](frac(t, 2.94, 3.38)) if t < 3.38 else 0
    if 1.0 < t < 1.8: b = geom(p); tx, ty = g36_tip(t); pin(p, 1, b.bx + b.bw + 14, clamp(ty - 14, b.top - 8, b.yb), 1)
def g36_back(c, t, p, b):
    g36_tick(c, t)
    if .3 < t < .44: g36_brush(c, t, b)
def g36_front(c, t, p, b):
    if .44 <= t < 2.4: g36_brush(c, t, b); t < 1.9 and side_arm(c, b, 1)
    for i in range(18): u = (t - 1.02 - .042 * i) / .4; x, y = g36_tip(1.02 + .042 * i) if u > 0 else (0, 0); 0 < u < 1 and i % 2 and c.r(x + 16 * (hsh(i) - .5) * u, y + 12 + 40 * u * u, 4, 4, GRN)
    if 2.2 < t < 2.9: [c.line(b.cx + 34 + 8 * k, b.yb - 30 + 12 * k, b.cx + 50 + 8 * k, b.yb - 46 + 12 * k, SMOKE[k % 2], 2) for k in range(3)]
    dust(c, CX - 76, GY, (t - 3.42) / .4, 46, 9)
    for t0 in (3.75, 4.0, 4.25): u = (t - t0) / .4; 0 < u < 1 and star(c, (232, 128, 196)[int((t0 - 3.7) * 4)], (84, 150, 120)[int((t0 - 3.7) * 4)], 3 if .25 < u < .7 else 2, 0xF2BC4B)
    for i in range(12): u = (t - 5.62) / .5; a = i * tau / 12; 0 < u < 1 and star(c, 165 + 80 * EASE['out'](u) * cos(a), 150 - 60 * EASE['out'](u) * sin(a), 2 if u < .6 else 1, (GRN, 0xF2BC4B)[i % 2])
scene2('check', 'Галочка', 'поставил и съехал с неё', 6.9, dict(
    sq=[(.1, 1), (.28, .92), (.54, 1.05), (.7, 1), (.96, .82), (1.2, .92), (1.34, .74), (1.44, 1.18, 'out'), (1.8, 1.08), (2.12, 1), (2.17, .82, 'out'), (2.3, .9), (2.7, .8), (2.96, 1.1, 'out'), (3.4, 1), (3.46, .66, 'out'), (3.66, 1.08, 'back'), (3.8, 1), (4.1, .97), (4.26, .86), (4.36, 1.08, 'out'), (4.6, .88), (4.68, 1.05), (4.9, .9), (5.05, 1), (5.3, 1), (5.4, 1.04), (5.5, 1)],
    lean=[(.1, 0), (.28, -.07), (.54, .06), (.64, -.12), (.94, -.14), (1.02, .04), (1.24, .16), (1.34, .12), (1.5, -.1), (1.8, -.05), (2.1, -.22), (2.66, -.3), (2.78, .1, 'lin'), (2.94, .3), (3.0, 0), (3.42, 0), (3.5, -.2, 'out'), (3.7, .04, 'back'), (3.9, 0), (4.3, -.06), (5.2, -.06), (5.5, .1), (6.25, .1), (6.45, 0)],
    hry=[(.1, -.55), (.28, -.8), (.5, .2, 'back'), (.95, .2), (1.86, .8), (2.1, .9), (2.7, 1.1), (3.42, .8), (3.7, -.4), (4.24, -.7), (4.36, .9, 'out'), (4.6, .4), (4.72, .9), (5.0, -.55), (5.5, -.55)],
    hly=[(1.3, -.55), (1.44, .6, 'out'), (1.9, .8), (2.1, .9), (2.7, 1.1), (3.42, .8), (3.7, -.4), (4.24, -.7), (4.36, .9, 'out'), (4.6, .4), (4.72, .9), (5.0, -.55), (5.5, -.55)],
    rw=[(.1, 1), (.26, .3), (.36, .3), (.52, 1)],
    lookx=[(.08, 0), (.2, .8), (.6, .4), (.68, -.8), (.94, -.6), (1.02, .8), (1.9, .8), (2.04, -.6), (2.9, -1), (3.42, 0), (3.7, 1, 'out'), (5.4, 1), (6.3, .8), (6.5, 0)],
    looky=[(.9, 0), (1.0, -.6), (1.34, -.4), (1.5, .8), (1.9, .6), (2.04, -.6), (2.9, .3), (3.42, 0), (3.72, .6), (5.4, .6), (6.0, 0)],
    open=[(1.8, 1), (1.92, 1.35, 'out'), (2.2, 1.1), (3.4, 1), (5.36, 1), (5.44, 1.2), (5.7, 1)],
    eye=[(0, 'dot'), (1.0, 'flat'), (1.34, 'squeeze'), (1.84, 'dot'), (2.2, 'happy'), (3.4, 'squeeze'), (3.58, 'dot'), (3.96, 'happy'), (5.3, 'dot')]),
    blinks=(.74, 3.84, 5.9, 6.7), pose=g36_pose, back=g36_back, front=g36_front)

# ================================================================ 34 dizzy
G34 = dict(turn=[(.62, 0), (.8, -.5, 'out'), (1.2, tau, 'in'), (2.16, 5 * tau, 'lin'), (2.4, 6 * tau, 'out')], fall=[(3.86, 0), (4.0, .1), (4.34, -pi / 2, 'in3')], rise=[(5.62, 0), (5.92, 1, 'io')])
def g34_wob(t): return tr(t, [(2.66, 0), (3.1, 1), (4.34, 1), (4.5, .6), (5.3, .5), (5.7, 0)])
def g34_pose(t, p):
    p['turn'] = tr(t, G34['turn']) if t < 2.4 else 0; tn = p['turn']; q = .5 + .5 * abs(cos(tn))
    if .8 < t < 2.4: p['lw'] = p['rw'] = .45 + 1.1 * abs(cos(tn)); p['lift'] = 3 * tr(t, [(1.0, 0), (1.3, 1), (2.2, 1), (2.36, 0)]); p['f0'] = p['f3'] = 0
    w = g34_wob(t); p['ex'] = 4 * w * cos(t * 11); p['ey'] = 4 * w * sin(t * 11)
    if 2.7 < t < 3.9: p['x'] += 13 * w * sin((t - 2.7) * 5.2); p['lean'] += .24 * w * sin((t - 2.7) * 5.2 + .9); s_ = sin((t - 2.7) * 10.4); p['f0'] = p['f1'] = 8 * max(0, s_) * w; p['f2'] = p['f3'] = 8 * max(0, -s_) * w
    if 3.86 < t < 5.94:
        r = tr(t, G34['fall']); k = tr(t, G34['rise']); r = r * (1 - k); p['rot'] = r + (.12 * math.exp(-8 * (t - 4.34)) * abs(sin((t - 4.34) * 18)) if t > 4.34 else 0); p['x'] += 26 * sin(-r) ; p['lift'] = -2 * sin(-r) + 22 * sin(pi * k) + 6 * bump(t, 4.0, 4.34); p['tuck'] = 0
        if t > 4.34: p['rw'] = .3 + .7 * k; j = sin(t * 30) * tr(t, [(4.34, 1), (4.7, 0)]); 
def g34_front(c, t, p, b):
    if .9 < t < 2.4:                                                  # whirl lines round the feet and the waist
        for k in range(5): a = t * 24 + k * 1.3; x, y = b.cx + 46 * cos(a), (GY - 6, GY - 22, GY - 38)[k % 3] + 5 * sin(a); sin(a) > -.4 and c.r(x - 8, y, 16, 2, SMOKE[k % 2])
        dust(c, b.cx, GY, ((t - .9) * 3) % 1, 40, 6)
    if 2.42 < t < 2.9: [star(c, b.cx + sg * (46 + 10 * (t - 2.42)), b.top - 2 - 22 * (t - 2.42), 3 if t < 2.7 else 2, 0xF2BC4B) for sg in (-1, 1)]
    w = tr(t, [(2.8, 0), (3.1, 1, 'back'), (5.66, 1)])
    if t > 2.8 and t < 6.2:                                           # what goes round and round
        hx, hy = (b.cx, b.top - 10) if t < 4.0 else (b.cx + (30 - 30 * 0) * frac(t, 4.0, 4.34) * 0 + 0, 0); u = frac(t, 4.0, 4.34); hx = b.cx; hy = (b.top - 10) * (1 - u) + 138 * u if t < 5.62 else 138
        for k in range(4):
            a = t * 6.5 + k * tau / 4; x, y = hx + 38 * w * cos(a), hy + 9 * w * sin(a); d = 5.0 + .16 * k
            if t > d:                                                 # they get tired as well and drop one by one
                v = t - d; xx = hx + 38 * cos(d * 6.5 + k * tau / 4); y0 = hy + 9 * sin(d * 6.5 + k * tau / 4); yy = y0 + 420 * v * v; g = GY - 6
                if yy > g: vv = v - math.sqrt(max(0, (g - y0) / 420)); yy = g - 60 * max(0, vv * (1 - vv / .26)) * 1; (vv < .5) and star(c, xx + 26 * vv * (1 if k % 2 else -1), yy, 3 if vv < .3 else 2 if vv < .4 else 1, (0xF2BC4B, 0x5C9CFA)[k % 2])
                else: star(c, xx, yy, 3, (0xF2BC4B, 0x5C9CFA)[k % 2])
            elif w > .3 and (sin(a) > 0 or 1): star(c, x, y, 3 if sin(a) > -.5 else 2, (0xF2BC4B, 0x5C9CFA)[k % 2])
    dust(c, b.cx, GY, (t - 4.34) / .45, 56, 10); dust(c, b.cx, GY, (t - 5.94) / .3, 34, 6)
scene2('dizzy', 'Пируэт', 'идеально... пол, стой', 6.9, dict(
    x=[(3.9, 0), (5.62, 0)],
    sq=[(.3, 1), (.6, .84), (.8, .8), (1.0, 1.1, 'out'), (1.4, 1.16), (2.2, 1.16), (2.4, .9, 'out'), (2.52, 1.08, 'back'), (2.7, 1.02), (3.86, 1), (4.0, 1.04), (4.34, 1), (5.4, 1), (5.58, .86), (5.7, 1.05, 'out'), (5.92, 1.04), (5.98, .76, 'out'), (6.2, 1.02), (6.35, 1)],
    lean=[(.3, 0), (.6, .1), (.8, .14), (1.0, 0), (2.4, 0), (2.7, 0), (3.9, 0)],
    spread=[(2.36, 0), (2.44, 5, 'out'), (2.8, 3), (3.8, 3), (4.0, 0)],
    hly=[(.3, -.55), (.6, 0), (.8, -.3), (1.1, .1), (1.5, 1.1), (2.2, 1.1), (2.4, .9, 'out'), (2.66, .9), (3.0, -.2), (3.3, .6), (3.6, -.2), (3.9, .9), (4.34, 1.1), (4.5, -.3, 'out'), (5.5, -.55)],
    hry=[(.3, -.55), (.6, .4), (.8, -.2), (1.1, .1), (1.5, 1.1), (2.2, 1.1), (2.4, .9, 'out'), (2.66, .9), (3.0, .5), (3.3, -.2), (3.6, .6), (3.9, .2), (4.34, -.55), (5.9, -.55)],
    lookx=[(.4, 0), (.55, -.8), (.62, -.8), (.75, 0)], looky=[(2.4, 0), (2.46, .5), (2.7, .3), (2.9, 0)],
    open=[(2.7, 1), (3.0, .8), (3.9, .8), (4.0, 1.35, 'out'), (4.34, 1.2), (4.4, 1), (5.9, 1), (6.02, 1.1), (6.3, 1)], openl=[(5.1, 1), (5.14, 1)],
    eye=[(0, 'dot'), (1.0, 'flat'), (2.42, 'happy'), (2.74, 'dot'), (4.34, 'squeeze'), (4.9, 'dot'), (5.6, 'squeeze'), (5.96, 'flat'), (6.32, 'dot')],
    br=[(.6, 1), (.9, 0), (2.4, 0), (2.6, 1)]),
    blinks=(.3, 5.2, 6.2, 6.66), pose=g34_pose, front=g34_front)

# ================================================================ 33 the tangle
THR, THRL, THRD = 0x7A5BC0, 0xB49BEA, 0x553C94
G33 = dict(n=[(.1, 0), (.95, 1, 'out'), (1.95, 1), (2.2, .84), (2.36, .84), (2.6, .64), (2.76, .64), (3.0, .42), (3.12, .42), (3.3, .3), (3.86, .3), (4.0, 0, 'in')], pull=(2.0, 2.4, 2.8, 3.14))
def g33_ball(c, t, b):
    n = tr(t, G33['n'])
    if n < .02: return
    x0, y0 = b.cx + 1.5 * sin(t * 3), b.top - 34 + 2 * sin(t * 2.3) + (rd(1.6 * sin(t * 80)) if 3.3 < t < 3.9 else 0); R = 9 + 24 * n; sp = sum(1.6 * EASE['out'](frac(t, a, a + .22)) for a in G33['pull']) + .8 * t * (t < 1.9) * 0
    N = int(420 * n) + 60; prev = None
    for i in range(N):                                               # one endless scribble, darker loops lie below
        u = i / 420; r = R * (.08 + .92 * abs(sin(u * 23.1 + 1)) ** .7); a = u * 71 + 9 * sin(u * 9.7) + sp; x, y = x0 + r * cos(a), y0 + r * .86 * sin(a + .5 * sin(u * 31))
        if prev: c.line(*prev, x, y, (THRD, THR, THR, THRL)[int(u * 13) % 4], 3)
        prev = x, y
    return x0, y0, R
def g33_front(c, t, p, b):
    bl = g33_ball(c, t, b); hx, hy = b.hr
    if bl:
        x0, y0, R = bl; ex, ey = x0 + R * .9, y0 + 4
        if t < 1.95 and t > .8: [c.r(ex + 2 * i, ey + 2 * i * .4 + 5 * sin(t * 6 - i * .5) * i / 9, 4, 4, THRL) for i in range(9)]       # the loose end wags
        elif t >= 1.95: c.line(ex - 4, ey, hx, hy, THRL, 3)
    if t > 2.0 and t < 6.2:                                           # what has been pulled out lies in a heap
        q = tr(t, [(2.0, 0), (2.3, .3), (2.7, .55), (3.1, .8), (3.9, .85), (4.1, 1), (5.9, 1), (6.15, 0, 'in')]); px, py = 214, GY - 3
        if t < 4.05: 
            for i in range(20): u = i / 19; c.r(rd((hx + (px - hx) * u) / 2) * 2, rd((hy + (py - hy) * u * u) / 2) * 2, 3, 4, THRL)
        for k in range(int(9 * q)):
            w = 26 - 2.2 * k; [c.r(rd((px + w * cos(a) + 3 * sin(k * 2.1)) / 2) * 2, rd((py - 3 * k + 4 * sin(a)) / 2) * 2, 4, 3, (THR, THRL, THRD)[k % 3]) for a in np.arange(0, tau, .13)]
    if 4.0 <= t < 5.94:                                               # the last knot jumps out: that was the whole question
        k = tr(t, [(4.0, 0), (4.14, 1.25, 'out'), (4.3, 1)]); y = b.top - 14 - 6 * bump(t, 4.0, 4.3); fall = tr(t, [(5.5, 0), (5.62, -6, 'out'), (5.94, 200, 'in')]); h = rd(20 * k) * 2; col = 0xF2BC4B; hop = 3 * abs(sin((t - 4.3) * 9)) * (4.3 < t < 5.1)
        c.r(b.cx - 6, y - 14 - h - hop - fall, 12, h, col); c.r(b.cx - 6, y - 14 - h - hop - fall, 4, h, 0xFFE59A); dy = tr(t, [(5.5, 0), (5.66, 12, 'in')]); 
        if t < 5.66: c.r(b.cx - 6, y - 8 + dy, 12, 12, col); c.r(b.cx - 6, y - 8 + dy, 4, 4, 0xFFE59A)
        for i in range(9): u = (t - 4.0) / .4; a = pi * (i + .5) / 9; 0 < u < 1 and c.line(b.cx + (26 + 20 * u) * cos(a), y - 30 - (26 + 20 * u) * sin(a), b.cx + (32 + 20 * u) * cos(a), y - 30 - (32 + 20 * u) * sin(a), 0xF6B23C, 3)
    if 5.66 <= t < 6.1: v = (t - 5.66) / .44; c.r(b.cx - 6 - 60 * v, b.top - 14 - 90 * v * (1 - v) + 64 * v * v, 12 if v < .8 else 6, 12 if v < .8 else 6, 0xF2BC4B)   # and the dot bounces off the head
    if t > 1.9 and t < 4.1: side_arm(c, b, 1)
def g33_pose(t, p):
    p['lift'] = 10 * bump(t, 4.62, 4.88) + 7 * bump(t, 4.92, 5.12)
    k = tr(t, [(.3, 0), (.5, 1), (1.3, 1), (1.45, 0)]); p['lookx'] += .9 * k * cos(t * 9); p['looky'] += .3 + .7 * k * sin(t * 9) - .3
    if 3.3 < t < 3.9: p['x'] += 1.3 * sin(t * 85)
    b = geom(p); q = 0
    for a in G33['pull']: q = max(q, tr(t, [(a - .16, 0), (a, 1), (a + .24, 1), (a + .36, 0)]))
    far = sum(tr(t, [(a - .02, 0), (a + .22, 1, 'back'), (a + .3, 0)]) for a in G33['pull']) + tr(t, [(3.2, 0), (3.3, .5), (3.84, .6), (3.96, 1.4, 'in'), (4.06, 0)])
    pin(p, 1, 176 + p['x'] + 16 * far, b.top - 4 + 34 * far, tr(t, [(1.8, 0), (1.96, 1), (4.02, 1), (4.12, 0)])); p['f0'] = 5 * tr(t, [(3.4, 0), (3.6, 1), (3.86, 1), (3.94, 0)])
scene2('tangle', 'Клубок мыслей', 'потянул за нитку — и понял', 6.7, dict(
    sq=[(.2, 1), (.9, .9), (1.4, .9), (1.55, 1.03), (1.84, 1.06), (2.0, 1.04), (2.2, .92), (2.36, 1.03), (2.6, .92), (2.76, 1.03), (3.0, .92), (3.12, 1.02), (3.32, .9), (3.84, .82), (3.98, 1.02), (4.04, 1.18, 'out'), (4.3, 1), (4.6, .97), (5.6, 1), (5.66, .88, 'out'), (5.8, 1.02), (6.0, 1)],
    lean=[(.2, 0), (.5, .1), (.8, -.1), (1.1, .11), (1.4, .1), (1.6, -.08), (1.96, -.05), (2.0, -.1), (2.22, .13), (2.38, -.08), (2.62, .14), (2.78, -.08), (3.02, .15), (3.14, -.06), (3.34, .2), (3.84, .27), (3.98, .34, 'in'), (4.1, -.1, 'out'), (4.3, 0), (5.0, 0), (5.68, 0), (5.76, .06), (5.95, 0)],
    spread=[(3.2, 0), (3.4, 6), (3.96, 7), (4.1, 0)],
    lin=[(.5, 0), (.7, 20), (1.4, 20), (1.55, 0)], hly=[(.5, -.55), (.7, -1.1), (1.4, -1.1), (1.6, -.3), (1.9, -.55), (3.3, -.2), (3.9, .3), (4.05, 1.1, 'out'), (4.4, .4), (4.7, -.55), (5.66, -.55), (5.7, .2, 'out'), (6.0, -.55)],
    hry=[(1.5, -.55), (1.8, .8), (4.05, 1.1, 'out'), (4.4, .4), (4.7, -.55), (5.66, -.55), (5.7, .2, 'out'), (6.0, -.55)],
    lookx=[(1.3, 0), (1.45, .8), (2.2, .9), (3.9, .9), (4.05, 0), (5.7, 0), (5.76, -.9, 'out'), (6.05, -1), (6.25, 0)],
    looky=[(.1, 0), (.3, .8), (1.4, 1), (1.96, 1), (2.2, .3), (2.4, .8), (3.3, .5), (3.9, .2), (4.05, 1.2, 'out'), (5.3, 1.1), (5.6, 1.2), (5.7, 0), (6.05, -.8), (6.25, 0)],
    open=[(1.4, 1), (1.5, 1.35, 'out'), (1.9, 1), (3.98, 1), (4.06, 1.35, 'out'), (4.5, 1.2), (5.0, 1)],
    eye=[(0, 'dot'), (2.04, 'flat'), (3.24, 'angry'), (3.6, 'squeeze'), (4.0, 'dot'), (4.56, 'happy'), (5.4, 'dot'), (5.64, 'squeeze'), (5.78, 'dot')]),
    blinks=(1.34, 5.3, 6.2, 6.45), pose=g33_pose, front=g33_front)

# ================================================================ 30 treasure map
PAPER, PAPERD, INKR = 0xF0DDB0, 0xCDB37C, 0xE5405E
G30 = dict(open=[(.34, 0), (.5, .33, 'back'), (.64, .66, 'back'), (.8, 1, 'back')], flip=[(3.0, 0), (3.34, pi, 'back')])
def g30_map(c, t, b):
    o = tr(t, G30['open']); cl = tr(t, [(4.3, 0), (4.5, 1, 'in')]); rs = tr(t, [(.22, 0), (.4, 1, 'out')]); w = 92 * max(.18, o) * (1 - cl); h = 34; x = b.cx + (1 - o) * 30; y = b.top + 36 + (1 - rs) * 20 + 30 * cl; l = C()
    if w < 6: return
    X, Y = rd(x - w / 2), rd(y - h / 2); n = 4
    for i in range(0, int(w), 2): f = int(i / w * n) % 2; dy = 2 if f else 0; l.r(X + i, Y + dy, 2, h, PAPER if not f else 0xE6CF9C); l.r(X + i, Y + dy + h - 2, 2, 2, PAPERD)
    if o > .95 and cl < .2:
        for tx, ty in ((14, 25), (25, 26), (62, 8), (80, 12)): l.spr(X + tx, Y + ty, ["..G..", ".GGG.", "GGGGG", "..D.."], dict(G=0x57B560, D=0x8A5C3C))
        for k in range(12): l.r(X + 46 + 3 * k, Y + 28 + rd(2 * sin(k * 1.1)), 4, 3, 0x5C9CFA)
        for k in range(9): u = k / 8; l.r(X + 16 + 44 * u, Y + 8 + 11 * u + 5 * sin(u * 6), 4, 3, 0x7A4A2C)                                 # a dotted way
        l.spr(X + 68, Y + 20, CROSS, dict(X=INKR), sx=1.2, sy=1.2)
        m = clamp((b.cx - CX) / 60, -1, 1); l.disc(X + 40 + 22 * m, Y + 16 + 3 * m, 4, 0x3F6E96) if int(t * 5) % 3 or 1 else 0
    a = tr(t, G30['flip']); spin_layer(c, l, x, y, a) if .02 < a < 3.1 else (setattr(l, 'a', np.roll(l.a, 0)), spin_layer(c, l, x, y, a))[0] if a > 3 else paste(c, l, 0, 0, W, H)
    if cl < .5:
        for sg in (-1, 1): hx_ = x + sg * (w / 2 - 1); c.r(hx_ - 6, y - 2, 12, 10, A); c.r(hx_ - 6, y + 8, 12, 2, D)
def g30_cross(c, t):
    k = tr(t, [(.6, 0), (.8, 1, 'back'), (5.2, 1), (5.28, 0)]); 
    if .8 > t > .6 or k: [c.line(CX - 17 * k, GY - 1 - 5 * k * s_, CX + 17 * k, GY - 1 + 5 * k * s_, INKR, 5) for s_ in (-1, 1)] if k > .1 else 0
def g30_chest(c, t):
    r = tr(t, [(5.2, 0), (5.34, 1, 'back'), (6.36, 1), (6.52, 0, 'in')]); 
    if r < .03: return
    l = C(); y = GY + 36 * (1 - r); lid = 3 * abs(sin(t * 14)) if 5.5 < t < 6.2 else 0; l.r(CX - 30, y - 22, 60, 22, 0x9A6236); l.r(CX - 30, y - 22, 60, 4, 0x7A4A2C); [l.r(CX + q - 3, y - 34, 6, 34, 0xF2BC4B) for q in (-22, 22)]; l.r(CX - 30, y - 2, 60, 2, 0x6B3F22)
    lid and l.r(CX - 28, y - 25 - lid, 56, 4 + lid, 0xFFE59A); l.r(CX - 30, y - 36 - lid, 60, 13, 0xB97A45); l.r(CX - 30, y - 36 - lid, 60, 3, 0xD9A06A); [l.r(CX + q - 3, y - 36 - lid, 6, 13, 0xF2BC4B) for q in (-22, 22)]; l.r(CX - 5, y - 26, 10, 10, 0xF2BC4B); l.r(CX - 1, y - 23, 2, 4, 0x5A4320); paste(c, l, 0, 0, W, GY)
def coin(c, x, y, t, i): w = max(2, rd(5 * abs(cos(t * 9 + i))) * 2); c.r(x - w / 2, y - 5, w, 10, 0xF2BC4B); c.r(x - w / 2, y - 5, max(2, w // 3), 10, 0xFFE59A)
def g30_back(c, t, p, b): g30_cross(c, t); g30_chest(c, t)
def g30_front(c, t, p, b):
    if .24 < t < 4.5: g30_map(c, t, b)
    dust(c, CX, GY, (t - 5.2) / .4, 56, 10, (0x8A5C3C, 0x6F4A30, 0x8A5C3C))
    for i in range(12):
        u = (t - 5.42 - .06 * i) / .75; sg = 1 if i % 2 else -1; X = CX + sg * (20 + 74 * (.3 + .7 * hsh(i)) * u); Y = 178 - (60 + 60 * hsh(i, 1)) * 2.2 * u * (1 - u) + 32 * u * u; 0 < u < 1 and coin(c, X, Y, t, i)
    bang(c, b.cx, b.top - 6, pop(t, 4.86, 5.18)) if 4.86 < t < 5.18 else 0
    if 3.42 < t < 3.72: k = pop(t, 3.42, 3.74); c.spr(b.cx, b.top - 16, QM, dict(X=0xF2A93B), sx=k, sy=k)
def g30_pose(t, p):
    walk(p); p['step'] = 8; p['gait'] = tr(t, [(.96, 0), (1.04, 1), (2.9, 1), (2.98, 0), (3.6, 0), (3.68, 1), (4.12, 1), (4.2, 0)])
    if .9 < t < 4.4: p['lw'] = p['rw'] = .3
    if t > 5.2: p['lift'] = max(34 * tr(t, [(5.2, 0), (5.34, 1, 'back'), (6.36, 1), (6.52, 0, 'in')]) + 14 * bump(t, 5.22, 5.62), 0); p['feet'] = None; p['tuck'] = 1 if t < 5.6 or t > 6.36 else 0
scene2('map', 'Карта сокровищ', 'искал везде, кроме как под собой', 7.0, dict(
    x=[(.98, 0), (1.72, 64, 'lin'), (1.94, 64), (2.94, -64, 'lin'), (3.62, -64), (4.18, 0, 'lin')],
    sq=[(.05, 1), (.22, .92), (.5, 1.05), (.8, .98), (.95, 1), (1.7, 1), (1.76, .94), (1.92, 1), (2.96, .94), (3.1, 1), (3.4, 1.03), (4.18, 1), (4.24, .94, 'out'), (4.5, 1.04), (4.7, 1), (4.92, .95), (5.18, .93), (5.24, 1.14, 'out'), (5.6, .96), (5.8, 1.04), (6.0, .96), (6.2, 1.02), (6.34, 1), (6.52, 1.03), (6.57, .88, 'out'), (6.75, 1)],
    lean=[(.05, 0), (.22, -.06), (.6, .05), (.9, 0), (1.02, .09), (1.7, .09), (1.78, -.08, 'out'), (1.94, 0), (2.04, -.09), (2.9, -.09), (2.98, .08, 'out'), (3.1, 0), (3.36, .1), (3.6, .1), (3.72, .09), (4.14, .09), (4.24, -.05, 'out'), (4.4, 0), (5.2, 0), (5.7, .05), (5.9, -.05), (6.1, .04), (6.3, 0)],
    hry=[(.05, -.55), (.2, -.8), (.4, -.3), (.8, -.6), (4.3, -.6), (4.5, -.9), (4.7, -.55), (5.22, .9, 'out'), (5.5, .3), (5.66, .8), (5.84, .3), (6.0, .8), (6.3, .4), (6.6, -.55)],
    hly=[(.3, -.55), (.8, -.6), (4.3, -.6), (4.5, -.9), (4.7, -.55), (5.22, .9, 'out'), (5.5, .3), (5.66, .3), (5.84, .8), (6.0, .3), (6.3, .4), (6.6, -.55)],
    rw=[(.05, 1), (.18, .3), (.26, .3), (.4, 1), (.9, .3), (4.36, .3), (4.5, 1)], lw=[(.7, 1), (.9, .3), (4.36, .3), (4.5, 1)],
    lookx=[(.06, 0), (.16, .8), (.5, .4), (.8, 0), (1.0, .7), (1.7, .7), (1.8, 0), (1.96, -.7), (2.9, -.7), (3.0, 0), (3.6, 0), (3.7, .7), (4.2, .5), (4.5, 0), (4.56, -1, 'out'), (4.68, -1), (4.76, 1, 'out'), (4.86, 1), (4.92, 0)],
    looky=[(.8, 0), (.9, .3), (1.2, -.1), (1.5, .5), (1.9, .4), (2.3, -.1), (2.7, .5), (3.3, .4), (4.3, .4), (4.5, 0), (4.84, .2), (4.94, -1.1, 'out'), (5.2, -1), (5.3, .3), (6.3, -.4), (6.6, 0)],
    open=[(4.86, 1), (4.94, 1.35, 'out'), (5.4, 1.35), (5.6, 1)],
    eye=[(0, 'dot'), (5.52, 'happy'), (6.3, 'dot')]),
    blinks=(.85, 1.84, 3.1, 3.38, 6.72), pose=g30_pose, back=g30_back, front=g30_front)

# ================================================================ 38 speech bubble
SPB, SPE = 0xF9FBFF, 0x8CA3BF; WORDS = (0x5D6A80, 0x8594AB)
G38 = dict(w=[(.4, 0), (.54, 36, 'back'), (.95, 36), (1.07, 54, 'back'), (1.45, 54), (1.57, 78, 'back'), (1.95, 78), (2.07, 104, 'back'), (2.45, 104), (2.57, 132, 'back'), (2.95, 132), (3.07, 160, 'back')],
           h=[(.4, 0), (.54, 22, 'back'), (.95, 22), (1.07, 28, 'back'), (1.45, 28), (1.57, 38, 'back'), (1.95, 38), (2.07, 48, 'back'), (2.45, 48), (2.57, 62, 'back'), (2.95, 62), (3.07, 78, 'back')], gap=[(2.0, 18), (2.5, 14), (2.7, 10), (3.1, 0, 'in')])
def spbox(c, x, y, w, h, tail=True):
    X, Y, w, h = rd(x - w / 2), rd(y - h), rd(w / 2) * 2, rd(h / 2) * 2
    for g, col in ((0, SPE), (2, SPB)): c.r(X + g, Y + 4 + g / 2, w - 2 * g, h - 8 - g, col); c.r(X + 4 + g / 2, Y + g, w - 8 - g, h - 2 * g, col)
    if tail: [c.r(x - 6 + j, Y + h - 2 + 2 * j, 12 - 2 * j, 2, SPE if j > 3 else SPB) for j in range(5)]
def words(n, w):                                                       # gibberish: rows of dashes, laid out once
    out = []; x = y = 0
    for i in range(n):
        q = 6 + 2 * int(hsh(i, 5) * 8)
        if x + q > w: x = 0; y += 1
        out.append((x, y, q)); x += q + 6
    return out
def g38_front(c, t, p, b):
    if .4 < t < 4.96:
        w, h, g = tr(t, G38['w']), tr(t, G38['h']), tr(t, G38['gap']); jx = rd(1.2 * sin(t * 80)) if 3.3 < t < 4.1 else 0; y = b.top - g + (2 if g < 2 else 1.5 * sin(t * 4)); spbox(c, CX + jx, y, w, h, g > 9)
        if w > 24: X, Y = CX + jx - w / 2 + 9, y - h + 9; n = int(tr(t, [(.5, 1), (.9, 3, 'lin'), (1.0, 3), (1.4, 7, 'lin'), (1.5, 7), (1.9, 14, 'lin'), (2.0, 14), (2.4, 25, 'lin'), (2.5, 25), (2.9, 42, 'lin'), (3.0, 42), (3.3, 62, 'lin')])); [c.r(X + a, Y + 9 * r, q, 4, WORDS[(a + r) // 2 % 2]) for a, r, q in words(n, w - 18) if 9 * r < h - 14]
    if 4.96 <= t < 5.9:                                               # pierced: it whistles away like a balloon
        u = (t - 4.96) / .94; k = 1 - .82 * u; x = CX + 74 * sin(u * 9) * u; y = b.top + (30 - b.top) * EASE['in'](u) - 20 * u + 16 * sin(u * 14); y > 6 and spbox(c, x, y, 160 * k, 78 * k, False)
        for j in range(4): c.disc(CX + 74 * sin((u - .03 * j) * 9) * u + 10 * j * cos(u * 9) * -1, y + 6 + 7 * j, 4 - .7 * j, SMOKE[j % 3])
    for i in range(34):                                               # the words rain down
        u = (t - 4.98 - .012 * i) / (.5 + .25 * hsh(i)); y0 = 112 + 60 * hsh(i, 1); y = y0 - 14 * u + 130 * u * u; 0 < u < 1 and y < GY - 4 and c.r(CX + 150 * (hsh(i, 2) - .5) * (1 + .3 * u), y, 6 + 2 * int(hsh(i, 5) * 6), 4, WORDS[i % 2])
    if 4.92 < t < 5.04: burst(c, CX + 44, b.top - 8, 16, 8, (0xF2BC4B, 0xFFE07A, 0xFFF6CF))
    k = pop(t, 5.86, 6.42)
    if 5.86 < t < 6.42 and k > .1: spbox(c, CX, b.top - 15, 30 * k, 18 * k); k > .9 and [c.r(CX - 9 + 7 * i, b.top - 26, 4, 4, WORDS[0]) for i in range(3)]
    if 3.3 < t < 5.06: side_arm(c, b, -1); side_arm(c, b, 1)
def g38_pose(t, p):
    k = tr(t, [(.45, 0), (.6, 1), (3.1, 1), (3.24, 0)]) * tr(t, [(.6, .5), (3.0, 1)]); r = tr(t, [(.45, 0), (3.2, 17, 'in')]) * tau; p['sq'] += .05 * k * sin(r); p['hly'] += .9 * k * max(0, sin(r / 2)); p['hry'] += .9 * k * max(0, -sin(r / 2)); p['lean'] += .05 * k * sin(r / 2)
    if 3.3 < t < 4.1: p['x'] += .9 * sin(t * 90)
    pin(p, 1, CX + 40, geom(p).top - 6 - 10 * bump(t, 4.8, 4.94), tr(t, [(4.7, 0), (4.82, 1), (4.96, 1), (5.04, 0)]))
scene2('talk', 'Болтун', 'наговорил лишнего', 6.7, dict(
    sq=[(.3, 1), (.42, 1.06, 'back'), (2.6, 1), (3.1, .95), (3.3, .86), (3.6, .92), (4.05, .82), (4.14, .56, 'in'), (4.3, .6), (4.7, .58), (4.94, .6), (5.04, 1.14, 'out'), (5.3, 1), (5.85, .97), (6.2, .96), (6.4, 1)],
    crouch=[(4.05, 0), (4.14, 6, 'in'), (4.94, 6), (5.04, 0)], spread=[(3.2, 0), (3.5, 5), (4.1, 9), (4.94, 9), (5.1, 0)],
    lean=[(.2, 0), (.4, .06), (.7, 0), (5.0, 0), (5.3, -.05), (5.6, 0)],
    hly=[(.4, -.55), (3.2, -.55), (3.34, 1.1, 'out'), (4.05, 1.25), (4.14, .2, 'in'), (4.94, .2), (5.04, .8, 'out'), (5.4, -.55)],
    hry=[(.4, -.55), (3.2, -.55), (3.34, 1.1, 'out'), (4.05, 1.25), (4.14, .2, 'in'), (4.94, .2), (5.04, .8, 'out'), (5.4, -.55)],
    lookx=[(.1, 0), (.25, .6), (.7, 0), (4.3, 0), (4.42, -1), (4.56, -1), (4.66, 1), (4.94, 1), (5.1, .4), (5.4, -.6), (5.7, 0)],
    looky=[(3.1, 0), (3.22, 1.2, 'out'), (4.0, .8), (4.14, 0), (4.94, .3), (5.06, 1.2, 'out'), (5.7, 1.1), (5.86, 0)],
    open=[(3.14, 1), (3.22, 1.35, 'out'), (3.5, 1), (4.94, 1), (5.04, 1.3, 'out'), (5.4, 1)],
    eye=[(0, 'dot'), (.98, 'happy'), (3.14, 'dot'), (3.5, 'squeeze'), (4.3, 'dot'), (5.94, 'flat'), (6.36, 'dot')],
    br=[(.4, 1), (.6, 0), (5.0, 0), (5.6, 1)]),
    blinks=(4.36, 5.6, 6.5), pose=g38_pose, front=g38_front)

# ================================================================ 39 dash
G39 = dict(run=[(.42, 0), (.7, 1.2, 'in'), (1.2, 6.2, 'lin')])
def g39_ghost(c, t):
    """Its own shape in dust, eaten away cell by cell."""
    u = frac(t, 1.24, 2.1)
    if t < 1.24 or u >= 1: return
    l = C(); b = geom(dict(IDLE, lean=.16)); legs(l, b); side_arm(l, b, -1); side_arm(l, b, 1); torso(l, b)
    for y in range(140, GY, 4):
        for x in range(90, 194, 4):
            if l.a[y + 1, x + 1] >= 0 and hsh(x * .37, y) > u ** 1.4: c.r(x + 14 * u * hsh(y, x), y - 8 * u * hsh(x, 2), 4, 4, SMOKE[int(hsh(x, y * 1.7) * 3)])
def g39_back(c, t, p, b): g39_ghost(c, t)
def g39_front(c, t, p, b):
    if .5 < t < 1.26: [puff(c, b.cx - 24 - 26 * ((t * 5 + k * .33) % 1), GY - 5, (t * 5 + k * .33) % 1, 9 * tr(t, [(.5, .4), (1.2, 1.3)]), 4, 8, seed=k) for k in range(3)]
    for a, y0, n in ((1.22, 164, 7), (2.12, 164, 7)):
        for i in range(n): u = (t - a - .012 * i) / .32; y = 158 + 8 * i; 0 < u < 1 and c.r((130 if a < 2 else -10) + 170 * u, y, 60 * (1 - u) + 8, 2, SMOKE[i % 2])
    for i in range(9): t0 = 2.3 + .055 * i; puff(c, 140 + tr(t0, SC['dash']['tracks']['x']) + 30, GY - 4, (t - t0) / .45, 11, 4, 8, seed=i)
    if 3.6 < t < 3.9: [(c.r(x - 2, y - 4, 9, 17, 0xF3EDE4), c.r(x, y - 2, 5, 13, INK)) for x, y in b.eyes if x < b.bx or x > b.bx + b.bw - 5]      # light rim: they must be seen on a dark desktop
    if 3.62 < t < 3.96:                                               # wake of the two eyes that were left behind
        [c.r(b.eyes[k][0] - 12 - 9 * j, b.eyes[k][1] + 1 + 4 * (j % 2), 7, 2, SMOKE[j % 2]) for k in (0, 1) for j in range(3)]
    if 3.92 < t < 4.12: [c.line(b.cx + sg * 42, b.top + 4 + 10 * k, b.cx + sg * 48, b.top + 1 + 13 * k, 0xF2BC4B, 2) for sg in (-1, 1) for k in (0, 1)]
    k = pop(t, 2.96, 3.5); 2.96 < t < 3.5 and c.spr(b.cx, b.top - 14, QM, dict(X=0xF2A93B), sx=k, sy=k)
    u = (t - 4.72) / .5; puff(c, b.cx - 40, b.top + 22, u, 7, 4, 4)
def g39_pose(t, p):
    if .42 < t < 1.22: p['feet'] = tr(t, G39['run']) % 1; p['gait'] = tr(t, [(.42, 0), (.55, 1.2)]); p['step'] = 9; p['x'] += .9 * sin(t * 80) * frac(t, .6, 1.2)
    if 5.0 < t < 5.9: p['feet'] = ((p['x'] - 44) / 20) % 1; p['gait'] = clamp(min(t - 5.0, 5.9 - t) / .07); p['step'] = 7
    p['hide'] = 1.36 < t < 2.12
    if 2.1 < t < 3.62: p['noface'] = 1
    if 3.3 < t < 3.62: p['x'] += 0
scene2('dash', 'Рывок', 'глаза догнали позже', 6.7, dict(
    x=[(.3, 0), (1.18, -10), (1.36, 200, 'in'), (2.0, 200), (2.01, -210), (2.12, -200), (2.36, 10, 'lin'), (2.86, 44, 'out3'), (5.0, 44), (5.9, 0, 'lin')],
    ex=[(3.61, 0), (3.62, -190, 'st'), (3.86, 30, 'lin'), (3.93, 34, 'out'), (4.02, -7), (4.1, 4), (4.18, 0)],
    sq=[(.2, 1), (.42, .88), (.9, .84), (1.18, .78), (1.3, .8, 'out'), (2.0, .82), (2.4, .86), (2.86, 1.12, 'out'), (3.0, .96), (3.12, 1), (3.86, 1), (3.94, 1.08, 'out'), (4.05, .95), (4.2, 1), (4.5, 1.05), (4.72, .9), (4.95, 1)],
    lean=[(.2, 0), (.42, -.14), (.8, -.2), (1.16, -.26), (1.24, .3, 'in'), (2.1, .3), (2.3, .1), (2.44, -.34, 'out'), (2.8, -.3), (2.92, .1, 'back'), (3.08, 0), (3.2, -.07), (3.34, .07), (3.5, 0), (3.84, 0), (3.93, .14, 'out'), (4.06, -.05), (4.2, 0), (5.02, 0), (5.1, -.08), (5.8, -.08), (5.98, 0)],
    spread=[(2.3, 0), (2.42, 9), (2.8, 9), (2.95, 0)],
    hly=[(.2, -.55), (.42, .2), (.7, -.5), (.82, .3), (.94, -.5), (1.04, .4), (1.14, -.4), (1.24, .3), (2.3, .3), (2.44, 1.1, 'out'), (2.8, .8), (2.96, -.55), (3.22, -.2), (3.55, -.2), (3.7, -.55)],
    hry=[(.2, -.55), (.42, -.8), (.7, .2), (.82, -.6), (.94, .3), (1.04, -.6), (1.14, .4), (1.24, -.4), (2.3, .3), (2.44, 1.1, 'out'), (2.8, .8), (2.96, -.55), (3.22, -.2), (3.55, -.2), (3.7, -.55), (4.3, -.55), (4.5, .1), (4.66, .1), (4.8, -.55)],
    lin=[(3.08, 0), (3.22, 18), (3.32, 26), (3.42, 18), (3.52, 24), (3.62, 0)], rin=[(3.08, 0), (3.22, 18), (3.32, 26), (3.42, 18), (3.52, 24), (3.62, 0), (4.3, 0), (4.44, 26), (4.62, 8), (4.72, 0)],
    lookx=[(.08, 0), (.2, 1), (1.3, 1), (3.6, 0), (4.3, 0), (4.4, -1), (4.6, -1), (4.7, 0), (5.02, -.7), (5.8, -.7), (6.0, 0)],
    open=[(3.6, 1.3), (4.2, 1.3), (4.4, 1)],
    eye=[(0, 'dot'), (.44, 'angry'), (1.6, 'dot'), (4.62, 'flat'), (4.98, 'dot')], br=[(.3, 1), (.5, 0), (3.0, .5), (4.4, 1)]),
    blinks=(.14, 4.24, 5.9, 6.3), pose=g39_pose, back=g39_back, front=g39_front)
SC['dash']['tracks']['open'].insert(0, (1.3, 1))

# ================================================================ 40 ghost costume
SHT, SHTD, SHTE = 0xE4EAF8, 0xBFCAE4, 0x93A3C8; MIR = 227
G40 = dict(y=[(.12, -190), (.42, 0, 'in')], off=[(3.3, 0), (3.6, 92, 'out'), (3.9, 84), (4.5, 0, 'io')], hole=[(.42, -20), (1.12, -20), (1.24, -12, 'out'), (1.32, -14), (1.46, 0, 'back')])
def sheet(c, cx, top, hw, hang, t, arms, hole, eyes, look_, w0=0.):
    """The cloth over the body: arms = how high the two bumps are lifted, hole = px the eye holes are off."""
    for i in range(-hw - 12, hw + 12, 2):
        u = abs(i + 1); v = u / (hw + 12); k = arms[i > 0]; y0 = top - 7 + (18 * max(0, (u - hw * .5) / (hw * .5 + 12)) ** 2) * (1 - k); q = clamp((u - hw * .62) / (hw * .3)); y0 -= 22 * k * q * q * (3 - 2 * q); y0 += 8 * k * clamp((u - hw - 6) / 6) ** 2
        y1 = hang - 3 + 3 * sin(i * .42 + t * 3 + w0) - 5 * k * q; fold = sin(i * .42 + w0) > .72 and v > .2; c.r(cx + i, y0, 2, y1 - y0, SHTE if u > hw + 9 else SHTD if fold else SHT); c.r(cx + i, y0, 2, 2, SHTE); c.r(cx + i, y1 - 2, 2, 2, SHTE)
    for sg in (-1, 1):
        x = cx + sg * 17 + hole; c.disc(x, top + 15, 8, A if abs(hole) > 4 else 0x3A2A3A); abs(hole) <= 4 and eyes and c.r(x - 3 + 3 * look_, top + 10, 6, 10 if eyes == 1 else 13, 0xFFFFFF) or (abs(hole) <= 4 and eyes and c.r(x - 1 + 3 * look_, top + 13, 4, 6, INK))
        if abs(hole) <= 4 and eyes: c.r(x - 1 + 3 * look_, top + 13, 4, 6, INK)
def g40_on(t): return .42 <= t < 3.3
def g40_sheet(c, t, b, cx=None, flip=1):
    p = b.p; ar = [clamp((p['h' + k + 'y'] + .55) / 1.5) for k in 'lr']; ar = ar if flip > 0 else ar[::-1]; sheet(c, b.cx if cx is None else cx, b.top, b.bw // 2 + 2, GY - 4 - b.lift, t, ar, tr(t, G40['hole']) * flip, 2 if p['open'] > 1.15 else 1 if p['open'] > .3 else 0, p['lookx'] * .8 * flip)
def g40_mirror(c, t, b):
    y0 = GY + tr(t, [(.02, -240), (.4, 0, 'in'), (.47, -5, 'out'), (.54, 0, 'in'), (6.1, 0), (6.18, 4, 'out'), (6.42, -250, 'in')])
    if y0 < 4: return
    X, Y, w, h = MIR - 40, rd(y0 - 100), 80, 94; c.r(X - 4, Y - 4, w + 8, h + 8, 0x9A6236); c.r(X - 4, Y - 4, w + 8, 4, 0xD9A06A); c.r(X - 4, Y - 4, 4, h + 8, 0xB97A45); [c.r(MIR + 34 * q - 4, y0 - 6, 8, 6, 0x7A4A2C) for q in (-1, 1)]
    l = C(); l.r(X, Y, w, h, 0xCFE4F2); [l.line(X + 8 + 8 * k, Y + 26, X + 30 + 8 * k, Y + 4, 0xEAF5FB, 4) for k in (0, 1)]
    d = clamp((144 - b.cx) / 14, 0, 4); cx = MIR + 28 * d                                         # the closer it stands, the further the double comes into the glass
    if y0 == GY and t > .6 and d < 3.2:
        if g40_on(t): g40_sheet(l, t, b, cx, -1)
        else: p2 = dict(b.p); p2['x'] = cx - CX; p2['lean'] = -p2['lean']; p2['lookx'] = -p2['lookx']; p2['hly'], p2['hry'] = b.p['hry'], b.p['hly']; p2['hlx'], p2['hrx'] = -.62, .62; q = geom(p2); legs(l, q); side_arm(l, q, -1); side_arm(l, q, 1); torso(l, q); face(l, q)
    paste(c, l, X, max(0, Y), min(W, X + w), max(0, Y + h))
def g40_pose(t, p):
    p['lift'] = 11 * bump(t, 1.66, 1.92) + 11 * bump(t, 2.0, 2.24) + 46 * bump(t, 3.3, 3.78) + 7 * bump(t, 5.36, 5.56); walk(p); p['gait'] = 0; p['step'] = 8
    for a, z in ((.18, .42), (2.42, 2.86), (4.6, 5.12)):
        if a < t < z: p['gait'] = clamp(min(t - a, z - t) / .06)
    if p['lift'] > 2: p['feet'] = None; p['tuck'] = 1
    if 3.86 < t < 4.5: p['x'] += 1.1 * sin(t * 85)
def g40_empty(c, t):
    if 3.3 <= t < 6.5:                                               # left behind in the air, it comes down empty
        h = tr(t, G40['off']); k = tr(t, [(3.3, 1), (3.6, .9), (4.4, .55), (4.56, .2, 'in')]); go = tr(t, [(6.1, 0), (6.4, 60, 'in')]); x = CX + 2; hh = 58 * k; l = C()
        for i in range(-38, 38, 2): v = abs(i) / 38; y1 = GY - h + go + 3 * sin(i * .4 + t * 9) * (h > 4); y0 = y1 - hh * (1 - v ** 3) - 3 - 3 * sin(i * .3) * (k < .4); l.r(x + i * (1.0 + .25 * (1 - k)), y0, 4, y1 - y0, SHTD if sin(i * .42) > .7 else SHT); l.r(x + i * (1.0 + .25 * (1 - k)), y0, 4, 2, SHTE)
        if k > .5: [l.disc(x + 15 * sg, GY - h - hh * .62, 6 * k, 0x3A2A3A) for sg in (-1, 1)]
        paste(c, l, 0, 0, W, GY)
def g40_back(c, t, p, b): g40_mirror(c, t, b); t >= 4.5 and g40_empty(c, t)
def g40_front(c, t, p, b):
    if .12 < t < .42: y = tr(t, G40['y']); [c.r(b.cx - 38 + i, 154 + y + 8 * sin(i * .15 + t * 20), 2, 40 + 10 * sin(i * .1 + 1), SHTD if i % 14 < 3 else SHT) for i in range(0, 76, 2)]
    if g40_on(t): g40_sheet(c, t, b)
    t < 4.5 and g40_empty(c, t)
    dust(c, MIR, GY, (t - .4) / .35, 34, 6); dust(c, b.cx, GY, (t - 3.78) / .35, 40, 7)
    if 1.66 < t < 1.8 or 2.0 < t < 2.14: [c.line(b.cx + sg * 50, b.top - 6 + 12 * k, b.cx + sg * 60, b.top - 11 + 15 * k, 0xF2A93B, 2) for sg in (-1, 1) for k in (0, 1)]
    k = pop(t, 3.28, 3.7); 3.28 < t < 3.7 and (bang(c, b.cx - 6, b.top - 8, k), bang(c, b.cx + 6, b.top - 8, k))
    for i in range(3): u = (t - 3.9 - .2 * i) / .4; 0 < u < 1 and c.r(b.cx + (34 if i % 2 else -36), b.top + 4 + 24 * u * u - 8 * u, 4, 5, 0x6DB9E4)
scene2('costume', 'Костюм', 'напугал сам себя', 6.9, dict(
    x=[(.18, 0), (.42, -44, 'lin'), (2.42, -44), (2.86, 2, 'lin'), (3.3, 2), (3.78, -66, 'lin'), (4.6, -66), (5.12, 0, 'lin'), (5.7, 0), (6.3, 0)],
    sq=[(.38, 1), (.44, .86, 'out'), (.6, 1.03), (.75, 1), (1.14, .95), (1.24, 1.04), (1.5, 1), (1.62, .82), (1.7, 1.12, 'out'), (1.92, 1), (1.96, .82, 'out'), (2.06, 1.12, 'out'), (2.24, 1), (2.3, .86, 'out'), (2.42, 1), (2.8, 1.04), (3.2, 1.04), (3.27, .74, 'in'), (3.36, 1.26, 'out'), (3.74, 1), (3.82, .72, 'out'), (4.0, .82), (4.5, .84), (4.66, 1), (5.2, 1), (5.34, .88), (5.42, 1.06, 'out'), (5.6, 1)],
    lean=[(1.1, 0), (1.24, -.07), (1.36, .07), (1.5, 0), (2.4, 0), (2.46, .12), (2.72, .1), (2.8, -.06, 'out'), (3.0, 0), (3.28, .04), (3.36, -.25, 'out'), (3.78, 0), (4.0, -.1), (4.5, -.08), (4.68, .08), (5.08, .08), (5.2, .05), (5.5, 0)],
    hly=[(1.1, -.55), (1.24, .1), (1.4, -.55), (1.6, -.55), (1.7, 1.1, 'out'), (2.24, 1.0), (2.4, -.55), (3.26, -.55), (3.36, 1.5, 'out'), (3.7, .9), (3.84, -.2), (4.5, -.2), (4.7, -.55)],
    hry=[(1.1, -.55), (1.24, .1), (1.4, -.55), (1.6, -.55), (1.7, 1.1, 'out'), (2.24, 1.0), (2.4, -.55), (2.94, -.55), (3.08, .8, 'back'), (3.26, .8), (3.36, 1.5, 'out'), (3.7, .9), (3.84, -.2), (4.5, -.2), (4.7, -.55), (5.2, -.55), (5.34, .5, 'back'), (5.46, .1), (5.58, .5), (5.72, -.55)],
    lin=[(3.8, 0), (3.94, 20), (4.4, 20), (4.6, 0)], rin=[(3.8, 0), (3.94, 20), (4.3, 20), (4.45, 6), (4.6, 0)],
    lookx=[(.05, 0), (.15, .5), (.4, 0), (1.5, 0), (2.3, 0), (2.42, 1), (3.3, 1), (3.8, 1), (5.7, 1), (6.0, .8), (6.3, 0)],
    looky=[(.02, 0), (.12, 1.2), (.38, 1), (.45, 0)],
    open=[(1.5, 1), (2.7, 1), (2.78, 1.35, 'out'), (3.3, 1.35), (3.8, 1.2), (4.6, 1), (5.12, 1), (5.2, 1.2)] + [(5.4, 1)],
    eye=[(0, 'dot'), (3.32, 'squeeze'), (3.7, 'dot'), (3.86, 'squeeze'), (4.28, ('squeeze', 'dot')), (4.56, 'dot'), (5.3, 'happy'), (5.72, 'dot')]),
    blinks=(1.56, 2.92, 4.72, 6.5), pose=g40_pose, back=g40_back, front=g40_front)

# ================================================================ 41 globe
GLX, GLR = 210, 38; SEA, SEAL, LAND, LANDD = 0x2F9E8F, 0x6FD0C0, 0xB4DC7A, 0x86B552
WORLD = ["................................", "....XXXXX.........XXXXXXXX......", "..XXXXXXX....X.XXXXXXXXXXXXX....", "...XXXXXX......XXXXXXXXXXXXX....", "....XXXX......XX.XXXXXXXXX......", ".....XX.......XXXX.XXXXXX.X.....", "......XX......XXXXX..XX.XX......", ".......XXX....XXXXXX..X..XX.....", ".......XXXX....XXXX......X.X....", ".......XXXXX....XXX.......XXX...", "........XXX.....XX.X.....XXXX...", "........XX......XX........XX....", "........X...................X...", "................................", "...XXXXXXXXXX...XXXXXXXXXXXXX...", "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX"]
G41 = dict(a=[(.74, 0), (.8, .1), (1.3, 3.2, 'out'), (1.36, 3.2), (1.9, 9.5, 'out'), (1.94, 9.6), (2.9, 27.9, 'lin'), (3.02, 28.35, 'out')], floor=[(4.22, 0), (4.5, .12, 'in'), (5.0, .9, 'lin'), (5.22, 1, 'out')])
def globe(c, t):
    y0 = GY + tr(t, [(.02, -230), (.4, 0, 'in'), (.47, -5, 'out'), (.54, 0, 'in'), (6.36, 0), (6.44, 4, 'out'), (6.68, -240, 'in')])
    if y0 < 4: return
    a = tr(t, G41['a']); fast = 1.4 < t < 1.7 or 1.94 < t < 2.96; jx = rd(1.4 * sin(t * 70)) if fast else 0; X, Y = GLX + jx, y0 - 58
    c.r(GLX - 20, y0 - 6, 40, 6, 0x8A5C3C); c.r(GLX - 20, y0 - 6, 40, 2, 0xB98552); c.r(GLX - 4, y0 - 18, 8, 12, 0x8A5C3C)
    for k in range(24): q = -pi * .5 + pi * 1.04 * k / 23; c.r(rd((X + (GLR + 5) * cos(q) * 1.0) / 2) * 2, rd((Y - (GLR + 5) * sin(q)) / 2) * 2 - 2, 5, 5, 0xF2BC4B)
    for j in range(-GLR, GLR, 2):
        for i in range(-GLR, GLR, 2):
            u, v = (i + 1) / GLR, (j + 1) / GLR; d = u * u + v * v
            if d >= 1: continue
            z = math.sqrt(1 - d); lon = math.atan2(u, z) - a; r = WORLD[min(15, int((math.asin(v) / pi + .5) * 16))]; land = r[int((lon / tau) % 1 * 32) % 32] == 'X'
            if fast: land = (j // 6) % 3 == 1 and hsh(j // 6, int(lon * 2)) > .25
            c.r(X + i, Y + j, 2, 2, (LAND if u - v * .3 < .55 else LANDD) if land else SEAL if (u + .4) ** 2 + (v + .45) ** 2 < .035 else SEA)
def g41_mini(c, t):
    """Somebody lives on the pole and has a globe of its own."""
    k = tr(t, [(3.2, 0), (3.36, 1, 'back'), (6.2, 1), (6.32, 0, 'in')])
    if k < .1: return
    y = GY - 58 - GLR + 1; x = GLX - 12; wob = 3 * sin(t * 16) * tr(t, [(3.3, 1), (3.85, 0)]); push = bump(t, 4.02, 4.26); l = C(); hop = 5 * bump(t, 5.62, 5.8)
    l.spr(x + wob, y - hop, [".AAAAAAA.", "AAKAAAKAA", ".AAAAAAA.", ".DDDDDDD.", ".D.D.D.D."], MINIP, ay=5, sx=k * 1.7, sy=k * 1.7); push > .1 and l.r(x + 12, y - 12 - 4 * push, 14, 6, A)
    gx = x + 32; l.r(gx - 6, y - 2, 12, 3, 0x8A5C3C); l.disc(gx, y - 13, 11 * k, SEA); q = int(t * 22) % 3 if 4.1 < t < 5.15 else 1; k > .8 and [l.r(gx - 8 + 5 * ((i + q) % 3), y - 19 + 4 * i, 6, 4, LAND) for i in range(3)]; paste(c, l, 0, 0, W, H)
def g41_pose(t, p):
    k = tr(t, [(2.76, 0), (2.92, 1), (3.1, 1), (3.24, 0)]); pin(p, 1, GLX - GLR + 1, GY - 58 + 0, k); 
    for a in (.74, 1.36, 1.9): q = tr(t, [(a - .16, 0), (a - .04, 1), (a + .12, 1), (a + .26, 0)]); pin(p, 1, GLX - GLR - 2 + 9 * tr(t, [(a - .02, 0), (a + .1, 1)]), GY - 62 + 14 * tr(t, [(a - .04, 0), (a + .1, 1)]), q)
    f = tr(t, G41['floor']); p['turn'] = -tau * 2 * f if 0 < f < 1 else 0
    if 4.22 < t < 5.2: p['x'] += 1.5 * sin(t * 60); p['lw'] = p['rw'] = .5 + .8 * abs(cos(p['turn']))
def g41_front(c, t, p, b):
    dust(c, GLX, GY, (t - .4) / .35, 34, 6)
    if .6 < t < 2.2 or 2.76 < t < 3.2: side_arm(c, b, 1)
    for i in range(10): u = (t - 2.92 - .012 * i) / .3; 0 < u < 1 and c.r(GLX - GLR - 2 - 30 * u * (.5 + hsh(i)), GY - 58 + 40 * (hsh(i, 1) - .5) * u + 26 * u * u, 4 if u < .5 else 2, 2, (0xF9A03A, 0xFFE07A)[i % 2])
    if 4.3 < t < 5.2:                                                 # now the floor turns under the pet
        for k in range(12): x = (k * 26 + 760 * tr(t, G41['floor'])) % 300 - 10; c.r(x, GY + 2 + 5 * (k % 3), 18, 2, SMOKE[k % 2])
        dust(c, b.cx, GY, ((t - 4.3) * 3) % 1, 44, 6)
    k = pop(t, 3.4, 3.9); 3.4 < t < 3.9 and bang(c, b.cx, b.top - 6, k, 0xF2A93B)
    y = tr(t, [(5.36, -10), (5.64, 82, 'out'), (5.74, 77), (6.04, 78), (6.26, -12, 'in')])                          # and somebody bigger is watching
    if 5.36 < t < 6.26:
        c.r(8, 0, 180, y, A); c.r(8, y - 14, 180, 14, D); c.r(8, 0, 6, y - 14, B_); h = 6 if 5.86 < t < 5.94 else 36
        for x in (58, 146): c.r(x, y - 40 - h / 2, 18, h, INK)
scene2('globe', 'Глобус', 'а кто крутит нас?', 7.0, dict(
    x=[(.5, 0), (3.6, 0)],
    sq=[(.36, 1), (.42, .93, 'out'), (.6, 1), (.7, 1.05), (.86, .95), (1.1, 1), (1.3, 1.07), (1.46, .92), (1.7, 1), (1.84, 1.08), (2.0, .9), (2.3, .97), (2.76, 1), (2.96, .92, 'out'), (3.2, 1), (3.36, 1.08, 'out'), (3.7, .98), (4.2, .96), (4.3, 1.08, 'out'), (5.0, 1.02), (5.24, .88, 'out'), (5.4, 1), (5.64, 1), (5.7, .84), (5.8, .86), (5.88, .74), (6.14, .84), (6.3, 1)],
    lean=[(.5, 0), (.68, -.06), (.86, .12), (1.1, 0), (1.3, -.09), (1.46, .16), (1.7, 0), (1.84, -.12), (2.0, .2), (2.3, .12), (2.76, .08), (2.96, .16), (3.2, -.05), (3.7, .1), (4.2, .13), (4.3, 0), (5.2, 0), (5.3, .14, 'out'), (5.45, -.08), (5.58, 0)],
    spread=[(4.22, 0), (4.34, 6), (5.2, 6), (5.5, 0)],
    hly=[(3.2, -.55), (3.36, .3, 'out'), (3.7, -.55), (4.22, -.55), (4.34, .9, 'out'), (5.15, .9), (5.3, .2), (5.6, -.55), (5.84, 0), (6.1, 0), (6.3, -.55)],
    hry=[(3.2, -.55), (3.36, .3, 'out'), (3.7, -.55), (4.22, -.55), (4.34, .9, 'out'), (5.15, .9), (5.3, .2), (5.6, -.55)],
    lookx=[(.05, 0), (.15, .8), (3.9, 1), (4.2, 1), (4.3, 0), (5.3, 0), (5.5, -.5), (6.2, -.5), (6.4, 0)],
    looky=[(.02, 0), (.1, 1.1), (.3, .8), (.5, .2), (3.1, .2), (3.3, 1.1, 'out'), (4.2, 1.1), (4.3, 0), (5.36, 0), (5.48, 1.2, 'out'), (6.1, 1.2), (6.3, .4), (6.46, 0)],
    open=[(1.94, 1), (2.1, 1.2), (2.8, 1.2), (3.26, 1), (3.36, 1.35, 'out'), (3.8, 1.15), (4.3, 1.3), (5.2, 1), (5.4, 1), (5.52, 1.35, 'out'), (6.2, 1.35), (6.4, 1)],
    eye=[(0, 'dot'), (1.5, 'happy'), (1.88, 'dot'), (2.86, 'squeeze'), (3.1, 'dot'), (5.24, 'flat'), (5.42, 'dot')],
    br=[(4.1, 1), (4.2, 0), (6.2, 0), (6.6, 1)]),
    blinks=(.62, 3.98, 6.22, 6.8), pose=g41_pose, back=lambda c, t, p, b: (globe(c, t), g41_mini(c, t)), front=g41_front)

# ================================================================ 28 it depends: scales that never settle
SCX, BRS, BRSL, BRSD = 206, 0xD9A23A, 0xFFE08A, 0xA87524
def g28_a(t):
    """Beam angle: thrown by each weight, damped, and yet it never quite stops."""
    a = 0
    for t0, k in ((.44, .1), (1.14, .42), (1.86, -.42), (2.36, .14)): a += k * (1 - math.exp(-9 * (t - t0))) * math.exp(-1.0 * (t - t0)) * cos((t - t0) * 7.5) if t > t0 else 0
    eq = .34 * tr(t, [(1.14, 0), (1.4, 1), (1.86, 1), (2.1, 0)]); a = a * .8 + eq + .1 * sin(t * 6.2) * tr(t, [(2.0, 0), (2.5, 1)])
    hold = tr(t, [(3.06, 0), (3.2, 1), (3.95, 1), (4.0, 1)]); a *= 1 - hold if t < 4.5 else 0
    return a if t < 4.5 else .17 * sin((t - 4.5) * 6.2) * tr(t, [(4.5, 0), (4.95, 1), (5.3, 1), (5.42, 0)])
def g28_scales(c, t):
    y0 = GY + tr(t, [(.02, -240), (.4, 0, 'in'), (.47, -6, 'out'), (.54, 0, 'in'), (6.3, 0), (6.38, 4, 'out'), (6.62, -250, 'in')])
    if y0 < 4: return
    a = g28_a(t); sh = tr(t, [(5.4, 0), (5.52, 1, 'back'), (5.86, 1), (6.04, 0, 'in')]); top = y0 - 92 + 5 * sh; c.r(SCX - 22, y0 - 6, 44, 6, BRSD); c.r(SCX - 22, y0 - 6, 44, 2, BRS); c.r(SCX - 14, y0 - 10, 28, 4, BRS); c.r(SCX - 3, top, 6, y0 - 10 - top, BRS); c.r(SCX - 3, top, 2, y0 - 10 - top, BRSL)
    for sg in (-1, 1):                                               # both ends go up when it shrugs
        ex, ey = SCX + sg * 46 * cos(a), top + sg * -46 * sin(a) * -1 * -1 - 20 * sh; c.line(SCX, top, ex, ey, BRS, 6); c.line(SCX, top - 2, ex, ey - 2, BRSL, 2); sw = 3 * sin(t * 6.2 + 1) * min(1, abs(a) * 8); px, py = ex + sw, ey + 38
        for q in (-1, 1): c.line(ex, ey, px + 17 * q, py, 0x8A7A5A, 2)
        for j in range(0, 8, 2): w = (20, 20, 16, 10)[j // 2]; c.r(px - w, py + j, 2 * w, 2, BRS if j else BRSL)
        t0 = 1.14 if sg < 0 else 1.86
        if t >= t0: g28_apple(c, px, py - 8 - 3 * bump(t, t0, t0 + .14))
    c.disc(SCX, top, 6, BRSL); c.disc(SCX, top, 3, BRSD)
APPLE = ["....D...", "...DGG..", ".XXDXXX.", "XLXXXXXX", "XLXXXXXX", "XXXXXXXS", "XXXXXXSS", ".XXXXSS.", "..XX.S.."]
def g28_apple(c, x, y, rot=0.): c.spr(x, y, APPLE, dict(X=0xE5405E, L=0xFFB3BF, S=0xB5284A, D=0x7A4A2C, G=0x57B560), rot=rot)
def g28_pose(t, p):
    k = tr(t, [(2.0, 0), (2.3, 1), (2.94, 1), (3.06, 0)]) + tr(t, [(4.6, 0), (4.9, 1), (5.2, 1), (5.34, 0)]); p['lean'] += 1.0 * k * g28_a(t); p['lookx'] += 0
    h = tr(t, [(3.0, 0), (3.14, 1), (3.94, 1), (4.12, 0)]); pin(p, 1, SCX - 40, GY - 92 + 8 + 14, h)
    if 3.2 < t < 3.95: p['x'] += .8 * sin(t * 75)
def g28_front(c, t, p, b):
    dust(c, SCX, GY, (t - .4) / .35, 34, 6)
    for t0, sg, hgt in ((1.14, -1, 54), (1.86, 1, 74)):              # the apples are thrown on the pans
        if t0 - .5 < t < t0:
            u = frac(t, t0 - .3, t0); hx, hy = b.hr; x1, y1 = SCX + 46 * sg, GY - 92 + 30; x, y = (hx + 4, hy - 8) if u <= 0 else (hx + 4 + (x1 - hx - 4) * u, hy - 8 + (y1 - hy + 8) * u - 4 * hgt * u * (1 - u) * .6)
            if t > t0 - .42: g28_apple(c, x, y); side_arm(c, b, 1)
    if 2.98 < t < 4.12: side_arm(c, b, 1)
    k = pop(t, 5.0, 5.42); 5.0 < t < 5.42 and c.spr(b.cx, b.top - 14, QM, dict(X=0xF2A93B), sx=k, sy=k)
scene2('scales', 'Как посмотреть', 'весы тоже пожали плечами', 6.9, dict(
    x=[(.2, 0), (.44, -22, 'out'), (2.86, -22), (3.06, -14), (3.95, -14), (4.2, -22), (6.3, -22), (6.6, 0, 'lin')],
    sq=[(.2, 1), (.3, 1.06), (.46, .9, 'out'), (.64, 1), (.8, .93), (.92, 1.08, 'out'), (1.14, 1), (1.42, .9), (1.56, 1.12, 'out'), (1.86, 1), (2.9, 1), (3.12, 1.16), (3.94, 1.18), (4.1, 1), (4.3, 1.05), (4.48, 1.03), (4.56, .95, 'out'), (4.9, 1), (5.36, .98), (5.46, .9), (5.56, 1.1, 'back'), (5.86, 1.1), (6.04, .97), (6.2, 1)],
    lean=[(.2, 0), (.34, -.1), (.56, 0), (.8, -.09), (.92, .1, 'out'), (1.12, .03), (1.42, -.12), (1.56, .13, 'out'), (1.8, .04), (2.0, 0), (3.0, .05), (3.94, .05), (4.14, -.06), (4.5, -.06), (4.6, 0), (6.2, 0), (6.34, .08), (6.56, 0)],
    hry=[(.2, -.55), (.3, .3, 'out'), (.5, -.55), (.64, -.8), (.8, -.75), (.88, .9, 'out'), (1.1, -.2), (1.3, -.8), (1.44, -.8), (1.56, 1.2, 'out'), (1.8, 0), (2.1, -.55), (4.1, .6), (4.4, .4), (4.7, -.55), (5.4, -.7), (5.54, .95, 'back'), (5.86, .95), (6.06, -.55)],
    hly=[(.2, -.55), (.3, .3, 'out'), (.5, -.55), (3.94, -.55), (4.14, .5), (4.4, .4), (4.7, -.55), (5.4, -.7), (5.54, .95, 'back'), (5.86, .95), (6.06, -.55)],
    rw=[(.5, 1), (.62, .3), (.7, .3), (.8, 1), (1.18, 1), (1.3, .3), (1.38, .3), (1.48, 1)],
    lookx=[(.05, 0), (.15, .8), (1.0, 1), (1.9, 1), (2.1, .7), (2.3, 1.1), (2.55, .5), (2.8, 1.1), (3.06, .9), (5.3, .9), (5.44, 0), (5.92, 0), (6.04, .9), (6.4, .9), (6.6, 0)],
    looky=[(.02, 0), (.1, 1.1), (.3, .9), (.6, .5), (3.0, .5), (3.2, .9), (5.3, .5), (5.44, 0), (6.04, .3), (6.4, 1.1), (6.62, 0)],
    open=[(3.94, 1), (4.06, 1.3), (4.5, 1.3), (4.62, 1)],
    eye=[(0, 'dot'), (3.1, 'flat'), (3.6, 'squeeze'), (3.92, 'dot'), (4.72, 'flat'), (5.06, 'dot'), (5.48, 'flat'), (6.02, 'dot')],
    br=[(3.0, 1), (3.1, 0), (4.5, 0), (5.0, 1)]),
    blinks=(.7, 2.44, 4.64, 6.72), pose=g28_pose, back=lambda c, t, p, b: g28_scales(c, t), front=g28_front)
STEPS['scales'] = [(6.3, 6.6)]

if __name__ == '__main__':
    a = sys.argv[1:]
    if a[0] == 'look': look(a[1], *map(float, a[2:4]), **(dict(step=int(a[4])) if len(a) > 4 else {}), **(dict(k=2, crop=eval(a[5])) if len(a) > 5 else {}))
    else: [save(k) for k in (MINE if a[0] == 'all' else a)]
