//! Platform-independent monitor layout math for `--desktop-probe`: orientation,
//! seams between adjacent monitors and window placement checks.
use crate::Rect;

/// One monitor in physical virtual-desktop pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub full: Rect,
    /// Work area as the app uses it (taskbar removed).
    pub work: Rect,
    pub primary: bool,
    /// Effective DPI; 0 when Windows did not report it.
    pub dpi: u32,
}

impl Monitor {
    pub fn scale_percent(&self) -> u32 {
        (self.dpi * 100 + 48) / 96
    }
    pub fn orientation(&self) -> &'static str {
        if self.full.w > self.full.h {
            "landscape"
        } else if self.full.w < self.full.h {
            "portrait"
        } else {
            "square"
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Monitors side by side: the shared edge is vertical, its span is in y.
    Horizontal,
    /// Monitors stacked: the shared edge is horizontal, its span is in x.
    Vertical,
}

impl Axis {
    pub fn name(self) -> &'static str {
        match self {
            Axis::Horizontal => "horizontal",
            Axis::Vertical => "vertical",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seam {
    /// Left (or upper) monitor index.
    pub first: usize,
    /// Right (or lower) monitor index.
    pub second: usize,
    pub axis: Axis,
    /// x of a side-by-side edge, y of a stacked one.
    pub edge: f64,
    pub span_start: f64,
    pub span_end: f64,
    /// Second work-area floor minus first; positive means the second is lower.
    pub floor_step: f64,
}

/// Every pair of monitors sharing an edge of non-zero length. Corner touches and
/// gaps are not seams.
pub fn seams(monitors: &[Monitor]) -> Vec<Seam> {
    let mut out = Vec::new();
    for (first, a) in monitors.iter().enumerate() {
        for (second, b) in monitors.iter().enumerate() {
            let sides = [
                (
                    Axis::Horizontal,
                    a.full.right(),
                    b.full.x,
                    a.full.y.max(b.full.y),
                    a.full.bottom().min(b.full.bottom()),
                ),
                (
                    Axis::Vertical,
                    a.full.bottom(),
                    b.full.y,
                    a.full.x.max(b.full.x),
                    a.full.right().min(b.full.right()),
                ),
            ];
            for (axis, edge, other, span_start, span_end) in sides {
                if first != second && (edge - other).abs() < 0.5 && span_end - span_start > 0.5 {
                    out.push(Seam {
                        first,
                        second,
                        axis,
                        edge,
                        span_start,
                        span_end,
                        floor_step: b.work.bottom() - a.work.bottom(),
                    });
                }
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Centred in this monitor's work area.
    Monitor(usize),
    /// Across a seam, mostly on the monitor `mostly_on`.
    Seam { seam: usize, mostly_on: usize },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub target: Target,
    pub expected: Rect,
}

/// One placement per monitor and two straddling each seam, in whole pixels.
pub fn placements(monitors: &[Monitor], width: f64, height: f64) -> Vec<Placement> {
    let at = |target, x: f64, y: f64| Placement {
        target,
        expected: Rect::new(x.round(), y.round(), width, height),
    };
    let mut out: Vec<_> = monitors
        .iter()
        .enumerate()
        .map(|(i, m)| {
            at(
                Target::Monitor(i),
                m.work.x + (m.work.w - width) * 0.5,
                m.work.y + (m.work.h - height) * 0.5,
            )
        })
        .collect();
    for (seam, s) in seams(monitors).into_iter().enumerate() {
        let middle = (s.span_start + s.span_end) * 0.5;
        // Three quarters of the window on one side, one quarter on the other.
        for (mostly_on, before) in [(s.first, 0.75), (s.second, 0.25)] {
            let target = Target::Seam { seam, mostly_on };
            out.push(match s.axis {
                Axis::Horizontal => at(target, s.edge - width * before, middle - height * 0.5),
                Axis::Vertical => at(target, middle - width * 0.5, s.edge - height * before),
            });
        }
    }
    out
}

/// True when the window Windows reports is the one that was asked for.
pub fn placement_matches(expected: Rect, actual: Rect) -> bool {
    [
        expected.x - actual.x,
        expected.y - actual.y,
        expected.w - actual.w,
        expected.h - actual.h,
    ]
    .iter()
    .all(|d| d.abs() < 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(x: f64, y: f64, w: f64, h: f64, dpi: u32) -> Monitor {
        Monitor {
            full: Rect::new(x, y, w, h),
            work: Rect::new(x, y, w, h - 40.0 * f64::from(dpi) / 96.0),
            primary: x == 0.0 && y == 0.0,
            dpi,
        }
    }

    #[test]
    fn mixed_dpi_side_by_side_with_vertical_offset() {
        let m = [
            monitor(0.0, 0.0, 1920.0, 1080.0, 96),
            monitor(1920.0, 200.0, 2560.0, 1440.0, 144),
        ];
        assert_eq!(m[0].scale_percent(), 100);
        assert_eq!(m[1].scale_percent(), 150);
        assert_eq!(
            seams(&m),
            [Seam {
                first: 0,
                second: 1,
                axis: Axis::Horizontal,
                edge: 1920.0,
                span_start: 200.0,
                span_end: 1080.0,
                floor_step: 540.0,
            }]
        );
    }

    #[test]
    fn portrait_next_to_landscape() {
        let m = [
            monitor(0.0, 0.0, 1920.0, 1080.0, 96),
            monitor(1920.0, -420.0, 1080.0, 1920.0, 96),
        ];
        assert_eq!(m[0].orientation(), "landscape");
        assert_eq!(m[1].orientation(), "portrait");
        let s = seams(&m);
        assert_eq!((s[0].span_start, s[0].span_end), (0.0, 1080.0));
        assert_eq!(s[0].floor_step, 420.0);
    }

    #[test]
    fn monitor_left_of_primary_keeps_negative_coordinates() {
        let m = [
            monitor(0.0, 0.0, 1920.0, 1080.0, 96),
            monitor(-1280.0, 0.0, 1280.0, 1024.0, 96),
        ];
        let s = seams(&m);
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].first, s[0].second, s[0].edge), (1, 0, 0.0));
        assert_eq!(s[0].floor_step, 56.0);
        let p = placements(&m, 280.0, 240.0);
        assert_eq!(p[1].expected, Rect::new(-780.0, 372.0, 280.0, 240.0));
        assert_eq!(p[2].expected.x, -210.0);
        assert_eq!(p[3].expected.x, -70.0);
    }

    #[test]
    fn stacked_monitors_share_a_horizontal_edge() {
        let m = [
            monitor(0.0, 0.0, 1920.0, 1080.0, 96),
            monitor(200.0, -900.0, 1600.0, 900.0, 96),
        ];
        let s = seams(&m);
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].first, s[0].second), (1, 0));
        assert_eq!(s[0].axis, Axis::Vertical);
        assert_eq!((s[0].span_start, s[0].span_end), (200.0, 1800.0));
        let p = placements(&m, 280.0, 240.0);
        assert_eq!(p[2].expected, Rect::new(860.0, -180.0, 280.0, 240.0));
        assert_eq!(p[3].expected.y, -60.0);
    }

    #[test]
    fn gaps_and_corner_touches_are_not_seams() {
        let primary = monitor(0.0, 0.0, 1920.0, 1080.0, 96);
        let corner = monitor(1920.0, 1080.0, 1920.0, 1080.0, 96);
        let gap = monitor(1921.0, 0.0, 1920.0, 1080.0, 96);
        assert!(seams(&[primary, corner]).is_empty());
        assert!(seams(&[primary, gap]).is_empty());
        assert_eq!(placements(&[primary, gap], 280.0, 240.0).len(), 2);
    }

    #[test]
    fn placement_comparison_catches_scaled_coordinates() {
        let expected = Rect::new(1920.0, 100.0, 280.0, 240.0);
        assert!(placement_matches(expected, expected));
        for actual in [
            Rect::new(1280.0, 100.0, 280.0, 240.0),
            Rect::new(1920.0, 67.0, 280.0, 240.0),
            Rect::new(1920.0, 100.0, 420.0, 240.0),
            Rect::new(1920.0, 100.0, 280.0, 360.0),
        ] {
            assert!(!placement_matches(expected, actual));
        }
    }
}
