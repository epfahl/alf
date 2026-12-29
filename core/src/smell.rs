//! How strongly something smells on each square: one kind of food, or creatures.

use crate::{Grid, SmellConfig};

/// Strengths are kept as whole numbers of this many parts, so that adding and removing
/// a source always cancels exactly.
const PARTS: f64 = 65_536.0;

/// The smell of any number of sources. Each adds `1 / (1 + r^2)` at distance `r`, the short way
/// around the edges, and nothing beyond the range.
#[derive(Clone)]
pub struct SmellMap {
    grid: Grid,
    /// The squares that one source reaches, row by row.
    reach: Vec<Row>,
    strength: Vec<u32>,
}

/// Neighboring squares in one row. Working on whole rows is much faster than on single squares.
#[derive(Clone)]
struct Row {
    /// Rows south of the source, wrapping around.
    down: usize,
    /// Columns east of the source where this starts, wrapping around.
    across: usize,
    strengths: Vec<u32>,
}

impl SmellMap {
    /// A map without sources.
    pub fn new(config: &SmellConfig, grid: Grid) -> Self {
        let Grid { width, height } = grid;
        let mut reach = Vec::new();
        for down in 0..height {
            let rows_away = down.min(height - down) as f64;
            // How far the row extends on both sides of the source's column.
            let extent2 = config.range * config.range - rows_away * rows_away;
            if extent2 < 0.0 {
                continue;
            }
            let extent = extent2.sqrt() as usize;
            let (across, count) =
                if 2 * extent + 1 < width { (width - extent, 2 * extent + 1) } else { (0, width) };
            let strength = |column: usize| {
                let columns_away = column.min(width - column) as f64;
                (PARTS / (1.0 + columns_away * columns_away + rows_away * rows_away)).round() as u32
            };
            let strengths = (0..count).map(|k| strength((across + k) % width)).collect();
            reach.push(Row { down, across, strengths });
        }
        Self { grid, reach, strength: vec![0; grid.size()] }
    }

    /// A source appeared on a square.
    pub fn add(&mut self, position: usize) {
        self.change(position, |here, strength| *here += strength);
    }

    /// A source on a square is gone.
    pub fn remove(&mut self, position: usize) {
        self.change(position, |here, strength| *here -= strength);
    }

    fn change(&mut self, position: usize, change: impl Fn(&mut u32, u32)) {
        let Grid { width, height } = self.grid;
        let (x, y) = self.grid.coordinates(position);
        for row in &self.reach {
            let start = (y + row.down) % height * width;
            let squares = &mut self.strength[start..start + width];
            let first = (x + row.across) % width;
            // The part up to the east edge, and the part that wraps around it.
            let (straight, wrapped) = row.strengths.split_at(row.strengths.len().min(width - first));
            squares[first..].iter_mut().zip(straight).for_each(|(here, &s)| change(here, s));
            squares.iter_mut().zip(wrapped).for_each(|(here, &s)| change(here, s));
        }
    }

    pub fn at(&self, position: usize) -> f64 {
        f64::from(self.strength[position]) / PARTS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows that wrap around, that reach all the way around, and that are cut off by the range.
    #[test]
    fn a_source_reaches_every_square_in_range_once() {
        for (width, height, range) in [(20, 15, 4.5), (7, 5, 20.0), (9, 30, 4.0), (2, 2, 1.0), (6, 6, 0.0)] {
            let grid = Grid { width, height };
            let mut map = SmellMap::new(&SmellConfig { range, ..Default::default() }, grid);
            for source in 0..grid.size() {
                map.add(source);
                for here in 0..grid.size() {
                    let (a, b) = (grid.coordinates(source), grid.coordinates(here));
                    let along =
                        |p: usize, q: usize, size: usize| p.abs_diff(q).min(size - p.abs_diff(q)) as f64;
                    let r2 = along(a.0, b.0, width).powi(2) + along(a.1, b.1, height).powi(2);
                    let expected = if r2 <= range * range { 1.0 / (1.0 + r2) } else { 0.0 };
                    assert!((map.at(here) - expected).abs() < 1e-5, "{width} {height} {source} {here}");
                }
                map.remove(source);
                assert!(map.strength.iter().all(|&s| s == 0));
            }
        }
    }
}
