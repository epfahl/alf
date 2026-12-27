//! What does a fatigue limit do to creatures that can't sense it?

use alf_core::{Config, FatigueConfig};
use alf_experiments::{Output, describe_habits, evolve_all, original};
use serde_json::json;

const SEEDS: u64 = 40;
const TICKS: u64 = 20_000;
/// Fatigue lost per tick of forced rest. A chosen rest loses 2.
const EXHAUSTED_RECOVERIES: [f64; 3] = [2.0, 1.0, 0.25];

fn main() {
    let mut output = Output::new(
        "fatigue-limit",
        &json!({
            "seeds": SEEDS, "ticks": TICKS, "exhausted_recoveries": EXHAUSTED_RECOVERIES,
            "config": original(),
        }),
    );
    let limited = EXHAUSTED_RECOVERIES.map(|recovery| {
        let fatigue = FatigueConfig { max: 10.0, rest_recovery: 2.0, exhausted_recovery: recovery };
        Config { fatigue: Some(fatigue), ..original() }
    });
    let configs = [vec![original()], limited.to_vec()].concat();
    let recoveries = [None].into_iter().chain(EXHAUSTED_RECOVERIES.map(Some));
    for (recovery, group) in recoveries.zip(&evolve_all(&configs, SEEDS, &[TICKS])) {
        for e in group {
            output.row(&json!({ "exhausted_recovery": recovery, "seed": e.seed, "habits": e.habits }));
        }
        let name = recovery.map_or("no limit".into(), |r| format!("forced rest recovers {r}"));
        println!("{name}: {}", describe_habits(group));
    }
}
