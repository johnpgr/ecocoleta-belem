//! One drawing function per storyboard scene (`storyboard.yaml`). Times inside each
//! function count from the scene's planned start; `lib.rs` hides the cross-fade lead.
use crate::draw::*;
use crate::style::*;
use fframes::{BreakLinesOpts, FFramesContext, FontQuery, Frame, Svgr, TextAlign};
use std::f32::consts::PI;

const BAG_X: f32 = 1060.0;
const BAG_Y: f32 = 845.0;
const DOOR_X: f32 = 470.0;
const DAYS: [&str; 7] = ["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"];

/// The sun's path over the street: it rises on the right, past the lamp post, and
/// climbs to the left over the house as `progress` goes from 0 (dawn) to 0.5 (midday).
fn sun_position(progress: f32) -> (f32, f32) {
    (1450.0 - 1200.0 * progress, 760.0 - 620.0 * (PI * progress).sin())
}

fn street_with_sun(day: f32, sun_progress: f32) -> Svgr<'static> {
    let (sun_x, sun_y) = sun_position(sun_progress);
    fframes::svgr!(<g>
        {sky(day)}
        {sun(sun_x, sun_y)}
        {street()}
    </g>)
}

pub fn s01_hook<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let reveal = tween(frame, &EASE_IN_OUT_LONG, 0.0, 0.5, 1920.0);
    let bag_scale = tween(frame, &SPRING_SNAPPY, 2.0, 0.01, 1.0);
    let (sun_x, sun_y) = sun_position(0.1 * linear(t, 3.0, 5.0));
    let day = 0.35 * linear(t, 3.0, 5.0);
    fframes::svgr!(<g>
        <defs>
            <clipPath id="s01-wipe">
                <rect x="0" y="0" width={reveal} height="1080" />
            </clipPath>
        </defs>
        {sky(day)}
        {sun(sun_x, sun_y)}
        <g clip-path="url(#s01-wipe)">
            {street()}
        </g>
        {trash_bag(BAG_X, BAG_Y, bag_scale, 0.0, 1.0)}
    </g>)
}

/// A wall clock; its hands show `hours` (6.0 is six o'clock).
fn clock(x: f32, y: f32, hours: f32) -> Svgr<'static> {
    let hour_angle = hours * 30.0;
    let minute_angle = hours.fract() * 360.0;
    fframes::svgr!(<g transform={format!("translate({x} {y})")}>
        <circle r="74" fill="#ffffff" stroke="#1f2937" stroke-width="6" />
        <path d="M0 -60 V-50 M60 0 H50 M0 60 V50 M-60 0 H-50" stroke="#1f2937" stroke-width="6" stroke-linecap="round" />
        <g transform={format!("rotate({hour_angle})")}>
            <path d="M0 0 V-34" stroke="#1f2937" stroke-width="9" stroke-linecap="round" />
        </g>
        <g transform={format!("rotate({minute_angle})")}>
            <path d="M0 0 V-52" stroke="#16a34a" stroke-width="6" stroke-linecap="round" />
        </g>
        <circle r="8" fill="#1f2937" />
    </g>)
}

pub fn s02_schedule_problem<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const CUT: f32 = 6.67;
    let t = frame.seconds();
    if t < CUT {
        // The hours run faster and faster while the bag waits on the sidewalk.
        let run = linear(t, 0.0, 5.0).powi(2);
        let hours = 6.0 + 5.0 * run;
        let wobble = 4.0 * (hours.fract() * 2.0 * PI).sin() * (1.0 - hours.fract());
        let flies: Vec<Svgr> = (0..3)
            .map(|i| {
                let phase = i as f32 * 2.1;
                let presence = linear(t, 2.5 + i as f32 * 0.4, 0.4);
                let x = BAG_X + 70.0 * (t * 3.1 + phase).cos();
                let y = BAG_Y - 190.0 + 26.0 * (t * 6.2 + phase).sin();
                fframes::svgr!(<circle cx={x} cy={y} r="6" fill="#1f2937" opacity={presence} />)
            })
            .collect();
        return fframes::svgr!(<g>
            {street_with_sun(0.35 + 0.65 * run, 0.1 + 0.4 * run)}
            {trash_bag(BAG_X, BAG_Y, 1.0, wobble, 1.0)}
            {flies}
            {clock(1760.0, 140.0, hours)}
        </g>);
    }

    // Inside the house, the next day: the bag waits by the door.
    let turn = tween(frame, &EASE_IN_OUT, 8.67, 1.0, 0.02);
    let old_page = (turn * 4.0).min(1.0);
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill="#f5f0e6" />
        <rect x="0" y="820" width="1920" height="260" fill="#d6c7a8" />
        <path d="M0 820 H1920" stroke="#1f2937" stroke-width="5" />
        <rect x="240" y="300" width="300" height="260" rx="10" fill="#dbeafe" stroke="#1f2937" stroke-width="6" />
        <path d="M390 300 V560 M240 430 H540" stroke="#1f2937" stroke-width="5" />
        <rect x="740" y="250" width="300" height="570" rx="8" fill="#166534" stroke="#1f2937" stroke-width="6" />
        <circle cx="1000" cy="560" r="10" fill="#fde68a" />
        <g transform="translate(1440 210)">
            <rect x="0" y="0" width="300" height="330" rx="16" fill="#ffffff" stroke="#1f2937" stroke-width="6" />
            <text x="150" y="245" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="120" fill={INK}>"QUA"</text>
            <g transform={format!("translate(0 80) scale(1 {turn}) translate(0 -80)")} opacity={old_page}>
                <rect x="3" y="80" width="294" height="247" fill="#ffffff" />
                <text x="150" y="245" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="120" fill={MUTED}>"TER"</text>
            </g>
            <rect x="0" y="0" width="300" height="80" rx="16" fill="#16a34a" stroke="#1f2937" stroke-width="6" />
            <path d="M80 -18 V30 M220 -18 V30" stroke="#1f2937" stroke-width="10" stroke-linecap="round" />
        </g>
        {trash_bag(1140.0, 820.0, 1.0, 0.0, 1.0)}
    </g>)
}

pub fn s03_disposal_problem<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let entries: Vec<(f32, f32)> = (0..3)
        .map(|i| {
            let start = 0.4 + i as f32 * 0.12;
            (tween(frame, &SPRING_SOFT, start, -90.0, 0.0), tween(frame, &EASE_OUT, start, 0.0, 1.0))
        })
        .collect();
    let bob = |i: usize| 4.0 * (t * 1.6 + i as f32 * 1.3).sin();
    let mark = tween(frame, &EASE_IN_OUT_LONG, 5.0, 0.0, 1.0);
    let dot = tween(frame, &SPRING_SNAPPY, 6.6, 0.01, 1.0);
    const MARK_LENGTH: f32 = 520.0;
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill="#f3f4f6" />
        <rect x="240" y="740" width="1440" height="40" rx="10" fill="#92400e" stroke="#1f2937" stroke-width="5" />
        <path d="M320 780 V960 M1600 780 V960" stroke="#1f2937" stroke-width="14" stroke-linecap="round" />
        {battery(640.0, 640.0 + entries[0].0 + bob(0), 1.0, entries[0].1)}
        {lamp_bulb(960.0, 642.0 + entries[1].0 + bob(1), 1.0, entries[1].1)}
        {oil_bottle(1280.0, 640.0 + entries[2].0 + bob(2), 1.0, entries[2].1)}
        <path d="M890 250 C890 150 1030 150 1030 240 C1030 300 960 310 960 380 V410" stroke="#16a34a" stroke-width="30"
            stroke-linecap="round" stroke-linejoin="round" fill="none"
            stroke-dasharray={MARK_LENGTH} stroke-dashoffset={MARK_LENGTH * (1.0 - mark)} />
        <circle cx="960" cy="470" r={18.0 * dot} fill="#16a34a" />
    </g>)
}

pub fn s04_who_faces_it<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let windows: Vec<Svgr> = [330.0, 790.0, 1250.0]
        .into_iter()
        .enumerate()
        .map(|(i, x)| {
            let lit = tween(frame, &EASE_OUT, 0.5 + 3.0 * i as f32, 0.0, 1.0);
            fframes::svgr!(<g>
                <rect x={x} y="330" width="340" height="420" rx="10" fill={WINDOW_OFF} stroke="#1f2937" stroke-width="6" />
                <rect x={x} y="330" width="340" height="420" rx="10" fill={WINDOW_ON} opacity={lit} />
                {trash_bag(x + 120.0, 730.0, 0.9, 0.0, lit)}
                <text x={x + 250.0} y="520" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="140" fill={GREEN_700} opacity={lit}>"?"</text>
                <path d={format!("M{} 330 V750 M{x} 540 H{}", x + 170.0, x + 340.0)} stroke="#1f2937" stroke-width="5" opacity={1.0 - lit} />
            </g>)
        })
        .collect();
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill="#1e293b" />
        <rect x="220" y="220" width="1480" height="760" fill="#d6d3d1" stroke="#1f2937" stroke-width="6" />
        <path d="M200 220 H1720" stroke="#1f2937" stroke-width="14" stroke-linecap="round" />
        {windows}
        {pending_label(frame, ctx, "P1 + P2 · situação real da equipe e quem passa por isso", 160.0, 80.0, 1.0)}
    </g>)
}

/// The pin and the name "EcoColeta Belém", centered. The pin falls from
/// `drop_height` px above at `drop_start`; the name is uncovered just after it lands.
fn brand_lockup<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, tip_y: f32, drop_start: f32, drop_height: f32) -> Svgr<'a> {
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
    let landing = drop_start + 0.22;
    let spread = linear(t, landing, 0.8);
    let ripple_opacity = 0.7 * (1.0 - spread) * (spread * 10.0).min(1.0);
    let shadow = (1.0 + fall / drop_height).clamp(0.0, 1.0);
    let reveal = (name_width + 20.0) * linear(t, landing, 0.5) + 0.5;

    fframes::svgr!(<g>
        <defs>
            <clipPath id="brand-wipe">
                <rect x={name_x - 10.0} y={baseline - SIZE as f32} width={reveal} height={SIZE as f32 * 1.4} />
            </clipPath>
        </defs>
        {ripple(pin_x, tip_y, 30.0 + 170.0 * spread, ripple_opacity, GREEN_200)}
        <ellipse cx={pin_x} cy={tip_y + 4.0} rx={44.0 * shadow + 0.5} ry={14.0 * shadow + 0.5} fill="#052e16" opacity={0.35 * presence} />
        {pin(pin_x, tip_y + fall, PIN_SCALE, GREEN_500, presence)}
        <g clip-path="url(#brand-wipe)">
            <text x={name_x} y={baseline} font-family={DISPLAY} font-weight="700" font-size={SIZE} fill="#ffffff">"EcoColeta"</text>
            <text x={name_x + first_width + space} y={baseline} font-family={DISPLAY} font-weight="700" font-size={SIZE} fill={GREEN_200}>"Belém"</text>
        </g>
    </g>)
}

/// Belém's grid of blocks, faint, drifting behind the name.
fn drifting_grid(t: f32) -> Svgr<'static> {
    let drift = -12.0 * t;
    fframes::svgr!(<g transform={format!("translate({drift} 0)")} opacity="0.5">
        <g transform="rotate(-24 960 540)" stroke="#15803d" stroke-width="10">
            <path d="M-400 40 H2400 M-400 200 H2400 M-400 360 H2400 M-400 520 H2400 M-400 680 H2400 M-400 840 H2400 M-400 1000 H2400" />
            <path d="M-200 -600 V1700 M0 -600 V1700 M200 -600 V1700 M400 -600 V1700 M600 -600 V1700 M800 -600 V1700 M1000 -600 V1700 M1200 -600 V1700 M1400 -600 V1700 M1600 -600 V1700 M1800 -600 V1700 M2000 -600 V1700 M2200 -600 V1700" />
        </g>
    </g>)
}

pub fn s05_name<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={GREEN_800} />
        {drifting_grid(t)}
        {brand_lockup(frame, ctx, 610.0, 3.2, 420.0)}
    </g>)
}

const CARD_X: f32 = 1030.0;
const CARD_Y: f32 = 470.0;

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

pub fn s06_map_animation<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const CLICK: f32 = 6.67;
    let t = frame.seconds();
    let (pin_x, pin_y) = project(&POINTS[0]);
    let coast = tween(frame, &EASE_IN_OUT_LONG, 0.2, 0.0, 1.0);
    let dim = tween(frame, &EASE_OUT, CLICK + 0.1, 1.0, 0.35);
    let pins = map_pins(frame, 2.0, Some(0), dim, 1.0, |_| 0.0);
    let cursor_x = tween(frame, &EASE_IN_OUT, 6.0, 1640.0, pin_x + 4.0);
    let cursor_y = tween(frame, &EASE_IN_OUT, 6.0, 1000.0, pin_y - 60.0);
    let cursor_presence = tween(frame, &EASE_OUT, 5.8, 0.0, 1.0) * (1.0 - linear(t, 8.4, 0.3));
    let press = 1.0 - 0.15 * pulse(t, CLICK, 0.2);
    let card_scale = tween(frame, &EASE_OUT, CLICK, 0.6, 1.0);
    let card_opacity = tween(frame, &EASE_OUT, CLICK, 0.0, 1.0);
    fframes::svgr!(<g>
        {map_base()}
        {coastline(coast)}
        {pins}
        {point_card(CARD_X, CARD_Y, &POINTS[0], card_scale, card_opacity)}
        <g transform={format!("translate({cursor_x} {cursor_y}) scale({press}) translate({} {})", -cursor_x, -cursor_y)}>
            {cursor(cursor_x, cursor_y, cursor_presence)}
        </g>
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

pub fn s07_tips_animation<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const ROUTE: [(f32, f32); 4] = [(240.0, 330.0), (600.0, 140.0), (1200.0, 140.0), (1640.0, 310.0)];
    const DROP_X: f32 = 1700.0;
    const DROP_Y: f32 = 360.0;
    let t = frame.seconds();
    let veil = tween(frame, &EASE_OUT, 0.0, 0.0, 1.0);
    let flip = tween(frame, &EASE_IN, 0.0, 1.0, 0.02);
    let card_opacity = 1.0 - linear(t, 0.28, 0.05);
    let dim = tween(frame, &EASE_OUT, 6.6, 1.0, 0.25);

    let bins = [
        (420.0, BIN_PAPER, "papel"),
        (780.0, BIN_GLASS, "vidro"),
        (1140.0, BIN_METAL, "metal"),
        (1500.0, BIN_PLASTIC, "plástico"),
    ];
    let drops = [2.0, 2.6, 3.2, 3.8];
    let bin_shapes: Vec<Svgr> = bins
        .iter()
        .zip(drops)
        .enumerate()
        .map(|(i, (&(x, color, label), drop))| {
            let scale = tween(frame, &SPRING_SNAPPY, 0.35 + 0.09 * i as f32, 0.02, 1.0);
            let bounce = 12.0 * pulse(t, drop + 0.55, 0.25);
            bin(x, 430.0 + bounce, scale, color, label, dim)
        })
        .collect();
    let objects: Vec<Svgr> = bins
        .iter()
        .zip(drops)
        .enumerate()
        .map(|(i, (&(x, _, _), drop))| {
            let y = tween(frame, &EASE_IN_OUT, drop, 110.0, 470.0);
            let opacity = linear(t, drop - 0.15, 0.15) * (1.0 - linear(t, drop + 0.45, 0.12));
            match i {
                0 => paper_sheet(x, y, opacity),
                1 => glass_bottle(x, y, opacity),
                2 => metal_can(x, y, opacity),
                _ => plastic_bottle(x, y, opacity),
            }
        })
        .collect();

    let route_reveal = 0.5 + 1480.0 * linear(t, 7.0, 2.3);
    let travel = |delay: f32| {
        let u = linear(t, 7.0 + delay, 2.1);
        bezier(ROUTE, u * u * (3.0 - 2.0 * u))
    };
    let (battery_x, battery_y) = travel(0.0);
    let (oil_x, oil_y) = travel(0.25);
    let carried = linear(t, 6.8, 0.3) * (1.0 - linear(t, 9.3, 0.3));
    let drop_pin = tween(frame, &SPRING_SNAPPY, 6.8, -120.0, 0.0);
    let drop_presence = tween(frame, &EASE_OUT, 6.8, 0.0, 1.0);
    let arrival = linear(t, 9.4, 0.8);

    fframes::svgr!(<g>
        <defs>
            <clipPath id="s07-route">
                <rect x="200" y="80" width={route_reveal} height="320" />
            </clipPath>
        </defs>
        {map_base()}
        {coastline(1.0)}
        {map_pins(frame, -10.0, Some(0), 0.35, 1.0, |_| 0.0)}
        <rect x="0" y="0" width="1920" height="1080" fill="#f3f4f6" opacity={veil} />
        <g transform={format!("translate({} 0) scale({flip} 1) translate({} 0)", CARD_X + 300.0, -(CARD_X + 300.0))}>
            {point_card(CARD_X, CARD_Y, &POINTS[0], 1.0, card_opacity)}
        </g>
        {bin_shapes}
        {objects}
        <path d="M240 330 C600 140 1200 140 1640 310" clip-path="url(#s07-route)" stroke="#16a34a" stroke-width="8" stroke-linecap="round" stroke-dasharray="2 22" fill="none" />
        {ripple(DROP_X, DROP_Y, 30.0 + 120.0 * arrival, 0.8 * (1.0 - arrival) * (arrival * 10.0).min(1.0), GREEN_600)}
        {pin(DROP_X, DROP_Y + drop_pin, 1.3, GREEN_600, drop_presence)}
        <text x={DROP_X} y={DROP_Y - 170.0} text-anchor="middle" font-family={TEXT} font-weight="500" font-size="36" fill={INK} opacity={drop_presence}>"ponto de entrega"</text>
        {battery(battery_x, battery_y, 0.5, carried)}
        {oil_bottle(oil_x, oil_y, 0.5, carried * linear(t, 7.1, 0.2))}
    </g>)
}

/// A phone showing the app: green header, a map and a pin.
fn phone(x: f32, y: f32, scale: f32, opacity: f32) -> Svgr<'static> {
    fframes::svgr!(<g transform={format!("translate({x} {y}) scale({scale})")} opacity={opacity}>
        <rect x="-90" y="-160" width="180" height="320" rx="26" fill="#1f2937" />
        <rect x="-78" y="-136" width="156" height="272" rx="10" fill="#fbfbf8" />
        <rect x="-78" y="-136" width="156" height="40" fill="#16a34a" />
        <path d="M-78 -40 L78 -80 M-78 30 L78 -10 M-78 100 L78 60 M-30 -96 L10 136" stroke="#e7e5df" stroke-width="10" />
        <g transform="translate(0 40) scale(0.8)">
            <path d="M0 0 C-10 -22 -38 -40 -38 -68 A38 38 0 1 1 38 -68 C38 -40 10 -22 0 0 Z" fill="#16a34a" stroke="#ffffff" stroke-width="5" />
            <circle cx="0" cy="-68" r="14" fill="#ffffff" />
        </g>
    </g>)
}

pub fn s08_benefit<'a>(frame: &mut Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    const PEV_X: f32 = 1430.0;
    let t = frame.seconds();
    let strip = tween(frame, &EASE_OUT, 0.0, -120.0, 0.0);
    let lit = tween(frame, &EASE_OUT, 1.33, 0.0, 1.0);
    let right_day = tween(frame, &EASE_OUT, 1.6, 0.0, 1.0);
    let chips: Vec<Svgr> = DAYS
        .iter()
        .enumerate()
        .map(|(i, &day)| {
            let x = 520.0 + 130.0 * i as f32;
            let glow = if i == 1 { lit } else { 0.0 };
            fframes::svgr!(<g>
                <rect x={x} y="110" width="110" height="64" rx="14" fill="#ffffff" stroke="#1f2937" stroke-width="4" />
                <rect x={x} y="110" width="110" height="64" rx="14" fill="#16a34a" opacity={glow} />
                <text x={x + 55.0} y="153" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="30" fill={INK} opacity={1.0 - glow}>{day}</text>
                <text x={x + 55.0} y="153" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="30" fill="#ffffff" opacity={glow}>{day}</text>
            </g>)
        })
        .collect();

    // The bag walks from the door to the curb, and the truck takes it.
    let walk = tween(frame, &EASE_IN_OUT, 2.0, 0.0, 1.0);
    let bag_x = DOOR_X + (BAG_X - DOOR_X) * walk;
    let bag_y = 800.0 + (BAG_Y - 800.0) * walk - 40.0 * (walk * PI).sin();
    let truck_x = -60.0 + 2560.0 * linear(t, 5.0, 3.0);
    let bag_left = 1.0 - linear(truck_x, BAG_X + 250.0, 60.0);

    let bottle_y = tween(frame, &EASE_IN_OUT, 3.0, 380.0, 560.0);
    let bottle = linear(t, 2.9, 0.15) * (1.0 - linear(t, 3.5, 0.12));
    let right_place = tween(frame, &EASE_OUT, 3.6, 0.0, 1.0);
    let bin_bounce = 10.0 * pulse(t, 3.55, 0.25);
    let phone_scale = tween(frame, &SPRING_SOFT, 8.5, 0.02, 1.0);
    let phone_presence = tween(frame, &EASE_OUT, 8.5, 0.0, 1.0);
    let (sun_x, sun_y) = sun_position(0.24 + 0.03 * linear(t, 0.0, 12.0));
    fframes::svgr!(<g>
        {sky(1.0)}
        {sun(sun_x, sun_y)}
        {street()}
        <g transform={format!("translate(0 {strip})")}>
            {chips}
            <text x="705" y="232" text-anchor="middle" font-family={TEXT} font-weight="500" font-size="36" fill={GREEN_800} opacity={right_day}>"dia certo"</text>
        </g>
        {bin(PEV_X, 540.0 + bin_bounce, 0.82, BIN_GLASS, "", 1.0)}
        {glass_bottle(PEV_X, bottle_y, bottle)}
        <text x={PEV_X} y="500" text-anchor="middle" font-family={TEXT} font-weight="500" font-size="36" fill={GREEN_800} opacity={right_place}>"lugar certo"</text>
        {trash_bag(bag_x, bag_y, 1.0, 0.0, bag_left)}
        {truck(truck_x, 950.0)}
        {phone(850.0, 520.0, phone_scale, phone_presence)}
    </g>)
}

/// A demo scene before its screen recording exists: the browser window with the app's
/// header and a description of what to record, with a slow settle from 1.04 to 1.
fn demo_placeholder<'a>(frame: &mut Frame, path: &'static str, what: &'static str, labels: Svgr<'a>) -> Svgr<'a> {
    let zoom = tween(frame, &EASE_OUT_LONG, 0.0, 1.04, 1.0);
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill="#e5e7eb" />
        <g transform={format!("translate(960 520) scale({zoom}) translate(-960 -520)")}>
            {browser_window(path, recording_placeholder(what))}
        </g>
        {labels}
    </g>)
}

pub fn s09_demo_map<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let label = tween(frame, &EASE_OUT, 0.4, 0.0, 1.0);
    let labels = simulated_label(frame, ctx, "SIMULADO · pontos de teste cadastrados pela equipe", 1720.0, 262.0, label);
    demo_placeholder(frame, "/", "Mapa de Belém com os quatro marcadores", labels)
}

pub fn s10_demo_detail<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let label = tween(frame, &EASE_OUT, 0.4, 0.0, 1.0);
    let schedule = tween(frame, &EASE_OUT, 5.5, 0.0, 1.0);
    let simulated = simulated_label(frame, ctx, "SIMULADO · horário de exemplo [P5]", 1720.0, 262.0, label);
    let info = label_pill(frame, ctx, "Seg · Qua · Sex · 06:00–12:00", 200.0, 262.0, (GREEN_100, GREEN_600, GREEN_900), false, schedule);
    demo_placeholder(
        frame,
        "/ponto/1",
        "Clique na Praça da República e abrir o detalhe",
        fframes::svgr!(<g>{simulated}{info}</g>),
    )
}

pub fn s11_demo_type<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let label = tween(frame, &EASE_OUT, 0.4, 0.0, 1.0);
    let labels = simulated_label(frame, ctx, "SIMULADO · dado de teste [P5]", 1720.0, 262.0, label);
    demo_placeholder(frame, "/ponto/4", "Voltar ao mapa, depois Estação das Docas · Tipo: Orgânico", labels)
}

pub fn s12_demo_tips<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let label = tween(frame, &EASE_OUT, 0.4, 0.0, 1.0);
    let labels = simulated_label(frame, ctx, "Conteúdo fixo no código [P5]", 1720.0, 262.0, label);
    demo_placeholder(frame, "/dicas", "Aba Dicas de Reciclagem · papel, vidro, metal, plástico", labels)
}

pub fn s13_demo_disposal<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let label = tween(frame, &EASE_OUT, 0.4, 0.0, 1.0);
    let labels = simulated_label(frame, ctx, "Conteúdo fixo no código [P5]", 1720.0, 262.0, label);
    demo_placeholder(frame, "/dicas", "Aba Descarte Correto · bloco Resíduos Perigosos", labels)
}

pub fn s14_demo_account<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let label = tween(frame, &EASE_OUT, 0.4, 0.0, 1.0);
    let note = tween(frame, &EASE_OUT, 7.0, 0.0, 1.0);
    let test_user = simulated_label(frame, ctx, "SIMULADO · usuário de teste", 1720.0, 262.0, label);
    let no_feature = simulated_label(frame, ctx, "Login ainda sem função extra", 1720.0, 330.0, note);
    let (path, what) = if t < 6.0 {
        ("/register", "Cadastro com um usuário de teste e a mensagem de sucesso")
    } else {
        ("/login", "Login, depois o cabeçalho troca Login e Cadastro por Sair")
    };
    demo_placeholder(frame, path, what, fframes::svgr!(<g>{test_user}{no_feature}</g>))
}

pub fn s15_demo_technical<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let boxes: Vec<Svgr> = [(200.0, "React + Leaflet"), (750.0, "API Django REST"), (1300.0, "SQLite")]
        .into_iter()
        .enumerate()
        .map(|(i, (x, title))| {
            let start = 0.3 + 0.1 * i as f32;
            let rise = tween(frame, &SPRING_SOFT, start, 50.0, 0.0);
            let presence = tween(frame, &EASE_OUT, start, 0.0, 1.0);
            let icon = match i {
                0 => fframes::svgr!(<g transform={format!("translate({} 500) scale(0.9)", x + 210.0)}>
                        <path d="M0 0 C-10 -22 -38 -40 -38 -68 A38 38 0 1 1 38 -68 C38 -40 10 -22 0 0 Z" fill="#16a34a" stroke="#ffffff" stroke-width="5" />
                        <circle cx="0" cy="-68" r="14" fill="#ffffff" />
                    </g>),
                1 => fframes::svgr!(<text x={x + 210.0} y="482" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="76" fill={GREEN_600}>"{ }"</text>),
                _ => fframes::svgr!(<g transform={format!("translate({} 420)", x + 210.0)}>
                        <path d="M-50 0 V70 A50 16 0 0 0 50 70 V0" fill="#dcfce7" stroke="#16a34a" stroke-width="6" />
                        <ellipse cx="0" cy="0" rx="50" ry="16" fill="#dcfce7" stroke="#16a34a" stroke-width="6" />
                        <path d="M-50 35 A50 16 0 0 0 50 35" fill="none" stroke="#16a34a" stroke-width="6" />
                    </g>),
            };
            fframes::svgr!(<g transform={format!("translate(0 {rise})")} opacity={presence}>
                <rect x={x} y="380" width="420" height="220" rx="24" fill="#ffffff" />
                {icon}
                <text x={x + 210.0} y="566" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="42" fill={INK}>{title}</text>
            </g>)
        })
        .collect();
    let links = tween(frame, &EASE_OUT, 0.8, 0.0, 1.0);
    const LINK: f32 = 110.0;

    // Rows of data leave SQLite and reach the browser through the API, twice, on a lane
    // under the boxes so the whole trip stays visible.
    let packet = |start: f32| {
        let u = linear(t, start, 1.8);
        let x = 1510.0 - 1100.0 * (u * u * (3.0 - 2.0 * u));
        let opacity = linear(t, start - 0.15, 0.15) * (1.0 - linear(t, start + 1.8, 0.15));
        fframes::svgr!(<g transform={format!("translate({x} 650)")} opacity={opacity}>
            <rect x="-44" y="-30" width="88" height="60" rx="10" fill={GREEN_200} />
            <path d="M-30 -12 H30 M-30 2 H30 M-30 16 H14" stroke={GREEN_800} stroke-width="5" stroke-linecap="round" />
        </g>)
    };
    let token_u = linear(t, 9.0, 1.4);
    let token_x = 960.0 - 550.0 * (token_u * token_u * (3.0 - 2.0 * token_u));
    let token = tween(frame, &EASE_OUT, 8.8, 0.0, 1.0) * (1.0 - linear(t, 11.0, 0.3));
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={GREEN_900} />
        <path d="M630 490 H740 M1180 490 H1290" stroke={GREEN_200} stroke-width="8" stroke-linecap="round"
            stroke-dasharray={LINK} stroke-dashoffset={LINK * (1.0 - links)} />
        {boxes}
        {packet(4.5)}
        {packet(6.6)}
        <g transform={format!("translate({token_x} 750)")} opacity={token}>
            <rect x="-80" y="-34" width="160" height="68" rx="34" fill={SUN} />
            <text x="0" y="13" text-anchor="middle" font-family={DISPLAY} font-weight="700" font-size="36" fill={INK}>"JWT"</text>
        </g>
        {pending_label(frame, ctx, "P11 · conhecimento do curso", 160.0, 80.0, 1.0)}
    </g>)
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

pub fn s17_result<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let rise = tween(frame, &SPRING_SOFT, 0.3, 940.0, 0.0);
    let lines = [tween(frame, &EASE_OUT, 1.4, 0.0, 1.0), tween(frame, &EASE_OUT, 1.8, 0.0, 1.0)];
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={PAPER} />
        <g transform={format!("translate(0 {rise})")}>
            {clipboard(BOARD_X, BOARD_Y)}
            {board_lines(lines)}
        </g>
        {pending_label(frame, ctx, "P3 · houve teste com moradores?", 160.0, 80.0, 1.0)}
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
        "P4 · próxima melhoria",
        "A equipe escolhe a melhoria (opções a–d na tabela de pendências). Esta cena anima a melhoria sobre o mapa.",
    )
}

pub fn s20_why<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    improvement_slate(
        frame,
        ctx,
        "P4 · por que essa melhoria",
        "Antes e depois no mesmo enquadramento, ligado às duas medidas: tempo para achar o horário e acerto do dia.",
    )
}

pub fn s21_invitation<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let address = tween(frame, &EASE_OUT, 2.0, 0.0, 1.0);
    let address_rise = tween(frame, &EASE_OUT, 2.0, 20.0, 0.0);
    let pending = pending_label(frame, ctx, "P9 · endereço do repositório", 160.0, 80.0, 1.0);
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={GREEN_800} />
        {drifting_grid(t)}
        {brand_lockup(frame, ctx, 560.0, 0.4, 200.0)}
        <text x="960" y={720.0 + address_rise} text-anchor="middle" font-family={TEXT} font-weight="500" font-size="48" fill={GREEN_200} opacity={address}>"github.com/[P9]"</text>
        {pending}
    </g>)
}

pub fn s22_credits<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let rise = 40.0 * (1.0 - linear(t, 0.0, 10.0));
    let lines = [
        ("Sistemas Multimídia · UNAMA", 48usize, "#ffffff"),
        ("Prof. Rodrigo Medeiros Costa", 40, "#ffffff"),
        ("Voz: [P7]", 36, GREEN_200),
        ("Música: [P8]", 36, GREEN_200),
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
    let team_label = pending_label(frame, ctx, "P6 · nomes da equipe", 260.0, 400.0, team);
    fframes::svgr!(<g>
        <rect x="0" y="0" width="1920" height="1080" fill={GREEN_900} />
        <g transform={format!("translate(0 {rise})")}>
            <text x="260" y="360" font-family={TEXT} font-weight="500" font-size="30" letter-spacing="4" fill={GREEN_200} opacity={team}>"EQUIPE"</text>
            {team_label}
            <path d="M880 300 V780" stroke="#166534" stroke-width="4" />
            {right}
        </g>
    </g>)
}
