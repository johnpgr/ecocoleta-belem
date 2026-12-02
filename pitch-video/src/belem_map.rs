//! The streets of central Belém from OpenStreetMap (© OpenStreetMap contributors, ODbL).
//!
//! `data/belem-roads.osm.json` is an Overpass API answer, saved as downloaded on
//! 2026-12-01: every way tagged `highway` = trunk, primary, secondary, tertiary,
//! residential or unclassified inside latitude -1.48 to -1.43 and longitude -48.51 to
//! -48.465, with its geometry. It is parsed once, on first use, and projected into
//! "map pixels": the frame's own pixels when the map camera is at zoom 1.
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct OverpassAnswer {
    elements: Vec<OverpassWay>,
}

#[derive(Deserialize)]
struct OverpassWay {
    tags: WayTags,
    geometry: Vec<Coordinate>,
}

#[derive(Deserialize)]
struct WayTags {
    highway: String,
}

#[derive(Deserialize)]
struct Coordinate {
    lat: f64,
    lon: f64,
}

pub struct Road {
    /// Trunk, primary and secondary roads: the avenues a viewer recognises.
    pub major: bool,
    pub d: String,
    pub length: f32,
    /// Distance from the focus street, for draw-on order (the map grows from the focus).
    pub distance: f32,
    /// The middle point of the way, where s04 places a household's bag.
    pub midpoint: (f32, f32),
}

pub struct BelemMap {
    pub roads: Vec<Road>,
    /// Midpoint of the residential street the camera pushes in on.
    pub focus: (f32, f32),
    /// Index in `roads` of that street.
    pub focus_road: usize,
    pub max_distance: f32,
}

const CENTER_LATITUDE: f64 = -1.455;
const CENTER_LONGITUDE: f64 = -48.4875;
/// Fits the 0.05° of latitude of the data into the 1080 px frame height. At this
/// latitude a degree of longitude and one of latitude differ by under 0.04 %, so one
/// scale keeps the real shape of the city.
const PIXELS_PER_DEGREE: f64 = 21_000.0;

/// The street the scene stands for: a residential street between Nazaré and Batista
/// Campos. It is an example street, not anyone's address.
const FOCUS_LATITUDE: f64 = -1.4515;
const FOCUS_LONGITUDE: f64 = -48.4840;

pub fn project(latitude: f64, longitude: f64) -> (f32, f32) {
    let x = 960.0 + (longitude - CENTER_LONGITUDE) * PIXELS_PER_DEGREE;
    let y = 540.0 - (latitude - CENTER_LATITUDE) * PIXELS_PER_DEGREE;
    (x as f32, y as f32)
}

pub static BELEM: LazyLock<BelemMap> = LazyLock::new(|| {
    let answer: OverpassAnswer = match serde_json::from_str(include_str!("../data/belem-roads.osm.json")) {
        Ok(answer) => answer,
        Err(error) => {
            eprintln!("belem-roads.osm.json: {error}");
            OverpassAnswer { elements: Vec::new() }
        }
    };
    let focus_target = project(FOCUS_LATITUDE, FOCUS_LONGITUDE);

    let projected: Vec<(bool, bool, Vec<(f32, f32)>)> = answer
        .elements
        .iter()
        .map(|way| {
            let major = matches!(way.tags.highway.as_str(), "trunk" | "primary" | "secondary");
            let residential = way.tags.highway == "residential";
            let points = way.geometry.iter().map(|c| project(c.lat, c.lon)).collect();
            (major, residential, points)
        })
        .collect();

    let midpoint = |points: &[(f32, f32)]| points[points.len() / 2];
    let focus_road = projected
        .iter()
        .enumerate()
        .filter(|(_, (_, residential, points))| *residential && points.len() >= 2)
        .min_by(|(_, (_, _, a)), (_, (_, _, b))| {
            let da = distance(midpoint(a), focus_target);
            let db = distance(midpoint(b), focus_target);
            da.total_cmp(&db)
        })
        .map_or(0, |(index, _)| index);
    let focus = projected.get(focus_road).map_or(focus_target, |(_, _, points)| midpoint(points));

    let roads: Vec<Road> = projected
        .iter()
        .map(|(major, _, points)| {
            let mut d = String::new();
            for (step, (x, y)) in points.iter().enumerate() {
                d.push_str(&format!("{}{x:.1} {y:.1}", if step == 0 { "M" } else { " L" }));
            }
            // A dash slightly longer than the line, so the draw-on always ends complete.
            let length = points.windows(2).map(|pair| distance(pair[0], pair[1])).sum::<f32>() + 2.0;
            let distance = points.iter().map(|&p| distance(p, focus)).fold(f32::MAX, f32::min);
            Road { major: *major, d, length, distance, midpoint: midpoint(points) }
        })
        .collect();
    let max_distance = roads.iter().map(|road| road.distance).fold(1.0, f32::max);
    BelemMap { roads, focus, focus_road, max_distance }
});

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
