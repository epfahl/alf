//! What does a stamina limit do, and does sensing stamina help within 20,000 ticks?

use alf_core::{Config, Sense, StaminaConfig};
use alf_experiments::{Output, compete_all, describe_habits, evolve_all, summary, with_input};
use serde_json::json;

const SEEDS: u64 = 40;
const TICKS: u64 = 20_000;
const CONTEST_TICKS: u64 = 10_000;
/// Stamina regained per tick of forced rest. A chosen rest regains 2.
const EXHAUSTED_GAINS: [f64; 3] = [2.0, 1.0, 0.25];

fn main() {
    let mut output = Output::new(
        "stamina-limit",
        &json!({
            "seeds": SEEDS, "ticks": TICKS, "contest_ticks": CONTEST_TICKS,
            "exhausted_gains": EXHAUSTED_GAINS, "config": Config::default(),
        }),
    );
    let plain = evolve_all(&[Config::default()], SEEDS, &[TICKS]).remove(0);
    for e in &plain {
        output.row(&json!({ "kind": "no stamina", "seed": e.seed, "habits": e.habits }));
    }
    println!("no stamina: {}", describe_habits(&plain));

    // The control's sixth input is a second copy of energy, which tells it nothing new.
    let names = ["can't sense it", "senses it", "control"];
    for gain in EXHAUSTED_GAINS {
        let stamina = StaminaConfig { exhausted_gain: gain, ..StaminaConfig::default() };
        let on = Config { stamina: Some(stamina), ..Config::default() };
        let configs = [on.clone(), with_input(&on, Sense::Stamina), with_input(&on, Sense::Energy)];
        let evolved = evolve_all(&configs, SEEDS, &[TICKS]);
        println!("forced rest regains {gain}");
        for (name, group) in names.iter().zip(&evolved) {
            for e in group {
                output.row(
                    &json!({ "exhausted_gain": gain, "kind": name, "seed": e.seed, "habits": e.habits }),
                );
            }
            println!("  {name}: {}", describe_habits(group));
        }
        for (a, b) in [(1, 0), (1, 2)] {
            let contests = compete_all(&on, &evolved[a], &evolved[b], 0, CONTEST_TICKS);
            for contest in &contests {
                output.row(&json!({
                    "exhausted_gain": gain, "first": names[a], "second": names[b], "contest": contest,
                }));
            }
            println!(
                "  {} against {}: {}",
                names[a],
                names[b],
                summary(contests.iter().map(|c| c.first_share))
            );
        }
    }
}
