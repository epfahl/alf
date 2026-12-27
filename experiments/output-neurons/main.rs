//! Do several output neurons per action, or output neurons for waiting, help?

use alf_core::{Action, Config};
use alf_experiments::{ACTIONS, Output, compete_all, describe_habits, evolve_all, summary};
use serde_json::json;

const SEEDS: u64 = 40;
const TICKS: u64 = 20_000;
const CONTEST_TICKS: u64 = 10_000;
/// Pairs of kinds to put in shared worlds.
const CONTESTS: [(usize, usize); 7] = [(1, 0), (1, 2), (2, 0), (3, 0), (4, 0), (4, 3), (4, 1)];

fn main() {
    let kind = |copies, wait: bool, hidden| {
        let mut config = Config::default();
        let mut outputs = ACTIONS.to_vec();
        outputs.extend(wait.then_some(Action::Wait));
        config.network.outputs = outputs.repeat(copies);
        config.network.hidden = hidden;
        config
    };
    let names = ["one", "three", "one, 8 more hidden", "one + wait", "three + wait"];
    let configs =
        [kind(1, false, 6), kind(3, false, 6), kind(1, false, 14), kind(1, true, 6), kind(3, true, 6)];
    let mut output = Output::new(
        "output-neurons",
        &json!({
            "seeds": SEEDS, "ticks": TICKS, "contest_ticks": CONTEST_TICKS, "kinds": names,
            "configs": configs, "contest_config": Config::default(),
        }),
    );
    let evolved = evolve_all(&configs, SEEDS, &[TICKS]);
    for (name, group) in names.iter().zip(&evolved) {
        for e in group {
            output.row(&json!({ "kind": name, "seed": e.seed, "habits": e.habits }));
        }
        println!("{name}: {}", describe_habits(group));
    }
    for (a, b) in CONTESTS {
        let contests = compete_all(&Config::default(), &evolved[a], &evolved[b], 0, CONTEST_TICKS);
        for contest in &contests {
            output.row(&json!({ "first": names[a], "second": names[b], "contest": contest }));
        }
        println!("{} against {}: {}", names[a], names[b], summary(contests.iter().map(|c| c.first_share)));
    }
}
