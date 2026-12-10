use serde::Deserialize;
use serde_json::{Value, json};
use yzipper_core::Plane;
use yzipper_core::straight::{BRIDGE_WIDTH, HALF_WIDTH, ROD_APOTHEM, ROW_SPACING, RailSettings};
use yzipper_core::sweep::{
    Frame, Layout, PathKind, Point, SweepPlan, SweepSettings, TOOTH_CENTER, add, norm, plan,
    preset, sample_points, scale, sub,
};

use super::straight::{
    box_feature, build_tooth, checked_bodies, feature, geometry_input, join_teeth, next_location,
};
use super::{PluginError, control, from_value, host, invalid, profile};

#[derive(Default, Deserialize)]
#[serde(default)]
struct Input {
    #[serde(flatten)]
    sweep: SweepSettings,
    bridge_thickness_mm: Option<f64>,
    print_chamfer_mm: Option<f64>,
    path_curves: Vec<SketchPick>,
}

#[derive(Deserialize)]
struct SketchPick {
    #[serde(rename = "type")]
    kind: String,
    sketch: u64,
    id: String,
}

impl Input {
    fn plan(&self, origin: Point) -> Result<SweepPlan, PluginError> {
        let (points, up) = match self.sweep.path_kind {
            PathKind::Sketch => sketch_path(&self.path_curves)?,
            _ => (
                preset(self.sweep, origin).map_err(geometry_input)?,
                [0.0, 0.0, 1.0],
            ),
        };
        plan(self.sweep, &points, up).map_err(geometry_input)
    }

    fn rail(&self) -> Result<RailSettings, PluginError> {
        let defaults = RailSettings::default();
        RailSettings {
            bridge_thickness_mm: self
                .bridge_thickness_mm
                .unwrap_or(defaults.bridge_thickness_mm),
            print_chamfer_mm: self.print_chamfer_mm.unwrap_or(defaults.print_chamfer_mm),
            ..defaults
        }
        .validate()
        .map_err(geometry_input)
    }
}

fn describe(plan: &SweepPlan, rail: RailSettings, input: &Input) -> Value {
    json!({
        "path_kind": input.sweep.path_kind,
        "layout": input.sweep.layout,
        "path_length_mm": plan.path_length,
        "stations": plan.stations.len(),
        "station_arc_lengths_mm": plan.stations_mm,
        "station_centers_mm": plan.stations.iter().map(|station| station.center).collect::<Vec<_>>(),
        "flat_rail_lengths_mm": plan.flat_lengths(),
        "bridge_thickness_mm": rail.bridge_thickness_mm,
        "print_chamfer_mm": rail.print_chamfer_mm,
    })
}

pub(super) fn validate(params: Value) -> Result<Value, PluginError> {
    let input: Input = from_value("sweep", params)?;
    let rail = input.rail()?;
    let plan = input.plan([0.0; 3])?;
    Ok(json!({"valid": true, "plan": describe(&plan, rail, &input)}))
}

pub(super) fn generate(params: Value) -> Result<Value, PluginError> {
    let input: Input = from_value("sweep", params)?;
    let rail = input.rail()?;
    let (label, x) = next_location("Y-Zipper sweep")?;
    // Presets can extend back around their axis. Leave room on that side in a
    // closed layout. A picked sketch uses its actual world position.
    let preset_x = match (input.sweep.layout, input.sweep.path_kind) {
        (Layout::Closed, PathKind::Bend | PathKind::Coil) => {
            x + input.sweep.radius_mm.abs().min(300.0) + HALF_WIDTH
        }
        _ => x,
    };
    let plan = input.plan([preset_x, 0.0, ROD_APOTHEM])?;
    let bodies = std::array::from_fn(|side| format!("{label} rail {}", side + 1));
    control::progress(0.05, "Building the wave teeth");
    match input.sweep.layout {
        Layout::Flat => build_flat(&label, &bodies, x, &plan, rail)?,
        Layout::Closed => build_closed(&label, &bodies, x, &plan, rail)?,
    }
    let measurement = checked_bodies(&bodies)?;
    let all = host("inspect.measure", json!({}))?;
    let generated = all["bodies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|part| {
            part["name"].as_str().is_some_and(|name| {
                name.starts_with(&label) && name.as_bytes().get(label.len()) == Some(&b' ')
            })
        })
        .count();
    if generated != 3 {
        return Err(invalid(
            "path",
            "A bridge did not join every tooth on its rail. Increase the radius or reduce the twist.",
        ));
    }
    control::progress(0.9, "Checking the three rails");
    if input.sweep.layout == Layout::Closed {
        let fit = host("inspect.interference", json!({"bodies": bodies}))?;
        if fit["count"].as_u64() != Some(0)
            || fit["pairs_not_checked"].as_u64().is_some_and(|n| n > 0)
        {
            return Err(invalid(
                "path",
                "The completed rails interfere on this path. Increase the radius or reduce the twist.",
            ));
        }
    }
    Ok(json!({"plan": describe(&plan, rail, &input), "bodies": bodies, "measurement": measurement}))
}

fn tooth_name(label: &str, side: usize, station: usize) -> String {
    format!("{label} side {} tooth {}", side + 1, station + 1)
}

fn tooth_names(label: &str, side: usize, count: usize) -> Vec<String> {
    (0..count)
        .map(|station| tooth_name(label, side, station))
        .collect()
}

fn repeat(
    label: &str,
    side: usize,
    count: usize,
    spacing: Value,
    listed: bool,
) -> Result<(), PluginError> {
    let name = tooth_name(label, side, 0);
    let mut args = json!({
        "bodies": [name], "dir1": [1, 0, 0], "count1": count, "body_name_start": 2,
        "body_name_template": format!("{label} side {} tooth {{i}}", side + 1),
        "name": format!("{label} repeat side {}", side + 1)
    });
    if listed {
        args["distance1"] = json!("count_list");
        args["spacing_list1"] = spacing;
    } else {
        args["spacing1"] = spacing;
    }
    feature("solid.pattern.rectangular", args)
}

fn build_flat(
    label: &str,
    bodies: &[String; 3],
    x: f64,
    plan: &SweepPlan,
    rail: RailSettings,
) -> Result<(), PluginError> {
    let y = HALF_WIDTH + 5.0;
    let seed = tooth_name(label, 0, 0);
    build_tooth(&seed, x, y, rail.print_chamfer_mm)?;
    for side in 1..3 {
        let name = tooth_name(label, side, 0);
        feature(
            "solid.move",
            json!({
                "bodies": [seed], "copy": true, "body_name": name,
                "translate": [0.0, side as f64 * ROW_SPACING, 0.0], "name": name
            }),
        )?;
    }
    for (side, body) in bodies.iter().enumerate() {
        check_cancelled()?;
        control::progress(
            0.25 + 0.18 * side as f32,
            "Developing the rails for printing",
        );
        let centers = &plan.flat_centers[side];
        let spacings: Vec<_> = centers.windows(2).map(|pair| pair[1] - pair[0]).collect();
        repeat(label, side, centers.len(), json!(spacings), true)?;
        let first = centers[0] - 0.9;
        let last = centers.last().unwrap() + 0.9;
        box_feature(
            &format!("{body} developed flexible bridge"),
            [
                x + first,
                y + side as f64 * ROW_SPACING - BRIDGE_WIDTH / 2.0,
                0.0,
            ],
            [last - first, BRIDGE_WIDTH, rail.bridge_thickness_mm],
            "new",
            body,
        )?;
        join_teeth(body, tooth_names(label, side, centers.len()))?;
    }
    Ok(())
}

fn build_closed(
    label: &str,
    bodies: &[String; 3],
    x: f64,
    plan: &SweepPlan,
    rail: RailSettings,
) -> Result<(), PluginError> {
    const STAGING_PITCH: f64 = 20.0;
    let seed = tooth_name(label, 0, 0);
    build_tooth(&seed, x, 0.0, rail.print_chamfer_mm)?;
    feature(
        "solid.pattern.circular",
        json!({
            "bodies": [seed], "axis": {"origin": [x, 0, ROD_APOTHEM], "dir": [1, 0, 0]},
            "count": 3, "angle": 360, "body_name_start": 2,
            "body_name_template": format!("{label} side {{i}} tooth 1"),
            "name": format!("{label} three mating tooth seats")
        }),
    )?;
    for side in 0..3 {
        repeat(
            label,
            side,
            plan.stations.len(),
            json!(STAGING_PITCH),
            false,
        )?;
    }
    for (i, frame) in plan.stations.iter().enumerate() {
        check_cancelled()?;
        let old_center = [
            x + TOOTH_CENTER + i as f64 * STAGING_PITCH,
            0.0,
            ROD_APOTHEM,
        ];
        let names = std::array::from_fn::<_, 3, _>(|side| tooth_name(label, side, i));
        feature(
            "solid.move",
            json!({
                "bodies": names, "matrix": station_matrix(*frame, old_center),
                "name": format!("{label} place tooth station {}", i + 1)
            }),
        )?;
    }

    for (side, body) in bodies.iter().enumerate() {
        check_cancelled()?;
        control::progress(0.35 + 0.15 * side as f32, "Sweeping the flexible bridges");
        let mut sections = Vec::with_capacity(plan.stations.len());
        for (i, station) in plan.stations.iter().enumerate() {
            let frame = station.rail(side);
            let plane = Plane {
                origin: frame.rail_base(),
                along: frame.across,
                across: frame.inward,
                depth_sign: 1.0,
            };
            // Seat the bent bridge slightly inside the teeth. A ribbon flush
            // with their curved bed edges introduces coincident trim faces.
            let edge = BRIDGE_WIDTH / 2.0 - 0.15;
            let seat = 0.12;
            let top = seat + rail.bridge_thickness_mm;
            let points = [[-edge, seat], [edge, seat], [edge, top], [-edge, top]];
            let name = format!("{body} bridge section {}", i + 1);
            let sketch = profile(&plane, &name, points, None)?;
            sections.push(json!({"sketch": sketch}));
        }
        feature(
            "solid.loft",
            json!({
                "sections": sections, "operation": "new", "body_name": body,
                "name": format!("{body} swept flexible bridge")
            }),
        )?;
        join_teeth(body, tooth_names(label, side, plan.stations.len()))?;
    }
    Ok(())
}

fn station_matrix(frame: Frame, old_center: Point) -> [[f64; 4]; 3] {
    std::array::from_fn(|i| {
        let [tx, ty, tz] = [frame.tangent[i], frame.across[i], frame.inward[i]];
        let moved = tx * old_center[0] + ty * old_center[1] + tz * old_center[2];
        [tx, ty, tz, frame.center[i] - moved]
    })
}

fn check_cancelled() -> Result<(), PluginError> {
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    Ok(())
}

fn sketch_path(picks: &[SketchPick]) -> Result<(Vec<Point>, Point), PluginError> {
    let first = picks
        .first()
        .ok_or_else(|| invalid("path_curves", "Select one or more sketch lines or arcs."))?;
    if picks
        .iter()
        .any(|pick| pick.kind != "external_sketch_curve" || pick.sketch != first.sketch)
    {
        return Err(invalid(
            "path_curves",
            "Select curves from one planar sketch.",
        ));
    }
    let sketch = host("sketch.inspect", json!({"sketch": first.sketch}))?;
    let curves = sketch["curves"]
        .as_array()
        .ok_or_else(|| invalid("path_curves", "Could not read the selected sketch."))?;
    let origin: Point = from_value("sketch origin", sketch["world_plane"]["origin"].clone())?;
    let x: Point = from_value("sketch X", sketch["world_plane"]["x_dir"].clone())?;
    let y: Point = from_value("sketch Y", sketch["world_plane"]["y_dir"].clone())?;
    let to_world = |[u, v]: [f64; 2]| add(origin, add(scale(x, u), scale(y, v)));
    let mut pieces = Vec::with_capacity(picks.len());
    for pick in picks {
        let curve = curves
            .iter()
            .find(|c| c["id"].as_str() == Some(pick.id.as_str()))
            .ok_or_else(|| {
                invalid(
                    "path_curves",
                    format!("Sketch curve {} could not be found.", pick.id),
                )
            })?;
        pieces.push(curve_points(curve, to_world)?);
    }

    // SolidCraft supplies picks in order. Reverse pieces when their start/end
    // direction is opposite to the direction in which the chain was picked.
    let mut points = pieces.remove(0);
    if let Some(next) = pieces.first() {
        let nearest = |p| norm(sub(p, next[0])).min(norm(sub(p, *next.last().unwrap())));
        if nearest(points[0]) < nearest(*points.last().unwrap()) {
            points.reverse();
        }
    }
    for mut piece in pieces {
        let previous = *points.last().unwrap();
        if norm(sub(previous, *piece.last().unwrap())) < norm(sub(previous, piece[0])) {
            piece.reverse();
        }
        if norm(sub(previous, piece[0])) > 0.02 {
            return Err(invalid(
                "path_curves",
                "Pick connected lines and arcs in travel order.",
            ));
        }
        points.extend(piece.into_iter().skip(1));
    }
    let up = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    Ok((points, up))
}

fn curve_points(
    curve: &Value,
    to_world: impl Fn([f64; 2]) -> Point,
) -> Result<Vec<Point>, PluginError> {
    use std::f64::consts::TAU;
    let kind = curve["type"].as_str();
    if !matches!(kind, Some("line" | "arc")) {
        return Err(invalid(
            "path_curves",
            "This generator accepts planar lines and circular arcs.",
        ));
    }
    let start: [f64; 2] = from_value("curve start", curve["start_at"].clone())?;
    let end: [f64; 2] = from_value("curve end", curve["end_at"].clone())?;
    if kind == Some("line") {
        return Ok(vec![to_world(start), to_world(end)]);
    }
    let [cx, cy]: [f64; 2] = from_value("arc center", curve["center_at"].clone())?;
    let radius: f64 = from_value("arc radius", curve["radius"].clone())?;
    let angle = |[x, y]: [f64; 2]| (y - cy).atan2(x - cx);
    let a0 = angle(start);
    let span = (angle(end) - a0).rem_euclid(TAU);
    let length = radius * span;
    if !(0.001..=560.0).contains(&length) {
        return Err(invalid(
            "path_curves",
            "Use an open arc within the supported path length.",
        ));
    }
    Ok(sample_points(length, |ratio| {
        let a = a0 + span * ratio;
        to_world([cx + radius * a.cos(), cy + radius * a.sin()])
    }))
}
