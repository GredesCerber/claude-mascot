//! The drawer: 0.17.1's character, cell for cell in the neutral pose.
use super::scenes::{self, Stage};
use super::{facing, pins, pose, Pin, Pins, Pose, BODY_H, BODY_W, LEG, TOES};
use crate::engine::{Pet, State};
use crate::palette::Palette;
use crate::render::{Canvas, FEET_X, FEET_Y, HEIGHT, WIDTH};
use crate::Vec2;

pub(super) const CX: i32 = FEET_X as i32;
pub(super) const GROUND: i32 = FEET_Y as i32;
const CELL: i32 = 5;
/// Body, dark strip and eyes under soot.
pub(super) const SOOT: [u32; 3] = [0xFF675D63, 0xFF4C444A, 0xFFF3EDE4];

pub(super) fn px(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}

/// Whole-pixel painter that mirrors exactly around the feet anchor.
pub(super) struct Brush<'a> {
    canvas: &'a mut Canvas,
    pub(super) flip: bool,
    /// Whatever comes close to the edge of the canvas fades out: props of a
    /// scene come and go there without a cut.
    melt: bool,
}

/// Width of the fading rim.
pub(super) const RIM: i32 = 14;

impl<'a> Brush<'a> {
    pub fn new(canvas: &'a mut Canvas, flip: bool) -> Self {
        Self {
            canvas,
            flip,
            melt: false,
        }
    }

    /// Lets everything fade out near the edge of the canvas.
    /// Nothing is left from this row down.
    pub(super) fn clear_below(&mut self, y: i32) {
        let from = y.max(0) as usize * self.canvas.width;
        if let Some(rest) = self.canvas.pixels.get_mut(from..) {
            rest.fill(0);
        }
    }

    pub fn melting(canvas: &'a mut Canvas, flip: bool) -> Self {
        Self {
            melt: true,
            ..Self::new(canvas, flip)
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x = if self.flip { 2 * CX - x - w } else { x };
        let (width, height) = (WIDTH as i32, HEIGHT as i32);
        let inside = x >= RIM && y >= RIM && x + w <= width - RIM && y + h < height;
        if inside || !self.melt {
            self.canvas.fill(x, y, w, h, color);
            return;
        }
        for y in y.max(0)..(y + h).min(height - 1) {
            for x in x.max(0)..(x + w).min(width) {
                let near = x.min(width - 1 - x).min(y).min(RIM) as u32;
                let alpha = (color >> 24) * near / RIM as u32;
                self.canvas.pixel(x, y, alpha << 24 | color & 0xFF_FFFF);
            }
        }
    }

    /// Bitmap on the 2 px prop grid; `slope` slides its columns for a tilt.
    pub fn sprite(&mut self, (x, y): (i32, i32), rows: &[&str], colors: &[(u8, u32)], slope: f64) {
        for (j, row) in rows.iter().enumerate() {
            for (i, key) in row.bytes().enumerate() {
                if let Some(&(_, color)) = colors.iter().find(|(k, _)| *k == key) {
                    let i = i as i32;
                    let y = y + 2 * j as i32 + px(slope * f64::from(2 * i));
                    self.rect(x + 2 * i, y, 2, 2, color);
                }
            }
        }
    }
}

/// Resolved body box, for the parts and props attached to it.
pub(super) struct Body {
    pub left: i32,
    pub width: i32,
    pub top: i32,
    pub bottom: i32,
    /// Center line the tilt turns around.
    pub center: i32,
    lean: f64,
    skew: f64,
    pub sq: f64,
}

impl Body {
    pub fn of(pose: &Pose) -> Self {
        let sq = pose.sq.clamp(0.6, 1.4);
        // Below zero the body gets fatter instead, up to 1.6 times.
        let slim = 1.0 - 0.24 * pose.slim.clamp(-2.5, 1.0);
        let width = 2 * px(BODY_W / 2.0 * sq.powf(-0.55) * slim);
        // The belly may touch the soles, wherever they are, but not pass them.
        let soles = pose.feet.iter().fold(f64::MAX, |low, foot| low.min(foot.y));
        let hip = (LEG + pose.y).max(soles);
        let bottom = GROUND - px(hip);
        let top = GROUND - px(hip + BODY_H * sq);
        let center = CX + px(pose.x);
        Self {
            left: center - width / 2,
            width,
            top,
            bottom,
            center,
            lean: pose.lean.clamp(-0.45, 0.45),
            skew: pose.skew.clamp(-0.45, 0.45),
            sq,
        }
    }

    pub fn right(&self) -> i32 {
        self.left + self.width
    }

    /// Whole cells slide down or up: a stair-step tilt, as pixel art does it.
    pub fn tilt(&self, x: i32) -> i32 {
        let cell = f64::from(
            ((x - self.left) * 12)
                .div_euclid(self.width.max(1))
                .clamp(0, 11),
        );
        px(self.lean * 0.85 * (cell - 5.5) * f64::from(self.width) / 12.0)
    }

    /// The same tilt, going on beyond the sides: for a hat brim.
    pub fn slope(&self, x: i32) -> i32 {
        let cell = f64::from((x - self.center).div_euclid(CELL) * CELL) + 2.5;
        px(self.lean * 0.85 * cell)
    }

    /// How far a row of the body is moved forward by the shear.
    pub fn slide(&self, y: i32) -> i32 {
        if self.skew == 0.0 {
            return 0;
        }
        let height = (self.bottom - self.top).max(1);
        let row = ((y - self.top) * 8).div_euclid(height);
        px(self.skew * (3.5 - f64::from(row)) * f64::from(height) / 8.0)
    }

    /// Paint a horizontal band of the body, tilted and sheared with it.
    pub fn band(&self, b: &mut Brush<'_>, x0: i32, x1: i32, y: i32, h: i32, color: u32) {
        let mut from = y;
        while from < y + h {
            let shift = self.slide(from);
            let mut to = from + 1;
            while to < y + h && self.slide(to) == shift {
                to += 1;
            }
            // Rows overlap: a tilted corner must not open a gap between them.
            let more = (y + h - to).min(3);
            self.row(b, (x0, x1), (from, to - from + more), shift, color);
            from = to;
        }
    }

    fn row(
        &self,
        b: &mut Brush<'_>,
        (x0, x1): (i32, i32),
        (y, h): (i32, i32),
        shift: i32,
        color: u32,
    ) {
        let mut x = x0;
        while x < x1 {
            let drop = self.tilt(x);
            let mut end = x + 1;
            while end < x1 && self.tilt(end) == drop {
                end += 1;
            }
            b.rect(x + shift, y + drop, end - x, h, color);
            x = end;
        }
    }
}

/// A leg from hip to sole. The foot is always a whole cell; the rest steps
/// back to the hip in runs that overlap, so it can never come apart.
fn leg(b: &mut Brush<'_>, hip: (i32, i32), sole: (i32, i32), color: u32) {
    let height = sole.1 - hip.1;
    if height <= 0 {
        return;
    }
    let foot = height.min(CELL);
    b.rect(sole.0, sole.1 - foot, CELL, foot, color);
    let rest = height - foot;
    let dx = hip.0 - sole.0;
    if rest == 0 {
        if dx.abs() > CELL {
            // Pulled up to the belly far aside: a flat limb, not a loose foot.
            b.rect(
                hip.0.min(sole.0),
                sole.1 - foot,
                dx.abs() + CELL,
                foot.min(4),
                color,
            );
        }
        return;
    }
    let runs = ((rest + CELL - 1) / CELL).max((dx.abs() + 3) / 4).min(rest);
    // Short slanted runs reach into the one below: a limb, not a staircase.
    let thick = (4 - rest / runs).max(0);
    let mut bottom = sole.1 - foot;
    let mut last = sole.0;
    for n in 1..=runs {
        let top = sole.1 - foot - rest * n / runs;
        let x = sole.0 + px(f64::from(dx * n) / f64::from(runs));
        // A flat stride has fewer rows than cells: longer runs still touch.
        let span = ((x - last).abs() - CELL + 1).max(0);
        let from = if x < last { x } else { x - span };
        b.rect(from, top, CELL + span, bottom - top + thick, color);
        (bottom, last) = (top, x);
    }
}

/// Resting shoulder line and hand box: x, y, width.
pub(super) fn hand(body: &Body, pose: &Pose, side: usize) -> (i32, i32, i32) {
    let width = px(10.0 + pose.hands[side].x).clamp(6, 16);
    let width = px(f64::from(width) * pose.arm[side].clamp(0.0, 1.5));
    let edge = if side == 0 {
        body.left
    } else {
        body.right() - 1
    };
    let line = body.top + px(15.0 * body.sq);
    let y = line + body.tilt(edge) - px(pose.hands[side].y);
    let shift = body.slide(line + 5);
    let over = px(pose.over[side].max(0.0));
    if over > 0 {
        // Laid over the body: the elbow stays outside.
        let elbow = (width - over / 2).max(4);
        let x = if side == 0 {
            body.left - elbow
        } else {
            body.right() - over
        };
        return (x + shift, y, elbow + over);
    }
    let x = if side == 0 {
        body.left - width
    } else {
        body.right()
    };
    (x + shift, y, width)
}

/// An arm in front of the body, outlined against it.
pub(super) fn arm_over(
    b: &mut Brush<'_>,
    body: &Body,
    pose: &Pose,
    side: usize,
    palette: &Palette,
) {
    let (x, y, width) = hand(body, pose, side);
    b.rect(x, y, width, 10, palette.body);
    b.rect(x, y + 10, width, 2, palette.shadow);
    let tip = if side == 0 { x + width } else { x - 2 };
    b.rect(tip, y, 2, 12, palette.shadow);
}

pub(super) fn arm(b: &mut Brush<'_>, body: &Body, pose: &Pose, side: usize, color: u32) {
    let (x, y, width) = hand(body, pose, side);
    if width <= 0 {
        return;
    }
    let rest = y + px(pose.hands[side].y);
    b.rect(x, y, width, 10, color);
    // The upper arm keeps a moved hand on its shoulder.
    let sleeve = if side == 0 { x + width - CELL } else { x };
    if y + 10 < rest + 6 {
        b.rect(sleeve, y + 5, CELL, rest + 6 - (y + 5), color);
    } else if y > rest + 4 {
        b.rect(sleeve, rest + 4, CELL, y - rest, color);
    }
}

/// A two-part limb from the shoulder to its pinned palm.
fn pinned_arm(
    b: &mut Brush<'_>,
    body: &Body,
    pose: &Pose,
    side: usize,
    pin: &Pin,
    palette: &Palette,
) {
    let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let (out, edge) = if side == 0 {
        (-1.0, body.left)
    } else {
        (1.0, body.right() - 1)
    };
    let shoulder = Vec2::new(
        f64::from(body.center + body.slide(body.top + 12))
            + out * (f64::from(body.width) / 2.0 - 4.0),
        f64::from(body.top + body.tilt(edge)) + 12.0,
    );
    let mut palm = Vec2::new(FEET_X + pin.at.x, FEET_Y + pin.at.y);
    if pin.reach < 1.0 {
        let (x, y, width) = hand(body, pose, side);
        let rest = Vec2::new(f64::from(x) + f64::from(width) / 2.0, f64::from(y) + 3.5);
        // Same reach as the real grab: never a longer arm on the way.
        let (dx, dy) = (palm.x - shoulder.x, palm.y - shoulder.y);
        let short = if pin.firm {
            1.0
        } else {
            (55.0 / dx.hypot(dy).max(1.0)).min(1.0)
        };
        palm = Vec2::new(
            mix(rest.x, shoulder.x + dx * short, pin.reach),
            mix(rest.y, shoulder.y + dy * short, pin.reach),
        );
    }
    // The elbow gives way outwards while the arm is slack.
    let slack = (1.0 - (shoulder.y - palm.y).max(0.0) / 34.0).clamp(0.0, 1.0);
    let bend = (out * shoulder.x).max(out * palm.x) + (2.0 + 5.0 * slack) * pin.reach;
    let elbow = Vec2::new(
        mix(shoulder.x, out * bend, pin.reach),
        shoulder.y * 0.5 + (palm.y + 8.0) * 0.5,
    );
    let wrist = Vec2::new(palm.x, palm.y + 5.0);
    for (from, to) in [(shoulder, elbow), (elbow, wrist)] {
        let steps = ((to.x - from.x).abs().max((to.y - from.y).abs()) / 3.0)
            .ceil()
            .clamp(1.0, 40.0);
        for n in 0..=steps as i32 {
            let t = f64::from(n) / steps;
            b.rect(
                px(mix(from.x, to.x, t) - 3.5),
                px(mix(from.y, to.y, t) - 3.0),
                7,
                7,
                palette.body,
            );
        }
    }
    let (x, y) = (px(palm.x - 4.0), px(palm.y - 3.0));
    b.rect(x, y, 8, 10, palette.body);
    if pin.firm {
        b.rect(x + 1, y, 6, 4, palette.highlight);
    }
}

/// An arm that holds on to a wall behind the pet, bent at the elbow.
fn wall_arm(b: &mut Brush<'_>, body: &Body, pose: &Pose, pin: &Pin, far: bool, color: [u32; 2]) {
    let mix = |a: Vec2, b: Vec2, t: f64| Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
    let line = body.top + px(if far { 11.0 } else { 15.0 } * body.sq);
    let edge = f64::from(body.left + body.slide(line));
    let inside = if far { 9.0 } else { 4.0 };
    let shoulder = Vec2::new(edge + inside, f64::from(line + body.tilt(body.left)));
    let rest = if far {
        shoulder
    } else {
        let (x, y, width) = hand(body, pose, 0);
        Vec2::new(f64::from(x) + f64::from(width) / 2.0, f64::from(y) + 3.5)
    };
    let palm = mix(
        rest,
        Vec2::new(FEET_X + pin.at.x, FEET_Y + pin.at.y),
        pin.reach,
    );
    // The elbow hangs down or gives way outwards, as the arm has slack.
    let (dx, dy) = (palm.x - shoulder.x, palm.y - shoulder.y);
    let far_off = dx.hypot(dy).max(1.0);
    let slack = (17.0_f64.powi(2) - (far_off / 2.0).powi(2)).max(0.0).sqrt() * 0.7 * pin.reach;
    let turn = if dx < 0.0 { 1.0 } else { -1.0 };
    let elbow = Vec2::new(
        shoulder.x + dx / 2.0 + turn * dy / far_off * slack,
        shoulder.y + dy / 2.0 - turn * dx / far_off * slack,
    );
    let wrist = Vec2::new(palm.x, palm.y + 2.0);
    for (from, to) in [(shoulder, elbow), (elbow, wrist)] {
        let steps = ((to.x - from.x).abs().max((to.y - from.y).abs()) / 3.0)
            .ceil()
            .clamp(1.0, 40.0);
        for n in 0..=steps as i32 {
            let at = mix(from, to, f64::from(n) / steps);
            b.rect(px(at.x - 3.5), px(at.y - 3.0), 7, 7, color[0]);
        }
    }
    let (x, y) = (px(palm.x - 4.0), px(palm.y - 3.0));
    b.rect(x, y, 8, 9, color[0]);
    b.rect(x + 1, y, 6, 4, color[1]);
}

/// Top left corner of an open eye, without its own roll.
pub(super) fn eye(body: &Body, pose: &Pose, side: usize) -> (i32, i32) {
    let inset = px(10.0 * f64::from(body.width) / BODY_W);
    let home = if side == 0 {
        body.left + inset
    } else {
        body.right() - inset - CELL
    };
    let line = body.top + px(10.0 * body.sq);
    let x = home + body.slide(line + 5) + px(pose.look.x);
    (x, line + px(pose.look.y) + body.tilt(x + 2))
}

const HAPPY: [&str; 3] = ["..XX..", ".XXXX.", "XX..XX"];
/// Shut tight, pointing at the nose.
const SQUEEZE: [[&str; 5]; 2] = [
    ["XX...", ".XXX.", "...XX", ".XXX.", "XX..."],
    ["...XX", ".XXX.", "XX...", ".XXX.", "...XX"],
];

pub(super) fn eyes(b: &mut Brush<'_>, body: &Body, pose: &Pose, angry: bool, palette: &Palette) {
    let inset = px(10.0 * f64::from(body.width) / BODY_W);
    let (look_x, look_y) = (px(pose.look.x), px(pose.look.y));
    for side in [0, 1] {
        let home = if side == 0 {
            body.left + inset
        } else {
            body.right() - inset - CELL
        };
        let line = body.top + px(10.0 * body.sq);
        let eye = &pose.eyes[side];
        let home = home + body.slide(line + 5);
        let x = home + look_x + px(eye.roll.x);
        let y = line + look_y + px(eye.roll.y) + body.tilt(x + 2);
        let ink = [(b'X', palette.eyes)];
        let open = pose.open * eye.open;
        if eye.squeeze > 0.5 {
            b.sprite(
                (home - 3, line + body.tilt(home + 2)),
                &SQUEEZE[side],
                &ink,
                0.0,
            );
        } else if eye.happy > 0.5 {
            b.sprite((x - 3, y + 2), &HAPPY, &ink, 0.0);
        } else if open < 0.3 {
            b.rect(home - 2, line + body.tilt(home + 2) + 5, 9, 2, palette.eyes);
        } else if eye.angry > 0.5 {
            // Steps down towards the nose.
            let s = side as i32;
            b.rect(x, y + 4, CELL, 6, palette.eyes);
            b.rect(x + 2 * s, y + 2, 3, 2, palette.eyes);
            b.rect(x + 4 * s, y, 1, 2, palette.eyes);
        } else if eye.sad > 0.5 {
            // Steps down away from the nose.
            let h = if open > 0.8 { 6 } else { 5 };
            b.rect(x, y + 11 - h, CELL, h - 1, palette.eyes);
            b.rect(x + 2 * (1 - side as i32), y + 9 - h, 3, 2, palette.eyes);
        } else if eye.flat > 0.5 {
            b.rect(x - 1, y + 3, 7, 4, palette.eyes);
        } else {
            let h = px(10.0 * open.min(1.35)).max(3);
            b.rect(x, y + 5 - h / 2, CELL, h, palette.eyes);
        }
        if angry {
            let y = body.top + px(6.0 * body.sq) + body.tilt(home + 2);
            b.rect(home - 2, y, 10, 3, 0xFF6E3029);
        }
    }
}

/// `snap` is what the window lost to whole pixels, in sprite pixels to the
/// right. Soles on the ground take it back, so a planted foot does not shimmer.
/// Everything else stays with the body it moves with. A pet that swings over a
/// rim belongs to the window as a whole.
pub(crate) fn draw(canvas: &mut Canvas, p: &Pet, snap: Vec2) {
    let mut pose = pose(p);
    let finishing = super::finish::current(p).is_some();
    let standing = !matches!(
        p.state,
        State::Jump | State::Fall | State::Thrown | State::Hold | State::Climb
    ) && !finishing;
    for foot in &mut pose.feet {
        if standing && foot.y.abs() < 0.3 {
            foot.x += snap.x * facing(p);
        }
    }
    let mut pins = pins(p);
    if finishing {
        let snap = Vec2::new(snap.x * facing(p), snap.y);
        pose.x += snap.x;
        pose.y -= snap.y;
        for foot in &mut pose.feet {
            foot.x += snap.x;
            foot.y -= snap.y;
        }
        for pin in pins.hands.iter_mut().chain([&mut pins.far]).flatten() {
            pin.at.x += snap.x;
            pin.at.y += snap.y;
        }
    }
    pins.hold(&mut pose);
    let palette = Palette::from_rgb(p.body_color);
    let mut b = Brush {
        canvas,
        flip: facing(p) < 0.0,
        melt: false,
    };
    let body = Body::of(&pose);
    let scene = scenes::of(p);
    b.melt = scene.is_some();
    let t = p.state_time;
    if let Some(scene) = scene {
        (scene.behind)(&mut Stage {
            brush: &mut b,
            body: &body,
            pose: &pose,
            t,
            palette: &palette,
        });
    }
    let calm = |brush: &mut Brush<'_>, front: bool| {
        let stage = &mut Stage {
            brush,
            body: &body,
            pose: &pose,
            t,
            palette: &palette,
        };
        scenes::calm::props(p, stage, front);
    };
    calm(&mut b, false);
    let dazed = p.state == State::Dizzy && !p.dragging;
    if dazed {
        super::air::stars(&mut b, &body, p, false);
    }
    super::run::dust(&mut b, p);
    let painted = scene.map_or([false; 2], |scene| (scene.hides)(t));
    if pose.hidden <= 0.5 {
        let angry = p.satisfaction < 30.0;
        figure(&mut b, &body, &pose, &pins, painted, angry, &palette);
    }
    if let Some(scene) = scene {
        (scene.mid)(&mut Stage {
            brush: &mut b,
            body: &body,
            pose: &pose,
            t,
            palette: &palette,
        });
    }
    if pose.hidden <= 0.5 {
        sleeves(&mut b, &body, &pose, &pins, painted, &palette);
    }
    super::winter::draw(&mut b, &body, &pose, p);
    calm(&mut b, true);
    if dazed {
        super::air::stars(&mut b, &body, p, true);
    }
    if let Some(scene) = scene {
        (scene.front)(&mut Stage {
            brush: &mut b,
            body: &body,
            pose: &pose,
            t,
            palette: &palette,
        });
        if (scene.inside)(t) {
            b.clear_below(GROUND);
        }
    }
}

/// The part of the body under soot. Beyond 1 it runs off again, from the head
/// down.
fn sooted(pose: &Pose) -> f64 {
    (1.0 - (pose.soot - 1.0).abs()).clamp(0.0, 1.0)
}

/// The palette of arms and legs. The soot climbs: they are inside the cloud
/// only at the end. When it runs off the legs are clean last.
pub(super) fn limbs(pose: &Pose, palette: &Palette) -> Palette {
    let mut limbs = *palette;
    let [arms, legs] = if pose.soot > 1.0 {
        [0.45, 0.05]
    } else {
        [0.7, 0.9]
    };
    if sooted(pose) >= arms {
        (limbs.body, limbs.highlight) = (SOOT[0], SOOT[0]);
    }
    if sooted(pose) >= legs {
        limbs.shadow = SOOT[1];
    }
    limbs
}

/// An arm that is neither pinned nor painted by the scene nor at the chin.
fn free(pose: &Pose, pins: &Pins, painted: [bool; 2], side: usize) -> bool {
    pins.hands[side].is_none() && !painted[side] && (side == 0 || pose.chin < 0.5)
}

/// Arms laid over the body, in front of whatever is held against it.
fn sleeves(
    b: &mut Brush<'_>,
    body: &Body,
    pose: &Pose,
    pins: &Pins,
    painted: [bool; 2],
    palette: &Palette,
) {
    for side in [0, 1] {
        if free(pose, pins, painted, side) && px(pose.over[side]) > 0 {
            arm_over(b, body, pose, side, &limbs(pose, palette));
        }
    }
}

/// Legs, arms at the sides, body and face. `painted` arms belong to the scene.
fn figure(
    b: &mut Brush<'_>,
    body: &Body,
    pose: &Pose,
    pins: &Pins,
    painted: [bool; 2],
    angry: bool,
    palette: &Palette,
) {
    let soot = sooted(pose);
    let limbs = limbs(pose, palette);
    for (i, toe) in TOES.into_iter().enumerate() {
        let hip = body.center + px(toe * f64::from(body.width) / BODY_W);
        let drop = body.tilt(hip + 2);
        let hip = hip + body.slide(body.bottom - 1);
        let sole = (CX + px(toe + pose.feet[i].x), GROUND - px(pose.feet[i].y));
        // One pixel under the belly, and never shorter than a visible paw.
        let top = (body.bottom + drop - 2).min(sole.1 - 2);
        leg(b, (hip, top), sole, limbs.shadow);
    }
    if let Some(pin) = &pins.far {
        wall_arm(b, body, pose, pin, true, [limbs.shadow, limbs.body]);
    }
    if pose.back > 0.5 {
        // Seen from behind the hands are on the far side.
        for side in [0, 1] {
            if let Some(pin) = pins.hands[side].as_ref().filter(|_| !painted[side]) {
                pinned_arm(b, body, pose, side, pin, &limbs);
            }
        }
    }
    for side in [0, 1] {
        if free(pose, pins, painted, side) && px(pose.over[side]) <= 0 {
            arm(b, body, pose, side, limbs.body);
        }
    }

    let height = body.bottom - body.top;
    let strip = px(5.0 * body.sq).max(3);
    let (left, right) = (body.left, body.right());
    // Down to the soles: the strip lies over it, without a seam in between.
    body.band(b, left, right, body.top, height, palette.body);
    body.band(b, left, right, body.bottom - strip, strip, palette.shadow);
    let unit = f64::from(body.width) / 12.0;
    let shine = left + px(unit * (1.0 + 4.0 * (pose.shine + 1.0)));
    let end = shine + px(3.0 * unit);
    body.band(b, shine, end, body.top, strip, palette.highlight);
    if soot > 0.0 {
        // An uneven edge that closes over the head at the end.
        const EDGE: [i32; 12] = [3, -5, 1, 6, -2, -6, 4, 0, -4, 5, 2, -3];
        for (i, edge) in EDGE.into_iter().enumerate() {
            let at = |i: usize| left + px(unit * i as f64);
            let rough = if soot < 0.98 { edge } else { 0 };
            let h = (px(f64::from(height) * soot) + rough).clamp(0, height);
            body.band(b, at(i), at(i + 1), body.bottom - h, h, SOOT[0]);
            let low = h.min(strip);
            body.band(b, at(i), at(i + 1), body.bottom - low, low, SOOT[1]);
        }
    }

    for side in [0, 1] {
        if let Some(pin) = pins.hands[side].as_ref().filter(|_| !painted[side]) {
            if pose.back > 0.5 {
                continue;
            }
            if side == 0 && pose.slim > 0.0 {
                wall_arm(b, body, pose, pin, false, [limbs.body, limbs.highlight]);
                continue;
            }
            pinned_arm(b, body, pose, side, pin, &limbs);
        }
    }
    let mut face = *palette;
    if soot >= 0.5 {
        face.eyes = SOOT[2];
    }
    if pose.back <= 0.5 {
        eyes(b, body, pose, angry, &face);
    }
    if pose.cheeks > 0.02 && pose.back <= 0.5 {
        let color = (((170.0 * pose.cheeks.min(1.0)) as u32) << 24) | 0xFF8C96;
        for x in [left + 3, right - 10] {
            let y = body.top + px(23.0 * body.sq) + body.tilt(x + 3);
            b.rect(x + body.slide(y), y, 7, 4, color);
        }
    }
    if pose.chin >= 0.5 {
        let x = right - 12;
        let y = body.top + px(26.0 * body.sq) + body.tilt(x) - px((pose.chin - 0.5) * 6.0);
        b.rect(x, y, 14, 10, limbs.body);
        b.rect(x, y, 10, 4, limbs.highlight);
        b.rect(x, y + 8, 14, 2, limbs.shadow);
    }
}

/// A pose and pins without a pet.
#[cfg(test)]
pub(super) fn paint_for_test(canvas: &mut Canvas, mut pose: Pose, pins: &Pins, flip: bool) {
    pins.hold(&mut pose);
    let palette = Palette::from_rgb(crate::palette::DEFAULT_BODY_COLOR);
    let body = Body::of(&pose);
    if pose.hidden <= 0.5 {
        let b = &mut Brush {
            canvas,
            flip,
            melt: false,
        };
        figure(b, &body, &pose, pins, [false; 2], false, &palette);
        sleeves(b, &body, &pose, pins, [false; 2], &palette);
    }
}
