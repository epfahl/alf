//! Do weak tendencies to attack pay, when the creatures that have them are rare?
//!
//! `steps-to-attacking-when-rich` found that attacking always pays for hand-wired creatures with an
//! `advantage` of 15, but evolved populations hardly attack there. Mutations are small, so evolution
//! starts from creatures that attack only now and then. Here such creatures are wired by hand and
//! start among many that never attack. If weak tendencies don't pay where strong ones do, evolution
//! has to jump over a gap.

use alf_core::{Action, AttackConfig, Config, Genome, World};
use alf_experiments::wiring::{attacker, sometimes_attacker};
use alf_experiments::{Output, SAMPLE, compete, mean, small_meals, still};
use rayon::prelude::*;
use serde_json::json;

const SEEDS: u64 = 200;
const MEAL: f64 = 15.0;
/// How much more energy than its victim an attacker needs to succeed half of the time.
const ADVANTAGES: [f64; 5] = [0.0, 5.0, 10.0, 15.0, 20.0];
/// Totals of the two attacking neurons with a creature ahead, from weak to strong. Creatures with a
/// total of 4 practically always attack.
const PULLS: [f64; 6] = [-0.75, -0.55, -0.25, 0.0, 0.3, 4.0];
/// Creatures of the attacking kind, and of the common kind that they start among.
const RARE: [usize; 2] = [10, 190];
const CONTEST_TICKS: u64 = 5000;
/// How often each kind attacks is measured in worlds of its own, over these ticks.
const RATE_TICKS: std::ops::Range<u64> = 1000..2000;
const RATE_SEEDS: u64 = 20;

fn world(advantage: f64) -> Config {
    let mut config = small_meals(MEAL);
    config.attack = Some(AttackConfig { advantage, ..Default::default() });
    config.mutation = still();
    config
}

/// How often these creatures attack when they are off food with a creature ahead.
fn attack_rate(config: &Config, seed: u64, genome: &Genome) -> Option<f64> {
    let mut world = World::with_genomes(config.clone(), seed, vec![genome.clone(); SAMPLE]);
    let (mut attacks, mut chances) = (0.0, 0.0);
    while world.tick() < RATE_TICKS.end {
        world.step();
        world.take_ended();
        if world.tick() > RATE_TICKS.start {
            let ahead = &world.stats().actions.creature_ahead;
            attacks += ahead.get(Action::Eat) as f64;
            chances += ahead.total() as f64;
        }
    }
    (chances > 0.0).then_some(attacks / chances)
}

fn main() {
    let never = attacker(f64::INFINITY);
    let kinds = PULLS.map(sometimes_attacker);
    let mut output = Output::new(
        "weak-attackers",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "advantages": ADVANTAGES, "pulls": PULLS, "rare": RARE,
            "contest_ticks": CONTEST_TICKS, "rate_ticks": [RATE_TICKS.start, RATE_TICKS.end],
            "rate_seeds": RATE_SEEDS, "configs": ADVANTAGES.map(world), "never": never, "kinds": kinds,
        }),
    );

    // Creatures alike apart from their numbers: the mean share stays at the 5% it starts from.
    let fair = RARE[0] as f64 / (RARE[0] + RARE[1]) as f64;
    for advantage in ADVANTAGES {
        let config = world(advantage);
        println!("advantage {advantage}");
        let all = std::iter::once((None, &never)).chain(PULLS.iter().map(|&p| Some(p)).zip(&kinds));
        for (pull, kind) in all {
            let rates: Vec<_> =
                (1..=RATE_SEEDS).into_par_iter().map(|s| attack_rate(&config, 9_000_000 + s, kind)).collect();
            let (few, many) = (vec![kind.clone(); RARE[0]], vec![never.clone(); RARE[1]]);
            let shares: Vec<_> = (1..=SEEDS)
                .into_par_iter()
                .map(|seed| compete(&config, 7_000_000 + seed, &few, &many, CONTEST_TICKS))
                .collect();
            output.row(
                &json!({ "advantage": advantage, "pull": pull, "attack_rates": rates, "shares": shares }),
            );
            let known: Vec<f64> = shares.into_iter().flatten().collect();
            let average = mean(known.iter().copied());
            let variance = mean(known.iter().map(|s| (s - average).powi(2)));
            println!(
                "  attacks {:.3} of the time: mean share {average:.3} (standard error {:.3}), grew in {} of {}, \
                 gone in {}",
                mean(rates.into_iter().flatten()),
                (variance / known.len() as f64).sqrt(),
                known.iter().filter(|&&s| s > fair).count(),
                known.len(),
                known.iter().filter(|&&s| s == 0.0).count(),
            );
        }
    }
}
