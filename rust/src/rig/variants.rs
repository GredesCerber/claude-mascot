//! Several ways to do the same thing. A pet picks one whenever it starts an
//! action: by its id and temperament and by how often it has done this before,
//! so a replay at any frame rate picks the same, and never the same way twice
//! in a row. A pet that is only shown does it the first way.
use crate::engine::Pet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Getting over the rim of a window.
    Climb,
    /// Coming down on the feet.
    Land,
    // What a pet does on its own, see `scenes::calm`.
    Dance,
    Wave,
    Laptop,
    Stretch,
    Look,
    /// Being petted.
    Happy,
    /// Watching a film from the rim of its window.
    Peek,
    /// Out of sleep, whatever comes next.
    Wake,
    // What pets do together, see `scenes::social`.
    Greet,
    Five,
    Duet,
    Share,
    Comfort,
    Tag,
    Tower,
    Leapfrog,
    Shove,
    /// The short sign after a game.
    Nod,
    /// A snowball fight.
    Snow,
    /// A ride in a row.
    Train,
    /// A present.
    Give,
}
const ACTIONS: usize = Action::Give as usize + 1;

/// What this pet does now, and how often it has done it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Cast {
    now: [u8; ACTIONS],
    times: [u16; ACTIONS],
    /// Chosen from outside, for every action.
    fixed: Option<u8>,
}

/// Which way the pet does `action` at the moment.
pub(crate) fn variant(p: &Pet, action: Action) -> usize {
    let cast = &p.cast;
    usize::from(cast.fixed.unwrap_or(cast.now[action as usize]))
}

impl Cast {
    /// The way of the last time.
    pub fn last(&self, action: Action) -> Option<usize> {
        let n = action as usize;
        (self.times[n] > 0).then_some(usize::from(self.now[n]))
    }

    /// Start `action` the way others have agreed on.
    pub fn take(&mut self, action: Action, way: usize) {
        let n = action as usize;
        self.now[n] = way as u8;
        self.times[n] = self.times[n].wrapping_add(1).max(1);
    }

    /// Start `action`: a way with weight 0 is out of the question.
    pub fn pick(&mut self, id: u64, action: Action, weights: &[u32]) {
        let n = action as usize;
        let last = (self.times[n] > 0).then_some(usize::from(self.now[n]));
        let fresh: u32 = (0..weights.len())
            .filter(|i| Some(*i) != last)
            .map(|i| weights[i])
            .sum();
        // Again the same only if nothing else is possible.
        let last = last.filter(|_| fresh > 0);
        let total = weights.iter().sum::<u32>().max(1);
        let total = if last.is_some() { fresh } else { total };
        let seed = (id << 24) ^ ((n as u64) << 16) ^ u64::from(self.times[n]);
        let mut roll = (scramble(seed) % u64::from(total)) as u32;
        for (i, &weight) in weights.iter().enumerate() {
            if Some(i) == last {
                continue;
            }
            if roll < weight {
                self.now[n] = i as u8;
                break;
            }
            roll -= weight;
        }
        self.times[n] = self.times[n].wrapping_add(1).max(1);
    }
}

/// SplitMix64.
fn scramble(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Pet {
    /// Do everything in one given way: previews, comparisons and tests.
    #[doc(hidden)]
    pub fn show_variant(&mut self, variant: Option<usize>) {
        self.cast.fixed = variant.map(|v| v.min(255) as u8);
    }
}
