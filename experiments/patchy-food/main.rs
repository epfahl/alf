//! What happens when food grows faster in some regions than in others, with the same
//! average rate?

use alf_core::FertilityConfig;
use alf_experiments::{Output, WorldTrial, sensing_fatigue};
use serde_json::json;

/// (correlation length, log sd), after an even world for comparison.
const MAPS: [(f64, f64); 6] = [(2.0, 1.0), (5.0, 1.0), (12.0, 1.0), (2.0, 2.0), (5.0, 2.0), (12.0, 2.0)];

fn main() {
    let trial = WorldTrial {
        seeds: 40,
        ticks: 50_000,
        lifetime_limit: 2000,
        contest_ticks: 5000,
        opponents: vec![7, 13, 19],
    };
    let base = sensing_fatigue();
    let mut output = Output::new("patchy-food", &json!({ "maps": MAPS, "trial": trial, "config": base }));
    trial.run(&mut output, "even", &base);
    for (correlation_length, log_sd) in MAPS {
        let mut config = base.clone();
        config.world.fertility = Some(FertilityConfig { correlation_length, log_sd });
        trial.run(&mut output, &format!("correlation length {correlation_length}, log sd {log_sd}"), &config);
    }
}
