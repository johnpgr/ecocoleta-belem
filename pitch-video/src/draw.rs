//! Drawings of the EcoColeta world: the street, the bag, the truck, the map of Belém
//! with the collection points of the app's database, the bins of the Dicas page, the
//! browser window that holds the screen recording, and the draft labels.
//!
//! Static markup (no `{}` inside) is hashed once and cached by the renderer, so each
//! drawing keeps its geometry literal and receives only its position and state.
use crate::style::*;
use fframes::{FFramesContext, FontQuery, Frame, Svgr};


/// The four collection points as stored in `backend/db.sqlite3` (table `api_pontocoleta`),
/// in the order of their ids. The team typed them in for testing (pending P5).
pub struct CollectionPoint {
    pub name: &'static str,
    pub latitude: f64,
    pub longitude: f64,
    pub schedule_days: &'static str,
    pub schedule_hours: &'static str,
    pub waste_type: &'static str,
}

pub static POINTS: [CollectionPoint; 4] = [
    CollectionPoint {
        name: "Praça da República",
        latitude: -1.4558,
        longitude: -48.4902,
        schedule_days: "Segunda, Quarta, Sexta",
        schedule_hours: "06:00 – 12:00",
        waste_type: "Tipo: comum",
    },
    CollectionPoint {
        name: "Praça Batista Campos",
        latitude: -1.452,
        longitude: -48.4889,
        schedule_days: "Terça, Quinta",
        schedule_hours: "07:00 – 11:00",
        waste_type: "Tipo: reciclável",
    },
    CollectionPoint {
        name: "Av. Nazaré",
        latitude: -1.4489,
        longitude: -48.4856,
        schedule_days: "Terça, Quinta, Sábado",
        schedule_hours: "05:30 – 11:30",
        waste_type: "Tipo: comum",
    },
    CollectionPoint {
        name: "Estação das Docas",
        latitude: -1.4601,
        longitude: -48.4931,
        schedule_days: "Segunda, Quarta",
        schedule_hours: "06:30 – 10:30",
        waste_type: "Tipo: orgânico",
    },
];

/// Equirectangular projection of the points' bounding box onto the frame. At this
/// latitude one degree of longitude and one of latitude differ by under 0.04 %, so a
/// single scale keeps the real proportions between the points.
pub fn project(point: &CollectionPoint) -> (f32, f32) {
    const CENTER_LONGITUDE: f64 = -48.48935;
    const CENTER_LATITUDE: f64 = -1.4545;
    const PIXELS_PER_DEGREE: f64 = 50_000.0;
    let x = 1000.0 + (point.longitude - CENTER_LONGITUDE) * PIXELS_PER_DEGREE;
    let y = 540.0 - (point.latitude - CENTER_LATITUDE) * PIXELS_PER_DEGREE;
    (x as f32, y as f32)
}

/// A map pin in the shape of the app's Leaflet marker; its tip touches (`x`, `y`).
pub fn pin(x: f32, y: f32, scale: f32, fill: &'static str, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) scale({scale})")} opacity={opacity}>
        <ellipse cx="0" cy="2" rx="20" ry="7" fill="#1f2937" opacity="0.18" />
        <path d="M0 0 C-10 -22 -38 -40 -38 -68 A38 38 0 1 1 38 -68 C38 -40 10 -22 0 0 Z" fill={fill} stroke="#ffffff" stroke-width="5" stroke-linejoin="round" />
        <circle cx="0" cy="-68" r="14" fill="#ffffff" />
    </g>)
}

/// The ring that spreads where a pin lands.
pub fn ripple(x: f32, y: f32, radius: f32, opacity: f32, stroke: &'static str) -> Svgr<'static> {
    fframes::svgr!(<ellipse cx={x} cy={y} rx={radius} ry={radius * 0.34} fill="none" stroke={stroke} stroke-width="4" opacity={opacity} />)
}

/// Water of the Baía do Guajará on the west, the city on the east with a street grid
/// turned like Belém's central blocks. A schematic, not a survey.
pub fn map_base() -> Svgr<'static> {
    fframes::svgr!(<g>
        <defs>
            <clipPath id="map-land">
                <path d="M760 0 C700 160 800 300 740 470 C690 610 770 700 730 860 C700 980 760 1040 750 1080 L1920 1080 L1920 0 Z" />
            </clipPath>
        </defs>
        <rect x="0" y="0" width="1920" height="1080" fill="#c7e3ea" />
        <path d="M120 300 C220 280 300 320 400 300 M180 760 C280 740 360 780 460 760 M80 980 C180 960 260 1000 360 980" stroke="#a9d1db" stroke-width="5" stroke-linecap="round" fill="none" />
        <path d="M760 0 C700 160 800 300 740 470 C690 610 770 700 730 860 C700 980 760 1040 750 1080 L1920 1080 L1920 0 Z" fill="#fbfbf8" />
        <g clip-path="url(#map-land)">
            <g transform="rotate(-24 1300 540)" stroke="#e7e5df" stroke-width="12" stroke-linecap="round">
                <path d="M500 60 H2300 M500 200 H2300 M500 340 H2300 M500 480 H2300 M500 620 H2300 M500 760 H2300 M500 900 H2300 M500 1040 H2300" />
                <path d="M700 -400 V1500 M860 -400 V1500 M1020 -400 V1500 M1180 -400 V1500 M1340 -400 V1500 M1500 -400 V1500 M1660 -400 V1500 M1820 -400 V1500" />
            </g>
            <path d="M780 900 L1960 120" stroke="#e2dfd6" stroke-width="22" stroke-linecap="round" />
        </g>
        <text x="380" y="530" text-anchor="middle" font-family="Red Hat Text" font-weight="500" font-size="32" letter-spacing="4" fill="#4b7f8c">"BAÍA DO"</text>
        <text x="380" y="574" text-anchor="middle" font-family="Red Hat Text" font-weight="500" font-size="32" letter-spacing="4" fill="#4b7f8c">"GUAJARÁ"</text>
    </g>)
}

/// The shore line, drawn on as `progress` goes from 0 to 1.
pub fn coastline(progress: f32) -> Svgr<'static> {
    const LENGTH: f32 = 1200.0;
    fframes::svgr!(<path d="M760 0 C700 160 800 300 740 470 C690 610 770 700 730 860 C700 980 760 1040 750 1080"
        stroke="#4b7f8c" stroke-width="5" fill="none" stroke-dasharray={LENGTH} stroke-dashoffset={LENGTH * (1.0 - progress)} />)
}

/// A name next to a map pin, with a white halo so it stays readable over streets.
pub fn point_label(x: f32, y: f32, name: &'static str, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<text x={x + 40.0} y={y - 58.0} font-family={TEXT} font-weight="500" font-size="30" fill={INK}
        stroke={PAPER_COOL} stroke-width="10" paint-order="stroke" stroke-linejoin="round" opacity={opacity}>{name}</text>)
}

pub fn cursor(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y})")} opacity={opacity}>
        <path d="M0 0 L0 62 L16 47 L28 74 L40 68 L28 42 L50 42 Z" fill="#ffffff" stroke="#1f2937" stroke-width="4" stroke-linejoin="round" />
    </g>)
}

/// The width of a label pill: its text plus 32 px of padding on each side. The renderer sets
/// this text about 4 % wider than `text_width` measures it, so the text is centered and the
/// difference splits between both paddings.
pub fn label_width<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, text: &'a str) -> f32 {
    let font = FontQuery { family: DISPLAY, size: 28, weight: 700, ..Default::default() };
    frame.text_width(ctx, font, text).unwrap_or(text.len() * 16) as f32 + 64.0
}

/// A label pill 56 px tall.
pub fn label_pill<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &'a str,
    left: f32,
    y: f32,
    colors: (&'static str, &'static str, &'static str),
    opacity: f32,
) -> Svgr<'a> {
    let width = label_width(frame, ctx, text);
    let (fill, stroke, ink) = colors;
    fframes::svgr!(<g opacity={opacity}>
        <rect x={left} y={y} width={width} height="56" rx="28" fill={fill} stroke={stroke} stroke-width="3" />
        <text x={left + width / 2.0} y={y + 38.0} text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="28" fill={ink}>{text}</text>
    </g>)
}

/// The on-screen "SIMULADO" mark the assignment requires on mocked parts, right-aligned
/// at `right`.
pub fn simulated_label<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &'a str,
    right: f32,
    y: f32,
    opacity: f32,
) -> Svgr<'a> {
    let width = label_width(frame, ctx, text);
    label_pill(frame, ctx, text, right - width, y, (SIMULATED_FILL, SIMULATED_STROKE, SIMULATED_TEXT), opacity)
}

/// A clipboard whose clip is centered at (`x`, `y`).
pub fn clipboard(x: f32, y: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y})")}>
        <rect x="-420" y="0" width="840" height="780" rx="30" fill="#166534" stroke="#1f2937" stroke-width="5" />
        <rect x="-380" y="70" width="760" height="670" rx="14" fill="#ffffff" stroke="#1f2937" stroke-width="4" />
        <rect x="-130" y="-26" width="260" height="70" rx="16" fill="#9ca3af" stroke="#1f2937" stroke-width="5" />
        <circle cx="0" cy="-2" r="12" fill="#1f2937" />
    </g>)
}

pub fn stopwatch(x: f32, y: f32, hand_degrees: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y})")}>
        <rect x="-10" y="-58" width="20" height="16" rx="4" fill="#1f2937" />
        <circle cx="0" cy="0" r="42" fill="#ffffff" stroke="#1f2937" stroke-width="6" />
        <g transform={format!("rotate({hand_degrees})")}>
            <path d="M0 0 V-30" stroke="#16a34a" stroke-width="6" stroke-linecap="round" />
        </g>
        <circle cx="0" cy="0" r="6" fill="#1f2937" />
    </g>)
}

pub fn calendar_check(x: f32, y: f32, check_length: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y})")}>
        <rect x="-42" y="-38" width="84" height="80" rx="10" fill="#ffffff" stroke="#1f2937" stroke-width="6" />
        <rect x="-42" y="-38" width="84" height="22" rx="10" fill="#16a34a" />
        <path d="M-22 -50 V-28 M22 -50 V-28" stroke="#1f2937" stroke-width="6" stroke-linecap="round" />
        <path d="M-20 10 L-4 24 L22 -4" stroke="#16a34a" stroke-width="7" stroke-linecap="round" stroke-linejoin="round" fill="none"
            stroke-dasharray="70" stroke-dashoffset={70.0 - check_length * 70.0} />
    </g>)
}
