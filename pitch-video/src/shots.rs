//! One drawing function per storyboard scene (`storyboard.yaml`). Times inside each
//! function count from the scene's planned start; `lib.rs` hides the cross-fade lead.
use crate::belem_map::{BELEM, BelemMap, Road, project as project_map};
use crate::draw::*;
use crate::sound::*;
use crate::style::*;
use fframes::{BreakLinesOpts, FFramesContext, FFramesSyncedVideoFrame, FontQuery, Frame, Svgr, SyncVideoFrameInput, TextAlign};
use std::f32::consts::PI;

const DAYS: [&str; 7] = ["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"];

/// Camera zoom of the street close-up that s01 ends on and s02 and s04 start from.
const MAP_ZOOM: f32 = 5.5;
/// Where the focus street sits on screen in the close-up: left of centre, so text fits
/// on the right.
const FOCUS_SCREEN: (f32, f32) = (600.0, 560.0);
const OSM_CREDIT: &str = "Mapa: © colaboradores do OpenStreetMap";

/// A view of the street map: the map point `center` sits at the screen point `screen`,
/// magnified `zoom` times.
#[derive(Clone, Copy)]
struct MapCamera {
    zoom: f32,
    center: (f32, f32),
    screen: (f32, f32),
}

impl MapCamera {
    fn to_screen(self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.screen.0 + self.zoom * (x - self.center.0), self.screen.1 + self.zoom * (y - self.center.1))
    }
}

/// The camera on the focus street at `zoom`. Between zoom 1 (the whole map, unmoved) and
/// `MAP_ZOOM`, it carries the focus street to `FOCUS_SCREEN` in step with the zoom.
fn street_camera(zoom: f32) -> MapCamera {
    let focus = BELEM.focus;
    let travel = (zoom - 1.0) / (MAP_ZOOM - 1.0);
    MapCamera {
        zoom,
        center: focus,
        screen: (focus.0 + (FOCUS_SCREEN.0 - focus.0) * travel, focus.1 + (FOCUS_SCREEN.1 - focus.1) * travel),
    }
}

/// Zoom of the whole-city view that s04 ends on and s05 and s06 start from.
const CITY_ZOOM: f32 = 1.25;
/// One street in this many gets a household dot in s04 and s05: about a hundred dots.
const HOUSEHOLD_SAMPLE: usize = 19;

/// The streets that get a household dot: a regular sample of the minor streets, not data.
fn household_streets() -> impl Iterator<Item = &'static Road> {
    let map: &'static BelemMap = &BELEM;
    map.roads
        .iter()
        .enumerate()
        .filter(move |&(index, road)| !road.major && index % HOUSEHOLD_SAMPLE == 0 && index != map.focus_road)
        .map(|(_, road)| road)
}

/// Belém's streets under `camera`. Each road draws itself on at a moment
/// set by its distance from the focus street, so from `t` = 2.5 s on the map is complete.
/// `highlight` (0 to 1) draws the focus street on in green.
fn belem_streets(t: f32, camera: MapCamera, highlight: f32) -> Svgr<'static> {
    let map = &*BELEM;
    let zoom = camera.zoom;
    let transform = format!(
        "translate({} {}) scale({zoom}) translate({} {})",
        camera.screen.0, camera.screen.1, -camera.center.0, -camera.center.1
    );
    let roads = |major: bool| -> Vec<Svgr<'static>> {
        map.roads
            .iter()
            .filter(|road| road.major == major)
            .map(|road| {
                let delay = 0.15 + 2.3 * road.distance / map.max_distance;
                let offset = road.length * (1.0 - linear(t, delay, 0.7));
                fframes::svgr!(<path d={road.d.as_str()} stroke-dasharray={road.length} stroke-dashoffset={offset} />)
            })
            .collect()
    };
    let minor_roads = roads(false);
    let major_roads = roads(true);
    let focus_road = map
        .roads
        .get(map.focus_road)
        .map(|road| {
            let offset = road.length * (1.0 - highlight);
            fframes::svgr!(<path d={road.d.as_str()} stroke={GREEN_600} stroke-width={10.0 / zoom}
                stroke-dasharray={road.length} stroke-dashoffset={offset} />)
        })
        .unwrap_or_else(Svgr::empty);
    fframes::svgr!(<g transform={transform} fill="none" stroke-linecap="round" stroke-linejoin="round">
        <g stroke={MAP_MINOR} stroke-width={2.0 / zoom.sqrt()}>{minor_roads}</g>
        <g stroke={MAP_MAJOR} stroke-width={3.6 / zoom.sqrt()}>{major_roads}</g>
        {focus_road}
    </g>)
}

/// The garbage bag as flat shapes in the app's greens, standing on the ground at (0, 120):
/// a lit left side, a shaded right side, two folds, the gathered neck and the knot.
/// About 260 px tall at scale 1.
fn garbage_bag() -> Svgr<'static> {
    fframes::svgr!(<g>
        <ellipse cx="0" cy="122" rx="96" ry="12" fill="#0f172a" opacity="0.12" />
        <path d="M-20 -70 C-52 -60 -96 -20 -104 40 C-110 86 -100 112 -62 118 L62 118 C100 112 110 86 104 40 C96 -20 52 -60 20 -70 Z" fill="#16a34a" />
        <path d="M20 -70 C52 -60 96 -20 104 40 C110 86 100 112 62 118 L22 118 C54 108 68 80 66 40 C62 -8 46 -44 20 -70 Z" fill="#15803d" />
        <path d="M-80 4 C-90 34 -88 66 -74 94" stroke="#4ade80" stroke-width="12" stroke-linecap="round" fill="none" opacity="0.7" />
        <path d="M-12 -64 C-38 -30 -54 10 -60 52 M2 -64 C0 -20 -4 30 -8 74 M14 -64 C36 -36 48 -4 54 34" stroke="#14532d" stroke-width="5" stroke-linecap="round" fill="none" opacity="0.3" />
        <path d="M-24 -70 L24 -70 L15 -90 L-15 -90 Z" fill="#14532d" />
        <path d="M-6 -88 C-26 -100 -54 -126 -46 -138 C-36 -146 -16 -120 -2 -92 Z" fill="#15803d" />
        <path d="M6 -88 C24 -104 50 -132 44 -142 C34 -150 14 -122 2 -92 Z" fill="#166534" />
    </g>)
}

/// The bag's small sway on its card, so a hold never looks frozen. `t` counts from the
/// moment the bag landed in s01; s02 continues the same clock (s01 lasts 7.5 s).
fn bag_sway(t: f32) -> f32 {
    1.4 * (2.0 * PI * t / 2.6).sin() * linear(t, 0.45, 0.8)
}

/// One line of words that rise into place one after another from `start`.
fn rising_line<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    words: &'static [&'static str],
    (x, y): (f32, f32),
    weight: u16,
    fill: &'static str,
    start: f32,
) -> Svgr<'a> {
    const SIZE: usize = 100;
    let query = FontQuery { family: DISPLAY, size: SIZE, weight, ..Default::default() };
    let space = frame.text_width(ctx, query.clone(), " ").unwrap_or(SIZE / 4) as f32;
    let mut offset = 0.0;
    let mut placed = Vec::with_capacity(words.len());
    for (index, word) in words.iter().enumerate() {
        let word_start = start + 0.11 * index as f32;
        let rise = tween(frame, &EASE_OUT, word_start, 28.0, 0.0);
        let opacity = tween(frame, &EASE_OUT, word_start, 0.0, 1.0);
        placed.push(fframes::svgr!(<text x={x + offset} y={y + rise} opacity={opacity} font-family={DISPLAY}
            font-weight={weight} font-size={SIZE} fill={fill}>{*word}</text>));
        offset += frame.text_width(ctx, query.clone(), word).unwrap_or(0) as f32 + space;
    }
    fframes::svgr!(<g>{placed}</g>)
}

/// Belém's real street map draws itself outward from one residential street, the camera
/// pushes in on that street, and a white card with the garbage bag lands on it: the bag on
/// the sidewalk is the subject, the city is where it happens.
/// The camera starts its 1.6 s dive toward the street.
const S01_ZOOM_START: f32 = 2.9;
/// The bag drops onto the card just after the card lands.
const S01_BAG_DROP: f32 = 4.55;
pub const S01_SFX: &[Cue] = &[
    Cue { effect: STREET_AMBIENCE, at: 0.0, pan: 0.0 },
    Cue { effect: AIR_SWELL, at: S01_ZOOM_START + 0.8, pan: 0.0 },
    Cue { effect: BAG_DROP, at: S01_BAG_DROP + SNAPPY_LANDING, pan: -0.25 },
];

pub fn s01_hook<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let zoom = tween(frame, &EASE_IN_OUT_LONG, S01_ZOOM_START, 1.0, MAP_ZOOM);
    // The street turns green on "na sua rua" (voice at 0.5 s, "na" at 3.27 s of the clip).
    let streets = belem_streets(t, street_camera(zoom), linear(t, 3.75, 0.6));

    // Out in the water, west of the shore of Cidade Velha and Reduto.
    let (bay_x, bay_y) = street_camera(zoom).to_screen(project_map(-1.4560, -48.5175));
    let city_label = linear(t, 0.6, 0.6) * (1.0 - linear(t, S01_ZOOM_START, 0.5));
    let bay_label = linear(t, 1.2, 0.6) * (1.0 - linear(t, 2.7, 0.4));

    let card_scale = tween(frame, &SPRING_SOFT, 4.3, 0.0, 1.0);
    let bag_drop = tween(frame, &SPRING_SNAPPY, S01_BAG_DROP, -60.0, 0.0);
    let bag_opacity = linear(t, S01_BAG_DROP, 0.15);
    let bag_transform = format!(
        "translate({} {}) rotate({} 0 120) scale(1.05)",
        FOCUS_SCREEN.0,
        FOCUS_SCREEN.1 - 10.0 + bag_drop,
        bag_sway(t - S01_BAG_DROP)
    );
    let veil = linear(t, 4.4, 0.6);
    let first_line = rising_line(frame, ctx, &["Que", "dia", "passa?"], (1130.0, 520.0), 700, INK, 5.1);
    let second_line = rising_line(frame, ctx, &["E", "a", "que", "horas?"], (1130.0, 645.0), 500, GREEN_700, 5.9);

    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {streets}
        <text x={bay_x} y={bay_y} text-anchor="middle" font-family={TEXT} font-weight="500" font-size={22.0 * zoom}
            letter-spacing={5.0 * zoom} fill={MAP_MAJOR} opacity={bay_label}>"BAÍA DO GUAJARÁ"</text>
        <text x="120" y="150" font-family={DISPLAY} font-weight="700" font-size="60" fill={INK}
            opacity={city_label}>"Belém, Pará"</text>
        <rect x="960" y="0" width="960" height="1080" fill="url(#map-veil)" opacity={veil} />
        <g transform={format!("translate({} {}) scale({card_scale}) rotate(-3)", FOCUS_SCREEN.0, FOCUS_SCREEN.1)}>
            <rect x="-180" y="-180" width="360" height="360" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
        </g>
        <g transform={bag_transform} opacity={bag_opacity}>{garbage_bag()}</g>
        {first_line}
        {second_line}
        <text x="1860" y="1040" text-anchor="end" font-family={TEXT} font-weight="400" font-size="20" fill={MAP_MAJOR}>
            {OSM_CREDIT}</text>
    </g>)
}

/// The clock readings of s02's day on the sidewalk, one per hour. They are illustrative
/// (the screen says so), not a measured schedule.
const SIDEWALK_HOURS: [&str; 7] = ["06:00", "07:00", "08:00", "09:00", "10:00", "11:00", "12:00"];

/// The voice starts at 0.3 s; "Ou o saco fica..." begins 4.26 s into the clip, and the
/// change to indoors lands just before it.
const S02_CUT: f32 = 4.45;
/// When the first hour turns and the gap between the turns: the last turn lands on
/// "passa horas ali" (2.57 s to 3.56 s of the clip).
const S02_FIRST_TICK: f32 = 0.6;
const S02_TICK: f32 = 0.55;
/// The calendar page turns on "dia".
const S02_PAGE_TURN: f32 = S02_CUT + 1.1;
pub const S02_SFX: &[Cue] = &[
    Cue { effect: CLOCK_TICK, at: S02_FIRST_TICK, pan: 0.3 },
    Cue { effect: CLOCK_TICK, at: S02_FIRST_TICK + S02_TICK, pan: 0.3 },
    Cue { effect: CLOCK_TICK, at: S02_FIRST_TICK + 2.0 * S02_TICK, pan: 0.3 },
    Cue { effect: CLOCK_TICK, at: S02_FIRST_TICK + 3.0 * S02_TICK, pan: 0.3 },
    Cue { effect: CLOCK_TICK, at: S02_FIRST_TICK + 4.0 * S02_TICK, pan: 0.3 },
    Cue { effect: CLOCK_TICK, at: S02_FIRST_TICK + 5.0 * S02_TICK, pan: 0.3 },
    // The 0.6 s turn is fastest at its middle.
    Cue { effect: PAGE_FLIP, at: S02_PAGE_TURN + 0.3, pan: 0.25 },
];

/// The same street and card as the end of s01. A white panel on the right runs the clock
/// from 06:00 to 12:00 while the bag sags on the sidewalk. Then the map gives way to plain
/// white: the bag is back indoors next to the door, and a calendar turns from TER to QUA.
pub fn s02_schedule_problem<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const TRACK_LEFT: f32 = 1170.0;
    const TRACK_WIDTH: f32 = 500.0;
    let t = frame.seconds();

    let indoors = tween(frame, &EASE_IN_OUT, S02_CUT - 0.3, 0.0, 1.0);
    let streets = if indoors < 1.0 { belem_streets(10.0, street_camera(MAP_ZOOM), 1.0) } else { Svgr::empty() };

    // Hours on the sidewalk: the bag slowly slumps, wider and lower, from the first tick.
    let slump = linear(t, S02_FIRST_TICK - S02_TICK, 6.0 * S02_TICK) * (1.0 - indoors);
    let bag_shift = tween(frame, &SPRING_SOFT, S02_CUT - 0.1, 0.0, 58.0);
    let bag_transform = format!(
        "translate({} {}) rotate({} 0 120) translate(0 120) scale({} {}) translate(0 -120)",
        FOCUS_SCREEN.0 + bag_shift,
        FOCUS_SCREEN.1 - 10.0,
        bag_sway(t + 7.5 - S01_BAG_DROP),
        1.05 + 0.04 * slump,
        1.05 - 0.06 * slump
    );

    let panel_in = tween(frame, &EASE_OUT, 0.15, 0.0, 1.0);
    let panel_rise = tween(frame, &EASE_OUT, 0.15, 40.0, 0.0) - 40.0 * indoors;
    let hours: Vec<Svgr<'static>> = SIDEWALK_HOURS
        .iter()
        .enumerate()
        .map(|(index, &hour)| {
            let enter = S02_FIRST_TICK + S02_TICK * (index as f32 - 1.0);
            let leave = enter + S02_TICK;
            let (enter_rise, enter_opacity) = if index == 0 {
                (0.0, 1.0)
            } else {
                (tween(frame, &EASE_OUT, enter, 150.0, 0.0), tween(frame, &EASE_OUT, enter, 0.0, 1.0))
            };
            let (leave_rise, leave_opacity) = if index + 1 == SIDEWALK_HOURS.len() {
                (0.0, 1.0)
            } else {
                (tween(frame, &EASE_OUT, leave, 0.0, -150.0), tween(frame, &EASE_OUT, leave, 1.0, 0.0))
            };
            fframes::svgr!(<text x={TRACK_LEFT} y={590.0 + enter_rise + leave_rise} opacity={enter_opacity * leave_opacity}
                font-family={DISPLAY} font-weight="700" font-size="150" fill={INK}>{hour}</text>)
        })
        .collect();
    let elapsed = linear(t, S02_FIRST_TICK - S02_TICK, 6.0 * S02_TICK);
    let knob_x = TRACK_LEFT + TRACK_WIDTH * elapsed;

    // Indoors, the next day.
    let calendar_in = tween(frame, &SPRING_SOFT, S02_CUT + 0.1, 60.0, 0.0);
    let calendar_opacity = tween(frame, &EASE_OUT, S02_CUT + 0.1, 0.0, 1.0);
    // The page turns on "mais um dia" (5.14 s to 5.77 s of the clip).
    let page_turn = tween(frame, &EASE_IN_OUT, S02_PAGE_TURN, 1.0, 0.0);
    let old_page = (page_turn * 4.0).min(1.0);
    let extra_day = rising_line(frame, ctx, &["+1", "dia", "em", "casa"], (1180.0, 870.0), 700, GREEN_700, S02_CUT + 1.85);

    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {streets}
        <rect x="960" y="0" width="960" height="1080" fill="url(#map-veil)" />
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} opacity={indoors} />
        <g transform={format!("translate({} {}) rotate(-3)", FOCUS_SCREEN.0, FOCUS_SCREEN.1)}>
            <rect x="-180" y="-180" width="360" height="360" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
            <g opacity={indoors}>
                <path d="M-180 120 H180" stroke="#e5e7eb" stroke-width="4" />
                <rect x="-150" y="-150" width="130" height="270" rx="10" fill="#e5e7eb" />
                <rect x="-132" y="-130" width="94" height="96" rx="6" fill="#d1d5db" />
                <rect x="-132" y="-12" width="94" height="108" rx="6" fill="#d1d5db" />
                <circle cx="-36" cy="-20" r="8" fill={GREEN_600} />
            </g>
        </g>
        <g transform={bag_transform}>{garbage_bag()}</g>

        <g transform={format!("translate(0 {panel_rise})")} opacity={panel_in * (1.0 - indoors)}>
            <rect x="1110" y="330" width="620" height="420" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
            <text x={TRACK_LEFT} y="410" font-family={DISPLAY} font-weight="600" font-size="36" fill={MUTED}>"Saco na calçada"</text>
            <clipPath id="s02-hours">
                <rect x={TRACK_LEFT - 10.0} y="440" width="560" height="180" />
            </clipPath>
            <g clip-path="url(#s02-hours)">{hours}</g>
            <rect x={TRACK_LEFT} y="650" width={TRACK_WIDTH} height="14" rx="7" fill="#e5e7eb" />
            <rect x={TRACK_LEFT} y="650" width={TRACK_WIDTH * elapsed + 0.1} height="14" rx="7" fill={GREEN_600} />
            <circle cx={knob_x} cy="657" r="15" fill={GREEN_600} stroke="#ffffff" stroke-width="5" />
            <text x={TRACK_LEFT} y="708" font-family={TEXT} font-weight="500" font-size="24" fill={MUTED}>"06h"</text>
            <text x={TRACK_LEFT + TRACK_WIDTH} y="708" text-anchor="end" font-family={TEXT} font-weight="500" font-size="24" fill={MUTED}>"12h"</text>
            <text x="1730" y="800" text-anchor="end" font-family={TEXT} font-weight="400" font-size="22" fill={MAP_MAJOR}>"horários ilustrativos"</text>
        </g>

        <g transform={format!("translate(1180 {})", 300.0 + calendar_in)} opacity={calendar_opacity}>
            <rect x="0" y="0" width="440" height="420" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
            <text x="220" y="330" text-anchor="middle" font-family={DISPLAY} font-weight="800" font-size="170" fill={INK}>"QUA"</text>
            <g transform={format!("translate(0 110) scale(1 {}) translate(0 -110)", page_turn.max(0.01))} opacity={old_page}>
                <rect x="0" y="110" width="440" height="300" fill="#ffffff" />
                <text x="220" y="330" text-anchor="middle" font-family={DISPLAY} font-weight="800" font-size="170" fill={MAP_MAJOR}>"TER"</text>
            </g>
            <path d="M0 32 A32 32 0 0 1 32 0 H408 A32 32 0 0 1 440 32 V110 H0 Z" fill={GREEN_600} />
            <rect x="112" y="-22" width="18" height="58" rx="9" fill={GREEN_900} />
            <rect x="310" y="-22" width="18" height="58" rx="9" fill={GREEN_900} />
        </g>
        {extra_day}

        <text x="1860" y="1040" text-anchor="end" font-family={TEXT} font-weight="400" font-size="20" fill={MAP_MAJOR}
            opacity={1.0 - indoors}>{OSM_CREDIT}</text>
    </g>)
}

/// A battery as flat shapes, standing on the ground at (0, 100).
fn flat_battery() -> Svgr<'static> {
    fframes::svgr!(<g>
        <ellipse cx="0" cy="102" rx="66" ry="10" fill="#0f172a" opacity="0.12" />
        <rect x="-18" y="-118" width="36" height="26" rx="6" fill="#9ca3ab" />
        <rect x="-50" y="-100" width="100" height="200" rx="18" fill="#1f2937" />
        <path d="M-50 -82 A18 18 0 0 1 -32 -100 H32 A18 18 0 0 1 50 -82 V-30 H-50 Z" fill="#f59e0b" />
        <rect x="20" y="-100" width="30" height="200" rx="14" fill="#0f172a" opacity="0.25" />
        <path d="M-12 28 H12 M0 16 V40" stroke="#f59e0b" stroke-width="7" stroke-linecap="round" />
    </g>)
}

/// A light bulb as flat shapes, standing on the ground at (0, 100).
fn flat_bulb() -> Svgr<'static> {
    fframes::svgr!(<g>
        <ellipse cx="0" cy="102" rx="50" ry="9" fill="#0f172a" opacity="0.12" />
        <circle cx="0" cy="-48" r="74" fill="#fde68a" />
        <path d="M30 -112 A74 74 0 0 1 40 14 L30 24 H6 C40 -10 50 -60 30 -112 Z" fill="#fcd34d" />
        <path d="M-44 -66 A48 48 0 0 1 -14 -100" stroke="#fffbeb" stroke-width="12" stroke-linecap="round" fill="none" />
        <path d="M-34 14 H34 L28 40 H-28 Z" fill="#fcd34d" />
        <rect x="-30" y="40" width="60" height="44" rx="8" fill="#9ca3ab" />
        <path d="M-30 54 H30 M-30 70 H30" stroke="#6b7280" stroke-width="5" />
        <path d="M-16 84 H16 L8 98 H-8 Z" fill="#4b5563" />
    </g>)
}

/// A bottle of cooking oil as flat shapes, standing on the ground at (0, 100).
fn flat_oil_bottle() -> Svgr<'static> {
    fframes::svgr!(<g>
        <ellipse cx="0" cy="102" rx="66" ry="10" fill="#0f172a" opacity="0.12" />
        <rect x="-20" y="-128" width="40" height="26" rx="6" fill={GREEN_800} />
        <path d="M-16 -104 H16 V-84 C50 -68 58 -44 58 -18 V84 C58 94 50 100 40 100 H-40 C-50 100 -58 94 -58 84 V-18 C-58 -44 -50 -68 -16 -84 Z" fill="#fbbf24" />
        <path d="M16 -84 C50 -68 58 -44 58 -18 V84 C58 94 50 100 40 100 H22 C34 96 38 88 38 78 V-18 C38 -44 30 -66 16 -84 Z" fill="#f59e0b" />
        <rect x="-58" y="-6" width="116" height="74" fill="#ffffff" opacity="0.9" />
        <path d="M0 6 C-12 22 -16 32 -16 40 C-16 50 -8 56 0 56 C8 56 16 50 16 40 C16 32 12 22 0 6 Z" fill="#f59e0b" />
    </g>)
}

/// A household bin as flat shapes, standing on the ground at (0, 86).
fn flat_bin() -> Svgr<'static> {
    fframes::svgr!(<g>
        <ellipse cx="0" cy="88" rx="62" ry="9" fill="#0f172a" opacity="0.12" />
        <path d="M-56 -58 H56 L46 86 H-46 Z" fill="#9ca3ab" />
        <path d="M-24 -36 L-20 66 M0 -36 V66 M24 -36 L20 66" stroke="#6b7280" stroke-width="8" stroke-linecap="round" />
        <rect x="-66" y="-80" width="132" height="24" rx="8" fill="#6b7280" />
        <rect x="-20" y="-94" width="40" height="16" rx="6" fill="#6b7280" />
    </g>)
}

/// Each card comes in on its word: "pilha", "lâmpada", "óleo" (voice at 0.3 s).
const S03_CARDS: [f32; 3] = [0.5, 1.2, 2.05];
const S03_BADGE: f32 = 3.5;
const S03_BADGE_STEP: f32 = 0.15;
/// The red ring around the bin starts to draw; the slash follows 0.5 s later.
const S03_RING: f32 = 7.5;
pub const S03_SFX: &[Cue] = &[
    Cue { effect: CARD_POP, at: S03_CARDS[0] + 0.05, pan: -0.25 },
    Cue { effect: CARD_POP, at: S03_CARDS[1] + 0.05, pan: 0.0 },
    Cue { effect: CARD_POP, at: S03_CARDS[2] + 0.05, pan: 0.25 },
    Cue { effect: BADGE_TICK, at: S03_BADGE + 0.1, pan: -0.25 },
    Cue { effect: BADGE_TICK, at: S03_BADGE + S03_BADGE_STEP + 0.1, pan: 0.0 },
    Cue { effect: BADGE_TICK, at: S03_BADGE + 2.0 * S03_BADGE_STEP + 0.1, pan: 0.25 },
    Cue { effect: DENIED, at: S03_RING, pan: 0.3 },
];

/// Three white cards come in as the narration names them: battery, bulb, cooking oil.
/// A "?" pins to each, then the question rises below, next to a household bin that gets
/// crossed out ("sem jogar no lixo comum").
pub fn s03_disposal_problem<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const CARD_Y: f32 = 440.0;
    const BIN: (f32, f32) = (1470.0, 780.0);
    let t = frame.seconds();
    let items: [(f32, f32, &str, Svgr<'static>); 3] = [
        (540.0, -2.0, "Pilha", flat_battery()),
        (960.0, 1.5, "Lâmpada", flat_bulb()),
        (1380.0, -1.5, "Óleo de cozinha", flat_oil_bottle()),
    ];
    let cards: Vec<Svgr<'static>> = items
        .into_iter()
        .enumerate()
        .map(|(index, (x, tilt, label, icon))| {
            let start = S03_CARDS[index];
            let rise = tween(frame, &SPRING_SOFT, start, 90.0, 0.0);
            let opacity = tween(frame, &EASE_OUT, start, 0.0, 1.0);
            let bob = 4.0 * (1.7 * t + 1.3 * index as f32).sin();
            let badge = tween(frame, &SPRING_SNAPPY, S03_BADGE + S03_BADGE_STEP * index as f32, 0.01, 1.0);
            fframes::svgr!(<g transform={format!("translate({x} {}) rotate({tilt})", CARD_Y + rise)} opacity={opacity}>
                <rect x="-180" y="-190" width="360" height="380" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
                <g transform={format!("translate(0 {})", -40.0 + bob)}>{icon}</g>
                <text x="0" y="150" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="38" fill={INK}>{label}</text>
                <g transform={format!("translate(150 -160) scale({badge})")}>
                    <circle r="34" fill={GREEN_600} />
                    <text x="0" y="15" text-anchor="middle" font-family={DISPLAY} font-weight="800" font-size="44" fill="#ffffff">"?"</text>
                </g>
            </g>)
        })
        .collect();

    let question = rising_line(frame, ctx, &["Onde", "entregar", "isso?"], (360.0, 840.0), 700, INK, 5.7);
    // The bin comes in on "sem jogar" and is crossed out on "lixo comum".
    let bin_rise = tween(frame, &SPRING_SOFT, 6.9, 60.0, 0.0);
    let bin_opacity = tween(frame, &EASE_OUT, 6.9, 0.0, 1.0);
    const RING: f32 = 2.0 * PI * 118.0;
    let ring = tween(frame, &EASE_IN_OUT, S03_RING, 0.0, 1.0);
    let slash = tween(frame, &EASE_OUT, S03_RING + 0.5, 0.0, 1.0);

    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {cards}
        {question}
        <g transform={format!("translate({} {})", BIN.0, BIN.1 + bin_rise)} opacity={bin_opacity}>
            {flat_bin()}
            <g transform="rotate(-90)">
                <circle r="118" fill="none" stroke="#dc2626" stroke-width="14"
                    stroke-dasharray={RING} stroke-dashoffset={RING * (1.0 - ring)} />
            </g>
            <path d="M-83 -83 L83 83" stroke="#dc2626" stroke-width="14" stroke-linecap="round"
                stroke-dasharray="236" stroke-dashoffset={236.0 * (1.0 - slash)} />
            <text x="0" y="168" text-anchor="middle" font-family={TEXT} font-weight="600" font-size="28" fill={MUTED}>"lixo comum"</text>
        </g>
    </g>)
}

/// Back on the street of s01. The camera pulls out to the whole city and a green dot pops
/// up on street after street: the same question in house after house. The dots are a
/// regular sample of the map's streets, not data. Who they stand for waits on P1 and P2.
pub fn s04_who_faces_it<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let map = &*BELEM;

    // Exponential in the zoom, so the pull-out feels even from start to end.
    let progress = linear(t, 0.6, 3.6);
    let eased = progress * progress * (3.0 - 2.0 * progress);
    let camera = street_camera(MAP_ZOOM * (CITY_ZOOM / MAP_ZOOM).powf(eased));

    let dots: Vec<Svgr<'static>> = household_streets()
        .map(|road| {
            let start = 1.0 + 4.0 * road.distance / map.max_distance;
            let (x, y) = camera.to_screen(road.midpoint);
            let size = tween(frame, &SPRING_SNAPPY, start, 0.01, 1.0);
            let spread = linear(t, start, 0.7);
            let ring_opacity = 0.6 * (1.0 - spread) * (spread * 10.0).min(1.0);
            fframes::svgr!(<g>
                {ripple(x, y, 10.0 + 34.0 * spread, ring_opacity, GREEN_500)}
                <circle cx={x} cy={y} r={9.0 * size} fill={GREEN_600} stroke={PAPER_COOL} stroke-width={3.0 * size} />
            </g>)
        })
        .collect();
    let (focus_x, focus_y) = camera.to_screen(map.focus);
    let focus_radius = 9.0 + 9.0 * (camera.zoom - CITY_ZOOM) / (MAP_ZOOM - CITY_ZOOM);

    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {belem_streets(10.0, camera, 1.0)}
        {dots}
        <circle cx={focus_x} cy={focus_y} r={focus_radius} fill={GREEN_600} stroke={PAPER_COOL} stroke-width="4" />
        <text x="1860" y="1040" text-anchor="end" font-family={TEXT} font-weight="400" font-size="20" fill={MAP_MAJOR}>
            {OSM_CREDIT}</text>
    </g>)
}

/// When the lockup's pin touches the ground after its drop starts; the name opens then.
const PIN_LANDING: f32 = 0.22;

/// The pin and the name "EcoColeta Belém", centered on the light background. The pin falls
/// from `drop_height` px above at `drop_start`; the name is uncovered just after it lands.
/// Also returns where the centre of the pin's head comes to rest.
fn brand_lockup<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    tip_y: f32,
    drop_start: f32,
    drop_height: f32,
) -> (Svgr<'a>, (f32, f32)) {
    const SIZE: usize = 136;
    const PIN_SCALE: f32 = 2.2;
    const PIN_WIDTH: f32 = 76.0 * PIN_SCALE;
    const GAP: f32 = 52.0;
    let t = frame.seconds();
    let font = FontQuery { family: DISPLAY, size: SIZE, weight: 700, ..Default::default() };
    let first_width = frame.text_width(ctx, font, "EcoColeta").unwrap_or(640) as f32;
    let space = frame.text_width(ctx, font, "EcoColeta ").unwrap_or(680) as f32 - first_width;
    let second_width = frame.text_width(ctx, font, "Belém").unwrap_or(380) as f32;
    let name_width = first_width + space + second_width;
    let left = 960.0 - (PIN_WIDTH + GAP + name_width) / 2.0;
    let pin_x = left + PIN_WIDTH / 2.0;
    let name_x = left + PIN_WIDTH + GAP;
    let baseline = tip_y - 68.0 * PIN_SCALE + SIZE as f32 * 0.35;

    let fall = tween(frame, &SPRING_SNAPPY, drop_start, -drop_height, 0.0);
    let presence = tween(frame, &EASE_OUT, drop_start, 0.0, 1.0);
    let landing = drop_start + PIN_LANDING;
    let spread = linear(t, landing, 0.8);
    let ripple_opacity = 0.7 * (1.0 - spread) * (spread * 10.0).min(1.0);
    let shadow = (1.0 + fall / drop_height).clamp(0.0, 1.0);
    let reveal = (name_width + 20.0) * linear(t, landing, 0.5) + 0.5;

    let lockup = fframes::svgr!(<g>
        <defs>
            <clipPath id="brand-wipe">
                <rect x={name_x - 10.0} y={baseline - SIZE as f32} width={reveal} height={SIZE as f32 * 1.4} />
            </clipPath>
        </defs>
        {ripple(pin_x, tip_y, 30.0 + 170.0 * spread, ripple_opacity, GREEN_500)}
        <ellipse cx={pin_x} cy={tip_y + 4.0} rx={44.0 * shadow + 0.5} ry={14.0 * shadow + 0.5} fill="#0f172a" opacity={0.15 * presence} />
        {pin(pin_x, tip_y + fall, PIN_SCALE, GREEN_600, presence)}
        <g clip-path="url(#brand-wipe)">
            <text x={name_x} y={baseline} font-family={DISPLAY} font-weight="700" font-size={SIZE} fill={INK}>"EcoColeta"</text>
            <text x={name_x + first_width + space} y={baseline} font-family={DISPLAY} font-weight="700" font-size={SIZE} fill={GREEN_600}>"Belém"</text>
        </g>
    </g>);
    (lockup, (pin_x, tip_y - 68.0 * PIN_SCALE))
}

/// The pin lands and the name opens on "EcoColeta" (voice at 0.6 s, the word at 2.72 s
/// of the clip).
const S05_PIN_DROP: f32 = 3.1;
pub const S05_SFX: &[Cue] = &[
    // The household dots, which leave between 2.0 s and 2.5 s, reach the pin at full speed.
    Cue { effect: SWISH, at: 3.0, pan: -0.2 },
    Cue { effect: PIN_TOK, at: S05_PIN_DROP + PIN_LANDING, pan: -0.3 },
];

/// The last frame of s04 (the whole city and its dots), then the map recedes and every dot
/// rushes into one point, where the app's pin lands with the name: one place to look for
/// everyone with the question.
pub fn s05_name<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let camera = street_camera(CITY_ZOOM);
    let (lockup, (target_x, target_y)) = brand_lockup(frame, ctx, 610.0, S05_PIN_DROP, 420.0);
    let recede = 0.85 * tween(frame, &EASE_IN_OUT_LONG, 1.2, 0.0, 1.0);
    let dots: Vec<Svgr<'static>> = household_streets()
        .map(|road| road.midpoint)
        .chain(std::iter::once(BELEM.focus))
        .enumerate()
        .map(|(index, point)| {
            let (x, y) = camera.to_screen(point);
            let start = 2.0 + 0.05 * (index % 11) as f32;
            let progress = linear(t, start, 1.0);
            // Ease in: the dots set off slowly and arrive fast, like they are pulled in.
            let pull = progress * progress;
            let opacity = 1.0 - linear(t, start + 0.85, 0.15);
            fframes::svgr!(<circle cx={x + (target_x - x) * pull} cy={y + (target_y - y) * pull} r={9.0 - 5.0 * pull}
                fill={GREEN_600} stroke={PAPER_COOL} stroke-width="3" opacity={opacity} />)
        })
        .collect();
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {belem_streets(10.0, camera, 1.0)}
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} opacity={recede} />
        {dots}
        {lockup}
    </g>)
}

/// The map framing of s06: the four test points, left of centre so the card fits right.
const POINTS_ZOOM: f32 = 2.8;
const POINTS_SCREEN: (f32, f32) = (640.0, 560.0);

/// The middle of the four collection points, in map pixels.
fn points_center() -> (f32, f32) {
    let (x, y) = POINTS
        .iter()
        .map(|point| project_map(point.latitude, point.longitude))
        .fold((0.0, 0.0), |(x, y), (px, py)| (x + px, y + py));
    (x / POINTS.len() as f32, y / POINTS.len() as f32)
}

/// On "clica" (voice at 0.3 s, the word at 3.32 s of the clip).
const S06_CLICK: f32 = 3.75;
const S06_PIN_DROP: f32 = 1.9;
const S06_PIN_STEP: f32 = 0.09;
pub const S06_SFX: &[Cue] = &[
    Cue { effect: PIN_TOK_SOFT, at: S06_PIN_DROP + SNAPPY_LANDING, pan: -0.15 },
    Cue { effect: PIN_TOK_SOFT, at: S06_PIN_DROP + S06_PIN_STEP + SNAPPY_LANDING, pan: -0.05 },
    Cue { effect: PIN_TOK_SOFT, at: S06_PIN_DROP + 2.0 * S06_PIN_STEP + SNAPPY_LANDING, pan: 0.05 },
    Cue { effect: PIN_TOK_SOFT, at: S06_PIN_DROP + 3.0 * S06_PIN_STEP + SNAPPY_LANDING, pan: 0.15 },
    Cue { effect: MOUSE_CLICK, at: S06_CLICK, pan: -0.1 },
    Cue { effect: CARD_POP, at: S06_CLICK + 0.15, pan: 0.3 },
];

/// The camera moves in from the whole city onto the four collection points of the app's
/// database, their pins drop onto their real places, and a click on Praça da República
/// opens its card: days, hours and type, each marked as the narration names it.
pub fn s06_map_animation<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const CARD_LEFT: f32 = 1150.0;
    const TEXT_LEFT: f32 = 1198.0;
    let t = frame.seconds();

    let from = street_camera(CITY_ZOOM);
    let center = points_center();
    let move_in = tween(frame, &EASE_IN_OUT_LONG, 0.2, 0.0, 1.0);
    let camera = MapCamera {
        zoom: from.zoom * (POINTS_ZOOM / from.zoom).powf(move_in),
        center: (from.center.0 + (center.0 - from.center.0) * move_in, from.center.1 + (center.1 - from.center.1) * move_in),
        screen: (from.screen.0 + (POINTS_SCREEN.0 - from.screen.0) * move_in, from.screen.1 + (POINTS_SCREEN.1 - from.screen.1) * move_in),
    };

    let dim = tween(frame, &EASE_OUT, S06_CLICK + 0.1, 1.0, 0.35);
    let pins: Vec<Svgr<'static>> = POINTS
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let (x, y) = camera.to_screen(project_map(point.latitude, point.longitude));
            let start = S06_PIN_DROP + S06_PIN_STEP * index as f32;
            let fall = tween(frame, &SPRING_SNAPPY, start, -140.0, 0.0);
            let presence = tween(frame, &EASE_OUT, start, 0.0, 1.0);
            let chosen = index == 0;
            let strength = if chosen { 1.0 } else { dim };
            let grow = if chosen { tween(frame, &SPRING_SNAPPY, S06_CLICK, 1.0, 1.3) } else { 1.0 };
            let label = tween(frame, &EASE_OUT, start + 0.3, 0.0, 1.0) * strength;
            fframes::svgr!(<g>
                {pin(x, y + fall, grow, GREEN_600, presence * strength)}
                {point_label(x, y, point.name, label)}
            </g>)
        })
        .collect();

    let point = &POINTS[0];
    let (chosen_x, chosen_y) = camera.to_screen(project_map(point.latitude, point.longitude));
    let cursor_x = tween(frame, &EASE_IN_OUT, S06_CLICK - 0.67, 1500.0, chosen_x + 4.0);
    let cursor_y = tween(frame, &EASE_IN_OUT, S06_CLICK - 0.67, 1000.0, chosen_y - 70.0);
    let cursor_presence = tween(frame, &EASE_OUT, S06_CLICK - 0.87, 0.0, 1.0) * (1.0 - linear(t, S06_CLICK + 1.3, 0.3));
    let press = 1.0 - 0.15 * pulse(t, S06_CLICK, 0.2);
    let spread = linear(t, S06_CLICK, 0.8);
    let ring = 0.7 * (1.0 - spread) * (spread * 10.0).min(1.0);

    let card_scale = tween(frame, &SPRING_SOFT, S06_CLICK + 0.05, 0.92, 1.0);
    let card_opacity = tween(frame, &EASE_OUT, S06_CLICK + 0.05, 0.0, 1.0);
    let line_start = |index: usize| S06_CLICK + 0.25 + 0.12 * index as f32;
    let pill_opacity = tween(frame, &EASE_OUT, line_start(3), 0.0, 1.0);
    let pill_rise = tween(frame, &EASE_OUT, line_start(3), 24.0, 0.0);
    let type_pill = label_pill(frame, ctx, point.waste_type, TEXT_LEFT, 622.0, (GREEN_100, GREEN_100, GREEN_800), pill_opacity);
    let rises: Vec<(f32, f32)> = (0..3)
        .map(|index| (tween(frame, &EASE_OUT, line_start(index), 24.0, 0.0), tween(frame, &EASE_OUT, line_start(index), 0.0, 1.0)))
        .collect();
    // A soft green band behind each line while the narration names it.
    let mark = |start: f32| linear(t, start, 0.2) * (1.0 - linear(t, start + 0.5, 0.25));
    let label_opacity = tween(frame, &EASE_OUT, 2.3, 0.0, 1.0);
    let simulated = simulated_label(frame, ctx, "SIMULADO · pontos de teste cadastrados pela equipe", 1800.0, 60.0, label_opacity);

    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {belem_streets(10.0, camera, 0.0)}
        {ripple(chosen_x, chosen_y, 20.0 + 70.0 * spread, ring, GREEN_500)}
        {pins}
        <g transform={format!("translate(1460 520) scale({card_scale}) translate(-1460 -520)")} opacity={card_opacity}>
            <rect x={CARD_LEFT} y="330" width="620" height="380" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
            <rect x={CARD_LEFT + 20.0} y="446" width="580" height="52" rx="14" fill={GREEN_100} opacity={mark(4.8)} />
            <rect x={CARD_LEFT + 20.0} y="512" width="580" height="88" rx="14" fill={GREEN_100} opacity={mark(5.3)} />
            <rect x={CARD_LEFT + 20.0} y="612" width="580" height="76" rx="14" fill={GREEN_100} opacity={mark(6.15)} />
            <text x={TEXT_LEFT} y={412.0 + rises[0].0} opacity={rises[0].1} font-family={DISPLAY} font-weight="700" font-size="48" fill={INK}>{point.name}</text>
            <text x={TEXT_LEFT} y={484.0 + rises[1].0} opacity={rises[1].1} font-family={TEXT} font-weight="500" font-size="34" fill={MUTED}>{point.schedule_days}</text>
            <text x={TEXT_LEFT} y={582.0 + rises[2].0} opacity={rises[2].1} font-family={DISPLAY} font-weight="700" font-size="72" fill={GREEN_700}>{point.schedule_hours}</text>
            <g transform={format!("translate(0 {pill_rise})")}>{type_pill}</g>
        </g>
        <g transform={format!("translate({cursor_x} {cursor_y}) scale({press}) translate({} {})", -cursor_x, -cursor_y)}>
            {cursor(cursor_x, cursor_y, cursor_presence)}
        </g>
        {simulated}
        <text x="1860" y="1040" text-anchor="end" font-family={TEXT} font-weight="400" font-size="20" fill={MAP_MAJOR}>
            {OSM_CREDIT}</text>
    </g>)
}

/// A point on the cubic Bézier `points` at parameter `u`.
fn bezier(points: [(f32, f32); 4], u: f32) -> (f32, f32) {
    let v = 1.0 - u;
    let weights = [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
    points
        .iter()
        .zip(weights)
        .fold((0.0, 0.0), |(x, y), ((px, py), w)| (x + px * w, y + py * w))
}

/// A bin of the Dicas page colors as flat shapes, open at the top, standing on the
/// ground at (0, 100). What falls into it is drawn before it and disappears behind it.
fn flat_color_bin(color: &'static str) -> Svgr<'static> {
    fframes::svgr!(<g>
        <ellipse cx="0" cy="102" rx="74" ry="10" fill="#0f172a" opacity="0.12" />
        <path d="M-72 -64 H72 L60 100 H-60 Z" fill={color} />
        <path d="M30 -64 H72 L60 100 H26 Z" fill="#0f172a" opacity="0.14" />
        <path d="M-26 -30 L-22 70 M0 -30 V70 M26 -30 L22 70" stroke="#ffffff" stroke-width="8" stroke-linecap="round" opacity="0.35" />
        <rect x="-80" y="-84" width="160" height="24" rx="10" fill={color} />
        <rect x="-80" y="-84" width="160" height="24" rx="10" fill="#0f172a" opacity="0.18" />
    </g>)
}

/// What goes into the four bins of the Dicas page, as flat shapes centered on (0, 0), in
/// the order paper, glass, metal, plastic. About 150 px tall.
fn recyclables() -> [Svgr<'static>; 4] {
    [
        fframes::svgr!(<g transform="rotate(-8)">
            <rect x="-46" y="-60" width="92" height="120" rx="6" fill="#dbeafe" />
            <path d="M-26 -30 H26 M-26 -10 H26 M-26 10 H26 M-26 30 H8" stroke="#60a5fa" stroke-width="7" stroke-linecap="round" />
        </g>),
        fframes::svgr!(<g transform="rotate(8)">
            <path d="M-12 -70 H12 V-46 C34 -32 36 -16 36 0 V58 C36 66 30 72 22 72 H-22 C-30 72 -36 66 -36 58 V0 C-36 -16 -34 -32 -12 -46 Z" fill="#4ade80" />
            <path d="M12 -46 C34 -32 36 -16 36 0 V58 C36 66 30 72 22 72 H10 C18 66 20 60 20 52 V0 C20 -18 18 -34 12 -46 Z" fill="#22c55e" />
            <rect x="-14" y="-84" width="28" height="16" rx="4" fill={GREEN_800} />
        </g>),
        fframes::svgr!(<g transform="rotate(-6)">
            <rect x="-34" y="-56" width="68" height="112" rx="12" fill="#cbd5e1" />
            <rect x="12" y="-56" width="22" height="112" rx="10" fill="#94a3b8" />
            <rect x="-34" y="-18" width="68" height="36" fill="#eab308" />
            <ellipse cx="0" cy="-56" rx="34" ry="9" fill="#e2e8f0" />
        </g>),
        fframes::svgr!(<g transform="rotate(-12)">
            <path d="M-10 -72 H10 V-56 C30 -46 32 -30 32 -18 V60 C32 68 26 74 18 74 H-18 C-26 74 -32 68 -32 60 V-18 C-32 -30 -30 -46 -10 -56 Z" fill="#bfdbfe" />
            <path d="M10 -56 C30 -46 32 -30 32 -18 V60 C32 68 26 74 18 74 H8 C14 68 16 62 16 54 V-18 C16 -32 14 -46 10 -56 Z" fill="#93c5fd" />
            <rect x="-32" y="0" width="64" height="26" fill="#dc2626" />
            <rect x="-13" y="-86" width="26" height="16" rx="4" fill="#dc2626" />
        </g>),
    ]
}

/// Each object starts to fall so it lands as the voice names its material (voice at
/// 0.3 s; "papel", "vidro", "metal", "plástico" at 2.55, 3.50, 4.19 and 5.02 s of the clip).
const S07_DROPS: [f32; 4] = [2.6, 3.55, 4.25, 5.05];
const S07_MAP_CARD: f32 = 6.4;
/// The pin drops on "onde entregar".
const S07_PIN_DROP: f32 = 6.75;
/// The battery and the oil start toward the pin (0.25 s apart, 1.8 s each).
const S07_TRAVEL: f32 = 7.3;
const S07_ARRIVAL: f32 = 9.2;
pub const S07_SFX: &[Cue] = &[
    Cue { effect: PAPER_DROP, at: S07_DROPS[0] + EASE_IN_LANDING, pan: -0.35 },
    Cue { effect: GLASS_DROP, at: S07_DROPS[1] + EASE_IN_LANDING, pan: -0.1 },
    Cue { effect: METAL_DROP, at: S07_DROPS[2] + EASE_IN_LANDING, pan: 0.1 },
    Cue { effect: PLASTIC_DROP, at: S07_DROPS[3] + EASE_IN_LANDING, pan: 0.35 },
    Cue { effect: CARD_POP, at: S07_MAP_CARD + 0.05, pan: 0.35 },
    Cue { effect: PIN_TOK, at: S07_PIN_DROP + SNAPPY_LANDING, pan: 0.35 },
    Cue { effect: SWISH, at: S07_TRAVEL + 1.0, pan: 0.1 },
    Cue { effect: ARRIVAL_CHIME, at: S07_ARRIVAL, pan: 0.35 },
];

/// The Dicas page: four bins on white cards, and each object falls into its bin as the
/// narration names the material. Then the battery and the oil of s03 come back and follow
/// a dotted path to a drop-off pin on the map.
pub fn s07_tips_animation<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const CARD_Y: f32 = 560.0;
    const PIN_TIP: (f32, f32) = (1520.0, 600.0);
    const PATH_END: (f32, f32) = (1490.0, 470.0);
    let t = frame.seconds();

    let leave = tween(frame, &EASE_IN, 5.75, 0.0, 1.0);
    let bins = [(360.0, BIN_PAPER, "Papel"), (760.0, BIN_GLASS, "Vidro"), (1160.0, BIN_METAL, "Metal"), (1560.0, BIN_PLASTIC, "Plástico")];
    let cards: Vec<Svgr<'static>> = bins
        .into_iter()
        .zip(recyclables())
        .zip(S07_DROPS)
        .enumerate()
        .map(|(index, (((x, color, label), object), drop))| {
            let start = 0.3 + 0.12 * index as f32;
            let rise = tween(frame, &SPRING_SOFT, start, 90.0, 0.0) - 40.0 * leave;
            let opacity = tween(frame, &EASE_OUT, start, 0.0, 1.0) * (1.0 - leave);
            let fall = tween(frame, &EASE_IN, drop, -310.0, 20.0);
            let object_opacity = linear(t, drop - 0.15, 0.15) * (1.0 - linear(t, drop + 0.35, 0.1));
            let bounce = 10.0 * pulse(t, drop + 0.28, 0.25);
            fframes::svgr!(<g transform={format!("translate({x} {})", CARD_Y + rise)} opacity={opacity}>
                <rect x="-170" y="-210" width="340" height="420" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
                <g transform={format!("translate(0 {fall})")} opacity={object_opacity}>{object}</g>
                <g transform={format!("translate(0 {})", 10.0 + bounce)}>{flat_color_bin(color)}</g>
                <text x="0" y="170" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="38" fill={INK}>{label}</text>
            </g>)
        })
        .collect();
    let title = tween(frame, &EASE_OUT, 0.2, 0.0, 1.0) * (1.0 - leave);

    // The drop-off point, on a small card of the real map.
    let map_card = tween(frame, &SPRING_SOFT, S07_MAP_CARD, 0.9, 1.0);
    let map_opacity = tween(frame, &EASE_OUT, S07_MAP_CARD, 0.0, 1.0);
    let map_camera = MapCamera { zoom: 3.4, center: points_center(), screen: (1520.0, 550.0) };
    // The pin drops on "onde entregar".
    let pin_fall = tween(frame, &SPRING_SNAPPY, S07_PIN_DROP, -120.0, 0.0);
    let pin_presence = tween(frame, &EASE_OUT, S07_PIN_DROP, 0.0, 1.0);
    let arrival = linear(t, S07_ARRIVAL, 0.8);

    let path_reveal = 0.5 + 1120.0 * linear(t, 6.9, 1.0);
    let items: Vec<Svgr<'static>> = [(flat_battery(), (430.0, 620.0), 6.1, 0.0), (flat_oil_bottle(), (560.0, 630.0), 6.25, 0.25)]
        .into_iter()
        .map(|(drawing, start, enter, delay)| {
            let progress = linear(t, S07_TRAVEL + delay, 1.8);
            let along = progress * progress * (3.0 - 2.0 * progress);
            let (x, y) = bezier([start, (760.0, 300.0), (1180.0, 300.0), PATH_END], along);
            let rise = tween(frame, &SPRING_SOFT, enter, 60.0, 0.0);
            let opacity = tween(frame, &EASE_OUT, enter, 0.0, 1.0) * (1.0 - linear(t, 9.05 + delay, 0.15));
            let scale = 0.7 - 0.35 * along;
            fframes::svgr!(<g transform={format!("translate({x} {}) scale({scale})", y + rise)} opacity={opacity}>{drawing}</g>)
        })
        .collect();

    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        <text x="960" y="200" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="64" fill={INK} opacity={title}>"Dicas"</text>
        {cards}
        <g transform={format!("translate(1520 550) scale({map_card}) translate(-1520 -550)")} opacity={map_opacity}>
            <defs>
                <clipPath id="s07-map">
                    <rect x="1300" y="330" width="440" height="440" rx="32" />
                </clipPath>
            </defs>
            <rect x="1300" y="330" width="440" height="440" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
            <g clip-path="url(#s07-map)">{belem_streets(10.0, map_camera, 0.0)}</g>
            <text x="1520" y="830" text-anchor="middle" font-family={TEXT} font-weight="600" font-size="32" fill={INK}>"ponto de entrega"</text>
        </g>
        <defs>
            <clipPath id="s07-route">
                <rect x="420" y="240" width={path_reveal} height="460" />
            </clipPath>
        </defs>
        <path d={format!("M495 600 C760 300 1180 300 {} {}", PATH_END.0, PATH_END.1)} clip-path="url(#s07-route)"
            stroke={GREEN_600} stroke-width="10" stroke-linecap="round" stroke-dasharray="2 24" fill="none" />
        {ripple(PIN_TIP.0, PIN_TIP.1, 30.0 + 120.0 * arrival, 0.8 * (1.0 - arrival) * (arrival * 10.0).min(1.0), GREEN_500)}
        {pin(PIN_TIP.0, PIN_TIP.1 + pin_fall, 1.5, GREEN_600, pin_presence)}
        {items}
    </g>)
}

/// A garbage truck as flat shapes, driving to the right, its front bumper on the ground
/// at (0, 0). About 300 px long.
fn flat_truck() -> Svgr<'static> {
    fframes::svgr!(<g>
        <ellipse cx="-150" cy="2" rx="150" ry="10" fill="#0f172a" opacity="0.12" />
        <rect x="-300" y="-150" width="196" height="118" rx="14" fill={GREEN_600} />
        <rect x="-300" y="-104" width="196" height="14" fill="#ffffff" opacity="0.8" />
        <path d="M-110 -112 H-46 C-36 -112 -30 -108 -26 -100 L0 -58 V-32 H-110 Z" fill={GREEN_700} />
        <path d="M-96 -100 H-50 L-26 -64 H-96 Z" fill="#e0f2fe" />
        <rect x="-300" y="-40" width="300" height="14" rx="6" fill="#374151" />
        <circle cx="-250" cy="-22" r="24" fill={INK} />
        <circle cx="-180" cy="-22" r="24" fill={INK} />
        <circle cx="-54" cy="-22" r="24" fill={INK} />
        <circle cx="-250" cy="-22" r="9" fill="#9ca3ab" />
        <circle cx="-180" cy="-22" r="9" fill="#9ca3ab" />
        <circle cx="-54" cy="-22" r="9" fill="#9ca3ab" />
    </g>)
}

/// QUA lights up and the bag hops.
const S08_RIGHT_DAY: f32 = 1.9;
const S08_TRUCK: f32 = 2.2;
const S08_TRUCK_CROSSING: f32 = 1.2;
const S08_BOTTLE_DROP: f32 = 3.7;
const S08_PHONE: f32 = 7.25;
pub const S08_SFX: &[Cue] = &[
    Cue { effect: DAY_DING, at: S08_RIGHT_DAY, pan: 0.0 },
    // Loudest as the truck passes the middle of the card.
    Cue { effect: TRUCK_PASS, at: S08_TRUCK + S08_TRUCK_CROSSING / 2.0, pan: 0.0 },
    Cue { effect: BOTTLE_IN_BIN, at: S08_BOTTLE_DROP + EASE_IN_LANDING, pan: 0.2 },
    Cue { effect: CARD_POP, at: S08_PHONE + 0.05, pan: 0.0 },
];

/// The answer to s01, on the same street and card. A week strip lights Wednesday, "dia
/// certo" rises where "Que dia passa?" stood, and a truck takes the bag. Then a bottle
/// drops into the plastic bin, "lugar certo". Last, the bag is back and a phone with the
/// app shows the street's day and hours: the resident checks before taking it out.
pub fn s08_benefit<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    /// Wednesday: one of the days of Praça da República, the point the card of s06 showed.
    const RIGHT_DAY: usize = 3;
    const CHIPS_LEFT: f32 = 1154.0;
    let t = frame.seconds();

    let week_rise = tween(frame, &EASE_OUT, 0.2, 30.0, 0.0);
    let week_opacity = tween(frame, &EASE_OUT, 0.2, 0.0, 1.0);
    // Wednesday lights on "dia certo" (1.79 s of the clip).
    let lit = tween(frame, &EASE_OUT, S08_RIGHT_DAY, 0.0, 1.0);
    let pop = 1.0 + 0.12 * pulse(t, S08_RIGHT_DAY, 0.35);
    let chips: Vec<Svgr<'static>> = DAYS
        .iter()
        .enumerate()
        .map(|(index, &day)| {
            let x = CHIPS_LEFT + 86.0 * index as f32;
            let (glow, scale) = if index == RIGHT_DAY { (lit, pop) } else { (0.0, 1.0) };
            fframes::svgr!(<g transform={format!("translate({} 360) scale({scale})", x + 38.0)}>
                <rect x="-38" y="-38" width="76" height="76" rx="18" fill="#f3f4f6" />
                <rect x="-38" y="-38" width="76" height="76" rx="18" fill={GREEN_600} opacity={glow} />
                <text x="0" y="9" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="24" fill={MUTED} opacity={1.0 - glow}>{day}</text>
                <text x="0" y="9" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="24" fill="#ffffff" opacity={glow}>{day}</text>
            </g>)
        })
        .collect();
    let right_day = rising_line(frame, ctx, &["dia", "certo"], (1130.0, 560.0), 700, INK, 2.0);
    let right_place = rising_line(frame, ctx, &["lugar", "certo"], (1130.0, 685.0), 500, GREEN_700, 4.3);

    // On the card: the bag hops when its day lights up, and the truck takes it.
    let hop = -24.0 * pulse(t, S08_RIGHT_DAY, 0.35);
    // The truck is through before "o reciclável" (2.98 s of the clip).
    let truck_x = -230.0 + 990.0 * linear(t, S08_TRUCK, S08_TRUCK_CROSSING);
    let taken = linear(truck_x, 140.0, 20.0);
    let to_bin = linear(t, 3.35, 0.3);
    // The bag is back on "Quem ganha é o morador".
    let back = linear(t, 5.6, 0.3);
    let bag_opacity = (1.0 - taken) * (1.0 - to_bin) + back;
    let bag_transform = format!("translate(10 {}) rotate({} 0 120) scale(0.78)", 12.0 + hop, bag_sway(t + 3.0));
    let bottle_fall = tween(frame, &EASE_IN, S08_BOTTLE_DROP, -300.0, 10.0);
    let bottle_opacity = 1.0 - linear(t, 4.05, 0.1);
    let bin_bounce = 8.0 * pulse(t, S08_BOTTLE_DROP + EASE_IN_LANDING, 0.25);
    let bin_opacity = to_bin * (1.0 - linear(t, 5.4, 0.3));
    let [_, _, _, bottle] = recyclables();

    // The phone comes in on "que confere" (7.00 s of the clip).
    let phone_scale = tween(frame, &SPRING_SOFT, S08_PHONE, 0.01, 1.0);
    let phone_opacity = tween(frame, &EASE_OUT, S08_PHONE, 0.0, 1.0);
    let point = &POINTS[0];

    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {belem_streets(10.0, street_camera(MAP_ZOOM), 1.0)}
        <rect x="960" y="0" width="960" height="1080" fill="url(#map-veil)" />
        <g transform={format!("translate({} {}) rotate(-3)", FOCUS_SCREEN.0, FOCUS_SCREEN.1)}>
            <defs>
                <clipPath id="s08-card">
                    <rect x="-180" y="-180" width="360" height="360" rx="32" />
                </clipPath>
            </defs>
            <rect x="-180" y="-180" width="360" height="360" rx="32" fill="#ffffff" filter="url(#card-shadow)" />
            <g clip-path="url(#s08-card)">
                <g transform={bag_transform} opacity={bag_opacity}>{garbage_bag()}</g>
                <g transform={format!("translate({truck_x} 120)")}>{flat_truck()}</g>
                <g opacity={bin_opacity}>
                    <g transform={format!("translate(0 {bottle_fall})")} opacity={bottle_opacity}>{bottle}</g>
                    <g transform={format!("translate(0 {})", 20.0 + bin_bounce)}>{flat_color_bin(BIN_PLASTIC)}</g>
                </g>
            </g>
        </g>
        <g transform={format!("translate(0 {week_rise})")} opacity={week_opacity}>
            <rect x="1130" y="300" width="644" height="120" rx="28" fill="#ffffff" filter="url(#card-shadow)" />
            {chips}
        </g>
        {right_day}
        {right_place}
        <g transform={format!("translate({} {}) rotate(6) scale({phone_scale})", FOCUS_SCREEN.0 + 250.0, FOCUS_SCREEN.1 + 70.0)} opacity={phone_opacity}>
            <rect x="-120" y="-230" width="240" height="460" rx="34" fill={INK} filter="url(#card-shadow)" />
            <rect x="-108" y="-218" width="216" height="436" rx="24" fill={PAPER_COOL} />
            <path d="M-108 -194 A24 24 0 0 1 -84 -218 H84 A24 24 0 0 1 108 -194 V-162 H-108 Z" fill={GREEN_600} />
            <text x="-88" y="-182" font-family={DISPLAY} font-weight="700" font-size="22" fill="#ffffff">"EcoColeta"</text>
            <path d="M-108 -90 L108 -130 M-108 -10 L108 -50 M-108 70 L108 30 M-40 -162 L10 90" stroke={MAP_MINOR} stroke-width="8" />
            {pin(0.0, -10.0, 0.8, GREEN_600, 1.0)}
            <rect x="-96" y="96" width="192" height="108" rx="16" fill="#ffffff" />
            <rect x="-80" y="112" width="64" height="32" rx="16" fill={GREEN_600} />
            <text x="-48" y="134" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="18" fill="#ffffff">"QUA"</text>
            <text x="-80" y="184" font-family={DISPLAY} font-weight="700" font-size="24" fill={GREEN_700}>{point.schedule_hours}</text>
        </g>
        <text x="1860" y="1040" text-anchor="end" font-family={TEXT} font-weight="400" font-size="20" fill={MAP_MAJOR}>
            {OSM_CREDIT}</text>
    </g>)
}

/// The four pins on the map; the pin at `focus` keeps full strength, the others take
/// `dim`, and each pin's vertical offset comes from `offset`.
fn map_pins(frame: &Frame, drop_start: f32, focus: Option<usize>, dim: f32, label_opacity: f32, offset: impl Fn(usize) -> f32) -> Vec<Svgr<'static>> {
    POINTS
        .iter()
        .enumerate()
        .map(|(i, point)| {
            let (x, y) = project(point);
            let start = drop_start + 0.09 * i as f32;
            let fall = tween(frame, &SPRING_SNAPPY, start, -140.0, 0.0);
            let presence = tween(frame, &EASE_OUT, start, 0.0, 1.0);
            let strength = if focus == Some(i) { 1.0 } else { dim };
            let label = tween(frame, &EASE_OUT, start + 0.3, 0.0, 1.0) * strength * label_opacity;
            // The focused pin's name moves into its card, so it fades out with the others' dimming.
            let label = if focus == Some(i) { label * (dim - 0.35) / 0.65 } else { label };
            fframes::svgr!(<g>
                {pin(x, y + fall + offset(i), 1.0, GREEN_600, presence * strength)}
                {point_label(x, y, point.name, label)}
            </g>)
        })
        .collect()
}

/// A screen take of the app (`capture/record_demo.py`). `start` is the second of the file where
/// the scene starts, measured on the take's marker flash 0.8 s before the scene's first action;
/// `length` is the file's length (its frame count over 25 fps). The `Sxx_SFX` click cues are the
/// press times the script logged, in scene seconds. All come from `data/capture/<scene>.json`
/// and change with every new take.
pub struct ScreenTake {
    file: &'static str,
    start: f32,
    length: f32,
    push: Option<PushIn>,
}

/// A slow move of the camera onto the part of the page the voice talks about, so its
/// small text can be read. `x` and `y` are in the recorded page's pixels (1920x1080).
pub struct PushIn {
    at: f32,
    x: f32,
    y: f32,
    scale: f32,
}

const S09_TAKE: ScreenTake = ScreenTake { file: "demo-s09-demo-mapa.webm", start: 2.442, length: 12.28, push: None };
/// Onto the detail card on "página", before the voice reads its schedule.
const S10_TAKE: ScreenTake = ScreenTake {
    file: "demo-s10-demo-detalhe.webm",
    start: 4.400,
    length: 16.52,
    push: Some(PushIn { at: 3.9, x: 960.0, y: 615.0, scale: 1.6 }),
};
pub const S10_SFX: &[Cue] = &[Cue { effect: MOUSE_CLICK, at: 1.291, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 2.332, pan: 0.0 }];
/// Onto the Docas card on "Lá", before the voice names its type.
const S11_TAKE: ScreenTake = ScreenTake {
    file: "demo-s11-demo-tipo.webm",
    start: 1.042,
    length: 8.08,
    push: Some(PushIn { at: 3.0, x: 960.0, y: 615.0, scale: 1.6 }),
};
pub const S11_SFX: &[Cue] = &[Cue { effect: MOUSE_CLICK, at: 0.412, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 1.701, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 2.32, pan: 0.0 }];
/// Onto the four material cards on "No papel".
const S12_TAKE: ScreenTake = ScreenTake {
    file: "demo-s12-demo-dicas.webm",
    start: 1.517,
    length: 10.84,
    push: Some(PushIn { at: 4.1, x: 960.0, y: 600.0, scale: 1.45 }),
};
/// Onto the hazardous waste and drop-off lists on "Pilha e óleo".
const S13_TAKE: ScreenTake = ScreenTake {
    file: "demo-s13-demo-descarte.webm",
    start: 1.442,
    length: 10.16,
    push: Some(PushIn { at: 2.8, x: 974.0, y: 680.0, scale: 1.35 }),
};
pub const S13_SFX: &[Cue] = &[Cue { effect: MOUSE_CLICK, at: 0.54, pan: 0.0 }];
const S14_TAKE: ScreenTake = ScreenTake { file: "demo-s14-demo-conta.webm", start: 1.000, length: 12.24, push: None };
pub const S14_SFX: &[Cue] = &[Cue { effect: MOUSE_CLICK, at: 0.347, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 1.194, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 2.199, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 2.89, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 3.73, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 4.348, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 5.044, pan: 0.0 }, Cue { effect: MOUSE_CLICK, at: 5.671, pan: 0.0 }];

/// The recorded 1920x1080 page at 5/6 size, inside a plain browser window on the cool paper,
/// with a slow settle from 1.04 to 1 as the scene opens. The take holds its last frame if the
/// scene outlasts it. The labels (text, second it appears) sit in the window's title bar, right
/// to left, so they never cover the app while the camera moves over it.
fn demo_take<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, take: &ScreenTake, labels: &[(&'a str, f32)]) -> Svgr<'a> {
    const LEFT: f32 = 160.0;
    const TOP: f32 = 58.0;
    const BAR: f32 = 64.0;
    const LABEL_GAP: f32 = 12.0;
    const WIDTH: f32 = 1600.0;
    const HEIGHT: f32 = 900.0;
    const PAGE_WIDTH: f32 = 1920.0;
    const PAGE_HEIGHT: f32 = 1080.0;
    // The last frame of a take can be the page closing; hold one 0.1 s before the end.
    const END_MARGIN: f32 = 0.1;
    let zoom = tween(frame, &EASE_OUT_LONG, 0.0, 1.04, 1.0);
    let file_seconds = (frame.seconds() + take.start).min(take.length - END_MARGIN);
    let mut in_file = frame.clone();
    in_file.index = (file_seconds * frame.fps as f32).round() as usize;
    let (scale, focus_x, focus_y) = match &take.push {
        Some(push) => {
            let progress = tween(frame, &EASE_IN_OUT_LONG, push.at, 0.0, 1.0);
            let scale = 1.0 + (push.scale - 1.0) * progress;
            // Keep the visible part inside the page, so no edge of the recording shows.
            let half_width = PAGE_WIDTH / (2.0 * scale);
            let half_height = PAGE_HEIGHT / (2.0 * scale);
            let x = PAGE_WIDTH / 2.0 + (push.x - PAGE_WIDTH / 2.0) * progress;
            let y = PAGE_HEIGHT / 2.0 + (push.y - PAGE_HEIGHT / 2.0) * progress;
            (scale, x.clamp(half_width, PAGE_WIDTH - half_width), y.clamp(half_height, PAGE_HEIGHT - half_height))
        }
        None => (1.0, PAGE_WIDTH / 2.0, PAGE_HEIGHT / 2.0),
    };
    let to_window = WIDTH / PAGE_WIDTH;
    let camera = format!(
        "translate({} {}) scale({scale}) translate({} {})",
        LEFT + WIDTH / 2.0,
        TOP + BAR + HEIGHT / 2.0,
        -focus_x * to_window,
        -focus_y * to_window
    );
    let page = in_file
        .get_synced_video_frame(ctx, take.file, &SyncVideoFrameInput::default())
        .map(|video_frame| {
            let image = video_frame.into_image();
            fframes::svgr!(<g clip-path="url(#demo-page)">
                <g transform={camera}>
                    <image href={image.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />
                </g>
            </g>)
        })
        .unwrap_or_else(Svgr::empty);
    let mut right = LEFT + WIDTH - LABEL_GAP;
    let mut pills = Vec::with_capacity(labels.len());
    for &(text, at) in labels {
        let opacity = tween(frame, &EASE_OUT, at, 0.0, 1.0);
        pills.push(simulated_label(frame, ctx, text, right, TOP + (BAR - 56.0) / 2.0, opacity));
        right -= label_width(frame, ctx, text) + LABEL_GAP;
    }
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        <defs>
            <clipPath id="demo-page">
                <path d={format!("M{LEFT} {} H{} V{} A20 20 0 0 1 {} {} H{} A20 20 0 0 1 {LEFT} {} Z", TOP + BAR, LEFT + WIDTH, TOP + BAR + HEIGHT - 20.0, LEFT + WIDTH - 20.0, TOP + BAR + HEIGHT, LEFT + 20.0, TOP + BAR + HEIGHT - 20.0)} />
            </clipPath>
        </defs>
        <g transform={format!("translate(960 540) scale({zoom}) translate(-960 -540)")}>
            <rect x={LEFT} y={TOP} width={WIDTH} height={BAR + HEIGHT} rx="20" fill="#ffffff" filter="url(#card-shadow)" />
            <path d={format!("M{LEFT} {} V{} A20 20 0 0 1 {} {TOP} H{} A20 20 0 0 1 {} {} V{} Z", TOP + BAR, TOP + 20.0, LEFT + 20.0, LEFT + WIDTH - 20.0, LEFT + WIDTH, TOP + 20.0, TOP + BAR)} fill="#e5e7eb" />
            <circle cx={LEFT + 32.0} cy={TOP + BAR / 2.0} r="8" fill="#f87171" />
            <circle cx={LEFT + 58.0} cy={TOP + BAR / 2.0} r="8" fill="#fbbf24" />
            <circle cx={LEFT + 84.0} cy={TOP + BAR / 2.0} r="8" fill="#34d399" />
            <rect x={LEFT + 120.0} y={TOP + BAR / 2.0 - 18.0} width="400" height="36" rx="18" fill="#ffffff" />
            <text x={LEFT + 142.0} y={TOP + BAR / 2.0 + 8.0} font-family={TEXT} font-weight="400" font-size="24" fill={MUTED}>"localhost:5173"</text>
            {page}
            {pills}
        </g>
    </g>)
}

pub fn s09_demo_map<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    demo_take(frame, ctx, &S09_TAKE, &[("SIMULADO · pontos de teste cadastrados pela equipe", 0.4)])
}

/// The schedule label once the detail page is up (it opens on "detalhes").
pub fn s10_demo_detail<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    demo_take(frame, ctx, &S10_TAKE, &[("SIMULADO · horário de exemplo", 3.0)])
}

pub fn s11_demo_type<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    demo_take(frame, ctx, &S11_TAKE, &[("SIMULADO · dado de teste", 3.0)])
}

pub fn s12_demo_tips<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    demo_take(frame, ctx, &S12_TAKE, &[("Conteúdo fixo no código, sem fonte conferida", 0.4)])
}

pub fn s13_demo_disposal<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    demo_take(frame, ctx, &S13_TAKE, &[("Conteúdo fixo no código, sem fonte conferida", 0.4)])
}

/// The second label on "o login não libera nenhuma função extra".
pub fn s14_demo_account<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    demo_take(frame, ctx, &S14_TAKE, &[("SIMULADO · usuário de teste", 0.4), ("Login ainda sem função extra", 5.8)])
}

pub fn s16_demo_simulated<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let pins: Vec<Svgr> = POINTS
        .iter()
        .enumerate()
        .map(|(i, point)| {
            let x = 420.0 + 360.0 * i as f32;
            let start = 2.4 + 0.5 * i as f32;
            let tag_fall = tween(frame, &SPRING_SNAPPY, start, -40.0, 0.0);
            let tag = tween(frame, &EASE_OUT, start, 0.0, 1.0);
            let sway = 3.0 * (t * 2.0 + i as f32).sin() * tag;
            fframes::svgr!(<g>
                {pin(x, 470.0, 1.4, GREEN_600, 1.0)}
                <text x={x} y="540" text-anchor="middle" font-family={TEXT} font-weight="500" font-size="32" fill={INK}>{point.name}</text>
                <g transform={format!("translate({} {}) rotate({sway})", x + 40.0, 300.0 + tag_fall)} opacity={tag}>
                    <path d="M-20 -14 L-40 -40" stroke="#d97706" stroke-width="4" />
                    <rect x="-20" y="-24" width="124" height="48" rx="10" fill={SIMULATED_FILL} stroke={SIMULATED_STROKE} stroke-width="3" />
                    <text x="42" y="10" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="26" fill={SIMULATED_TEXT}>"teste"</text>
                </g>
            </g>)
        })
        .collect();
    let card = tween(frame, &EASE_OUT, 5.0, 0.0, 1.0);
    let card_rise = tween(frame, &EASE_OUT, 5.0, 30.0, 0.0);
    let stamp_scale = tween(frame, &SPRING_SNAPPY, 6.67, 1.6, 1.0);
    let stamp = tween(frame, &EASE_OUT, 6.67, 0.0, 1.0);
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER} />
        {pins}
        <g transform={format!("translate(0 {card_rise})")} opacity={card}>
            <rect x="440" y="640" width="1040" height="190" rx="22" fill="#ffffff" stroke={GREEN_200} stroke-width="4" />
            <text x="490" y="700" font-family={TEXT} font-weight="500" font-size="30" fill={MUTED}>"Horário"</text>
            <text x="490" y="776" font-family={DISPLAY} font-weight="700" font-size="48" fill={INK}>"Segunda, Quarta, Sexta · 06:00–12:00"</text>
        </g>
        <g transform={format!("translate(1240 735) rotate(-6) scale({stamp_scale})")} opacity={stamp}>
            <rect x="-230" y="-58" width="460" height="116" rx="14" fill="#fffbeb" stroke={SIMULATED_STROKE} stroke-width="8" />
            <text x="0" y="26" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="76" letter-spacing="6" fill={SIMULATED_STROKE}>"SIMULADO"</text>
        </g>
    </g>)
}

const BOARD_X: f32 = 960.0;
const BOARD_Y: f32 = 140.0;
const ROW_Y: [f32; 2] = [520.0, 700.0];

fn board_lines(progress: [f32; 2]) -> Svgr<'static> {
    let first = 680.0 * progress[0] + 0.5;
    let second = 680.0 * progress[1] + 0.5;
    fframes::svgr!(<g fill="#d1d5db">
        <rect x="620" y={ROW_Y[0]} width={first} height="5" rx="2" />
        <rect x="620" y={ROW_Y[1]} width={second} height="5" rx="2" />
    </g>)
}

pub fn s17_result<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let rise = tween(frame, &SPRING_SOFT, 0.3, 940.0, 0.0);
    let lines = [tween(frame, &EASE_OUT, 1.4, 0.0, 1.0), tween(frame, &EASE_OUT, 1.8, 0.0, 1.0)];
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER} />
        <g transform={format!("translate(0 {rise})")}>
            {clipboard(BOARD_X, BOARD_Y)}
            {board_lines(lines)}
        </g>
    </g>)
}

pub fn s18_measures<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let first = tween(frame, &EASE_OUT, 0.3, 0.0, 1.0);
    let first_shift = tween(frame, &EASE_OUT, 0.3, 30.0, 0.0);
    let second = tween(frame, &EASE_OUT, 5.5, 0.0, 1.0);
    let second_shift = tween(frame, &EASE_OUT, 5.5, 30.0, 0.0);
    let check = tween(frame, &EASE_OUT, 6.1, 0.0, 1.0);
    let hand = 360.0 * linear(t, 0.3, 4.0) * 4.0;
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER} />
        {clipboard(BOARD_X, BOARD_Y)}
        {board_lines([1.0, 1.0])}
        <g transform={format!("translate({first_shift} 0)")} opacity={first}>
            {stopwatch(660.0, ROW_Y[0] - 34.0, hand)}
            <text x="730" y={ROW_Y[0] - 16.0} font-family={TEXT} font-weight="500" font-size="40" fill={INK}>"tempo para achar o horário"</text>
        </g>
        <g transform={format!("translate({second_shift} 0)")} opacity={second}>
            {calendar_check(660.0, ROW_Y[1] - 40.0, check)}
            <text x="730" y={ROW_Y[1] - 16.0} font-family={TEXT} font-weight="500" font-size="40" fill={INK}>"acertou o dia da coleta?"</text>
        </g>
    </g>)
}

/// The dimmed map of s06 under a slate that waits on P4.
fn improvement_slate<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, title: &'a str, body: &'a str) -> Svgr<'a> {
    let t = frame.seconds();
    let pins = map_pins(frame, -10.0, None, 1.0, 1.0, |i| 6.0 * (t * PI + i as f32 * 1.6).sin());
    let slate = tween(frame, &EASE_OUT, 0.3, 0.0, 1.0);
    let body_lines = frame
        .text_break_lines(
            ctx,
            body,
            BreakLinesOpts {
                font: FontQuery { family: TEXT, size: 36, weight: 400, ..Default::default() },
                width: 1040,
                line_height: 1.35,
                x: 440usize,
                y: 590usize,
                align: TextAlign::Left,
                fill: PENDING_TEXT,
                ..Default::default()
            },
        )
        .unwrap_or_else(Svgr::empty);
    fframes::svgr!(<g>
        {map_base()}
        {coastline(1.0)}
        {pins}
        <rect x="0" y="0" width="1920" height="1080" fill="#ffffff" opacity="0.6" />
        <g opacity={slate}>
            <rect x="380" y="400" width="1160" height="340" rx="28" fill={PENDING_FILL} stroke={PENDING_STROKE} stroke-width="4" stroke-dasharray="14 10" />
            <text x="440" y="500" font-family={DISPLAY} font-weight="700" font-size="56" fill={PENDING_TEXT}>{title}</text>
            {body_lines}
        </g>
    </g>)
}

pub fn s19_improvement<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    improvement_slate(
        frame,
        ctx,
        "Próxima melhoria: horários oficiais",
        "Rascunho. A animação a fazer troca o horário de exemplo do cartão da s06 pelo horário oficial da coleta.",
    )
}

pub fn s20_why<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    improvement_slate(
        frame,
        ctx,
        "Por que essa melhoria",
        "Rascunho. As duas medidas da s18 (tempo para achar o horário e acerto do dia) dependem do horário certo.",
    )
}

const S21_PIN_DROP: f32 = 0.4;
pub const S21_SFX: &[Cue] = &[Cue { effect: PIN_TOK, at: S21_PIN_DROP + PIN_LANDING, pan: -0.3 }];

pub fn s21_invitation<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let address = tween(frame, &EASE_OUT, 2.0, 0.0, 1.0);
    let address_rise = tween(frame, &EASE_OUT, 2.0, 20.0, 0.0);
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER_COOL} />
        {brand_lockup(frame, ctx, 560.0, S21_PIN_DROP, 200.0).0}
        <text x="960" y={720.0 + address_rise} text-anchor="middle" font-family={TEXT} font-weight="500" font-size="48" fill={MUTED} opacity={address}>"github.com/johnpgr/ecocoleta-belem"</text>
    </g>)
}

pub fn s22_credits<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let rise = 40.0 * (1.0 - linear(t, 0.0, 10.0));
    let lines = [
        ("Sistemas Multimídia · UNAMA", 48usize, "#ffffff"),
        ("Prof. Rodrigo Medeiros Costa", 40, "#ffffff"),
        ("Voz sintética e efeitos: elevenlabs.io", 36, GREEN_200),
        ("Mapa: © colaboradores do OpenStreetMap", 36, GREEN_200),
        ("Uso de IA: declaração no repositório", 36, GREEN_200),
    ];
    let right: Vec<Svgr> = lines
        .iter()
        .enumerate()
        .map(|(i, &(text, size, fill))| {
            let presence = tween(frame, &EASE_OUT, 0.4 + 0.12 * i as f32, 0.0, 1.0);
            let y = 360.0 + 90.0 * i as f32;
            fframes::svgr!(<text x="1000" y={y} font-family={DISPLAY} font-weight="700" font-size={size} fill={fill} opacity={presence}>{text}</text>)
        })
        .collect();
    let team = tween(frame, &EASE_OUT, 0.3, 0.0, 1.0);
    let names: Vec<Svgr> = ["João Paulo Greidinger dos Reis", "Pamela Laise Santos da Silva", "Igor Neves de Souza"]
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let presence = tween(frame, &EASE_OUT, 0.4 + 0.12 * i as f32, 0.0, 1.0);
            let y = 450.0 + 80.0 * i as f32;
            fframes::svgr!(<text x="260" y={y} font-family={DISPLAY} font-weight="700" font-size="36" fill="#ffffff" opacity={presence}>{name}</text>)
        })
        .collect();
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={GREEN_900} />
        <g transform={format!("translate(0 {rise})")}>
            <text x="260" y="360" font-family={TEXT} font-weight="500" font-size="30" letter-spacing="4" fill={GREEN_200} opacity={team}>"EQUIPE"</text>
            {names}
            <path d="M880 300 V780" stroke="#166534" stroke-width="4" />
            {right}
        </g>
    </g>)
}
