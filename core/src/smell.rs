//! How strongly something smells on each square: one kind of food, or creatures.

use crate::{Grid, SmellConfig};

/// Strengths are kept as whole numbers of this many parts, so that adding and removing
/// a source always cancels exactly.
const PARTS: f64 = 65_536.0;

/// The smell of any number of sources. Each adds `1 / (1 + r^2)` at distance `r`, the short way
/// around the edges, and nothing beyond the range.
pub struct SmellMap {
    grid: Grid,
    /// (columns east, rows south, strength) for each square that one source reaches.
    reach: Vec<(usize, usize, u32)>,
    strength: Vec<u32>,
}

impl SmellMap {
    /// A map without sources.
    pub fn new(config: &SmellConfig, grid: Grid) -> Self {
        let mut reach = Vec::new();
        for y in 0..grid.height {
            for x in 0..grid.width {
                let (across, down) = (x.min(grid.width - x) as f64, y.min(grid.height - y) as f64);
                let r2 = across * across + down * down;
                if r2 <= config.range * config.range {
                    reach.push((x, y, (PARTS / (1.0 + r2)).round() as u32));
                }
            }
        }
        Self { grid, reach, strength: vec![0; grid.size()] }
    }

    /// A source appeared on a square.
    pub fn add(&mut self, position: usize) {
        self.change(position, |here, strength| here + strength);
    }

    /// A source on a square is gone.
    pub fn remove(&mut self, position: usize) {
        self.change(position, |here, strength| here - strength);
    }

    fn change(&mut self, position: usize, change: impl Fn(u32, u32) -> u32) {
        let Grid { width, height } = self.grid;
        let (x, y) = self.grid.coordinates(position);
        for &(across, down, strength) in &self.reach {
            let column = if x + across < width { x + across } else { x + across - width };
            let row = if y + down < height { y + down } else { y + down - height };
            let here = &mut self.strength[row * width + column];
            *here = change(*here, strength);
        }
    }

    pub fn at(&self, position: usize) -> f64 {
        f64::from(self.strength[position]) / PARTS
    }
}
