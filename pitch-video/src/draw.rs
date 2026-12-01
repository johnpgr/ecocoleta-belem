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

/// The sky above the street: dawn below, daylight fading in over it as `day` goes 0 to 1.
pub fn sky(day: f32) -> Svgr<'static> {
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="800" fill="#fcd9b6" />
        <rect x="0" y="0" width="1920" height="800" fill="#dbeafe" opacity={day} />
    </g>)
}

pub fn sun(x: f32, y: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y})")}>
        <circle r="96" fill="#fde68a" opacity="0.45" />
        <circle r="62" fill={SUN} />
    </g>)
}

/// Ground, sidewalk, road, a house with its gate, a lamp post and a mango tree
/// (mangueiras line the streets of Belém).
pub fn street() -> Svgr<'static> {
    fframes::svgr!(<g>
        <rect x="0" y="800" width="1920" height="60" fill="#e5e7eb" />
        <rect x="0" y="860" width="1920" height="220" fill="#9ca3af" />
        <path d="M0 860 H1920" stroke="#6b7280" stroke-width="6" />
        <path d="M0 970 H1920" stroke="#f9fafb" stroke-width="8" stroke-dasharray="80 60" />
        <path d="M0 800 H1920" stroke="#1f2937" stroke-width="5" />

        <path d="M206 512 L470 330 L734 512 Z" fill="#15803d" stroke="#1f2937" stroke-width="5" stroke-linejoin="round" />
        <rect x="240" y="500" width="460" height="300" fill="#ffffff" stroke="#1f2937" stroke-width="5" />
        <rect x="420" y="640" width="100" height="160" rx="6" fill="#166534" stroke="#1f2937" stroke-width="5" />
        <circle cx="500" cy="725" r="7" fill="#fde68a" />
        <rect x="285" y="565" width="95" height="80" rx="6" fill="#e0f2fe" stroke="#1f2937" stroke-width="5" />
        <rect x="560" y="565" width="95" height="80" rx="6" fill="#e0f2fe" stroke="#1f2937" stroke-width="5" />
        <path d="M332 565 V645 M607 565 V645" stroke="#1f2937" stroke-width="4" />

        <path d="M700 728 H1000 M700 760 H1000" stroke="#1f2937" stroke-width="4" />
        <path d="M720 712 V800 M760 712 V800 M800 712 V800 M840 712 V800 M880 712 V800 M920 712 V800 M960 712 V800 M1000 712 V800" stroke="#1f2937" stroke-width="5" stroke-linecap="round" />

        <path d="M1180 800 V420 H1250" stroke="#1f2937" stroke-width="10" stroke-linecap="round" fill="none" />
        <path d="M1226 420 H1274 L1262 448 H1238 Z" fill="#1f2937" />
        <circle cx="1250" cy="456" r="10" fill="#fde68a" />

        <rect x="1700" y="600" width="44" height="200" rx="8" fill="#92400e" stroke="#1f2937" stroke-width="5" />
        <circle cx="1620" cy="590" r="96" fill="#15803d" stroke="#1f2937" stroke-width="5" />
        <circle cx="1820" cy="590" r="96" fill="#15803d" stroke="#1f2937" stroke-width="5" />
        <circle cx="1722" cy="520" r="150" fill="#16a34a" stroke="#1f2937" stroke-width="5" />
        <circle cx="1670" cy="500" r="12" fill="#eab308" />
        <circle cx="1780" cy="560" r="12" fill="#eab308" />
        <circle cx="1730" cy="430" r="12" fill="#eab308" />
    </g>)
}

/// A tied green garbage bag standing on its base at (`x`, `y`).
pub fn trash_bag(x: f32, y: f32, scale: f32, tilt: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) rotate({tilt}) scale({scale})")} opacity={opacity}>
        <path d="M-62 0 C-80 -58 -62 -110 -18 -124 L-34 -152 L-8 -140 L0 -156 L8 -140 L34 -152 L18 -124 C62 -110 80 -58 62 0 Z" fill="#22c55e" stroke="#1f2937" stroke-width="5" stroke-linejoin="round" />
        <path d="M-34 -30 C-40 -62 -30 -88 -12 -100" stroke="#bbf7d0" stroke-width="6" stroke-linecap="round" fill="none" />
    </g>)
}

/// A garbage truck whose front bumper is at (`x`, `y`), driving to the right.
pub fn truck(x: f32, y: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y})")}>
        <rect x="-440" y="-240" width="300" height="200" rx="14" fill="#16a34a" stroke="#1f2937" stroke-width="5" />
        <rect x="-440" y="-120" width="300" height="20" fill="#ffffff" />
        <path d="M-140 -180 H-40 L0 -110 V-40 H-140 Z" fill="#15803d" stroke="#1f2937" stroke-width="5" stroke-linejoin="round" />
        <path d="M-122 -164 H-50 L-22 -116 H-122 Z" fill="#e0f2fe" stroke="#1f2937" stroke-width="4" />
        <circle cx="-370" cy="-34" r="36" fill="#1f2937" />
        <circle cx="-230" cy="-34" r="36" fill="#1f2937" />
        <circle cx="-60" cy="-34" r="36" fill="#1f2937" />
        <circle cx="-370" cy="-34" r="13" fill="#9ca3af" />
        <circle cx="-230" cy="-34" r="13" fill="#9ca3af" />
        <circle cx="-60" cy="-34" r="13" fill="#9ca3af" />
    </g>)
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
        stroke="#fbfbf8" stroke-width="10" paint-order="stroke" stroke-linejoin="round" opacity={opacity}>{name}</text>)
}

/// A recycling bin of the Dicas page colors, its lid top at (`x`, `y`).
pub fn bin(x: f32, y: f32, scale: f32, color: &'static str, label: &'static str, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) scale({scale})")} opacity={opacity}>
        <path d="M-110 30 L110 30 L90 262 L-90 262 Z" fill={color} stroke="#1f2937" stroke-width="5" stroke-linejoin="round" />
        <path d="M-50 90 L-44 220 M0 90 V220 M50 90 L44 220" stroke="#ffffff" stroke-width="6" stroke-linecap="round" opacity="0.45" />
        <rect x="-126" y="0" width="252" height="36" rx="10" fill={color} stroke="#1f2937" stroke-width="5" />
        <rect x="-52" y="12" width="104" height="12" rx="6" fill="#1f2937" opacity="0.55" />
        <text x="0" y="330" text-anchor="middle" font-family={TEXT} font-weight="500" font-size="40" fill={INK}>{label}</text>
    </g>)
}

pub fn paper_sheet(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) rotate(-8)")} opacity={opacity}>
        <rect x="-40" y="-52" width="80" height="104" rx="4" fill="#ffffff" stroke="#1f2937" stroke-width="4" />
        <path d="M-24 -28 H24 M-24 -10 H24 M-24 8 H24 M-24 26 H8" stroke="#2563eb" stroke-width="4" stroke-linecap="round" />
    </g>)
}

pub fn glass_bottle(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) rotate(10)")} opacity={opacity}>
        <path d="M-12 -70 H12 V-44 C34 -30 34 -14 34 0 V56 C34 64 28 70 20 70 H-20 C-28 70 -34 64 -34 56 V0 C-34 -14 -34 -30 -12 -44 Z" fill="#86efac" stroke="#166534" stroke-width="4" stroke-linejoin="round" />
        <rect x="-14" y="-82" width="28" height="14" rx="3" fill="#166534" />
    </g>)
}

pub fn metal_can(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) rotate(-6)")} opacity={opacity}>
        <rect x="-32" y="-52" width="64" height="104" rx="10" fill="#cbd5e1" stroke="#1f2937" stroke-width="4" />
        <path d="M-32 -30 H32 M-32 30 H32" stroke="#eab308" stroke-width="8" />
        <ellipse cx="0" cy="-52" rx="32" ry="8" fill="#e2e8f0" stroke="#1f2937" stroke-width="4" />
    </g>)
}

pub fn plastic_bottle(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) rotate(-12)")} opacity={opacity}>
        <path d="M-10 -74 H10 V-56 C30 -46 30 -30 30 -18 V60 C30 68 24 74 16 74 H-16 C-24 74 -30 68 -30 60 V-18 C-30 -30 -30 -46 -10 -56 Z" fill="#bfdbfe" stroke="#1d4ed8" stroke-width="4" stroke-linejoin="round" />
        <path d="M-30 0 H30 M-30 24 H30" stroke="#dc2626" stroke-width="6" />
        <rect x="-13" y="-88" width="26" height="16" rx="3" fill="#dc2626" />
    </g>)
}

pub fn battery(x: f32, y: f32, scale: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) scale({scale})")} opacity={opacity}>
        <rect x="-18" y="-128" width="36" height="22" rx="4" fill="#9ca3af" stroke="#1f2937" stroke-width="4" />
        <rect x="-46" y="-110" width="92" height="210" rx="14" fill="#1f2937" />
        <rect x="-46" y="-110" width="92" height="56" rx="14" fill="#fbbf24" />
        <rect x="-46" y="-70" width="92" height="16" fill="#fbbf24" />
        <path d="M-14 10 H14 M0 -4 V24" stroke="#fbbf24" stroke-width="7" stroke-linecap="round" />
    </g>)
}

pub fn lamp_bulb(x: f32, y: f32, scale: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) scale({scale})")} opacity={opacity}>
        <circle cx="0" cy="-56" r="70" fill="#fef9c3" stroke="#1f2937" stroke-width="5" />
        <path d="M-22 -40 C-10 -70 10 -70 22 -40" stroke="#eab308" stroke-width="5" fill="none" stroke-linecap="round" />
        <path d="M-34 8 H34 L28 40 H-28 Z" fill="#fef9c3" stroke="#1f2937" stroke-width="5" stroke-linejoin="round" />
        <rect x="-30" y="40" width="60" height="58" rx="8" fill="#9ca3af" stroke="#1f2937" stroke-width="5" />
        <path d="M-30 60 H30 M-30 78 H30" stroke="#1f2937" stroke-width="4" />
    </g>)
}

pub fn oil_bottle(x: f32, y: f32, scale: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) scale({scale})")} opacity={opacity}>
        <rect x="-18" y="-130" width="36" height="24" rx="5" fill="#a16207" stroke="#1f2937" stroke-width="4" />
        <path d="M-16 -108 H16 V-86 C50 -70 56 -46 56 -20 V84 C56 94 48 100 38 100 H-38 C-48 100 -56 94 -56 84 V-20 C-56 -46 -50 -70 -16 -86 Z" fill="#f2c14e" stroke="#1f2937" stroke-width="5" stroke-linejoin="round" />
        <path d="M0 4 C-18 30 -22 42 -22 52 C-22 66 -12 74 0 74 C12 74 22 66 22 52 C22 42 18 30 0 4 Z" fill="#ffffff" opacity="0.75" />
    </g>)
}

pub fn cursor(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y})")} opacity={opacity}>
        <path d="M0 0 L0 62 L16 47 L28 74 L40 68 L28 42 L50 42 Z" fill="#ffffff" stroke="#1f2937" stroke-width="4" stroke-linejoin="round" />
    </g>)
}

/// The popup of a collection point, in the layout of the app's detail page: name,
/// days, hours, type. Its left edge sits at (`x`, `y`) and it opens from there.
pub fn point_card(x: f32, y: f32, point: &'static CollectionPoint, scale: f32, opacity: f32) -> Svgr<'static> {
    let shift_x = x * (1.0 - scale);
    let shift_y = (y + 130.0) * (1.0 - scale);
    fframes::svgr!(<g transform={format!("translate({shift_x} {shift_y}) scale({scale})")} opacity={opacity}>
        <g transform={format!("translate({x} {y})")}>
            <path d="M0 110 L-34 130 L0 150 Z" fill="#ffffff" />
            <rect x="0" y="0" width="600" height="260" rx="22" fill="#ffffff" stroke="#bbf7d0" stroke-width="4" />
            <rect x="0" y="0" width="12" height="260" rx="6" fill="#16a34a" />
            <text x="44" y="66" font-family={DISPLAY} font-weight="700" font-size="44" fill={INK}>{point.name}</text>
            <text x="44" y="122" font-family={TEXT} font-weight="400" font-size="34" fill={MUTED}>{point.schedule_days}</text>
            <text x="44" y="188" font-family={DISPLAY} font-weight="700" font-size="56" fill={GREEN_700}>{point.schedule_hours}</text>
            <text x="44" y="234" font-family={TEXT} font-weight="500" font-size="30" fill={MUTED}>{point.waste_type}</text>
        </g>
    </g>)
}

/// A browser window with the app's green header, holding the screen recording (or,
/// until it exists, a placeholder of what it must show).
pub fn browser_window(url_path: &'static str, content: Svgr<'static>) -> Svgr<'static> {
    fframes::svgr!(<g>
        <rect x="160" y="110" width="1600" height="820" rx="24" fill="#f3f4f6" stroke="#9ca3af" stroke-width="3" />
        <path d="M160 166 V134 A24 24 0 0 1 184 110 H1736 A24 24 0 0 1 1760 134 V166 Z" fill="#e5e7eb" />
        <circle cx="200" cy="138" r="9" fill="#f87171" />
        <circle cx="230" cy="138" r="9" fill="#fbbf24" />
        <circle cx="260" cy="138" r="9" fill="#34d399" />
        <rect x="300" y="120" width="820" height="36" rx="18" fill="#ffffff" />
        <text x="324" y="148" font-family={TEXT} font-weight="400" font-size="28" fill={MUTED}>"localhost:5173" {url_path}</text>
        <rect x="160" y="166" width="1600" height="76" fill="#16a34a" />
        <text x="200" y="217" font-family={DISPLAY} font-weight="700" font-size="36" fill="#ffffff">"EcoColeta"</text>
        <text x="1720" y="215" text-anchor="end" font-family={TEXT} font-weight="500" font-size="28" fill="#ffffff">"Mapa    Dicas    Login    Cadastro"</text>
        {content}
    </g>)
}

/// What the screen recording of a demo scene must show, until the recording exists (P10).
pub fn recording_placeholder(what: &'static str) -> Svgr<'static> {
    fframes::svgr!(<g>
        <rect x="360" y="320" width="1200" height="540" rx="28" fill="none" stroke="#9ca3af" stroke-width="4" stroke-dasharray="22 16" />
        <circle cx="960" cy="500" r="62" fill="#16a34a" />
        <path d="M940 466 L996 500 L940 534 Z" fill="#ffffff" />
        <text x="960" y="640" text-anchor="middle" font-family={DISPLAY} font-weight="500" font-size="48" fill={INK}>"Gravação de tela · P10"</text>
        <text x="960" y="704" text-anchor="middle" font-family={TEXT} font-weight="400" font-size="34" fill={MUTED}>{what}</text>
    </g>)
}

pub fn label_pill<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &'a str,
    left: f32,
    y: f32,
    colors: (&'static str, &'static str, &'static str),
    dashed: bool,
    opacity: f32,
) -> Svgr<'a> {
    let font = FontQuery { family: DISPLAY, size: 28, weight: 700, ..Default::default() };
    // The renderer sets this text about 4 % wider than `text_width` measures it, so the
    // text is centered and the difference splits between both paddings.
    let width = frame.text_width(ctx, font, text).unwrap_or(text.len() * 16) as f32 + 64.0;
    let (fill, stroke, ink) = colors;
    let dash = if dashed { "10 8" } else { "none" };
    fframes::svgr!(<g opacity={opacity}>
        <rect x={left} y={y} width={width} height="56" rx="28" fill={fill} stroke={stroke} stroke-width="3" stroke-dasharray={dash} />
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
    let font = FontQuery { family: DISPLAY, size: 28, weight: 700, ..Default::default() };
    let width = frame.text_width(ctx, font, text).unwrap_or(text.len() * 16) as f32 + 64.0;
    label_pill(frame, ctx, text, right - width, y, (SIMULATED_FILL, SIMULATED_STROKE, SIMULATED_TEXT), false, opacity)
}

/// A mark for content that waits on an answer of the script's "Pendências" table.
pub fn pending_label<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &'a str,
    left: f32,
    y: f32,
    opacity: f32,
) -> Svgr<'a> {
    label_pill(frame, ctx, text, left, y, (PENDING_FILL, PENDING_STROKE, PENDING_TEXT), true, opacity)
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
