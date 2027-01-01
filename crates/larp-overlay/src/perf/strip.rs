//! The simple panel: every figure on one line, and under it a memory
//! problem when there is one. Modelled on EngineHook's frame counter.

use super::PerfView;
use super::draw::{left, low};
use super::layout::{LABEL, ROW, VALUE, gb};
use crate::text::{self, Face, TextStyle};
use crate::{Canvas, Limiter, Picture, Point, Rect, Size, Theme};

const HEIGHT: f32 = 28.0;
const PAD: f32 = 10.0;
const RADIUS: f32 = 7.0;
/// Between two figures, a hairline in the middle.
const BETWEEN: f32 = 19.0;
/// Between a figure and what it is called.
const NAME_GAP: f32 = 5.0;
/// Over and under the lines of a problem.
const PROBLEM_PAD: f32 = 5.0;
const FIGURE: TextStyle = TextStyle::new(Face::Bold, 15.0);
const NAME: TextStyle = TextStyle::new(Face::Regular, 12.0);

struct Figure {
    value: String,
    /// The figure ends where the widest of its length would, so nothing
    /// beside it moves when it changes.
    room: f32,
    name: &'static str,
    warn: bool,
}

pub(super) struct Strip {
    pub size: Size,
    figures: Vec<Figure>,
    problem: Option<Problem>,
}

struct Problem {
    headline: String,
    /// After the headline where both fit one line, else under it.
    tip: Vec<String>,
    beside: bool,
    urgent: bool,
}

fn whole(value: Option<f32>, most: f32) -> String {
    match value.filter(|v| v.is_finite()) {
        Some(v) => format!("{:.0}", v.clamp(0.0, most)),
        None => "-".to_owned(),
    }
}

fn figures(view: &PerfView) -> Vec<Figure> {
    let mut all = Vec::with_capacity(8);
    let mut add = |value: String, least: &str, name, warn| {
        let widest: String = value.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
        let room = text::measure(&widest, FIGURE).max(text::measure(least, FIGURE));
        all.push(Figure { value, room, name, warn });
    };
    // The game's own rate first, then what reaches the screen.
    add(whole(view.fps, 9999.0), "000", "FPS", false);
    if let Some(fg) = &view.frame_generation {
        add(whole(Some(fg.fps), 9999.0), "000", "FG", false);
    }
    let ms = view.frame_ms.filter(|ms| ms.is_finite());
    add(ms.map_or("-".to_owned(), |ms| format!("{:.1}", ms.clamp(0.0, 9999.0))), "00.0", "ms", false);
    add(view.lows.map_or("-".to_owned(), |l| low(l.one_percent_ms)), "000", "1% low", false);
    let load = &view.load;
    add(whole(load.gpu_percent, 100.0), "000", "GPU", false);
    add(whole(load.cpu_percent, 100.0), "000", "CPU", load.cpu_percent.is_some_and(|v| v >= 90.0));
    let (used, total) = load.vram;
    let vram = match (used, total) {
        (0, 0) => "-".to_owned(),
        (used, 0) => format!("{:.1}G", gb(used)),
        (used, total) => format!("{:.1}/{:.1}G", gb(used), gb(total)),
    };
    add(vram, "0.0/0.0G", "VRAM", total > 0 && used > total);
    let ram = if load.ram == 0 { "-".to_owned() } else { format!("{:.1}G", gb(load.ram)) };
    add(ram, "00.0G", "RAM", false);
    all
}

impl Problem {
    fn new(limit: &Limiter, width: f32) -> Self {
        let headline = match &limit.figure {
            Some(figure) => format!("{}, {figure}", limit.headline),
            None => limit.headline.clone(),
        };
        let headline = text::fit(&headline, VALUE, width);
        let tip = limit.tip.as_deref().unwrap_or_default();
        let beside = text::measure(&headline, VALUE) + PAD + text::measure(tip, LABEL) <= width;
        let tip = text::wrap(tip, LABEL, width, if beside { 1 } else { 2 });
        Self { headline, tip, beside, urgent: limit.urgent }
    }

    fn height(&self) -> f32 {
        let rows = if self.beside { 1 } else { 1 + self.tip.len() };
        2.0 * PROBLEM_PAD + ROW * rows as f32
    }
}

impl Strip {
    pub fn new(view: &PerfView) -> Self {
        let figures = figures(view);
        let wide: f32 = figures.iter().map(|f| f.room + NAME_GAP + text::measure(f.name, NAME)).sum();
        let width = 2.0 * PAD + wide + BETWEEN * (figures.len() - 1) as f32;
        let problem = view.limiter.as_ref().map(|limit| Problem::new(limit, width - 2.0 * PAD));
        let height = HEIGHT + problem.as_ref().map_or(0.0, Problem::height);
        Self { size: Size::new(width, height), figures, problem }
    }

    pub fn draw(self, t: &Theme, scale: f32, opacity: u32) -> Picture {
        let mut c = Canvas::panel(self.size, scale, t.bg, opacity);
        // Figures and names stand on one baseline.
        let base = text::baseline(HEIGHT / 2.0, FIGURE);
        let hair = c.scale().floor().max(1.0) / c.scale();
        let mut x = PAD;
        for (i, figure) in self.figures.iter().enumerate() {
            if i > 0 {
                let rule = Rect::new(c.snap(x + BETWEEN / 2.0), 8.0, hair, HEIGHT - 16.0);
                c.fill(rule, t.line_strong);
                x += BETWEEN;
            }
            let start = x + figure.room - text::measure(&figure.value, FIGURE);
            c.text(Point::new(start, base), &figure.value, FIGURE, if figure.warn { t.warn } else { t.fg });
            x += figure.room + NAME_GAP;
            x += c.text(Point::new(x, base), figure.name, NAME, t.muted);
        }
        if let Some(problem) = &self.problem {
            c.surface(Rect::new(0.0, HEIGHT, self.size.width, self.size.height - HEIGHT), 0.0, t.surface);
            let mut y = HEIGHT + PROBLEM_PAD + ROW / 2.0;
            let colour = if problem.urgent { t.warn } else { t.fg };
            let end = left(&mut c, PAD, y, &problem.headline, VALUE, colour);
            for line in &problem.tip {
                let x = if problem.beside {
                    end + PAD
                } else {
                    y += ROW;
                    PAD
                };
                left(&mut c, x, y, line, LABEL, t.muted);
            }
        }
        c.outline(Rect::new(0.0, 0.0, self.size.width, self.size.height), RADIUS, 1.0, t.line);
        c.finish(RADIUS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perf::{FrameGeneration, Load, Lows};

    fn view() -> PerfView {
        PerfView {
            fps: Some(62.0),
            frame_ms: Some(16.1),
            lows: Some(Lows { one_percent_ms: 26.0, tenth_percent_ms: 38.0, longest_ms: 41.7 }),
            load: Load {
                gpu_percent: Some(97.0), cpu_percent: Some(52.0), vram: (6 << 30, 7 << 30), ram: 11 << 30,
            },
            ..PerfView::default()
        }
    }

    fn names(view: &PerfView) -> Vec<String> {
        figures(view).iter().map(|f| format!("{} {}", f.value, f.name)).collect()
    }

    #[test]
    fn one_line_says_every_figure_in_order() {
        let mut v = view();
        assert_eq!(names(&v), [
            "62 FPS", "16.1 ms", "38 1% low", "97 GPU", "52 CPU", "6.0/7.0G VRAM", "11.0G RAM",
        ]);
        assert_eq!(v.size().height, HEIGHT);
        let without = v.size().width;
        v.frame_generation = Some(FrameGeneration { backend: "DLSS".into(), ratio: 2.0, fps: 124.0 });
        assert_eq!(names(&v)[..2], ["62 FPS", "124 FG"]);
        assert!(v.size().width > without);
        assert_eq!(v.size().height, HEIGHT);
    }

    #[test]
    fn changing_and_missing_figures_keep_the_width() {
        let width = view().size().width;
        for (fps, ms, gpu) in [(7.0, 99.9, 0.0), (111.0, 9.0, 100.0), (240.0, 4.2, 8.0)] {
            let mut v = view();
            (v.fps, v.frame_ms, v.load.gpu_percent) = (Some(fps), Some(ms), Some(gpu));
            assert_eq!(v.size().width, width, "{fps}");
        }
        let unknown = PerfView::default();
        assert!(names(&unknown).iter().all(|f| f.starts_with("- ")), "{:?}", names(&unknown));
        assert!((unknown.size().width - width).abs() < 0.01);
    }

    #[test]
    fn a_full_card_and_a_busy_pc_are_marked() {
        let warned = |v: &PerfView| figures(v).iter().filter(|f| f.warn).map(|f| f.name).collect::<Vec<_>>();
        let mut v = view();
        assert!(warned(&v).is_empty());
        v.load.cpu_percent = Some(90.0);
        v.load.vram = (8 << 30, 7 << 30);
        assert_eq!(warned(&v), ["CPU", "VRAM"]);
        // Nothing to compare with.
        v.load.vram = (8 << 30, 0);
        assert_eq!(warned(&v), ["CPU"]);
    }

    #[test]
    fn a_problem_takes_one_line_or_wraps_inside_the_strip() {
        let mut v = view();
        let limit = |tip: &str| Some(Limiter {
            headline: "VRAM is full".into(), figure: Some("7.1 of 7.2 GB".into()),
            tip: Some(tip.into()), urgent: true,
        });
        let width = v.size().width;
        v.limiter = limit("Lower the texture quality");
        assert_eq!(v.size(), Size::new(width, HEIGHT + 2.0 * PROBLEM_PAD + ROW));
        v.limiter = limit(&"Lower the texture quality. ".repeat(20));
        assert_eq!(v.size(), Size::new(width, HEIGHT + 2.0 * PROBLEM_PAD + 3.0 * ROW));
        let picture = v.draw(&Theme::EMBER, 0.96);
        assert_eq!(picture.height, (v.size().height * 0.96).round() as u32);
    }

    #[test]
    fn nothing_is_drawn_into_the_padding() {
        let mut v = view();
        v.frame_generation = Some(FrameGeneration { backend: String::new(), ratio: 4.0, fps: 1248.0 });
        v.fps = Some(f32::MAX);
        let picture = v.draw(&Theme::EMBER, 1.0);
        let width = picture.width as usize;
        // Inside the outline, left and right of the figures.
        for row in picture.pixels.chunks_exact(width).skip(8).take(12) {
            for side in [2..PAD as usize - 1, width - PAD as usize + 1..width - 2] {
                assert!(row[side].iter().all(|&pixel| pixel == Theme::EMBER.bg.0));
            }
        }
    }
}
