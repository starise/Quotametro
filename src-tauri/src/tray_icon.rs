//! Renders the tray icon from the generated micro tray SVG: a coloured gauge on Windows and Linux,
//! and a monochrome template of the mark for the macOS menu bar.

use std::sync::OnceLock;

use roxmltree::Document;
use svgtypes::{PathParser, PathSegment};
use tauri::image::Image;
use tiny_skia::{FillRule, Mask, Paint, Path, PathBuilder, Pixmap, Transform};

#[cfg(any(not(target_os = "macos"), test))]
use crate::pacing::QuotaStatus;

const SOURCE: &str = include_str!("../../assets/brand/quotametro-tray-micro.svg");
const SOURCE_SIZE: f32 = 240.0;
const SEGMENT_COUNT: usize = 4;

#[cfg(any(not(target_os = "macos"), test))]
const ICON_SIZE: u32 = 32;
/// The macOS menu bar draws status items at 18 pt, so the template carries a 2x image.
#[cfg(any(target_os = "macos", test))]
const TEMPLATE_SIZE: u32 = 36;

/// The ring centre in source units, matching `CX` and `CY` in scripts/build-icons.js.
#[cfg(any(not(target_os = "macos"), test))]
const GAUGE_CENTER: (f32, f32) = (117.0, 120.0);
#[cfg(any(not(target_os = "macos"), test))]
const CURVE_SAMPLES: usize = 128;
#[cfg(any(not(target_os = "macos"), test))]
const SWEEP_STEPS_PER_TURN: f32 = 192.0;

type Rgba = (u8, u8, u8, u8);

#[cfg(any(not(target_os = "macos"), test))]
const TRACK_COLOR: Rgba = (142, 142, 147, 150);
#[cfg(any(not(target_os = "macos"), test))]
const HEALTHY_COLOR: Rgba = (0x00, 0x96, 0x8F, 255);
#[cfg(any(not(target_os = "macos"), test))]
const CAUTION_LIGHT_COLOR: Rgba = (0xAF, 0x85, 0x00, 255);
#[cfg(any(not(target_os = "macos"), test))]
const CAUTION_DARK_COLOR: Rgba = (0xC0, 0x93, 0x13, 255);
#[cfg(any(not(target_os = "macos"), test))]
const CRITICAL_COLOR: Rgba = (0xE4, 0x54, 0x4B, 255);
#[cfg(any(target_os = "macos", test))]
const TEMPLATE_COLOR: Rgba = (0, 0, 0, 255);

/// The appearance of the system bar that hosts the tray icon.
#[cfg(any(not(target_os = "macos"), test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarTheme {
    Light,
    Dark,
}

struct MarkPaths {
    track: Vec<Path>,
    q_tail: Path,
    #[cfg(any(not(target_os = "macos"), test))]
    fill: Vec<Path>,
    #[cfg(any(not(target_os = "macos"), test))]
    sweep: Sweep,
}

/// The clockwise angular extent of each fill segment, measured in degrees around the ring centre
/// from the base of the tail. Gaps between segments are skipped so that every step of the shown
/// fraction visibly advances the fill.
#[cfg(any(not(target_os = "macos"), test))]
struct Sweep {
    origin_degrees: f32,
    spans: Vec<(f32, f32)>,
}

/// Renders the tray gauge: the fill sweeps clockwise from the base of the tail, through the ring
/// and then the ticks, while the tail always shows the Quota status colour. Without a known bar
/// theme the dark Caution variant is used.
#[cfg(not(target_os = "macos"))]
pub(crate) fn render_gauge(
    display_fraction: f64,
    status: QuotaStatus,
    theme: Option<BarTheme>,
) -> Image<'static> {
    let pixmap = render_gauge_pixmap(ICON_SIZE, display_fraction, status, theme);
    Image::new_owned(pixmap.take_demultiplied(), ICON_SIZE, ICON_SIZE)
}

/// Renders the monochrome micro mark for the macOS menu bar, to be installed as a template image.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn menu_bar_template() -> Image<'static> {
    let pixmap = render_template_pixmap(TEMPLATE_SIZE);
    Image::new_owned(pixmap.take_demultiplied(), TEMPLATE_SIZE, TEMPLATE_SIZE)
}

#[cfg(any(not(target_os = "macos"), test))]
fn render_gauge_pixmap(
    size: u32,
    display_fraction: f64,
    status: QuotaStatus,
    theme: Option<BarTheme>,
) -> Pixmap {
    let paths = mark_paths();
    let mut pixmap = Pixmap::new(size, size).expect("tray icon dimensions are valid");
    let transform = source_transform(size);
    let display_fraction = sanitized_fraction(display_fraction) as f32;
    let quota_color = status_color(status, theme.unwrap_or(BarTheme::Dark));

    draw_paths(&mut pixmap, &paths.track, TRACK_COLOR, transform, None);
    if display_fraction >= 1.0 {
        draw_paths(&mut pixmap, &paths.fill, quota_color, transform, None);
    } else if display_fraction > 0.0 {
        let mask = sweep_mask(size, &paths.sweep, display_fraction);
        draw_paths(
            &mut pixmap,
            &paths.fill,
            quota_color,
            transform,
            Some(&mask),
        );
    }
    draw_paths(
        &mut pixmap,
        std::slice::from_ref(&paths.q_tail),
        quota_color,
        transform,
        None,
    );
    pixmap
}

#[cfg(any(target_os = "macos", test))]
fn render_template_pixmap(size: u32) -> Pixmap {
    let paths = mark_paths();
    let mut pixmap = Pixmap::new(size, size).expect("template icon dimensions are valid");
    let transform = source_transform(size);
    draw_paths(&mut pixmap, &paths.track, TEMPLATE_COLOR, transform, None);
    draw_paths(
        &mut pixmap,
        std::slice::from_ref(&paths.q_tail),
        TEMPLATE_COLOR,
        transform,
        None,
    );
    pixmap
}

fn source_transform(size: u32) -> Transform {
    let scale = size as f32 / SOURCE_SIZE;
    Transform::from_scale(scale, scale)
}

fn draw_paths(
    pixmap: &mut Pixmap,
    paths: &[Path],
    color: Rgba,
    transform: Transform,
    mask: Option<&Mask>,
) {
    let mut paint = Paint::default();
    paint.set_color_rgba8(color.0, color.1, color.2, color.3);
    paint.anti_alias = true;
    for path in paths {
        pixmap.fill_path(path, &paint, FillRule::Winding, transform, mask);
    }
}

/// Builds a wedge from the base of the tail to the angle that covers `fraction` of the painted
/// sweep.
#[cfg(any(not(target_os = "macos"), test))]
fn sweep_mask(size: u32, sweep: &Sweep, fraction: f32) -> Mask {
    let mut mask = Mask::new(size, size).expect("tray mask dimensions are valid");
    let sweep_degrees = sweep.degrees_for(fraction);
    if sweep_degrees <= 0.0 {
        return mask;
    }
    let scale = size as f32 / SOURCE_SIZE;
    let center = (GAUGE_CENTER.0 * scale, GAUGE_CENTER.1 * scale);
    let radius = size as f32 * 1.5;
    let steps = ((SWEEP_STEPS_PER_TURN * sweep_degrees / 360.0).ceil() as usize).max(1);
    let point = |degrees: f32| {
        let radians = degrees.to_radians();
        (
            center.0 + radius * radians.cos(),
            center.1 + radius * radians.sin(),
        )
    };
    let mut builder = PathBuilder::new();
    builder.move_to(center.0, center.1);
    for step in 0..=steps {
        let (x, y) = point(sweep.origin_degrees + sweep_degrees * step as f32 / steps as f32);
        builder.line_to(x, y);
    }
    builder.close();
    if let Some(path) = builder.finish() {
        mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
    }
    mask
}

#[cfg(any(not(target_os = "macos"), test))]
impl Sweep {
    /// Measures the fill segments around the ring centre. The ring comes first and never crosses
    /// the 0° direction, so its smallest visible angle is the base of the tail; the ticks follow
    /// it clockwise.
    fn measure(fill: &[Path], q_tail: &Path) -> Result<Self, String> {
        // The ring runs on under the tail, so only the outline visible beside the tail counts.
        let tail = sample_points(q_tail, 1);
        let angles = |path: &Path| -> Vec<f32> {
            sample_points(path, CURVE_SAMPLES)
                .into_iter()
                .filter(|point| !inside_convex(&tail, *point))
                .map(|(x, y)| {
                    (y - GAUGE_CENTER.1)
                        .atan2(x - GAUGE_CENTER.0)
                        .to_degrees()
                        .rem_euclid(360.0)
                })
                .collect()
        };
        let ring = fill.first().ok_or("the gauge has no fill segments")?;
        let origin_degrees = angles(ring).into_iter().fold(f32::INFINITY, f32::min);
        let spans = fill
            .iter()
            .map(|path| {
                let relative = angles(path)
                    .into_iter()
                    .map(|angle| (angle - origin_degrees).rem_euclid(360.0));
                relative.fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), angle| {
                    (low.min(angle), high.max(angle))
                })
            })
            .collect::<Vec<_>>();
        let ordered = spans
            .windows(2)
            .all(|pair| pair[0].1 < pair[1].0 && pair[1].0 < pair[1].1);
        if !ordered || spans.last().is_some_and(|span| span.1 >= 360.0) {
            return Err("fill segments must follow each other clockwise from the tail".into());
        }
        Ok(Self {
            origin_degrees,
            spans,
        })
    }

    fn degrees_for(&self, fraction: f32) -> f32 {
        let total: f32 = self.spans.iter().map(|(start, end)| end - start).sum();
        let mut remaining = fraction.clamp(0.0, 1.0) * total;
        for &(start, end) in &self.spans {
            if remaining <= end - start {
                return start + remaining;
            }
            remaining -= end - start;
        }
        self.spans.last().map_or(0.0, |span| span.1)
    }
}

/// Samples a path outline, splitting every line and curve into `samples` steps.
#[cfg(any(not(target_os = "macos"), test))]
fn sample_points(path: &Path, samples: usize) -> Vec<(f32, f32)> {
    use tiny_skia::PathSegment as Segment;

    let mut points = Vec::new();
    let mut last = (0.0, 0.0);
    let push_steps = |points: &mut Vec<(f32, f32)>, at: &dyn Fn(f32) -> (f32, f32)| {
        for step in 1..=samples {
            points.push(at(step as f32 / samples as f32));
        }
    };
    for segment in path.segments() {
        match segment {
            Segment::MoveTo(point) => {
                last = (point.x, point.y);
                points.push(last);
            }
            Segment::LineTo(point) => {
                let start = last;
                push_steps(&mut points, &|t| {
                    (
                        start.0 + (point.x - start.0) * t,
                        start.1 + (point.y - start.1) * t,
                    )
                });
                last = (point.x, point.y);
            }
            Segment::QuadTo(control, point) => {
                let start = last;
                push_steps(&mut points, &|t| {
                    let u = 1.0 - t;
                    (
                        u * u * start.0 + 2.0 * u * t * control.x + t * t * point.x,
                        u * u * start.1 + 2.0 * u * t * control.y + t * t * point.y,
                    )
                });
                last = (point.x, point.y);
            }
            Segment::CubicTo(first, second, point) => {
                let start = last;
                push_steps(&mut points, &|t| {
                    let u = 1.0 - t;
                    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    (
                        a * start.0 + b * first.x + c * second.x + d * point.x,
                        a * start.1 + b * first.y + c * second.y + d * point.y,
                    )
                });
                last = (point.x, point.y);
            }
            Segment::Close => {}
        }
    }
    points
}

/// Whether `point` lies strictly inside the convex polygon traced by `outline`.
#[cfg(any(not(target_os = "macos"), test))]
fn inside_convex(outline: &[(f32, f32)], point: (f32, f32)) -> bool {
    let sides = outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .map(|(from, to)| {
            (to.0 - from.0) * (point.1 - from.1) - (to.1 - from.1) * (point.0 - from.0)
        })
        .filter(|cross| cross.abs() > f32::EPSILON)
        .collect::<Vec<_>>();
    !sides.is_empty()
        && (sides.iter().all(|cross| *cross > 0.0) || sides.iter().all(|cross| *cross < 0.0))
}

#[cfg(any(not(target_os = "macos"), test))]
fn sanitized_fraction(fraction: f64) -> f64 {
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(any(not(target_os = "macos"), test))]
fn status_color(status: QuotaStatus, theme: BarTheme) -> Rgba {
    match (status, theme) {
        (QuotaStatus::Healthy, _) => HEALTHY_COLOR,
        (QuotaStatus::Caution, BarTheme::Light) => CAUTION_LIGHT_COLOR,
        (QuotaStatus::Caution, BarTheme::Dark) => CAUTION_DARK_COLOR,
        (QuotaStatus::Critical, _) => CRITICAL_COLOR,
    }
}

fn mark_paths() -> &'static MarkPaths {
    static PATHS: OnceLock<MarkPaths> = OnceLock::new();
    PATHS.get_or_init(|| {
        parse_mark_paths().unwrap_or_else(|error| panic!("invalid bundled tray SVG: {error}"))
    })
}

fn parse_mark_paths() -> Result<MarkPaths, String> {
    let document = Document::parse(SOURCE).map_err(|error| error.to_string())?;
    require_element(&document, "quotametro-tray")?;

    let segments = |prefix: &str, group: &str| {
        (0..SEGMENT_COUNT)
            .map(|index| parse_named_path(&document, &format!("{prefix}-{index}"), Some(group)))
            .collect::<Result<Vec<_>, _>>()
    };
    let track = segments("track-segment", "track")?;
    let q_tail = parse_named_path(&document, "q-tail", None)?;
    #[cfg(any(not(target_os = "macos"), test))]
    let fill = segments("fill-segment", "fill")?;
    #[cfg(any(not(target_os = "macos"), test))]
    let sweep = Sweep::measure(&fill, &q_tail)?;
    Ok(MarkPaths {
        track,
        q_tail,
        #[cfg(any(not(target_os = "macos"), test))]
        sweep,
        #[cfg(any(not(target_os = "macos"), test))]
        fill,
    })
}

fn require_element<'a>(
    document: &'a Document<'a>,
    id: &str,
) -> Result<roxmltree::Node<'a, 'a>, String> {
    document
        .descendants()
        .find(|node| node.is_element() && node.attribute("id") == Some(id))
        .ok_or_else(|| format!("missing #{id}"))
}

fn parse_named_path(
    document: &Document<'_>,
    id: &str,
    expected_group: Option<&str>,
) -> Result<Path, String> {
    let node = require_element(document, id)?;
    if node.tag_name().name() != "path" {
        return Err(format!("#{id} must be a path"));
    }
    if let Some(group) = expected_group {
        let is_grouped = node
            .ancestors()
            .any(|ancestor| ancestor.attribute("id") == Some(group));
        if !is_grouped {
            return Err(format!("#{id} must be inside #{group}"));
        }
    }
    let data = node
        .attribute("d")
        .ok_or_else(|| format!("#{id} has no path data"))?;
    parse_path_data(data).map_err(|error| format!("#{id}: {error}"))
}

fn parse_path_data(data: &str) -> Result<Path, String> {
    let mut builder = PathBuilder::new();
    for segment in PathParser::from(data) {
        match segment.map_err(|error| error.to_string())? {
            PathSegment::MoveTo { abs: true, x, y } => builder.move_to(x as f32, y as f32),
            PathSegment::LineTo { abs: true, x, y } => builder.line_to(x as f32, y as f32),
            PathSegment::CurveTo {
                abs: true,
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => builder.cubic_to(
                x1 as f32, y1 as f32, x2 as f32, y2 as f32, x as f32, y as f32,
            ),
            PathSegment::ClosePath { .. } => builder.close(),
            _ => return Err("only absolute M, L, C and Z commands are supported".into()),
        }
    }
    builder.finish().ok_or_else(|| "path is empty".into())
}

#[cfg(test)]
mod tests {
    use tiny_skia::Pixmap;

    use super::{
        mark_paths, render_gauge_pixmap, render_template_pixmap, sanitized_fraction, BarTheme,
        Rgba, CAUTION_DARK_COLOR, CAUTION_LIGHT_COLOR, CRITICAL_COLOR, HEALTHY_COLOR, ICON_SIZE,
        SEGMENT_COUNT, SOURCE_SIZE, TEMPLATE_SIZE,
    };
    use crate::pacing::QuotaStatus;

    const STATUSES: [QuotaStatus; 3] = [
        QuotaStatus::Healthy,
        QuotaStatus::Caution,
        QuotaStatus::Critical,
    ];
    /// A pixel well inside the tail, in source units.
    const TAIL_SAMPLE: (f32, f32) = (177.0, 191.0);
    /// A pixel inside the fourth tick, the last part of the sweep, in source units.
    const LAST_TICK_SAMPLE: (f32, f32) = (204.0, 140.0);
    /// A pixel inside the ring, on the left, in source units.
    const RING_SAMPLE: (f32, f32) = (30.0, 120.0);

    fn rgba(size: u32, fraction: f64, status: QuotaStatus, theme: Option<BarTheme>) -> Vec<u8> {
        render_gauge_pixmap(size, fraction, status, theme).take_demultiplied()
    }

    fn pixel(rgba: &[u8], size: u32, source: (f32, f32)) -> Rgba {
        let scale = size as f32 / SOURCE_SIZE;
        let (x, y) = ((source.0 * scale) as usize, (source.1 * scale) as usize);
        let index = (y * size as usize + x) * 4;
        (
            rgba[index],
            rgba[index + 1],
            rgba[index + 2],
            rgba[index + 3],
        )
    }

    /// Sums how strongly each pixel shows the Critical colour rather than the grey track.
    fn critical_weight(rgba: &[u8]) -> u64 {
        rgba.as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| u64::from(pixel[0].saturating_sub(pixel[2])) * u64::from(pixel[3]))
            .sum()
    }

    #[test]
    fn bundled_svg_exposes_four_track_and_fill_segments_and_the_tail() {
        let paths = mark_paths();
        assert_eq!(paths.track.len(), SEGMENT_COUNT);
        assert_eq!(paths.fill.len(), SEGMENT_COUNT);
        assert_eq!(paths.sweep.spans.len(), SEGMENT_COUNT);

        let bounds = paths
            .track
            .iter()
            .chain(&paths.fill)
            .chain(std::iter::once(&paths.q_tail))
            .map(|path| path.compute_tight_bounds().unwrap())
            .fold(None, |union: Option<tiny_skia::Rect>, rect| {
                Some(union.map_or(rect, |union| {
                    tiny_skia::Rect::from_ltrb(
                        union.left().min(rect.left()),
                        union.top().min(rect.top()),
                        union.right().max(rect.right()),
                        union.bottom().max(rect.bottom()),
                    )
                    .unwrap()
                }))
            })
            .unwrap();
        assert!(bounds.left() >= 0.0 && bounds.top() >= 0.0);
        assert!(bounds.right() <= SOURCE_SIZE && bounds.bottom() <= SOURCE_SIZE);
        assert!(bounds.width() > 220.0 && bounds.height() > 200.0);
        assert!(paths.q_tail.bounds().width() > 0.0);
    }

    #[test]
    fn the_sweep_runs_through_the_ring_before_the_ticks() {
        let sweep = &mark_paths().sweep;
        let ring = sweep.spans[0].1 - sweep.spans[0].0;
        let ticks: f32 = sweep.spans[1..]
            .iter()
            .map(|(start, end)| end - start)
            .sum();
        assert!(
            ring > 200.0 && ring < 270.0,
            "the ring spans {ring} degrees"
        );
        assert!(
            ticks > 45.0 && ticks < 90.0,
            "the ticks span {ticks} degrees"
        );
        assert_eq!(sweep.degrees_for(0.0), 0.0);
        assert_eq!(sweep.degrees_for(1.0), sweep.spans[3].1);
    }

    #[test]
    fn fractions_are_sanitized_without_quantizing_them() {
        assert_eq!(sanitized_fraction(f64::NAN), 0.0);
        assert_eq!(sanitized_fraction(-1.0), 0.0);
        assert_eq!(sanitized_fraction(0.24), 0.24);
        assert_eq!(sanitized_fraction(0.25), 0.25);
        assert_eq!(sanitized_fraction(2.0), 1.0);
    }

    #[test]
    fn fill_advances_with_every_percentage_point() {
        let weights = (0..=100)
            .map(|percent| {
                critical_weight(&rgba(
                    ICON_SIZE,
                    f64::from(percent) / 100.0,
                    QuotaStatus::Critical,
                    None,
                ))
            })
            .collect::<Vec<_>>();
        for (percent, pair) in weights.windows(2).enumerate() {
            assert!(
                pair[0] < pair[1],
                "fill did not advance from {percent}% to {}%",
                percent + 1
            );
        }
    }

    #[test]
    fn fill_reaches_the_last_tick_only_at_the_end() {
        let tick = |fraction| {
            pixel(
                &rgba(ICON_SIZE, fraction, QuotaStatus::Critical, None),
                ICON_SIZE,
                LAST_TICK_SAMPLE,
            )
        };
        let ring = |fraction| {
            pixel(
                &rgba(ICON_SIZE, fraction, QuotaStatus::Critical, None),
                ICON_SIZE,
                RING_SAMPLE,
            )
        };
        assert_ne!(ring(0.1), CRITICAL_COLOR);
        assert_eq!(ring(0.5), CRITICAL_COLOR);
        assert_ne!(tick(0.9), CRITICAL_COLOR);
        assert_eq!(tick(1.0), CRITICAL_COLOR);
    }

    #[test]
    fn the_tail_shows_the_quota_status_colour_even_when_the_fill_is_empty() {
        for (status, expected) in [
            (QuotaStatus::Healthy, HEALTHY_COLOR),
            (QuotaStatus::Caution, CAUTION_DARK_COLOR),
            (QuotaStatus::Critical, CRITICAL_COLOR),
        ] {
            for fraction in [0.0, 0.5, 1.0] {
                let icon = rgba(ICON_SIZE, fraction, status, Some(BarTheme::Dark));
                assert_eq!(pixel(&icon, ICON_SIZE, TAIL_SAMPLE), expected, "{status:?}");
            }
        }
    }

    #[test]
    fn caution_follows_the_bar_theme() {
        let tail = |theme| {
            pixel(
                &rgba(ICON_SIZE, 0.5, QuotaStatus::Caution, theme),
                ICON_SIZE,
                TAIL_SAMPLE,
            )
        };
        assert_eq!(tail(Some(BarTheme::Light)), CAUTION_LIGHT_COLOR);
        assert_eq!(tail(Some(BarTheme::Dark)), CAUTION_DARK_COLOR);
        for status in [QuotaStatus::Healthy, QuotaStatus::Critical] {
            assert_eq!(
                rgba(ICON_SIZE, 0.5, status, Some(BarTheme::Light)),
                rgba(ICON_SIZE, 0.5, status, Some(BarTheme::Dark)),
            );
        }
    }

    #[test]
    fn an_unknown_bar_theme_falls_back_to_the_dark_variant() {
        for status in STATUSES {
            assert_eq!(
                rgba(ICON_SIZE, 0.4, status, None),
                rgba(ICON_SIZE, 0.4, status, Some(BarTheme::Dark)),
            );
        }
    }

    #[test]
    fn unfilled_segments_show_the_grey_track() {
        let icon = rgba(ICON_SIZE, 0.0, QuotaStatus::Critical, None);
        let (red, green, blue, alpha) = pixel(&icon, ICON_SIZE, RING_SAMPLE);
        assert!(alpha > 100 && alpha < 255);
        assert!(red.abs_diff(green) < 10 && green.abs_diff(blue) < 10);
    }

    #[test]
    fn renderer_produces_a_transparent_icon_of_the_tray_size() {
        let icon = rgba(ICON_SIZE, 0.5, QuotaStatus::Caution, None);
        assert_eq!(icon.len(), (ICON_SIZE * ICON_SIZE * 4) as usize);
        assert_eq!(&icon[..4], &[0, 0, 0, 0]);
        assert!(icon.as_chunks::<4>().0.iter().any(|pixel| pixel[3] > 0));
    }

    /// Writes the rendered tray icons for visual review. Run it with `pnpm tray:preview`; the
    /// images land in `QUOTAMETRO_TRAY_PREVIEW_DIR`, or `src-tauri/target/tray-preview` by
    /// default.
    #[test]
    #[ignore = "writes review images to disk; run with `pnpm tray:preview`"]
    fn write_tray_previews() {
        const FRACTIONS: [f64; 7] = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0];
        const THEMES: [(BarTheme, &str, (u8, u8, u8)); 2] = [
            (BarTheme::Light, "light", (0xF3, 0xF3, 0xF3)),
            (BarTheme::Dark, "dark", (0x20, 0x20, 0x20)),
        ];
        const CELL: u32 = 48;

        let directory = std::env::var_os("QUOTAMETRO_TRAY_PREVIEW_DIR").map_or_else(
            || std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tray-preview"),
            std::path::PathBuf::from,
        );
        std::fs::create_dir_all(&directory).unwrap();
        let save = |pixmap: &Pixmap, name: String| pixmap.save_png(directory.join(name)).unwrap();

        for (theme, theme_name, bar) in THEMES {
            let mut sheet = Pixmap::new(CELL * FRACTIONS.len() as u32, CELL * 3).unwrap();
            sheet.fill(tiny_skia::Color::from_rgba8(bar.0, bar.1, bar.2, 255));
            for (row, status) in STATUSES.into_iter().enumerate() {
                let status_name = format!("{status:?}").to_lowercase();
                for (column, fraction) in FRACTIONS.into_iter().enumerate() {
                    let percent = (fraction * 100.0).round();
                    let icon = render_gauge_pixmap(ICON_SIZE, fraction, status, Some(theme));
                    save(
                        &icon,
                        format!("tray-{status_name}-{theme_name}-{percent:03}.png"),
                    );
                    save(
                        &render_gauge_pixmap(ICON_SIZE * 8, fraction, status, Some(theme)),
                        format!("tray-{status_name}-{theme_name}-{percent:03}@8x.png"),
                    );
                    let inset = (CELL - ICON_SIZE) / 2;
                    sheet.draw_pixmap(
                        (column as u32 * CELL + inset) as i32,
                        (row as u32 * CELL + inset) as i32,
                        icon.as_ref(),
                        &tiny_skia::PixmapPaint::default(),
                        tiny_skia::Transform::identity(),
                        None,
                    );
                }
            }
            save(&sheet, format!("sheet-{theme_name}.png"));
        }
        save(
            &render_template_pixmap(TEMPLATE_SIZE),
            "macos-template.png".into(),
        );
        save(
            &render_template_pixmap(TEMPLATE_SIZE * 8),
            "macos-template@8x.png".into(),
        );
        println!("tray previews written to {}", directory.display());
    }
}
