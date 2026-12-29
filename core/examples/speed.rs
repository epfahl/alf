//! How fast worlds of several sizes run, on one core. Compare before and after a change, on a machine
//! that is doing nothing else:
//!
//!     cargo run --release -p alf-core --example speed
//!
//! Each world first runs until its population has settled. Then the same stretch is timed several
//! times from the same state, and the fastest counts, because other programs can only slow it down.

use alf_core::{Config, LearningConfig, Sense, World};
use std::time::Instant;

const SETTLE_TICKS: u64 = 10_000;
const REPEATS: u64 = 5;

fn main() {
    let default = Config::default();
    let mut social = Config { learning: Some(LearningConfig::default()), ..Config::default() };
    social.network.inputs.extend([Sense::CreatureAhead, Sense::CreatureSmell]);
    println!("{:<28}{:>8}{:>12}{:>14}{:>18}", "world", "size", "creatures", "us per tick", "ns per creature");
    for (name, config) in [("default", &default), ("learning, smells others", &social)] {
        for size in [100, 200, 400] {
            let mut config = config.clone();
            (config.world.width, config.world.height) = (size, size);
            config.world.starting_creatures = size * size / 50;
            // Fewer ticks for larger worlds, so that all take about as long.
            let ticks = 40_000_000 / (size * size) as u64;
            let mut settled = World::new(config, 3);
            for _ in 0..SETTLE_TICKS {
                settled.step();
                settled.take_ended();
            }
            let mut fastest = f64::INFINITY;
            let mut creatures = 0.0;
            for _ in 0..REPEATS {
                let mut world = settled.clone();
                let mut lived = 0;
                let start = Instant::now();
                for _ in 0..ticks {
                    world.step();
                    world.take_ended();
                    lived += world.creatures().len();
                }
                fastest = fastest.min(start.elapsed().as_secs_f64() / ticks as f64);
                creatures = lived as f64 / ticks as f64;
            }
            println!(
                "{name:<28}{size:>8}{creatures:>12.0}{:>14.1}{:>18.0}",
                fastest * 1e6,
                fastest * 1e9 / creatures
            );
        }
    }
}
