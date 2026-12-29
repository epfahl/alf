//! The shape of the world: a rectangle of squares whose edges wrap around.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub const ALL: [Direction; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub fn right(self) -> Self {
        Self::ALL[(self as usize + 1) % 4]
    }

    pub fn left(self) -> Self {
        Self::ALL[(self as usize + 3) % 4]
    }
}

/// Squares are numbered row by row, starting in the northwest corner. That number is a square's
/// **position**, used everywhere else in this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
}

impl Grid {
    /// Number of squares.
    pub fn size(self) -> usize {
        self.width * self.height
    }

    /// Column and row of a square. Row 0 is the north edge.
    pub fn coordinates(self, position: usize) -> (usize, usize) {
        (position % self.width, position / self.width)
    }

    /// The next square in a direction.
    pub fn neighbor(self, position: usize, direction: Direction) -> usize {
        let (width, height) = (self.width, self.height);
        let (x, y) = self.coordinates(position);
        let (x, y) = match direction {
            Direction::North => (x, (y + height - 1) % height),
            Direction::East => ((x + 1) % width, y),
            Direction::South => (x, (y + 1) % height),
            Direction::West => ((x + width - 1) % width, y),
        };
        y * width + x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn going_around_or_back_returns_to_the_start() {
        let grid = Grid { width: 7, height: 4 };
        for start in 0..grid.size() {
            for direction in Direction::ALL {
                let around = (0..28).fold(start, |p, _| grid.neighbor(p, direction));
                assert_eq!(around, start);
                let back = grid.neighbor(grid.neighbor(start, direction), direction.left().left());
                assert_eq!(back, start);
            }
            let (x, y) = grid.coordinates(start);
            assert_eq!(y * 7 + x, start);
        }
        assert_eq!(grid.neighbor(0, Direction::North), 21);
        assert_eq!(grid.neighbor(0, Direction::West), 6);
    }
}
