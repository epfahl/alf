//! Steps a world and remembers what the viewer needs. No drawing here.

use crate::families::Families;
use alf_core::{Config, Creature, CreatureId, End, World};
use std::time::{Duration, Instant};

pub struct Playback {
    config: Config,
    seed: u64,
    world: World,
    pub history: History,
    pub families: Families,
    /// Creatures eaten by others since the start.
    pub eaten: usize,
    selected: Option<CreatureId>,
    /// What last happened to the selected creature, if it ended.
    pub note: Option<String>,
}

impl Playback {
    pub fn new(config: Config, seed: u64) -> Self {
        let world = World::new(config.clone(), seed);
        let mut history = History::default();
        history.push(&world);
        let families = Families::new(&world);
        Self { config, seed, world, history, families, eaten: 0, selected: None, note: None }
    }

    /// Starts the same run over.
    pub fn restart(&mut self) {
        *self = Self::new(self.config.clone(), self.seed);
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn is_extinct(&self) -> bool {
        self.world.creatures().is_empty()
    }

    pub fn select(&mut self, id: Option<CreatureId>) {
        self.selected = id;
        self.note = None;
    }

    pub fn selected(&self) -> Option<&Creature> {
        let id = self.selected?;
        self.world.creatures().iter().find(|c| c.id == id)
    }

    pub fn step(&mut self) {
        self.world.step();
        self.history.push(&self.world);
        self.families.update(&self.world);
        self.eaten += self.world.stats().eaten;
        // Taken every tick even if unused, so that the records don't pile up.
        for ended in self.world.take_ended() {
            if Some(ended.id) != self.selected {
                continue;
            }
            let tick = self.world.tick();
            self.selected = match ended.end {
                Some(End::Split) => {
                    self.world.creatures().iter().find(|c| c.parent == Some(ended.id)).map(|c| c.id)
                }
                _ => None,
            };
            self.note = Some(match self.selected {
                Some(next) => format!("{} split at tick {tick}. Now following {next}.", ended.id),
                None if ended.end == Some(End::OldAge) => {
                    format!("{} died of old age at tick {tick}.", ended.id)
                }
                None if ended.end == Some(End::Eaten) => format!("{} was eaten at tick {tick}.", ended.id),
                None => format!("{} starved at tick {tick}.", ended.id),
            });
        }
    }

    /// Steps until `target`, extinction, or the time runs out. Returns whether it is done.
    pub fn run_towards(&mut self, target: u64, budget: Duration) -> bool {
        let start = Instant::now();
        while self.world.tick() < target && !self.is_extinct() {
            if start.elapsed() >= budget {
                return false;
            }
            self.step();
        }
        true
    }
}

/// Population and food over the whole run, thinned out as it grows.
pub struct History {
    /// (tick, creatures, food)
    points: Vec<(u64, usize, usize)>,
    latest: (u64, usize, usize),
    /// Ticks between points.
    stride: u64,
}

const MAX_POINTS: usize = 4000;

impl Default for History {
    fn default() -> Self {
        Self { points: Vec::new(), latest: (0, 0, 0), stride: 1 }
    }
}

impl History {
    fn push(&mut self, world: &World) {
        let stats = world.stats();
        self.latest = (world.tick(), stats.creatures, stats.food);
        if world.tick().is_multiple_of(self.stride) {
            self.points.push(self.latest);
        }
        if self.points.len() > MAX_POINTS {
            self.stride *= 2;
            let stride = self.stride;
            self.points.retain(|p| p.0.is_multiple_of(stride));
        }
    }

    pub fn creatures(&self) -> Vec<[f64; 2]> {
        self.series(|p| p.1)
    }

    pub fn food(&self) -> Vec<[f64; 2]> {
        self.series(|p| p.2)
    }

    fn series(&self, value: impl Fn(&(u64, usize, usize)) -> usize) -> Vec<[f64; 2]> {
        let newest = self.points.last().is_none_or(|p| p.0 != self.latest.0).then_some(&self.latest);
        self.points.iter().chain(newest).map(|p| [p.0 as f64, value(p) as f64]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_out_like_a_plain_world() {
        let mut playback = Playback::new(Config::default(), 4);
        let id = playback.world().creatures()[0].id;
        playback.select(Some(id));
        let mut world = World::new(Config::default(), 4);
        for _ in 0..1000 {
            playback.step();
            world.step();
            assert_eq!(playback.world().stats(), world.stats());
        }
        playback.restart();
        assert!(playback.run_towards(1000, Duration::from_secs(60)));
        assert_eq!(playback.world().stats(), world.stats());
    }

    #[test]
    fn follows_the_selected_creature_until_its_line_ends() {
        let mut splits = 0;
        let mut deaths = 0;
        for i in 0..200 {
            let mut playback = Playback::new(Config::default(), 4);
            let id = playback.world().creatures()[i].id;
            playback.select(Some(id));
            for _ in 0..500 {
                let before = playback.selected().map(|c| c.id);
                playback.step();
                match (before, playback.selected()) {
                    (Some(old), Some(new)) if new.id != old => {
                        assert_eq!(new.parent, Some(old));
                        splits += 1;
                    }
                    (Some(_), None) => {
                        let note = playback.note.as_ref().unwrap();
                        assert!(note.contains("starved") || note.contains("died of old age"));
                        deaths += 1;
                    }
                    _ => {}
                }
            }
        }
        assert!(splits > 0 && deaths > 0, "{splits} {deaths}");
    }

    #[test]
    fn history_stays_small_and_ends_at_the_latest_tick() {
        let mut playback = Playback::new(Config::default(), 4);
        playback.run_towards(9001, Duration::from_secs(60));
        let points = playback.history.creatures();
        assert!(points.len() <= MAX_POINTS + 1);
        assert_eq!((points[0][0], points.last().unwrap()[0]), (0.0, 9001.0));
        assert!(points.windows(2).all(|w| w[0][0] < w[1][0]));
    }
}
