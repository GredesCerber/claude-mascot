//! Bounded pairwise body contact resolution for the desktop simulation.
use crate::{
    engine::{Knock, Pet, State},
    social::SocialKind,
    Vec2, World,
};

const CAP: usize = 8;
const RESTITUTION: f64 = 0.55;
const HALF_WIDTH: f64 = 38.0;
const HALF_HEIGHT: f64 = 27.5;
/// Closing speed of a side hit that is hard enough to tumble a body. Walking,
/// running, tag and jump-over contacts stay well below it.
const TUMBLE_SIDE_SPEED: f64 = 480.0;
/// Head-on vertical drops need far more speed; a normal hop onto a friend's
/// head only bounces.
const TUMBLE_VERTICAL_SPEED: f64 = 950.0;
/// The receiving body's own velocity change must also be meaningful, so a
/// heavy (scaled-up) pet barely moved by a light one stays on its feet.
const TUMBLE_MIN_DV: f64 = 240.0;
/// A pet in the user's hand that is swung faster than this hits the others.
const BLOW: f64 = 1200.0;
/// Overlap of a body that comes down on a head, not against a side.
const GRAZE: f64 = 10.0;
/// The contact box is wider than the body by the arms. Nothing stands on arms:
/// a body that overlaps by less than this from above falls past.
const ARMS: f64 = 16.0;
/// Bodies that got into each other come apart at this speed, not at once.
const PART: f64 = 600.0;
/// A body that lands on a head slower than this stays there and has to slide.
const RESTING: f64 = 90.0;
/// How fast it slides off.
const SLIDE: f64 = 220.0;
/// How fast the one below moves aside meanwhile, unless it rests.
const MAKE_ROOM: f64 = 90.0;

#[derive(Clone, Copy, Debug)]
struct Body {
    id: u64,
    pos: Vec2,
    old: Vec2,
    vel: Vec2,
    scale: f64,
    dragged: bool,
    state: State,
    /// Belongs to a tower, and stands or waits for it.
    tower: bool,
    /// Has jumped off a finished one, which still counts it in.
    left_tower: bool,
    /// Comes down from a tower.
    from_tower: bool,
    tag: bool,
    /// The other one of a game of tag, who may be touched.
    tagged: Option<u64>,
    /// One of a train: they hold on to each other.
    train: bool,
    /// The other one of a game of leapfrog.
    mate: Option<u64>,
    /// Walking out of the typing zone.
    aside: bool,
    /// The user holds this friend over its head.
    awaits: Option<u64>,
    /// In the user's hand, or just let go or thrown from it.
    in_hand: bool,
    /// Taken out of a tower that is still near.
    taken: bool,
    /// Stands in a tower that the user has built.
    stacked: bool,
    supported: bool,
    /// In the air on its own account, not for a game.
    loose: bool,
}

impl Body {
    fn stands_in_tower(self) -> bool {
        self.tower && !self.from_tower
    }

    /// Under a tower it stays where it is, and the other one makes room.
    fn carries_beside(self, other: Self) -> bool {
        self.stands_in_tower() && self.supported && !other.tower && !other.dragged
    }
}

#[derive(Clone)]
pub struct ContactCoordinator {
    previous: [Option<(u64, Vec2)>; CAP],
    pub contact_count: u64,
    pub strong_impacts: u64,
    /// Contacts hard enough to hand at least one body to a knock-back tumble.
    pub tumble_impacts: u64,
}
impl ContactCoordinator {
    pub fn new() -> Self {
        Self {
            previous: [None; CAP],
            contact_count: 0,
            strong_impacts: 0,
            tumble_impacts: 0,
        }
    }

    pub fn update<'a, I>(&mut self, dt: f64, pets: I, world: &World)
    where
        I: IntoIterator<Item = &'a mut Pet>,
    {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        let mut slots: [Option<&mut Pet>; CAP] = std::array::from_fn(|_| None);
        let mut count = 0;
        for pet in pets {
            if count == CAP {
                break;
            }
            slots[count] = Some(pet);
            count += 1;
        }
        let mut bodies = [None; CAP];
        for i in 0..count {
            let p = slots[i].as_deref().unwrap();
            let old = self
                .previous
                .iter()
                .flatten()
                .find(|(id, _)| *id == p.id)
                .map(|(_, pos)| *pos)
                .unwrap_or(p.pos);
            let scale = if p.display_scale.is_finite() {
                p.display_scale.clamp(0.5, 3.0)
            } else {
                1.0
            };
            let vel = if p.dragging && dt > 0.0 {
                Vec2::new(
                    ((p.pos.x - old.x) / dt).clamp(-2200.0, 2200.0),
                    ((p.pos.y - old.y) / dt).clamp(-2200.0, 2200.0),
                )
            } else {
                p.vel
            };
            bodies[i] = Some(Body {
                id: p.id,
                pos: p.pos,
                old,
                vel,
                scale,
                dragged: p.dragging,
                state: p.state,
                tower: p.social.is_some_and(|s| s.kind == SocialKind::Tower),
                left_tower: p.has_left_tower(),
                from_tower: p.from_tower,
                tag: p.social.is_some_and(|s| s.kind == SocialKind::Tag),
                tagged: partner(p, SocialKind::Tag),
                train: p.social.is_some_and(|s| s.kind == SocialKind::Train),
                mate: partner(p, SocialKind::Leapfrog),
                aside: p.aside.is_some(),
                awaits: p.awaits,
                in_hand: p.dragging || p.tossed || p.set_down,
                taken: p.taken,
                stacked: p.stacked,
                supported: p.socially_supported(world),
                loose: loose(p),
            });
        }
        for i in 0..count {
            for j in i + 1..count {
                let (Some(a), Some(b)) = (bodies[i], bodies[j]) else {
                    continue;
                };
                // The tower itself is no pile of contacts. Whoever has jumped
                // off it is a body like any other.
                if a.mate == Some(b.id) && b.mate == Some(a.id) {
                    continue;
                }
                if a.train && b.train {
                    continue;
                }
                // Whoever waits for the one in the user's hand, or in the air, is
                // not shoved away by it.
                if a.in_hand && b.awaits == Some(a.id) || b.in_hand && a.awaits == Some(b.id) {
                    continue;
                }
                // The user carries one over the others, or takes it out of a
                // tower, and does not want to clear the desktop with it.
                if carried_past(a, b) || carried_past(b, a) {
                    continue;
                }
                // Pets that make way walk past each other: nobody is shoved
                // back into the zone or held in it.
                let calm = |p: Body| !p.dragged && p.state != State::Thrown;
                if (a.aside || b.aside) && calm(a) && calm(b) {
                    continue;
                }
                // A game of tag runs past a scene, and past all who stand or
                // walk there, instead of pushing them along.
                let plays = |p: Body| p.state == State::Activity;
                // So does a train whose wagon has got off.
                let player = |p: Body| (p.tag || p.train) && calm(p);
                let bystander = |p: Body| plays(p) || !player(p) && p.supported && calm(p);
                if player(a) && bystander(b) || player(b) && bystander(a) {
                    continue;
                }
                // And two games past each other: head to head they would run on
                // the spot until one of them ends.
                if player(a) && player(b) && a.tagged != Some(b.id) && b.tagged != Some(a.id) {
                    continue;
                }
                // One tower that ends does not take the next one with it.
                if a.from_tower && b.stands_in_tower() || b.from_tower && a.stands_in_tower() {
                    continue;
                }
                let friends = a.tower && b.tower;
                if friends && !(a.left_tower && b.left_tower && (a.supported || b.supported)) {
                    continue;
                }
                let Some(hit) = contact(a, b) else {
                    continue;
                };
                self.contact_count = self.contact_count.saturating_add(1);
                let n = hit.normal;
                let vertical = n.y.abs() > 0.5;
                let inv_a = if a.dragged || (vertical && a.supported && !b.supported) {
                    0.0
                } else {
                    1.0 / (a.scale * a.scale)
                };
                let inv_b = if b.dragged || (vertical && b.supported && !a.supported) {
                    0.0
                } else {
                    1.0 / (b.scale * b.scale)
                };
                let inv_sum = inv_a + inv_b;
                if inv_sum <= 0.0 {
                    continue;
                }
                let relative = Vec2::new(b.vel.x - a.vel.x, b.vel.y - a.vel.y);
                let normal_speed = relative.x * n.x + relative.y * n.y;
                let mut new_a = a.vel;
                let mut new_b = b.vel;
                let mut strong = false;
                let mut knock_a = None;
                let mut knock_b = None;
                if normal_speed < 0.0 {
                    let impact = normal_speed.abs();
                    let restitution = if is_tag_pair(a, b) { 0.25 } else { RESTITUTION };
                    let impulse = -(1.0 + restitution) * normal_speed / inv_sum;
                    new_a.x -= impulse * n.x * inv_a;
                    new_a.y -= impulse * n.y * inv_a;
                    new_b.x += impulse * n.x * inv_b;
                    new_b.y += impulse * n.y * inv_b;
                    // Nobody gets hurt on the way down from a good tower.
                    strong = !friends
                        && (impact >= 260.0
                            || matches!(a.state, State::Thrown) && impact >= 150.0
                            || matches!(b.state, State::Thrown) && impact >= 150.0);
                    if strong {
                        self.strong_impacts = self.strong_impacts.saturating_add(1);
                    }
                    let threshold = if vertical {
                        TUMBLE_VERTICAL_SPEED
                    } else {
                        TUMBLE_SIDE_SPEED
                    };
                    if !friends && impact >= threshold && impulse.is_finite() {
                        // Spin follows the push each body receives. A purely
                        // vertical hit rolls away from the other body.
                        let side = if b.pos.x > a.pos.x || (b.pos.x == a.pos.x && a.id < b.id) {
                            1.0
                        } else {
                            -1.0
                        };
                        let dir_a = if n.x != 0.0 { -n.x } else { -side };
                        let dir_b = if n.x != 0.0 { n.x } else { side };
                        let dv_a = impulse * inv_a;
                        let dv_b = impulse * inv_b;
                        if dv_a >= TUMBLE_MIN_DV {
                            knock_a = Some(Knock {
                                direction: dir_a,
                                strength: dv_a,
                            });
                        }
                        if dv_b >= TUMBLE_MIN_DV {
                            knock_b = Some(Knock {
                                direction: dir_b,
                                strength: dv_b,
                            });
                        }
                        if knock_a.is_some() || knock_b.is_some() {
                            self.tumble_impacts = self.tumble_impacts.saturating_add(1);
                        }
                    }
                }
                if let Some((pa, pb)) = pair_mut(&mut slots, i, j) {
                    if hit.swept {
                        if !a.dragged {
                            pa.contact_position(hit.at_a, world, HALF_WIDTH * a.scale);
                        }
                        if !b.dragged {
                            pb.contact_position(hit.at_b, world, HALF_WIDTH * b.scale);
                        }
                    } else if hit.penetration > 0.0 {
                        let deep = (hit.penetration - 0.05).max(0.0);
                        // Nobody who stands, walks or rests is flung aside, as
                        // by a game of tag that ends right on top of it.
                        let still = |p: Body| {
                            p.supported && calm(p) && !matches!(p.state, State::Run | State::Chase)
                        };
                        let part = if still(a) && still(b) {
                            2.0 * MAKE_ROOM * a.scale.max(b.scale).sqrt()
                        } else {
                            PART
                        };
                        let deep = deep.min(part.max(1.2 * normal_speed.abs()) * dt);
                        let (inv_a, inv_b) = if a.carries_beside(b) {
                            (0.0, 1.0)
                        } else if b.carries_beside(a) {
                            (1.0, 0.0)
                        } else if undisturbed(a, b, &bodies, world) {
                            (0.0, 1.0)
                        } else if undisturbed(b, a, &bodies, world) {
                            (1.0, 0.0)
                        } else {
                            (inv_a, inv_b)
                        };
                        let correction = deep / (inv_a + inv_b);
                        for (p, body, other, way) in [
                            (&mut *pa, a, b, -correction * inv_a),
                            (&mut *pb, b, a, correction * inv_b),
                        ] {
                            let half = HALF_WIDTH * body.scale;
                            if !vertical && body.supported && other.loose {
                                p.shift_on_support(n.x * way, world, half);
                                continue;
                            }
                            let to = Vec2::new(body.pos.x + n.x * way, body.pos.y + n.y * way);
                            p.contact_position(to, world, half);
                        }
                    }
                    if normal_speed < 0.0 {
                        if inv_a > 0.0 {
                            pa.contact_impact(new_a, strong, knock_a);
                        }
                        if inv_b > 0.0 {
                            pb.contact_impact(new_b, strong, knock_b);
                        }
                    }
                    if vertical && normal_speed.abs() < RESTING {
                        // Nobody lives on somebody's head.
                        let (upper, lower, top, under) = if n.y > 0.0 {
                            (a, b, pa, pb)
                        } else {
                            (b, a, pb, pa)
                        };
                        if upper.loose && !upper.supported {
                            let (side, room) = way_off(upper, lower, &bodies, world);
                            top.vel.x = side * upper.vel.x.abs().max(SLIDE * upper.scale.sqrt());
                            // It needs a gap: they pass each other. Whoever
                            // rests only gives way if there is no other.
                            let gives = !(rests(lower.state) && room);
                            if gives && lower.supported && !under.dragging && under.social.is_none()
                            {
                                let step = -side * MAKE_ROOM * lower.scale.sqrt() * dt;
                                under.shift_on_support(step, world, HALF_WIDTH * lower.scale);
                            }
                        }
                    }
                }
                if let Some(pa) = slots[i].as_deref() {
                    if let Some(mut body) = bodies[i] {
                        body.pos = pa.pos;
                        body.old = pa.pos;
                        body.vel = if pa.dragging { a.vel } else { pa.vel };
                        body.state = pa.state;
                        body.tower = pa.social.is_some_and(|s| s.kind == SocialKind::Tower);
                        body.left_tower = pa.has_left_tower();
                        body.tag = pa.social.is_some_and(|s| s.kind == SocialKind::Tag);
                        body.tagged = partner(pa, SocialKind::Tag);
                        body.train = pa.social.is_some_and(|s| s.kind == SocialKind::Train);
                        body.mate = partner(pa, SocialKind::Leapfrog);
                        body.supported = pa.socially_supported(world);
                        body.loose = loose(pa);
                        bodies[i] = Some(body);
                    }
                }
                if let Some(pb) = slots[j].as_deref() {
                    if let Some(mut body) = bodies[j] {
                        body.pos = pb.pos;
                        body.old = pb.pos;
                        body.vel = if pb.dragging { b.vel } else { pb.vel };
                        body.state = pb.state;
                        body.tower = pb.social.is_some_and(|s| s.kind == SocialKind::Tower);
                        body.left_tower = pb.has_left_tower();
                        body.tag = pb.social.is_some_and(|s| s.kind == SocialKind::Tag);
                        body.tagged = partner(pb, SocialKind::Tag);
                        body.train = pb.social.is_some_and(|s| s.kind == SocialKind::Train);
                        body.mate = partner(pb, SocialKind::Leapfrog);
                        body.supported = pb.socially_supported(world);
                        body.loose = loose(pb);
                        bodies[j] = Some(body);
                    }
                }
            }
        }
        self.previous.fill(None);
        for (i, slot) in slots.iter().enumerate().take(count) {
            if let Some(p) = slot.as_deref() {
                self.previous[i] = Some((p.id, p.pos));
            }
        }
    }
}
impl Default for ContactCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether the user takes `hand` past `other` without touching it: its feet are
/// higher than the middle of the other one, or that one stands in a tower. A
/// real blow still hits.
fn carried_past(hand: Body, other: Body) -> bool {
    hand.dragged
        && !other.dragged
        && (hand.vel.x.hypot(hand.vel.y) < BLOW || hand.taken)
        && (other.stacked
            || other.supported && hand.pos.y <= other.pos.y - HALF_HEIGHT * other.scale)
}

#[derive(Clone, Copy)]
struct Hit {
    normal: Vec2,
    penetration: f64,
    swept: bool,
    at_a: Vec2,
    at_b: Vec2,
}
fn contact(a: Body, b: Body) -> Option<Hit> {
    let ax = HALF_WIDTH * a.scale;
    let ay = HALF_HEIGHT * a.scale;
    let bx = HALF_WIDTH * b.scale;
    let by = HALF_HEIGHT * b.scale;
    let dx = b.pos.x - a.pos.x;
    let dy = (b.pos.y - by) - (a.pos.y - ay);
    let ox = ax + bx - dx.abs();
    let oy = ay + by - dy.abs();
    if ox > 0.0 && oy > 0.0 {
        let horizontal_motion = (a.vel.x - b.vel.x).abs() >= (a.vel.y - b.vel.y).abs();
        let small = a.scale.min(b.scale);
        let level = a.supported && b.supported;
        // Falls past: nothing at first, and then it is a friend at its side.
        let past = !level && ox < ARMS * small;
        if past && oy < GRAZE * small {
            return None;
        }
        let graze = oy < GRAZE * small && ox > oy;
        if (a.supported && b.supported)
            || ((a.supported || b.supported) && horizontal_motion && !graze)
            || ox <= oy
            || past
        {
            // The hand can be past the middle of a friend within one picture.
            // It has come from the other side all the same.
            let swung = |p: Body| p.dragged && p.vel.x.hypot(p.vel.y) >= BLOW;
            let before = b.old.x - a.old.x;
            let side = if (swung(a) || swung(b)) && before != 0.0 {
                before
            } else {
                dx
            };
            let way = if side > 0.0 || (side == 0.0 && a.id < b.id) {
                1.0
            } else {
                -1.0
            };
            Some(Hit {
                normal: Vec2::new(way, 0.0),
                penetration: ax + bx - way * dx,
                swept: false,
                at_a: a.pos,
                at_b: b.pos,
            })
        } else {
            Some(Hit {
                normal: Vec2::new(
                    0.0,
                    if dy > 0.0 || (dy == 0.0 && a.id < b.id) {
                        1.0
                    } else {
                        -1.0
                    },
                ),
                penetration: oy,
                swept: false,
                at_a: a.pos,
                at_b: b.pos,
            })
        }
    } else {
        swept_hit(a, b, ax + bx, ay + by)
    }
}

fn swept_hit(a: Body, b: Body, hx: f64, hy: f64) -> Option<Hit> {
    let ay = HALF_HEIGHT * a.scale;
    let by = HALF_HEIGHT * b.scale;
    let start = Vec2::new(b.old.x - a.old.x, (b.old.y - by) - (a.old.y - ay));
    let end = Vec2::new(b.pos.x - a.pos.x, (b.pos.y - by) - (a.pos.y - ay));
    let delta = Vec2::new(end.x - start.x, end.y - start.y);
    let (mut enter, mut exit) = (0.0f64, 1.0f64);
    let mut normal = Vec2::default();
    for (s, d, extent, x_axis) in [(start.x, delta.x, hx, true), (start.y, delta.y, hy, false)] {
        if d.abs() < 1e-9 {
            if s.abs() > extent {
                return None;
            }
            continue;
        }
        let t1 = (-extent - s) / d;
        let t2 = (extent - s) / d;
        let near = t1.min(t2);
        let far = t1.max(t2);
        if near > enter {
            enter = near;
            normal = if x_axis {
                Vec2::new(if d > 0.0 { -1.0 } else { 1.0 }, 0.0)
            } else {
                Vec2::new(0.0, if d > 0.0 { -1.0 } else { 1.0 })
            };
        }
        exit = exit.min(far);
        if enter > exit {
            return None;
        }
    }
    if !(0.0..=1.0).contains(&enter) || normal == Vec2::default() {
        return None;
    }
    if normal.y != 0.0 {
        let aside = (start.x + delta.x * enter).abs();
        if hx - aside < ARMS * a.scale.min(b.scale) {
            return None;
        }
    }
    let ta = Vec2::new(
        a.old.x + (a.pos.x - a.old.x) * enter,
        a.old.y + (a.pos.y - a.old.y) * enter,
    );
    let tb = Vec2::new(
        b.old.x + (b.pos.x - b.old.x) * enter,
        b.old.y + (b.pos.y - b.old.y) * enter,
    );
    Some(Hit {
        normal,
        penetration: 0.0,
        swept: true,
        at_a: ta,
        at_b: tb,
    })
}

/// Who plays this game with it.
fn partner(p: &Pet, kind: SocialKind) -> Option<u64> {
    let game = p.social.filter(|s| s.kind == kind)?;
    Some(game.partner_id)
}

fn loose(p: &Pet) -> bool {
    matches!(p.state, State::Fall | State::Jump | State::Thrown)
        && !p.dragging
        && p.social_motion.is_none()
        && p.social.is_none_or(|s| s.kind == SocialKind::Tower)
}

fn rests(state: State) -> bool {
    matches!(state, State::Sit | State::Sleep)
}

type Bodies = [Option<Body>; CAP];

/// Whether `body` has room at `x` among those who stand where `level` does: no
/// wall, and no friend. Between two of them it would push without end.
fn free(x: f64, body: Body, level: Body, all: &Bodies, world: &World) -> bool {
    let half = HALF_WIDTH * body.scale;
    let taken = beside(level, body, all).any(|c| {
        (c.pos.x - x).abs() < HALF_WIDTH * (c.scale + body.scale) - ARMS * c.scale.min(body.scale)
    });
    !taken
        && world.work_areas.iter().any(|area| {
            x - half >= area.x - 1.0
                && x + half <= area.right() + 1.0
                && (area.y..=area.bottom() + 1.0).contains(&body.pos.y)
        })
}

/// All that stand as high as `level`, itself included, but not `body`.
fn beside(level: Body, body: Body, all: &Bodies) -> impl Iterator<Item = &Body> {
    all.iter().flatten().filter(move |c| {
        let high = HALF_HEIGHT * c.scale.min(level.scale);
        c.id != body.id && (c.pos.y - level.pos.y).abs() < high
    })
}

/// The place for one body right at the side of another one.
fn next_to(other: Body, body: Body, side: f64) -> f64 {
    other.pos.x + side * HALF_WIDTH * (body.scale + other.scale)
}

/// How far it is for `upper` over the heads to the next free place.
fn way(upper: Body, lower: Body, side: f64, all: &Bodies, world: &World) -> Option<f64> {
    beside(lower, upper, all)
        .filter(|c| (c.pos.x - lower.pos.x) * side >= 0.0)
        .map(|c| next_to(*c, upper, side))
        .filter(|x| free(*x, upper, lower, all, world))
        .map(|x| (x - upper.pos.x).abs())
        .min_by(f64::total_cmp)
}

/// Whether `body` lies or sits there while `other` comes down beside it, and
/// has room to do so: then the whole way is up to that one.
fn undisturbed(body: Body, other: Body, all: &Bodies, world: &World) -> bool {
    let side = (other.pos.x - body.pos.x).signum();
    rests(body.state)
        && body.supported
        && other.loose
        && free(next_to(body, other, side), other, body, all, world)
}

/// Where a body goes that lies on another one: on the way it already has, or
/// the shorter one, as long as there is a free place at the end of it. And
/// whether there is one at all.
fn way_off(upper: Body, lower: Body, all: &Bodies, world: &World) -> (f64, bool) {
    let dx = upper.pos.x - lower.pos.x;
    let moves = upper.vel.x.abs() >= 40.0;
    let side = if moves {
        upper.vel.x.signum()
    } else if dx.abs() > 2.0 {
        dx.signum()
    } else if (upper.id ^ lower.id) & 1 == 0 {
        1.0
    } else {
        -1.0
    };
    let [there, back] = [side, -side].map(|side| way(upper, lower, side, all, world));
    match (there, back) {
        (Some(there), Some(back)) if !moves && back + 1.0 < there => (-side, true),
        (Some(_), _) => (side, true),
        (None, Some(_)) => (-side, true),
        (None, None) => (side, false),
    }
}

fn is_tag_pair(a: Body, b: Body) -> bool {
    a.tag && b.tag
}
fn pair_mut<'a>(
    slots: &'a mut [Option<&mut Pet>; CAP],
    i: usize,
    j: usize,
) -> Option<(&'a mut Pet, &'a mut Pet)> {
    let (left, right) = slots.split_at_mut(j);
    Some((left[i].as_deref_mut()?, right[0].as_deref_mut()?))
}
