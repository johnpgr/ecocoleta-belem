//! Sound effects generated with the ElevenLabs Sound Effects API (prompts in
//! `data/sfx/`, see `ai-log.md`).
//!
//! `hit` is where the sound lands in its file, measured on a 5 ms RMS envelope: the
//! loudest window for impacts and clicks, the onset for tones and the bed. `gain_db`
//! brings that loudest window to about -24 dB for impacts and -27 to -30 dB for small
//! interface sounds, 10 to 18 dB under the voice peaks (about -11.5 dB after its gain).

#[derive(Debug)]
pub struct Effect {
    pub file: &'static str,
    pub hit: f32,
    pub gain_db: f32,
    /// A bed fades in and out over `BED_FADE`. It is not ducked: at -40 LUFS it already
    /// sits more than 20 LU under the voice.
    pub bed: bool,
}

/// An effect placed so that its hit lands `at` seconds after the scene's content starts.
/// `pan` follows where the event happens on screen, kept within ±0.4 so nothing leaves
/// one ear.
#[derive(Debug)]
pub struct Cue {
    pub effect: Effect,
    pub at: f32,
    pub pan: f32,
}

pub const BED_FADE: f32 = 1.0;

pub const STREET_AMBIENCE: Effect = Effect { file: "sfx-ambiente-rua.mp3", hit: 0.0, gain_db: 3.0, bed: true };
pub const AIR_SWELL: Effect = Effect { file: "sfx-zoom-ar.mp3", hit: 0.663, gain_db: 0.0, bed: false };
pub const BAG_DROP: Effect = Effect { file: "sfx-saco-cai.mp3", hit: 0.075, gain_db: -13.0, bed: false };
pub const CLOCK_TICK: Effect = Effect { file: "sfx-relogio-tique.mp3", hit: 0.030, gain_db: -13.0, bed: false };
pub const PAGE_FLIP: Effect = Effect { file: "sfx-pagina-vira.mp3", hit: 0.644, gain_db: -2.5, bed: false };
pub const CARD_POP: Effect = Effect { file: "sfx-cartao-pop.mp3", hit: 0.035, gain_db: -15.5, bed: false };
pub const BADGE_TICK: Effect = Effect { file: "sfx-selo-tique.mp3", hit: 0.035, gain_db: -22.0, bed: false };
pub const DENIED: Effect = Effect { file: "sfx-negado.mp3", hit: 0.0, gain_db: -20.0, bed: false };
pub const PIN_TOK: Effect = Effect { file: "sfx-pino-tok.mp3", hit: 0.030, gain_db: -12.0, bed: false };
/// The four pins of s06 land within 0.3 s; quieter so the run does not stack up.
pub const PIN_TOK_SOFT: Effect = Effect { file: "sfx-pino-tok.mp3", hit: 0.030, gain_db: -18.0, bed: false };
pub const MOUSE_CLICK: Effect = Effect { file: "sfx-mouse-clique.mp3", hit: 0.229, gain_db: -12.0, bed: false };
pub const PAPER_DROP: Effect = Effect { file: "sfx-papel-cai.mp3", hit: 0.0, gain_db: -9.0, bed: false };
pub const GLASS_DROP: Effect = Effect { file: "sfx-vidro-cai.mp3", hit: 0.100, gain_db: -15.0, bed: false };
pub const METAL_DROP: Effect = Effect { file: "sfx-metal-cai.mp3", hit: 0.035, gain_db: -17.0, bed: false };
pub const PLASTIC_DROP: Effect = Effect { file: "sfx-plastico-cai.mp3", hit: 0.025, gain_db: -18.0, bed: false };
pub const SWISH: Effect = Effect { file: "sfx-deslize.mp3", hit: 0.933, gain_db: 11.0, bed: false };
pub const ARRIVAL_CHIME: Effect = Effect { file: "sfx-chegada-sino.mp3", hit: 0.0, gain_db: -21.0, bed: false };
pub const DAY_DING: Effect = Effect { file: "sfx-dia-ding.mp3", hit: 0.010, gain_db: -20.5, bed: false };
pub const TRUCK_PASS: Effect = Effect { file: "sfx-caminhao-passa.mp3", hit: 0.569, gain_db: 0.0, bed: false };
pub const BOTTLE_IN_BIN: Effect = Effect { file: "sfx-garrafa-lixeira.mp3", hit: 0.045, gain_db: -15.0, bed: false };
