//! What happens as food grows more slowly, at the same rate everywhere?

use alf_experiments::{Output, WorldTrial, sensing_fatigue};
use serde_json::json;

/// Chance per tick that a square without food gains some. The default is 0.002.
const RATES: [f64; 5] = [0.004, 0.002, 0.001, 0.0005, 0.00025];

fn main() {
    let trial = WorldTrial {
        seeds: 40,
        ticks: 50_000,
        lifetime_limit: 2000,
        contest_ticks: 5000,
        opponents: vec![7, 13, 19],
    };
    let base = sensing_fatigue();
    let mut output = Output::new("scarce-food", &json!({ "rates": RATES, "trial": trial, "config": base }));
    for rate in RATES {
        let mut config = base.clone();
        config.world.food_growth = rate;
        trial.run(&mut output, &rate.to_string(), &config);
    }
}
