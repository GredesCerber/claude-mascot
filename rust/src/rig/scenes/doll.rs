//! A double of the pet, painted as a prop: for what the rig cannot do, such as
//! a somersault, hanging in the wind or a flight off the canvas. The pose has
//! to be `hidden` meanwhile.
use super::cast::Mood;
use super::Stage;
use crate::Vec2;

pub(super) struct Doll {
    /// The middle of the standing pet, 30 px over its soles.
    pub at: Vec2,
    /// Counter-clockwise, around the middle.
    pub turn: f64,
    pub size: (f64, f64),
    /// From the sides (0) to straight up (1), the back one first.
    pub arms: [f64; 2],
    /// How far raised arms go over the head.
    pub reach: [f64; 2],
    /// The feet swing aside.
    pub swing: f64,
    pub mood: Mood,
    pub look: Vec2,
    /// It lies on its front arm.
    pub lies: bool,
    /// No face.
    pub blank: bool,
}

impl Doll {
    pub const STANDING: Self = Self {
        at: Vec2 { x: 140.0, y: 186.0 },
        turn: 0.0,
        size: (1.0, 1.0),
        arms: [0.0; 2],
        reach: [0.0; 2],
        swing: 0.0,
        mood: Mood::Dot,
        look: Vec2 { x: 0.0, y: 0.0 },
        lies: false,
        blank: false,
    };

    /// Squashed the way the rig squashes a body.
    pub fn squash(mut self, sq: f64) -> Self {
        self.size = (sq.powf(-0.55), sq);
        self
    }

    /// Ink of an eye, `x` from its middle towards the nose, `up` likewise.
    fn eye(&self, x: f64, up: f64) -> bool {
        let row = (up.abs() / 2.0).floor();
        match self.mood {
            Mood::Squeeze => up.abs() < 5.0 && (x - 3.0 + 2.0 * row).abs() < 2.0,
            Mood::Happy => {
                let arm = (x.abs() / 2.0).floor();
                x.abs() < 5.0 && (up - 2.0 + 2.0 * arm).abs() < 1.5
            }
            Mood::Flat => x.abs() < 3.0 && up.abs() < 1.5,
            _ => x.abs() < 2.5 && up.abs() < 5.0,
        }
    }

    /// 0 is the body, 1 its shadow, 2 the highlight, 3 the ink.
    pub fn cell(&self, x: f64, up: f64) -> Option<usize> {
        let within = |v: f64, from: f64, to: f64| v >= from && v < to;
        let side = x.abs();
        if side < 30.0 && within(up, -15.0, 25.0) {
            // Whole pixels: a gaze between two of them would make one eye
            // wider than the other, and that from frame to frame.
            let look = Vec2::new(self.look.x.round(), self.look.y.round());
            let ahead = if x > 0.0 { look.x } else { -look.x };
            let eye = self.eye(17.5 - side + ahead, up - 10.0 + look.y);
            return Some(match () {
                () if eye && !self.blank => 3,
                () if up < -10.0 => 1,
                () if up >= 20.0 && within(x, -25.0, -10.0) => 2,
                () => 0,
            });
        }
        // The shoulder travels up the side; then the arm gets longer.
        let arm = usize::from(x > 0.0);
        let raised = self.arms[arm];
        let low = 15.0 * raised;
        let high = low + 10.0 + self.reach[arm] * raised;
        let there = !self.lies || x < 0.0;
        if there && within(side, 30.0, 40.0) && within(up, low, high) {
            return Some(0);
        }
        let swung = x - self.swing * (-15.0 - up) / 15.0;
        let foot = within(swung.abs(), 10.0, 15.0) || within(swung.abs(), 20.0, 25.0);
        (foot && within(up, -30.0, -15.0)).then_some(1)
    }
}

impl Stage<'_, '_> {
    pub(super) fn doll(&mut self, doll: &Doll) {
        let palette = self.palette;
        let colors = [
            palette.body,
            palette.shadow,
            palette.highlight,
            palette.eyes,
        ];
        let (w, h) = doll.size;
        let r = (42.0 * w).hypot((32.0 + doll.reach[0].max(doll.reach[1])) * h);
        self.brush
            .figure(doll.at.x, doll.at.y, r, doll.turn, |x, up| {
                let cell = doll.cell(x / w, up / h)?;
                Some(colors[cell] & 0xFF_FFFF)
            });
    }
}
