//! Colors, chosen for a dark background.

use eframe::egui::{Color32, lerp};

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const SURFACE: Color32 = rgb(0x191919);
pub const TEXT: Color32 = rgb(0xefefef);
pub const MUTED_TEXT: Color32 = rgb(0x9c9c9c);
pub const FOOD: Color32 = rgb(0x2c5233);
pub const LINE: Color32 = rgb(0x338ced);
pub const POSITIVE: Color32 = rgb(0x338ced);
pub const NEGATIVE: Color32 = rgb(0xe76624);

/// Families beyond the largest few share this gray.
pub const OTHER_FAMILY: Color32 = rgb(0x9c9c9c);
/// In order of how easily they are told apart. Past the first three, some pairs
/// look alike to color-blind viewers, so hovering also names the family.
/// No green, since it would be lost against the food.
pub const FAMILY: [Color32; 7] =
    [rgb(0x338ced), rgb(0xe76624), rgb(0x00a888), rgb(0xd28e05), rgb(0xe24d8b), rgb(0x9887ef), rgb(0xeb6263)];

/// Violet, magenta, orange, yellow. It gets steadily lighter, so the order still
/// reads without telling the hues apart.
const ENERGY: [Color32; 4] = [rgb(0x7a45f0), rgb(0xe0408f), rgb(0xff8c3a), rgb(0xfff066)];

/// The color for an amount from 0 to 1. Anything outside gets the end color.
pub fn energy(amount: f64) -> Color32 {
    let along = amount.clamp(0.0, 1.0) as f32 * (ENERGY.len() - 1) as f32;
    let i = (along as usize).min(ENERGY.len() - 2);
    let mix = |a: u8, b: u8| lerp(f32::from(a)..=f32::from(b), along - i as f32).round() as u8;
    let (a, b) = (ENERGY[i], ENERGY[i + 1]);
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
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
