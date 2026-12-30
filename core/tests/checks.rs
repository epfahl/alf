//! The checks in `SPEC.md`, plus the rules most likely to be broken by a change.

use alf_core::*;

fn small(starting_creatures: usize) -> Config {
    let mut config = Config::default();
    config.world.starting_creatures = starting_creatures;
    config
}

/// A creature that almost always takes one action, whatever it senses.
fn single_minded(action: Option<Action>) -> Genome {
    let neurons = (100..)
        .zip([Action::TurnLeft, Action::TurnRight, Action::MoveForward, Action::Eat])
        .map(|(id, a)| NeuronGene {
            id,
            action: Some(a),
            bias: if Some(a) == action { 100.0 } else { -100.0 },
            rate: 0.0,
        })
        .collect();
    let inputs = (0..).zip(Sense::all()).map(|(id, sense)| InputGene { id, sense }).collect();
    Genome { inputs, neurons, connections: vec![], learning_rate: 0.0, activation: Default::default() }
}

/// 1 if there is food of the first kind on this square, otherwise 0.
fn has_food(world: &World, position: usize) -> f64 {
    f64::from(u8::from(world.ground().food_at(position) == Some(Food::A)))
}

#[test]
fn check_1_same_seed_same_run() {
    let run = |seed| {
        let mut world = World::new(Config::default(), seed);
        let mut stats = vec![];
        let mut ended = vec![];
        for _ in 0..2000 {
            world.step();
            stats.push(world.stats().clone());
            ended.extend(world.take_ended());
        }
        (stats, ended)
    };
    let first = run(7);
    assert!(first == run(7));
    assert!(first != run(8));
}

#[test]
fn check_2_energy_adds_up() {
    let mut splits = 0;
    let mut deaths = 0;
    for seed in 0..5 {
        let mut world = World::new(Config::default(), seed);
        let mut before = 0.0;
        assert_eq!(world.stats().energy_changes.get(Cause::Start), world.stats().energy);
        before += world.stats().energy;
        for _ in 0..3000 {
            world.step();
            let s = world.stats();
            assert!((s.energy - before - s.energy_changes.total()).abs() < 1e-6, "tick {}", s.tick);
            assert_eq!(s.energy_changes.get(Cause::Split), -10.0 * s.splits as f64);
            assert!(s.energy_changes.get(Cause::Inherit).abs() < 1e-9);
            splits += s.splits;
            deaths += s.deaths;
            before = s.energy;
        }
    }
    assert!(splits > 0 && deaths > 0, "the check needs both: {splits} splits, {deaths} deaths");
}

#[test]
fn check_3_a_creature_that_only_waits_starves_on_schedule() {
    let mut world = World::with_genomes(small(1), 1, vec![single_minded(None)]);
    for _ in 0..99 {
        world.step();
        assert_eq!(world.creatures().len(), 1);
    }
    world.step();
    assert_eq!(world.creatures().len(), 0);
    let ended = world.take_ended();
    assert_eq!((ended[0].end_tick, ended[0].end), (Some(100), Some(End::Starved)));
}

#[test]
fn actions_cost_what_the_spec_says() {
    let cases = [
        (None, 0.5),
        (Some(Action::TurnLeft), 1.0),
        (Some(Action::Eat), 1.0),
        (Some(Action::MoveForward), 1.5),
    ];
    for (action, cost) in cases {
        let mut config = small(1);
        config.world.starting_food = Some(0.0);
        config.world.food_decay = 0.0;
        config.world.food_growth = 0.0;
        let mut world = World::with_genomes(config, 1, vec![single_minded(action)]);
        world.step();
        assert_eq!(world.creatures()[0].energy(), 50.0 - cost, "{action:?}");
    }
}

#[test]
fn eating_removes_the_food_and_gives_its_energy() {
    let mut config = small(1);
    config.world.starting_food = Some(1.0);
    config.world.food_decay = 0.0;
    config.world.food_growth = 0.0;
    let mut world = World::with_genomes(config, 1, vec![single_minded(Some(Action::Eat))]);
    let before = world.stats().food;
    world.step();
    assert_eq!(world.stats().food, before - 1);
    assert_eq!(world.creatures()[0].energy(), 59.0);
    world.step();
    assert_eq!(world.creatures()[0].energy(), 58.0);
}

#[test]
fn moving_goes_one_square_the_way_it_faces_and_wraps() {
    let mut world = World::with_genomes(small(1), 1, vec![single_minded(Some(Action::MoveForward))]);
    let (start, facing) = (world.creatures()[0].position, world.creatures()[0].facing);
    world.step();
    assert_eq!(world.creatures()[0].position, world.grid().neighbor(start, facing));
}

#[test]
fn a_split_shares_what_is_left_after_the_cost() {
    let mut config = small(1);
    config.energy.start = 121.0;
    let mut world = World::with_genomes(config, 1, vec![single_minded(None)]);
    world.step();
    let energies: Vec<_> = world.creatures().iter().map(|c| c.energy()).collect();
    assert_eq!(energies, [55.25, 55.25]);
    let [a, b] = world.creatures() else { panic!() };
    assert!(Direction::ALL.iter().any(|&d| world.grid().neighbor(a.position, d) == b.position));
    assert_eq!((a.parent, b.parent, a.generation), (Some(0), Some(0), 1));
}

#[test]
fn split_chance_is_a_straight_line() {
    let s = SplittingConfig::default();
    let chances = [50.0, 80.0, 90.0, 100.0, 120.0, 150.0].map(|e| s.chance(e));
    assert_eq!(chances, [0.0, 0.0, 0.25, 0.5, 1.0, 1.0]);
}

/// Squares and creatures must agree about who is where.
fn assert_squares_agree(world: &World) {
    for c in world.creatures() {
        assert_eq!(world.creature_at(c.position).map(|o| o.id), Some(c.id));
    }
    let occupied = (0..world.grid().size()).filter(|&p| world.creature_at(p).is_some()).count();
    assert_eq!(occupied, world.creatures().len());
}

#[test]
fn squares_and_creatures_agree() {
    let mut config = small(60);
    config.world.width = 10;
    config.world.height = 10;
    config.world.food_growth = 0.1;
    config.world.wear = None;
    let mut world = World::new(config, 3);
    for _ in 0..3000 {
        world.step();
        assert_squares_agree(&world);
        assert!(world.creatures().iter().all(|c| c.energy() > 0.0));
    }
    assert!(!world.creatures().is_empty());
}

#[test]
fn food_grows_at_the_configured_rate() {
    let mut config = small(0);
    config.world.fertility = None;
    config.world.starting_food = Some(0.05);
    config.world.food_decay = 0.0;
    config.world.food_growth = 0.002;
    let mut total = 0;
    for seed in 0..100 {
        let mut world = World::new(config.clone(), seed);
        total += world.stats().food;
        for _ in 0..100 {
            world.step();
        }
        let expected = 10_000.0 * (1.0 - 0.95 * 0.998f64.powi(100));
        assert!((world.stats().food as f64 - expected).abs() < 250.0);
    }
    assert!((total as f64 / 100.0 - 500.0).abs() < 10.0, "{total}");
}

#[test]
fn food_grows_in_proportion_to_fertility() {
    let mut config = small(0);
    config.world.starting_food = Some(0.0);
    config.world.food_decay = 0.0;
    config.world.food_growth = 0.002;
    config.world.fertility = Some(FertilityConfig { correlation_length: 4.0, log_sd: 1.0 });
    config.validate().unwrap();
    // Food in squares grouped by fertility, against what independent growth gives.
    let mut groups = [(0.0, 0.0); 4];
    for seed in 0..40 {
        let mut world = World::new(config.clone(), seed);
        for _ in 0..200 {
            world.step();
        }
        for position in 0..world.grid().size() {
            let fertility = world.ground().fertility_at(position, Food::A);
            let group = &mut groups[[0.3, 0.8, 2.0].iter().filter(|&&f| fertility > f).count()];
            group.0 += has_food(&world, position);
            group.1 += 1.0 - (1.0 - (0.002 * fertility).min(1.0)).powi(200);
        }
    }
    for (food, expected) in groups {
        assert!(expected > 1000.0 && (food / expected - 1.0).abs() < 0.03, "{groups:?}");
    }
}

#[test]
fn food_starts_and_stays_at_its_settled_level() {
    let config = small(0);
    assert!(config.world.starting_food.is_none() && config.world.food_decay > 0.0);
    // Squares grouped by the level they should settle to: food at the start, food after
    // 3,000 ticks, and what is expected.
    let mut groups = [[0.0; 3]; 3];
    for seed in 0..40 {
        let mut world = World::new(config.clone(), seed);
        let mut record = |world: &World, column: usize| {
            for position in 0..world.grid().size() {
                let level = world.ground().settled_food_at(position, Food::A);
                let group = &mut groups[[0.1, 0.5].iter().filter(|&&l| level > l).count()];
                group[column] += has_food(world, position);
                group[2] += level / 2.0;
            }
        };
        record(&world, 0);
        for _ in 0..3000 {
            world.step();
        }
        record(&world, 1);
    }
    for [start, later, expected] in groups {
        assert!(expected > 1000.0, "{groups:?}");
        assert!((start / expected - 1.0).abs() < 0.05, "{groups:?}");
        assert!((later / expected - 1.0).abs() < 0.05, "{groups:?}");
    }
}

#[test]
fn lifespans_follow_the_weibull_curve() {
    for shape in [1.0, 3.0] {
        let mut config = small(2000);
        config.energy.start = 1e6;
        config.splitting.never_at = 1e300;
        config.splitting.always_at = 2e300;
        config.lifespan = Some(LifespanConfig { scale: 200.0, shape });
        config.validate().unwrap();
        let mut world = World::new(config, 5);
        let mut held = world.stats().energy;
        for age in 1..=400 {
            world.step();
            let stats = world.stats();
            assert_eq!(stats.deaths, stats.deaths_of_age);
            assert!((stats.energy - held - stats.energy_changes.total()).abs() < 1e-3);
            held = stats.energy;
            let expected = (-(f64::from(age) / 200.0).powf(shape)).exp();
            let alive = world.creatures().len() as f64 / 2000.0;
            assert!((alive - expected).abs() < 0.04, "shape {shape}, age {age}: {alive} {expected}");
        }
        assert!(world.take_ended().iter().all(|e| e.end == Some(End::OldAge)));
    }
}

#[test]
fn ground_wears_where_food_is_eaten_and_recovers() {
    let mut config = small(1);
    config.world.starting_food = Some(1.0);
    config.world.food_growth = 0.0;
    config.world.food_decay = 0.0;
    config.world.wear = Some(WearConfig { per_meal: 0.4, recovery_ticks: 50.0 });
    config.validate().unwrap();
    let mut world = World::with_genomes(config, 1, vec![single_minded(Some(Action::Eat))]);
    let eaten = world.creatures()[0].position;
    let fresh = world.ground().fertility_at(eaten, Food::A);
    for tick in 1..=80 {
        world.step();
        // One meal, on the first tick, and then recovery on every tick.
        let expected = 1.0 - 0.4 * (-f64::from(tick) / 50.0).exp();
        assert!((world.ground().condition_at(eaten) - expected).abs() < 1e-9, "tick {tick}");
        assert!((world.ground().fertility_at(eaten, Food::A) - fresh * expected).abs() < 1e-9);
    }
    assert!((0..world.grid().size()).all(|p| p == eaten || world.ground().condition_at(p) == 1.0));
}

#[test]
fn worn_ground_grows_less_food() {
    let mut config = small(400);
    config.world.fertility = None;
    config.world.starting_food = Some(1.0);
    config.world.food_growth = 0.01;
    config.world.food_decay = 0.0;
    // Bare after one meal, and hardly recovering.
    config.world.wear = Some(WearConfig { per_meal: 1.0, recovery_ticks: 1e12 });
    let genomes = vec![single_minded(Some(Action::Eat)); 400];
    let mut world = World::with_genomes(config, 1, genomes);
    let positions: Vec<_> = world.creatures().iter().map(|c| c.position).collect();
    for _ in 0..1000 {
        world.step();
    }
    assert!(world.creatures().is_empty());
    assert!(positions.iter().all(|&p| world.ground().food_at(p).is_none()));
    assert_eq!(world.stats().food, 10_000 - 400);
}

#[test]
fn smell_adds_up_over_the_food_in_range() {
    for (width, height, range) in [(40, 30, 6.0), (7, 5, 20.0)] {
        let mut config = Config::default();
        config.world.width = width;
        config.world.height = height;
        config.world.starting_creatures = 20;
        config.world.smell.range = range;
        config.validate().unwrap();
        let mut world = World::new(config, 4);
        for _ in 0..500 {
            world.step();
        }
        assert!(world.stats().food > 0);
        for here in 0..world.grid().size() {
            let mut expected = 0.0;
            for food in (0..world.grid().size()).filter(|&p| world.ground().food_at(p).is_some()) {
                let (a, b) = (world.grid().coordinates(here), world.grid().coordinates(food));
                let along = |p: usize, q: usize, size: usize| p.abs_diff(q).min(size - p.abs_diff(q)) as f64;
                let r2 = along(a.0, b.0, width).powi(2) + along(a.1, b.1, height).powi(2);
                if r2 <= range * range {
                    expected += 1.0 / (1.0 + r2);
                }
            }
            assert!(
                (world.ground().smell_at(here, Food::A) - expected).abs() < 0.01,
                "{} {expected}",
                world.ground().smell_at(here, Food::A)
            );
        }
    }
    let smell = SmellConfig { range: 10.0, half: 4.0, ..Default::default() };
    assert_eq!([0.0, 4.0, 12.0].map(|s| smell.sensed(s)), [0.0, 0.5, 0.75]);
}

#[test]
fn a_second_food_has_its_own_ground_smell_and_energy() {
    let mut config = small(0);
    config.world.food_b = Some(FoodBConfig { energy: -7.0, ..Default::default() });
    config.world.wear = None;
    config.validate().unwrap();
    let mut world = World::with_genomes(config.clone(), 3, vec![]);
    for _ in 0..200 {
        world.step();
    }
    assert!(world.stats().food > 1000 && world.stats().food_b > 1000);
    // Each grows where its own ground is fertile, and is all that its own sense and smell show.
    let mut fertility = [[0.0; 2]; 2];
    let ground = world.ground();
    for position in 0..world.grid().size() {
        let Some(food) = ground.food_at(position) else { continue };
        let kind = food as usize;
        let fertile = [Food::A, Food::B].map(|f| ground.fertility_at(position, f).ln());
        assert!(ground.smell_at(position, food) >= 1.0);
        let count = [world.stats().food, world.stats().food_b][kind] as f64;
        (0..2).for_each(|g| fertility[kind][g] += fertile[g] / count);
    }
    assert!(fertility[0][0] > fertility[1][0] && fertility[1][1] > fertility[0][1], "{fertility:?}");

    // Only the second kind, everywhere: eating it costs energy, on top of 1 for the tick and the bite.
    config.world.fertility = None;
    config.world.food_growth = 0.0;
    config.world.food_decay = 0.0;
    config.world.food_b = Some(FoodBConfig { energy: -7.0, growth: 1.0, trade: None });
    let mut world = World::with_genomes(config, 1, vec![single_minded(Some(Action::Eat))]);
    assert_eq!((world.stats().food, world.stats().food_b), (0, 10_000));
    world.step();
    assert_eq!(world.creatures()[0].energy(), 42.0);
    assert_eq!(world.stats().energy_changes.get(Cause::FoodB), -7.0);
    assert_eq!(world.stats().actions.food_b_here.get(Action::Eat), 1);
}

#[test]
fn foods_trade_energies_in_half_of_the_world() {
    let mut config = small(200);
    config.world.food_b =
        Some(FoodBConfig { energy: -7.0, trade: Some(TradeConfig::default()), ..Default::default() });
    config.validate().unwrap();
    let genomes = vec![single_minded(Some(Action::Eat)); 200];
    let mut world = World::with_genomes(config, 5, genomes);
    assert_eq!((0..10_000).filter(|&p| world.ground().traded_at(p)).count(), 5_000);
    let expected: Vec<_> = world
        .creatures()
        .iter()
        .map(|c| match world.ground().food_at(c.position) {
            None => 0.0,
            Some(food) => {
                [10.0, -7.0][usize::from((food == Food::B) != world.ground().traded_at(c.position))]
            }
        })
        .collect();
    assert!(expected.contains(&10.0) && expected.contains(&-7.0));
    let sense = Sense::all().position(|s| s == Sense::GroundHere).unwrap();
    world.step();
    for (creature, gain) in world.creatures().iter().zip(&expected) {
        assert_eq!(creature.energy(), 49.0 + gain);
        let traded = world.ground().traded_at(creature.position);
        assert_eq!(creature.network.inputs()[sense], f64::from(u8::from(traded)));
    }
    let toxic = expected.iter().filter(|&&gain| gain < 0.0).count() as u64;
    assert_eq!(world.stats().actions.toxic_here.total(), toxic);
}

#[test]
fn a_tired_creature_must_rest() {
    let mut config = small(1);
    config.fatigue = Some(FatigueConfig::default());
    config.energy.start = 60.0;
    let mut world = World::with_genomes(config, 1, vec![single_minded(Some(Action::MoveForward))]);
    // Ten moves, then each forced rest allows only one more.
    for tick in 1..=30 {
        let before = world.creatures()[0].position;
        world.step();
        let c = &world.creatures()[0];
        let rests = tick > 10 && (tick - 11) % 2 == 0;
        assert_eq!(c.position == before, rests, "tick {tick}");
        assert_eq!(c.last_action, if rests { Action::Wait } else { Action::MoveForward });
        assert_eq!(c.too_tired_for, rests.then_some(Action::MoveForward));
        assert_eq!(world.stats().too_tired.total(), u64::from(rests));
        let cost = world.stats().energy_changes.total();
        assert_eq!(cost, if rests { -0.5 } else { -1.5 });
    }
}

#[test]
fn chosen_rest_recovers_more_than_forced_rest() {
    let recovered = {
        let mut config = small(1);
        config.fatigue = Some(FatigueConfig { max: 1.0, ..FatigueConfig::default() });
        let mut world = World::with_genomes(config, 1, vec![single_minded(Some(Action::MoveForward))]);
        world.step();
        assert_eq!(world.creatures()[0].fatigue(), 1.0);
        world.step();
        1.0 - world.creatures()[0].fatigue()
    };
    assert_eq!(recovered, FatigueConfig::default().exhausted_recovery);

    // One that turns about half the time and otherwise rests by choice.
    let mut config = small(1);
    config.fatigue = Some(FatigueConfig { max: 4.0, rest_recovery: 2.0, exhausted_recovery: 1.0 });
    let mut genome = single_minded(None);
    genome.neurons[0].bias = 0.0;
    let mut world = World::with_genomes(config, 1, vec![genome]);
    let mut chosen = 0;
    for _ in 0..40 {
        let before = world.creatures()[0].fatigue();
        world.step();
        let c = &world.creatures()[0];
        if c.last_action == Action::Wait && c.too_tired_for.is_none() {
            assert_eq!(c.fatigue(), (before - 2.0).max(0.0));
            chosen += usize::from(before > 0.0);
        }
    }
    assert!(chosen > 0);
}

#[test]
fn fatigue_stays_in_range_and_is_not_reset_by_a_split() {
    let mut world = World::new(Config::default(), 4);
    let mut checked = 0;
    for _ in 0..3000 {
        world.step();
        for c in world.creatures() {
            assert!((0.0..=10.0).contains(&c.fatigue()));
            assert_eq!(Sense::Fatigue.read(&world, c), c.fatigue() / 10.0);
            let sibling = world.creatures().iter().find(|o| o.id == c.id + 1 && o.parent == c.parent);
            if let Some(sibling) = sibling.filter(|_| c.parent.is_some() && c.birth_tick == world.tick()) {
                assert_eq!(c.fatigue(), sibling.fatigue());
                checked += usize::from(c.fatigue() > 0.0);
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn configuration_survives_json_and_fills_in_defaults() {
    let config = Config::default();
    config.validate().unwrap();
    let json = serde_json::to_string(&config).unwrap();
    assert_eq!(serde_json::from_str::<Config>(&json).unwrap(), config);
    let partial: Config = serde_json::from_str(r#"{"energy": {"food": 20}}"#).unwrap();
    assert_eq!((partial.energy.food, partial.energy.start), (20.0, 50.0));
    assert!(partial.fatigue.is_some());
    assert!(serde_json::from_str::<Config>(r#"{"fatigue": null}"#).unwrap().fatigue.is_none());
    assert!(serde_json::from_str::<Config>(r#"{"enery": {}}"#).is_err());
}

/// With no mutation, offspring have the genome of their parent, except for what it learned.
#[test]
fn learned_weights_are_passed_on_only_if_asked() {
    for pass_on in [false, true] {
        let mut config = Config::default();
        config.mutation.connection_redraw = 0.0;
        config.mutation.bias_sd = 0.0;
        config.mutation.weight_sd = 0.0;
        config.learning = Some(LearningConfig { pass_on, rate: 0.5, ..Default::default() });
        config.energy.food = 30.0;
        let mut world = World::new(config, 4);
        let genomes: Vec<_> = world.creatures().iter().map(|c| c.genome.clone()).collect();
        (0..1000).for_each(|_| world.step());
        let split: Vec<_> = world.creatures().iter().filter(|c| c.generation > 0).collect();
        assert!(!split.is_empty());
        assert!(split.iter().any(|c| {
            c.network.weights() != c.genome.connections.iter().map(|w| w.2).collect::<Vec<_>>()
        }));
        let same = split.iter().filter(|c| c.genome == genomes[c.ancestor as usize]).count();
        assert_eq!(same, if pass_on { 0 } else { split.len() });
    }
}

/// Two creatures side by side in a world without food. The first faces the second, and always tries
/// to eat. The second always waits.
fn attacker_and_victim(attack: Option<AttackConfig>) -> World {
    let mut config = small(0);
    config.world.width = 2;
    config.world.height = 2;
    config.world.fertility = None;
    config.world.food_growth = 0.0;
    config.lifespan = None;
    config.attack = attack;
    config.validate().unwrap();
    for seed in 0.. {
        let genomes = vec![single_minded(Some(Action::Eat)), single_minded(None)];
        let world = World::with_genomes(config.clone(), seed, genomes);
        let [first, second] = world.creatures() else { panic!("two creatures") };
        if world.grid().neighbor(first.position, first.facing) == second.position {
            return world;
        }
    }
    unreachable!()
}

#[test]
fn a_successful_attack_kills_and_feeds() {
    let sure = AttackConfig { advantage: -1e6, ..Default::default() };
    let mut world = attacker_and_victim(Some(sure));
    world.step();
    let stats = world.stats();
    assert_eq!((stats.attacks, stats.eaten, stats.deaths, stats.creatures), (1, 1, 1, 1));
    // 50 at first, 1 for the tick and the try, 5 for the attack, and two thirds of the victim's 50.
    // The victim may have paid nothing yet.
    assert!((world.creatures()[0].energy() - (44.0 + 100.0 / 3.0)).abs() < 1e-9);
    assert_eq!(stats.energy_changes.get(Cause::Eaten), -50.0);
    assert_eq!(stats.energy_changes.get(Cause::Death), 0.0);
    assert_eq!(stats.actions.creature_ahead.get(Action::Eat), 1);
    let ended = world.take_ended();
    assert_eq!((ended.len(), ended[0].end), (1, Some(End::Eaten)));
    assert_eq!(ended[0].last_choice, Action::Wait);
    assert_squares_agree(&world);
}

#[test]
fn a_failed_attack_costs_only_the_attacker() {
    let hopeless = AttackConfig { advantage: 1e6, ..Default::default() };
    let mut world = attacker_and_victim(Some(hopeless));
    world.step();
    assert_eq!((world.stats().attacks, world.stats().eaten), (1, 0));
    assert_eq!([0, 1].map(|i| world.creatures()[i].energy()), [44.0, 49.5]);

    let mut world = attacker_and_victim(None);
    world.step();
    assert_eq!(world.stats().attacks, 0);
    assert_eq!([0, 1].map(|i| world.creatures()[i].energy()), [49.0, 49.5]);
}

#[test]
fn chance_of_an_attack_depends_on_the_difference_in_energy() {
    let attack = AttackConfig::default();
    assert_eq!(attack.chance(100.0, 50.0), 0.5);
    let chances =
        [(45.0, 45.0), (100.0, 70.0), (100.0, 40.0), (40.0, 100.0)].map(|(a, v)| attack.chance(a, v));
    for (chance, expected) in chances.iter().zip([0.034, 0.209, 0.661, 0.001]) {
        assert!((chance - expected).abs() < 1e-3, "{chances:?}");
    }
}

/// The smell of creatures on a square, added up from the creatures that smell.
fn smell_of_creatures(world: &World, here: usize) -> f64 {
    let grid = world.grid();
    let along = |p: usize, q: usize, size: usize| p.abs_diff(q).min(size - p.abs_diff(q)) as f64;
    let (x, y) = grid.coordinates(here);
    let smelling = world.creatures().iter().filter(|c| world.smells(c));
    let distances = smelling.map(|c| {
        let (cx, cy) = grid.coordinates(c.position);
        along(x, cx, grid.width).powi(2) + along(y, cy, grid.height).powi(2)
    });
    distances.filter(|&r2| r2 <= 100.0).map(|r2| 1.0 / (1.0 + r2)).sum()
}

/// A creature that almost always takes one action, and signals if `signals` is set.
fn signaler(action: Option<Action>, signals: bool) -> Genome {
    let mut genome = single_minded(action);
    let bias = if signals { 100.0 } else { -100.0 };
    genome.neurons.push(NeuronGene { id: 200, action: Some(Action::Signal), bias, rate: 0.0 });
    genome
}

/// A world without food or old age, in which creatures choose when to smell.
fn world_of_signals(signal: SignalConfig, genomes: Vec<Genome>) -> World {
    let mut config = Config { signal: Some(signal), lifespan: None, ..small(0) };
    (config.world.width, config.world.height) = (8, 8);
    (config.world.fertility, config.world.food_growth) = (None, 0.0);
    config.validate().unwrap();
    World::with_genomes(config, 1, genomes)
}

#[test]
fn creatures_move_and_signal_in_the_same_tick() {
    let genomes = vec![signaler(Some(Action::MoveForward), true), signaler(None, false)];
    let mut world = world_of_signals(SignalConfig::default(), genomes);
    let sense = Sense::all().position(|s| s == Sense::CreatureSmell).unwrap();
    // Nobody has signaled yet.
    world.step();
    assert!(world.creatures().iter().all(|c| c.network.inputs()[sense] == 0.0));
    for tick in 1..4 {
        let expected = world.creature_smell_at(world.creatures()[1].position);
        assert!(expected > 0.0);
        assert_eq!([0, 1].map(|i| world.creatures()[i].signaling), [true, false]);
        assert_eq!(world.creatures()[0].last_action, Action::MoveForward);
        assert!((world.creatures()[0].energy() - (50.0 - 1.6 * f64::from(tick))).abs() < 1e-9);
        assert!((world.stats().energy_changes.get(Cause::Signal) + 0.1).abs() < 1e-12);
        let actions = &world.stats().actions.no_food_here;
        assert_eq!((actions.get(Action::Signal), actions.total()), (1, 2));
        world.step();
        // The sender doesn't smell itself. The other sensed the signal of the tick before.
        let sensed = [0, 1].map(|i| world.creatures()[i].network.inputs()[sense]);
        assert_eq!(sensed, [0.0, expected / (expected + 1.0)]);
    }
}

#[test]
fn signaling_can_tire() {
    let signal = SignalConfig { cost: 0.0, fatigue: 4.0 };
    let mut world = world_of_signals(signal, vec![signaler(Some(Action::MoveForward), true)]);
    // 5 per tick, up to the limit of 10. Then neither moving nor signaling is possible.
    for (signals, fatigue) in [(true, 5.0), (true, 10.0), (false, 9.0), (false, 10.0)] {
        world.step();
        let creature = &world.creatures()[0];
        assert_eq!((creature.signaling, creature.fatigue()), (signals, fatigue));
        assert_eq!(world.stats().too_tired.get(Action::Signal), u64::from(!signals));
    }
}

#[test]
fn a_world_with_signals_stays_consistent() {
    let mut config = Config {
        attack: Some(AttackConfig { advantage: 0.0, ..Default::default() }),
        signal: Some(SignalConfig::default()),
        ..Default::default()
    };
    config.network.inputs.extend([Sense::CreatureAhead, Sense::CreatureSmell]);
    config.network.outputs.push(Action::Signal);
    config.world.patches = Some(PatchConfig::default());
    config.validate().unwrap();
    let mut world = World::new(config, 3);
    let (mut signals, mut splits, mut deaths, mut energy) = (0, 0, 0, world.stats().energy);
    for _ in 0..1000 {
        world.step();
        let stats = world.stats();
        energy += stats.energy_changes.total();
        assert!((stats.energy - energy).abs() < 1e-6);
        signals += world.creatures().iter().filter(|c| c.signaling).count();
        (splits, deaths) = (splits + stats.splits, deaths + stats.deaths);
        assert_squares_agree(&world);
        for here in (0..10_000).step_by(997) {
            assert!((world.creature_smell_at(here) - smell_of_creatures(&world, here)).abs() < 0.01);
        }
    }
    assert!(signals > 0 && splits > 0 && deaths > 0, "{signals} {splits} {deaths}");
}

#[test]
fn patches_fill_blocks_of_squares() {
    let mut config = small(0);
    (config.world.width, config.world.height) = (30, 20);
    (config.world.food_growth, config.world.food_decay) = (0.0, 0.0);
    config.world.patches = Some(PatchConfig { size: 6, interval: 50.0 });
    config.validate().unwrap();
    let mut world = World::with_genomes(config.clone(), 1, vec![]);
    while world.stats().food == 0 {
        world.step();
    }
    // Six neighboring rows and columns, perhaps around the edges.
    let filled: Vec<_> = (0..600).filter(|&p| has_food(&world, p) == 1.0).collect();
    assert_eq!(filled.len(), 36);
    let grid = world.grid();
    let is_block = |corner: usize| {
        let row = |p| (0..6).scan(p, |p, _| Some(std::mem::replace(p, grid.neighbor(*p, Direction::East))));
        let mut block: Vec<_> =
            std::iter::successors(Some(corner), |&p| Some(grid.neighbor(p, Direction::South)))
                .take(6)
                .flat_map(row)
                .collect();
        block.sort_unstable();
        block == filled
    };
    assert!((0..600).any(is_block));

    // One in 50 ticks on average. Every piece decays at once, so each tick shows only its own patch.
    config.world.food_decay = 1.0;
    let mut world = World::with_genomes(config, 2, vec![]);
    let patches = (0..20_000)
        .filter(|_| {
            world.step();
            world.stats().food > 0
        })
        .count();
    assert!((330..470).contains(&patches), "{patches}");
}

#[test]
fn a_world_with_attacks_stays_consistent() {
    let mut config = Config { attack: Some(AttackConfig::default()), ..Default::default() };
    config.network.inputs.extend([Sense::CreatureAhead, Sense::CreatureSmell]);
    config.validate().unwrap();
    let run = |check: bool| {
        let mut world = World::new(config.clone(), 16);
        let (mut eaten, mut energy) = (0, world.stats().energy);
        for tick in 0..1000 {
            world.step();
            let stats = world.stats();
            eaten += stats.eaten;
            energy += stats.energy_changes.total();
            assert!((stats.energy - energy).abs() < 1e-6);
            assert!(stats.eaten <= stats.attacks);
            assert_squares_agree(&world);
            if check && tick % 250 == 0 {
                for here in (0..10_000).step_by(97) {
                    assert!((world.creature_smell_at(here) - smell_of_creatures(&world, here)).abs() < 0.01);
                }
            }
        }
        (eaten, world.creatures().len(), world.stats().clone())
    };
    let first = run(true);
    assert!(first.0 > 0 && first.1 > 0, "{} {}", first.0, first.1);
    assert!(first == run(false));
}
