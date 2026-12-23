//! Offline motion review: base-state loops, state changes from the headless
//! simulation, and Gallery exits, as 12 Hz PNG sequences plus `index.csv`.
//!
//! `cargo run --release --example motion_frames -- work/motion` (about 17k PNGs,
//! under a minute). Pass a fresh output directory. Tick 006 is the first
//! sample in the new state. Seeds are starting pet IDs (see Pet::new).
//! `gallery()` copies the phase split of `animation_gallery.rs`; keep them in step.
use claude_mascot::{
    activities::{visible, CATALOG},
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State::*},
    render::Renderer,
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, WindowInfo, World,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Audit {
    root: PathBuf,
    renderer: Renderer,
    csv: fs::File,
}
impl Audit {
    fn save(&mut self, dir: &str, i: usize, p: &Pet) -> Result<()> {
        let path = self.root.join(dir);
        if i == 0 {
            fs::create_dir_all(&path)?;
        }
        self.renderer
            .frame(p, false)
            .save_png(&path.join(format!("{i:03}.png")))?;
        writeln!(
            self.csv,
            "{dir},{i},{},{:.6},{:?},{:.6},{:.2},{:.2},{},{:?},{:?}",
            p.id,
            p.time,
            p.state,
            p.state_time,
            p.pos.x,
            p.pos.y,
            p.facing,
            p.activity.map(|a| a.0),
            p.social.as_ref().map(|s| s.kind)
        )?;
        Ok(())
    }
    fn loops(&mut self) -> Result<()> {
        for state in [
            Idle, Walk, Run, Climb, Approach, Chase, Sleep, Sit, Ledge, Peek, Dance, Wave, Crouch,
            Hold, Laptop, Stretch, LookAround, Happy, Dizzy,
        ] {
            for face in [-1., 1.] {
                let dir = format!("loops/{state:?}/{}", if face > 0. { "R" } else { "L" });
                let mut p = Pet::new(1, Skin::Claude, Vec2::new(960., 1040.));
                p.auto_activities = false;
                p.auto_reactions = false;
                p.state = state;
                p.facing = face;
                let world = World::default();
                let gait = matches!(state, Walk | Run | Approach | Chase);
                for i in 0..if matches!(state, Idle | Sit | Sleep) {
                    528
                } else if gait {
                    60
                } else {
                    144
                } {
                    // Use the shared walk/run distance integrator for isolated gait poses.
                    // Approach routes and chase steering are exercised separately in simulation.
                    if gait && i > 0 {
                        for _ in 0..20 {
                            p.state = if matches!(state, Walk | Approach) {
                                Walk
                            } else {
                                Run
                            };
                            p.facing = face;
                            p.update(1. / 240., &world);
                        }
                    }
                    p.state = state;
                    p.facing = face;
                    if !gait {
                        p.time = i as f64 / 12.;
                        p.state_time = p.time;
                    }
                    self.save(&dir, i, &p)?;
                }
            }
        }
        Ok(())
    }
    fn gallery(&mut self) -> Result<()> {
        // Mirror animation_gallery.rs paint timing without HWND or Instant.
        for spec in visible() {
            let mut p = Pet::new(1, Skin::Claude, Vec2::default());
            let end = (spec.duration * 12.).ceil() as usize;
            for i in 0..=end + 6 {
                let t = i as f64 / 12.;
                p.time = t;
                p.state = if t < spec.duration { Activity } else { Idle };
                p.activity = (p.state == Activity).then_some(spec.id);
                p.state_time = if p.activity.is_some() {
                    t
                } else {
                    t - spec.duration
                };
                if i + 6 >= end {
                    self.save(&format!("gallery/{}", spec.slug), i + 6 - end, &p)?;
                }
                if spec.id.0 == 76 {
                    self.save("confetti/R", i, &p)?;
                    p.facing = -1.;
                    self.save("confetti/L", i, &p)?;
                    p.facing = 1.;
                }
            }
        }
        Ok(())
    }
    fn simulate(&mut self, seed: u64, count: usize, kind: Option<SocialKind>) -> Result<()> {
        let mut world = World {
            cursor: Vec2::new(1520., 1040.),
            ..World::default()
        };
        if kind.is_none() {
            world.windows.push(WindowInfo {
                id: 1,
                rect: Rect::new(600., 690., 650., 350.),
                title: String::new(),
                active: true,
                fullscreen: false,
                is_file_manager: false,
                is_desktop_icon: false,
            });
        }
        let mut pets: Vec<_> = (0..count)
            .map(|k| {
                let mut p = Pet::new(
                    seed + k as u64,
                    Skin::Claude,
                    Vec2::new(300. + k as f64 * 135., 1040.),
                );
                p.state = if kind.is_some() { Walk } else { Idle };
                p.auto_activities = false;
                p.auto_reactions = false;
                p
            })
            .collect();
        let mut social = SocialCoordinator::new();
        let mut contacts = ContactCoordinator::new();
        let mut history = vec![std::collections::VecDeque::new(); count];
        let mut climbed = false;
        for tick in 0..if kind.is_some() { 300 } else { 3600 } {
            if let Some(game) = kind {
                if tick == 12 {
                    social.request_for(seed, Some(game));
                }
            } else {
                let p = &mut pets[0];
                if tick >= 500 && !climbed && p.state == Walk && p.state_time > 0.6 {
                    p.command(Command::Climb, &world);
                    climbed = true;
                }
                if tick == 900 {
                    p.auto_activities = true;
                    p.activity_intensity = 100;
                    p.frequencies.exploration = 100;
                }
                let command = match tick {
                    12 => Some(Command::Sit),
                    36 | 84 | 204 | 260 => Some(Command::Wander),
                    48 => Some(Command::Sleep),
                    96 => Some(Command::Activity(CATALOG[76].id)),
                    180 => Some(Command::Chase),
                    280 => Some(Command::Climb),
                    400 => Some(Command::Dance),
                    450 => Some(Command::Wave),
                    _ => None,
                };
                if let Some(c) = command {
                    p.command(c, &world);
                }
                match tick {
                    160 => p.jump(),
                    220 | 244 => p.drag_to(Vec2::new(360., 740.)),
                    230 => p.release(Vec2::new(550., -180.)),
                    252 => p.release(Vec2::default()),
                    _ => (),
                }
            }
            for _ in 0..20 {
                for p in &mut pets {
                    p.update(1. / 240., &world);
                }
                if count > 1 {
                    social.update(1. / 240., pets.iter_mut(), &world);
                    contacts.update(1. / 240., pets.iter_mut(), &world);
                }
            }
            for (h, p) in history.iter_mut().zip(&pets) {
                h.push_back(p.clone());
                if h.len() == 13 {
                    if h[5].state != h[6].state {
                        let dir = format!(
                            "{:?}-to-{:?}/seed{seed}-pet{}-t{}",
                            h[5].state,
                            h[6].state,
                            p.id,
                            tick - 6
                        )
                        .to_lowercase();
                        for (i, s) in h.iter().enumerate() {
                            self.save(&dir, i, s)?;
                        }
                    }
                    h.pop_front();
                }
            }
        }
        Ok(())
    }
}
fn main() -> Result<()> {
    let root = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("usage: motion_frames OUTPUT")?,
    );
    fs::create_dir_all(&root)?;
    let mut csv = fs::File::create(root.join(Path::new("index.csv")))?;
    writeln!(
        csv,
        "clip,frame,pet,time,state,state_time,x,y,facing,activity,social"
    )?;
    let mut audit = Audit {
        root,
        renderer: Renderer::new()?,
        csv,
    };
    for seed in [1, 3, 7, 11] {
        audit.simulate(seed, 1, None)?;
    }
    for (i, kind) in [
        SocialKind::Tag,
        SocialKind::RoughPlay,
        SocialKind::HighFive,
        SocialKind::DanceTogether,
        SocialKind::Leapfrog,
        SocialKind::Tower,
    ]
    .into_iter()
    .enumerate()
    {
        audit.simulate(20 + i as u64, if i == 5 { 3 } else { 2 }, Some(kind))?;
    }
    audit.gallery()?;
    audit.loops()
}
