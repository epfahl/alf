//! How strongly food smells on each square.

use crate::SmellConfig;

/// Strengths are kept as whole numbers of this many parts, so that adding and removing
/// food always cancels exactly.
const PARTS: f64 = 65_536.0;

pub struct SmellMap {
    width: usize,
    height: usize,
    /// (columns east, rows south, strength) for each square that one piece of food reaches.
    reach: Vec<(usize, usize, u32)>,
    strength: Vec<u32>,
}

impl SmellMap {
    /// A map without food. One piece adds `1 / (1 + r^2)` at distance `r`, the short way
    /// around the edges, and nothing beyond the range.
    pub fn new(config: &SmellConfig, width: usize, height: usize) -> Self {
        let mut reach = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let (across, down) = (x.min(width - x) as f64, y.min(height - y) as f64);
                let r2 = across * across + down * down;
                if r2 <= config.range * config.range {
                    reach.push((x, y, (PARTS / (1.0 + r2)).round() as u32));
                }
            }
        }
        Self { width, height, reach, strength: vec![0; width * height] }
    }

    /// Records that food appeared on a square, or that it is gone.
    pub fn change(&mut self, position: usize, appeared: bool) {
        let (x, y) = (position % self.width, position / self.width);
        for &(across, down, strength) in &self.reach {
            let column = if x + across < self.width { x + across } else { x + across - self.width };
            let row = if y + down < self.height { y + down } else { y + down - self.height };
            let here = &mut self.strength[row * self.width + column];
            *here = if appeared { *here + strength } else { *here - strength };
        }
    }

    pub fn at(&self, position: usize) -> f64 {
        f64::from(self.strength[position]) / PARTS
    }
}
