//! Colors, fonts and motion shared by every scene.
//!
//! The colors are the Tailwind tokens that the EcoColeta frontend already uses
//! (`bg-gray-100`, `bg-green-600` header, `bg-green-800` footer, the blue, green,
//! yellow and red cards of the Dicas page), so the animation and the screen recording
//! read as the same product.
use fframes::{
    AnimateRuntimeInput, Frame,
    animation::{AnimationRuntime, Easing},
};
use std::sync::LazyLock;

pub const DISPLAY: &str = "Red Hat Display";
pub const TEXT: &str = "Red Hat Text";

pub const PAPER: &str = "#f3f4f6";
pub const INK: &str = "#1f2937";
pub const MUTED: &str = "#4b5563";

/// The scenes that tell the problem: a white just off towards cool grey, and the street
/// map printed under the subject in two cool greys.
pub const PAPER_COOL: &str = "#f6f7f8";
pub const MAP_MINOR: &str = "#d4d8dd";
pub const MAP_MAJOR: &str = "#9ca3ab";

pub const GREEN_100: &str = "#dcfce7";
pub const GREEN_200: &str = "#bbf7d0";
pub const GREEN_500: &str = "#22c55e";
pub const GREEN_600: &str = "#16a34a";
pub const GREEN_700: &str = "#15803d";
pub const GREEN_800: &str = "#166534";
pub const GREEN_900: &str = "#14532d";


pub const BIN_PAPER: &str = "#2563eb";
pub const BIN_GLASS: &str = "#16a34a";
pub const BIN_METAL: &str = "#eab308";
pub const BIN_PLASTIC: &str = "#dc2626";

/// "Simulado" labels: amber, so they never read as part of the app's green UI.
pub const SIMULATED_FILL: &str = "#fffbeb";
pub const SIMULATED_STROKE: &str = "#d97706";
pub const SIMULATED_TEXT: &str = "#78350f";

/// Pending answers of the script (`[Pn]`): violet, a draft color that the final cut drops.
pub const PENDING_FILL: &str = "#f5f3ff";
pub const PENDING_STROKE: &str = "#7c3aed";
pub const PENDING_TEXT: &str = "#4c1d95";

pub static EASE_OUT: LazyLock<AnimationRuntime> =
    LazyLock::new(|| AnimationRuntime::new(0.5, &Easing::EaseOut));
pub static EASE_OUT_LONG: LazyLock<AnimationRuntime> =
    LazyLock::new(|| AnimationRuntime::new(1.2, &Easing::EaseOut));
pub static EASE_IN: LazyLock<AnimationRuntime> =
    LazyLock::new(|| AnimationRuntime::new(0.3, &Easing::EaseIn));
pub static EASE_IN_OUT: LazyLock<AnimationRuntime> =
    LazyLock::new(|| AnimationRuntime::new(0.6, &Easing::EaseInOut));
pub static EASE_IN_OUT_LONG: LazyLock<AnimationRuntime> =
    LazyLock::new(|| AnimationRuntime::new(1.6, &Easing::EaseInOut));
/// Springs settle on their own; 3 s is only the upper bound.
pub static SPRING_SOFT: LazyLock<AnimationRuntime> = LazyLock::new(|| {
    AnimationRuntime::new(3.0, &Easing::Spring { mass: 1.0, stiffness: 150.0, damping: 18.0 })
});
pub static SPRING_SNAPPY: LazyLock<AnimationRuntime> = LazyLock::new(|| {
    AnimationRuntime::new(3.0, &Easing::Spring { mass: 1.0, stiffness: 300.0, damping: 26.0 })
});
/// When a `SPRING_SNAPPY` drop first reaches its target (solved from the spring's
/// mass, stiffness and damping): the moment an object lands, for its sound.
pub const SNAPPY_LANDING: f32 = 0.21;
/// `EASE_IN` lasts 0.3 s, so a fall that uses it lands 0.3 s after it starts.
pub const EASE_IN_LANDING: f32 = 0.3;

pub fn tween(frame: &Frame, runtime: &AnimationRuntime, start: f32, from: f32, to: f32) -> f32 {
    frame.animate_runtime(AnimateRuntimeInput { on_second: start, from, to, animation_runtime: runtime })
}

/// Constant-speed progress from 0 to 1, for motion that must not ease (a sun crossing
/// the sky, a truck driving through the frame).
pub fn linear(seconds: f32, start: f32, duration: f32) -> f32 {
    ((seconds - start) / duration).clamp(0.0, 1.0)
}

/// A triangle from 0 up to 1 and back to 0 over `duration`, for a press or a bounce.
pub fn pulse(seconds: f32, start: f32, duration: f32) -> f32 {
    let progress = linear(seconds, start, duration);
    1.0 - (2.0 * progress - 1.0).abs()
}
