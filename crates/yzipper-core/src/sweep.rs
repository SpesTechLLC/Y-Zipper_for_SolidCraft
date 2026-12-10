//! Station planning for a sweep of the three-sided Y-Zipper.
use serde::{Deserialize, Serialize};

use crate::straight::{HALF_WIDTH, PITCH, RISE, ROD_APOTHEM, TOOTH_AXIAL};
use crate::{Invalid, invalid, range};

pub type Point = [f64; 3];
pub const TOOTH_CENTER: f64 = (RISE + TOOTH_AXIAL) / 2.0;
pub const MAX_STATIONS: usize = 36;
const PATH_STEP: f64 = 1.0;
const MAX_PATH_LENGTH: f64 = 560.0;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PathKind {
    Line,
    #[default]
    Bend,
    Coil,
    Sketch,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    #[default]
    Closed,
    Flat,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default)]
pub struct SweepSettings {
    pub path_kind: PathKind,
    pub layout: Layout,
    pub length_mm: f64,
    pub radius_mm: f64,
    pub sweep_deg: f64,
    pub rise_per_turn_mm: f64,
    pub twist_deg: f64,
    pub bed_length_mm: f64,
}

impl Default for SweepSettings {
    fn default() -> Self {
        Self {
            path_kind: PathKind::Bend,
            layout: Layout::Closed,
            length_mm: 96.0,
            radius_mm: 65.0,
            sweep_deg: 75.0,
            rise_per_turn_mm: 45.0,
            twist_deg: 0.0,
            bed_length_mm: 256.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Frame {
    pub center: Point,
    pub tangent: Point,
    pub across: Point,
    pub inward: Point,
}

impl Frame {
    pub fn rail(self, side: usize) -> Self {
        self.roll(side as f64 * std::f64::consts::TAU / 3.0)
    }

    pub fn rail_base(self) -> Point {
        add(self.center, scale(self.inward, -ROD_APOTHEM))
    }

    fn roll(self, angle: f64) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            across: add(scale(self.across, cos), scale(self.inward, sin)),
            inward: add(scale(self.across, -sin), scale(self.inward, cos)),
            ..self
        }
    }
}

pub struct SweepPlan {
    pub path_length: f64,
    pub stations: Vec<Frame>,
    pub stations_mm: Vec<f64>,
    pub flat_centers: [Vec<f64>; 3],
}

impl SweepPlan {
    pub fn flat_lengths(&self) -> [f64; 3] {
        self.flat_centers
            .each_ref()
            .map(|centers| centers.last().unwrap() + TOOTH_CENTER)
    }
}

pub fn preset(settings: SweepSettings, origin: Point) -> Result<Vec<Point>, Invalid> {
    use std::f64::consts::TAU;
    match settings.path_kind {
        PathKind::Line => {
            range("length_mm", settings.length_mm, 26.0, MAX_PATH_LENGTH, "mm")?;
            Ok(vec![origin, add(origin, [settings.length_mm, 0.0, 0.0])])
        }
        PathKind::Bend | PathKind::Coil => {
            range("radius_mm", settings.radius_mm, 28.0, 300.0, "mm")?;
            let max_sweep = if settings.path_kind == PathKind::Coil {
                540.0
            } else {
                270.0
            };
            range("sweep_deg", settings.sweep_deg.abs(), 5.0, max_sweep, "deg")?;
            let radius = settings.radius_mm;
            let rise = if settings.path_kind == PathKind::Coil {
                range(
                    "rise_per_turn_mm",
                    settings.rise_per_turn_mm.abs(),
                    35.0,
                    250.0,
                    "mm",
                )?;
                settings.rise_per_turn_mm
            } else {
                0.0
            };
            let theta = settings.sweep_deg.to_radians();
            let length = theta.abs() * radius.hypot(rise / TAU);
            range("path", length, 26.0, MAX_PATH_LENGTH, "mm")?;
            Ok(sample_points(length, |ratio| {
                let a = theta * ratio;
                add(
                    origin,
                    [
                        radius * a.sin() * theta.signum(),
                        radius * (1.0 - a.cos()) * theta.signum(),
                        rise * a.abs() / TAU,
                    ],
                )
            }))
        }
        PathKind::Sketch => Err(invalid(
            "path_curves",
            "Select the curves of one open sketch.",
        )),
    }
}

pub fn sample_points(length: f64, point: impl Fn(f64) -> Point) -> Vec<Point> {
    let segments = (length / PATH_STEP).ceil() as usize;
    (0..=segments)
        .map(|i| point(i as f64 / segments as f64))
        .collect()
}

pub fn plan(settings: SweepSettings, points: &[Point], up: Point) -> Result<SweepPlan, Invalid> {
    range("twist_deg", settings.twist_deg, -720.0, 720.0, "deg")?;
    if points.len() < 2 || points.iter().flatten().any(|v| !v.is_finite()) {
        return Err(invalid("path", "Use a finite open centerline."));
    }
    let tangents: Vec<_> = points
        .windows(2)
        .map(|pair| sub(pair[1], pair[0]))
        .collect();
    let mut lengths = vec![0.0];
    for direction in &tangents {
        let length = norm(*direction);
        if length < 1e-7 {
            return Err(invalid("path", "Remove zero-length segments."));
        }
        lengths.push(lengths.last().unwrap() + length);
    }
    let length = *lengths.last().unwrap();
    range("path", length, 26.0, MAX_PATH_LENGTH, "mm")?;
    let directions: Vec<_> = tangents.into_iter().map(unit).collect();
    if directions.windows(2).any(|t| dot(t[0], t[1]) < 0.995) {
        return Err(invalid(
            "path_curves",
            "Use a tangent chain of lines and arcs.",
        ));
    }

    let mut tangent = directions[0];
    let mut across = unit(cross(up, tangent));
    if norm(across) < 0.99 {
        across = unit(cross([0.0, 1.0, 0.0], tangent));
    }
    let mut frames = Vec::with_capacity(points.len());
    for (i, &center) in points.iter().enumerate() {
        let target = if i == 0 || i + 1 == points.len() {
            directions[i.min(directions.len() - 1)]
        } else {
            unit(add(directions[i - 1], directions[i]))
        };
        across = transport(across, tangent, target);
        tangent = target;
        frames.push(Frame {
            center,
            tangent,
            across,
            inward: cross(tangent, across),
        });
    }

    let span = length - 2.0 * TOOTH_CENTER;
    let max_count = ((span / PITCH).floor() as usize + 1).min(MAX_STATIONS);
    let mut layout = None;
    for count in (3..=max_count).rev() {
        let pitch = span / (count - 1) as f64;
        let distances: Vec<_> = (0..count)
            .map(|i| TOOTH_CENTER + pitch * i as f64)
            .collect();
        let stations: Vec<_> = distances
            .iter()
            .map(|&s| {
                interpolate(&frames, &lengths, s).roll(settings.twist_deg.to_radians() * s / length)
            })
            .collect();
        // The rigid tooth triplet at each station retains its three mating seats.
        // Separate complete stations using a conservative projection of their
        // longitudinal and transverse envelopes onto their centre-to-centre chord.
        if stations.windows(2).all(|pair| separated(pair[0], pair[1])) {
            layout = Some((stations, distances));
            break;
        }
    }
    let (stations, stations_mm) = layout.ok_or_else(|| {
        invalid("path", "This path has room for fewer than three clear tooth stations. Increase its length or radius.")
    })?;
    for (i, &station) in stations.iter().enumerate() {
        if stations
            .iter()
            .skip(i + 2)
            .any(|&other| !separated(station, other))
        {
            return Err(invalid(
                "path",
                "Separate the turns or remove a self-crossing section of the path.",
            ));
        }
    }
    let flat_centers = std::array::from_fn(|side| {
        let mut distances = vec![TOOTH_CENTER];
        for pair in stations.windows(2) {
            let chord = norm(sub(
                pair[1].rail(side).rail_base(),
                pair[0].rail(side).rail_base(),
            ));
            distances.push(distances.last().unwrap() + chord);
        }
        distances
    });
    if flat_centers.iter().any(|centers| {
        centers
            .windows(2)
            .any(|pair| pair[1] - pair[0] < TOOTH_AXIAL + 0.15)
    }) {
        return Err(invalid(
            "path",
            "The developed teeth would overlap on the inner rail. Increase the bend radius.",
        ));
    }
    let plan = SweepPlan {
        path_length: length,
        stations,
        stations_mm,
        flat_centers,
    };
    if settings.layout == Layout::Flat {
        range("bed_length_mm", settings.bed_length_mm, 80.0, 600.0, "mm")?;
        let longest = plan.flat_lengths().into_iter().fold(0.0, f64::max);
        if longest + 10.0 > settings.bed_length_mm {
            return Err(invalid(
                "bed_length_mm",
                format!(
                    "The longest developed rail is {longest:.1} mm. Shorten the path or choose a bed with at least {:.1} mm in X.",
                    longest + 10.0
                ),
            ));
        }
    }
    Ok(plan)
}

fn separated(a: Frame, b: Frame) -> bool {
    let chord = sub(b.center, a.center);
    let h = norm(chord);
    if h < PITCH - 0.25 {
        return false;
    }
    let n = scale(chord, 1.0 / h);
    let reach = |t: Point| {
        let c = dot(t, n).abs().min(1.0);
        TOOTH_CENTER * c + HALF_WIDTH.hypot(ROD_APOTHEM) * (1.0 - c * c).sqrt()
    };
    h >= reach(a.tangent) + reach(b.tangent) + 0.15
}

fn interpolate(frames: &[Frame], lengths: &[f64], distance: f64) -> Frame {
    let b = lengths
        .partition_point(|s| *s <= distance)
        .clamp(1, frames.len() - 1);
    let t = (distance - lengths[b - 1]) / (lengths[b] - lengths[b - 1]);
    let a = frames[b - 1];
    let b = frames[b];
    let tangent = unit(lerp(a.tangent, b.tangent, t));
    let across = transport(a.across, a.tangent, tangent);
    Frame {
        center: lerp(a.center, b.center, t),
        tangent,
        across,
        inward: cross(tangent, across),
    }
}

fn transport(vector: Point, from: Point, to: Point) -> Point {
    let axis = cross(from, to);
    let c = dot(from, to);
    let spun = add(
        add(vector, cross(axis, vector)),
        scale(cross(axis, cross(axis, vector)), 1.0 / (1.0 + c)),
    );
    unit(sub(spun, scale(to, dot(spun, to))))
}

pub fn add(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] + b[i])
}
pub fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn scale(a: Point, s: f64) -> Point {
    a.map(|x| x * s)
}
pub fn dot(a: Point, b: Point) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}
pub fn norm(a: Point) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: Point) -> Point {
    scale(a, 1.0 / norm(a).max(1e-20))
}
fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn lerp(a: Point, b: Point, t: f64) -> Point {
    add(a, scale(sub(b, a), t))
}
