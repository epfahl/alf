//! Colors, chosen for a dark background.

use alf_core::SplittingConfig;
use eframe::egui::{Color32, Stroke, Visuals, lerp};

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const SURFACE: Color32 = rgb(0x17181a);
/// Behind the map, darker than the panels so that food and creatures stand out.
pub const MAP: Color32 = rgb(0x0b0c0d);
/// The most fertile ground. The map color stands for barren ground.
pub const FERTILE: Color32 = rgb(0x173a22);
/// Where the two kinds of food trade energies.
pub const TRADED: Color32 = rgb(0x24324a);
/// Where food smells strongest.
pub const SMELL: Color32 = rgb(0x5c4420);
pub const BUTTON: Color32 = rgb(0x303338);
pub const BORDER: Color32 = rgb(0x44484f);
pub const TEXT: Color32 = rgb(0xf5f5f5);
pub const MUTED_TEXT: Color32 = rgb(0xb8bcc2);
/// Behind white text: the main button and the chosen option.
pub const ACCENT: Color32 = rgb(0x1f6fcc);
pub const FOOD: Color32 = rgb(0x3b7a48);
/// The second kind. Dull, so that it isn't taken for a creature.
pub const FOOD_B: Color32 = rgb(0x8a4a6e);
/// The glow around a creature that signals. See-through, so that food behind it still shows.
pub const SIGNAL: Color32 = Color32::from_rgba_premultiplied(150, 158, 170, 150);
pub const FOOD_LINE: Color32 = rgb(0x62c077);
pub const CREATURES_LINE: Color32 = rgb(0x5aabff);
pub const POSITIVE: Color32 = rgb(0x5aabff);
pub const NEGATIVE: Color32 = rgb(0xff7d3b);

/// Applies these colors to the controls and text that egui draws.
pub fn apply(visuals: &mut Visuals) {
    visuals.panel_fill = SURFACE;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = MAP;
    visuals.weak_text_color = Some(MUTED_TEXT);
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0, TEXT);
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    widgets.inactive.bg_fill = BORDER;
    widgets.inactive.weak_bg_fill = BUTTON;
    for state in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        state.fg_stroke.color = TEXT;
    }
}

/// Families beyond the largest few share this gray.
pub const OTHER_FAMILY: Color32 = rgb(0x9c9c9c);
/// In order of how easily they are told apart. Past the first three, some pairs
/// look alike to color-blind viewers, so hovering also names the family.
/// No green, since it would be lost against the food.
pub const FAMILY: [Color32; 7] =
    [rgb(0x338ced), rgb(0xe76624), rgb(0x00a888), rgb(0xd28e05), rgb(0xe24d8b), rgb(0x9887ef), rgb(0x7fdcf5)];

/// Violet, magenta, orange, yellow. It gets steadily lighter, so the order still
/// reads without telling the hues apart.
const ENERGY: [Color32; 4] = [rgb(0x8455f5), rgb(0xf0559a), rgb(0xff8c3a), rgb(0xfff066)];

/// The color of ground whose food grows at `fertility` times the average rate.
pub fn ground(fertility: f64) -> Color32 {
    MAP.lerp_to_gamma(FERTILE, (fertility / 3.0).min(1.0) as f32)
}

/// The color of ground where creatures sense this much smell, from 0 to 1.
pub fn smell(sensed: f64) -> Color32 {
    MAP.lerp_to_gamma(SMELL, sensed as f32)
}

/// The color for an amount from 0 to 1. Anything outside gets the end color.
pub fn energy(amount: f64) -> Color32 {
    let along = amount.clamp(0.0, 1.0) as f32 * (ENERGY.len() - 1) as f32;
    let i = (along as usize).min(ENERGY.len() - 2);
    let mix = |a: u8, b: u8| lerp(f32::from(a)..=f32::from(b), along - i as f32).round() as u8;
    let (a, b) = (ENERGY[i], ENERGY[i + 1]);
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// The energy drawn in the lightest color: halfway up the splitting range, since few creatures get
/// past it.
pub fn full_energy(splitting: &SplittingConfig) -> f64 {
    (splitting.never_at + splitting.always_at) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_energy_is_lighter() {
        let lightness =
            |c: Color32| 0.2126 * f32::from(c.r()) + 0.7152 * f32::from(c.g()) + 0.0722 * f32::from(c.b());
        let steps: Vec<_> = (0..=20).map(|i| lightness(energy(f64::from(i) / 20.0))).collect();
        assert!(steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
        assert_eq!((energy(-1.0), energy(2.0)), (ENERGY[0], ENERGY[3]));
    }
}
