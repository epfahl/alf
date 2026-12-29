//! The panel for changing every setting. It edits a draft, which takes effect when the
//! world is restarted.

use crate::colors;
use alf_core::{
    Action, AttackConfig, Config, EnergyChange, FatigueConfig, FertilityConfig, FoodBConfig,
    LargeMutationConfig, LearningConfig, LearningDirection, LifespanConfig, RunFile, Sense, TradeConfig,
    WearConfig,
};
use eframe::egui::{
    self, Button, CollapsingHeader, DragValue, Grid, RichText, ScrollArea, Slider, SliderClamping, Ui,
};
use std::fs;
use std::ops::RangeInclusive;
use std::path::Path;

/// What the user asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Request {
    Restart,
    Open,
    Save,
}

pub struct Settings {
    pub draft: Config,
    /// The result of the last file opened or saved.
    pub message: Option<String>,
    defaults: Config,
    parked: Parked,
}

/// The values of parts that can be turned off, so that turning one back on restores them.
struct Parked {
    starting_food: f64,
    fertility: FertilityConfig,
    wear: WearConfig,
    food_b: FoodBConfig,
    trade: TradeConfig,
    lifespan: LifespanConfig,
    attack: AttackConfig,
    fatigue: FatigueConfig,
    large: LargeMutationConfig,
    input_to_hidden: f64,
    learning: LearningConfig,
    average_ticks: f64,
    values_changed: f64,
}

impl Settings {
    pub fn new(draft: Config) -> Self {
        let parked = Parked {
            starting_food: 0.8,
            fertility: FertilityConfig::default(),
            wear: WearConfig::default(),
            food_b: FoodBConfig::default(),
            trade: TradeConfig::default(),
            lifespan: LifespanConfig::default(),
            attack: AttackConfig::default(),
            fatigue: FatigueConfig::default(),
            large: LargeMutationConfig::default(),
            input_to_hidden: 1.0,
            learning: LearningConfig::default(),
            average_ticks: 100.0,
            values_changed: 2.0,
        };
        Self { draft, message: None, defaults: Config::default(), parked }
    }

    /// Reads a configuration, or a `run.json`, which also has a seed. Changes nothing if
    /// the file can't be used.
    pub fn open(&mut self, path: &Path) -> Option<Option<u64>> {
        match read(path) {
            Ok((config, seed)) => {
                self.draft = config;
                self.message = Some(format!("Opened {}", name(path)));
                Some(seed)
            }
            Err(error) => {
                self.message = Some(format!("Can't open {}: {error}", name(path)));
                None
            }
        }
    }

    /// Writes every setting, including those at their defaults, so that the file means the
    /// same if the defaults change.
    pub fn save(&mut self, path: &Path) {
        let json = serde_json::to_string_pretty(&self.draft).expect("a configuration is valid JSON");
        self.message = Some(match fs::write(path, json + "\n") {
            Ok(()) => format!("Saved {}", name(path)),
            Err(error) => format!("Can't save {}: {error}", name(path)),
        });
    }

    pub fn show(&mut self, ui: &mut Ui, running: &Config) -> Option<Request> {
        let mut request = None;
        let problem = self.draft.validate().err();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let apply = Button::new(RichText::new("Apply and restart").strong()).fill(colors::ACCENT);
            if ui.add_enabled(problem.is_none(), apply).clicked() {
                request = Some(Request::Restart);
            }
            if ui.button("Open...").on_hover_text("A saved configuration, or a run.json").clicked() {
                request = Some(Request::Open);
            }
            let save = ui.add_enabled(problem.is_none(), Button::new("Save..."));
            if save.on_hover_text("Saves the settings, but not the seed").clicked() {
                request = Some(Request::Save);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if let Some(problem) = problem {
                ui.colored_label(colors::NEGATIVE, problem);
            } else if self.draft == *running {
                ui.weak("These settings are running.");
            } else {
                ui.label("Changed, but not running yet.");
            }
            if self.draft != self.defaults && ui.small_button("Reset all").clicked() {
                self.draft = self.defaults.clone();
            }
        });
        if let Some(message) = &self.message {
            ui.weak(message);
        }
        ui.separator();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            // Clear of the scroll bar.
            ui.set_max_width(ui.available_width() - 8.0);
            ui.weak("Hover over a name to see what it means. Click a number to type one.");
            ui.add_space(4.0);
            self.sections(ui);
        });
        request
    }

    fn sections(&mut self, ui: &mut Ui) {
        let Self { draft, defaults, parked, .. } = self;
        let (w, w0) = (&mut draft.world, &defaults.world);
        let (e, e0) = (&mut draft.energy, &defaults.energy);

        let changed =
            (w.width, w.height, w.starting_creatures) != (w0.width, w0.height, w0.starting_creatures);
        section(ui, "World", changed, false, |ui| {
            whole(ui, "Width", "Squares from west to east.", &mut w.width, w0.width, 2..=400);
            whole(ui, "Height", "Squares from north to south.", &mut w.height, w0.height, 2..=400);
            let meaning = "Creatures with random networks at the start.";
            let (count, default) = (&mut w.starting_creatures, w0.starting_creatures);
            whole(ui, "Starting creatures", meaning, count, default, 0..=5000);
        });

        let changed = (w.food_growth, w.food_decay, w.starting_food, e.food)
            != (w0.food_growth, w0.food_decay, w0.starting_food, e0.food);
        section(ui, "Food", changed, true, |ui| {
            let meaning = "Chance per tick that a square without food gains some, averaged over the map.";
            number(ui, "Growth", meaning, &mut w.food_growth, w0.food_growth, 0.0001..=0.1, true);
            let meaning = "Chance per tick that a piece of food disappears. At 0 it stays until eaten.";
            number(ui, "Decay", meaning, &mut w.food_decay, w0.food_decay, 0.0..=0.05, true);
            let meaning = "Energy gained by eating one piece.";
            number(ui, "Energy per piece", meaning, &mut e.food, e0.food, 1.0..=50.0, false);
            let meaning = "On: every square has the same chance of food at the start. Off: each starts at \
                the level its growth and decay settle to, so rich ground starts full.";
            let on = switch(
                ui,
                "Even start",
                meaning,
                &mut w.starting_food,
                &mut parked.starting_food,
                &w0.starting_food,
            );
            if let Some(chance) = on {
                let meaning = "Chance that a square has food at the start.";
                number(ui, "Starting food", meaning, chance, 0.8, 0.0..=1.0, false);
            }
        });

        section(ui, "Second food", w.food_b != w0.food_b, false, |ui| {
            let meaning = "A second kind of food, B, with its own fertile ground. It decays, smells, and wears \
                the ground like the first. Creatures can only tell it apart if they have its senses, under \
                Starting networks.";
            let on = switch(ui, "Food B", meaning, &mut w.food_b, &mut parked.food_b, &w0.food_b);
            if let Some(b) = on {
                let default = FoodBConfig::default();
                let meaning = "Energy gained by eating one piece. Below 0 it is toxic.";
                number(
                    ui,
                    "B: energy per piece",
                    meaning,
                    &mut b.energy,
                    default.energy,
                    -50.0..=50.0,
                    false,
                );
                let meaning =
                    "Chance per tick that a square without food gains some B, averaged over the map.";
                number(ui, "B: growth", meaning, &mut b.growth, default.growth, 0.0001..=0.1, true);
                let meaning = "On: in half of the world, drawn at random for each seed, A and B trade energies. \
                    If B is toxic elsewhere, there A is. Off: each kind is worth the same everywhere.";
                let on =
                    switch(ui, "Trade by region", meaning, &mut b.trade, &mut parked.trade, &default.trade);
                if let Some(t) = on {
                    let d = TradeConfig::default().correlation_length;
                    let meaning = "Correlation length of the regions, in squares. Along a straight line, \
                        borders are about 3 times this far apart.";
                    number(ui, "Region size", meaning, &mut t.correlation_length, d, 1.0..=50.0, true);
                }
            }
        });

        section(ui, "Fertile ground", w.fertility != w0.fertility, true, |ui| {
            let meaning = "Food grows faster in some regions than others, drawn at random for each seed. Off: \
                the same everywhere.";
            let on =
                switch(ui, "Uneven ground", meaning, &mut w.fertility, &mut parked.fertility, &w0.fertility);
            if let Some(f) = on {
                let default = FertilityConfig::default();
                let meaning = "How gradually fertility changes, in squares. Squares this far apart have a \
                    correlation of 0.61, and twice as far, 0.14. Higher gives broader regions.";
                let (length, d) = (&mut f.correlation_length, default.correlation_length);
                number(ui, "Correlation length", meaning, length, d, 1.0..=50.0, true);
                let meaning = "How much rich and poor ground differ: the standard deviation of the logarithm of \
                    the growth rate. At 0 all ground is the same. The average stays the same.";
                number(ui, "Contrast (log sd)", meaning, &mut f.log_sd, default.log_sd, 0.0..=4.0, false);
            }
        });

        section(ui, "Worn ground", w.wear != w0.wear, true, |ui| {
            let meaning = "Eating lowers a square's growth rate, which recovers slowly.";
            let on = switch(ui, "Ground wears out", meaning, &mut w.wear, &mut parked.wear, &w0.wear);
            if let Some(wear) = on {
                let default = WearConfig::default();
                let meaning =
                    "The share of its growth rate that a square loses each time food is eaten there.";
                number(ui, "Lost per meal", meaning, &mut wear.per_meal, default.per_meal, 0.0..=1.0, true);
                let meaning = "Ticks for a square left alone to regain 63% of what it lost.";
                let (ticks, d) = (&mut wear.recovery_ticks, default.recovery_ticks);
                number(ui, "Recovery ticks", meaning, ticks, d, 10.0..=50_000.0, true);
            }
        });

        section(ui, "Smell", w.smell != w0.smell, true, |ui| {
            let meaning = "How far away food can be smelled, in squares. One piece adds 1 / (1 + r^2) to the \
                smell at distance r.";
            number(ui, "Range", meaning, &mut w.smell.range, w0.smell.range, 1.0..=70.0, true);
            let meaning = "The smell that creatures sense as 0.5, halfway to the strongest. Lower makes them \
                more sensitive to faint smells, and less able to tell strong ones apart.";
            number(ui, "Half strength", meaning, &mut w.smell.half, w0.smell.half, 0.1..=20.0, true);
            let meaning = "The same for the smell of other creatures. A creature adds as much smell as a piece \
                of food, and doesn't smell itself.";
            let (half, d) = (&mut w.smell.creature_half, w0.smell.creature_half);
            number(ui, "Creatures: half strength", meaning, half, d, 0.1..=20.0, true);
        });

        section(ui, "Old age", draft.lifespan != defaults.lifespan, true, |ui| {
            let meaning = "Creatures can die of age. Off: they only die by starving.";
            let on = switch(
                ui,
                "Death from old age",
                meaning,
                &mut draft.lifespan,
                &mut parked.lifespan,
                &defaults.lifespan,
            );
            if let Some(l) = on {
                let default = LifespanConfig::default();
                let meaning = "The age in ticks that 37% live to, if they don't starve or split. Age restarts \
                    at a split.";
                number(ui, "Scale", meaning, &mut l.scale, default.scale, 50.0..=20_000.0, true);
                let meaning = "At 1 the chance of dying is the same at every age. Above 1 it rises with age, and \
                    higher values bring lifespans closer together.";
                number(ui, "Shape", meaning, &mut l.shape, default.shape, 0.5..=10.0, false);
            }
        });

        section(ui, "Eating each other", draft.attack != defaults.attack, false, |ui| {
            let meaning = "A creature that tries to eat where there is no food attacks the creature ahead of \
                it. If the attack succeeds, the victim dies. Creatures can only sense each other if they have \
                the senses for it, under Starting networks.";
            let on = switch(ui, "Attacks", meaning, &mut draft.attack, &mut parked.attack, &defaults.attack);
            if let Some(a) = on {
                let default = AttackConfig::default();
                let meaning =
                    "Energy an attack costs, whether or not it succeeds, on top of the cost of eating.";
                number(ui, "Cost of an attack", meaning, &mut a.cost, default.cost, 0.0..=50.0, false);
                let meaning = "The share of the victim's energy that the attacker gains. The rest is lost.";
                number(ui, "Share gained", meaning, &mut a.gain, default.gain, 0.0..=1.0, false);
                let meaning = "How much more energy than its victim an attacker needs to succeed half of the \
                    time.";
                let (advantage, d) = (&mut a.advantage, default.advantage);
                number(ui, "Advantage needed", meaning, advantage, d, -100.0..=200.0, false);
                let meaning = "How gradually the chance of success rises with how much more energy the attacker has. \
                    Lower makes the outcome more certain.";
                number(ui, "Softness", meaning, &mut a.softness, default.softness, 1.0..=100.0, true);
            }
        });

        let (s, s0) = (&mut draft.splitting, &defaults.splitting);
        section(ui, "Splitting", s != s0, false, |ui| {
            let meaning = "At or below this energy a creature never splits.";
            number(ui, "Never at", meaning, &mut s.never_at, s0.never_at, 0.0..=300.0, false);
            let meaning = "At or above this energy a creature with a free square beside it always splits.";
            number(ui, "Always at", meaning, &mut s.always_at, s0.always_at, 0.0..=500.0, false);
            let meaning = "Energy lost in a split. The two offspring share the rest.";
            number(ui, "Cost", meaning, &mut s.cost, s0.cost, 0.0..=100.0, false);
        });

        // Energy per piece of food is shown under Food.
        let changed = *e != alf_core::EnergyConfig { food: e.food, ..e0.clone() };
        section(ui, "Energy costs", changed, false, |ui| {
            let meaning = "Energy of each starting creature.";
            number(ui, "At the start", meaning, &mut e.start, e0.start, 1.0..=200.0, false);
            let meaning = "Paid every tick, on top of the cost of the action.";
            number(ui, "Cost of living", meaning, &mut e.tick_cost, e0.tick_cost, 0.0..=5.0, false);
            let meaning = "Also added to fatigue, like the cost of every action.";
            number(ui, "Cost of waiting", meaning, &mut e.wait_cost, e0.wait_cost, 0.0..=5.0, false);
            number(ui, "Cost of turning", meaning, &mut e.turn_cost, e0.turn_cost, 0.0..=5.0, false);
            let eating = "Paid for every attempt, whether or not there is food. Also added to fatigue.";
            number(ui, "Cost of eating", eating, &mut e.eat_cost, e0.eat_cost, 0.0..=5.0, false);
            number(ui, "Cost of moving", meaning, &mut e.move_cost, e0.move_cost, 0.0..=5.0, false);
            let meaning = "A creature senses its energy divided by this.";
            number(
                ui,
                "Sensed energy scale",
                meaning,
                &mut e.input_scale,
                e0.input_scale,
                1.0..=1000.0,
                true,
            );
        });

        section(ui, "Fatigue", draft.fatigue != defaults.fatigue, false, |ui| {
            let meaning = "Actions tire a creature, and it must rest to recover.";
            let on = switch(
                ui,
                "Creatures get tired",
                meaning,
                &mut draft.fatigue,
                &mut parked.fatigue,
                &defaults.fatigue,
            );
            if let Some(f) = on {
                let default = FatigueConfig::default();
                let meaning = "An action that would take fatigue above this fails.";
                number(ui, "Limit", meaning, &mut f.max, default.max, 1.0..=50.0, false);
                let meaning = "Fatigue lost on a tick that a creature chooses to wait.";
                let (rest, d) = (&mut f.rest_recovery, default.rest_recovery);
                number(ui, "Recovery at rest", meaning, rest, d, 0.1..=10.0, false);
                let meaning = "Fatigue lost on a tick that it has to wait because it was too tired.";
                let (forced, d) = (&mut f.exhausted_recovery, default.exhausted_recovery);
                number(ui, "Recovery if exhausted", meaning, forced, d, 0.1..=10.0, false);
            }
        });

        section(ui, "Learning", draft.learning != defaults.learning, false, |ui| {
            let meaning = "Weights change during life. If a neuron did something and the creature's energy \
                then rose, it becomes more likely to do that again in the same situation.";
            let on = switch(
                ui,
                "Creatures learn",
                meaning,
                &mut draft.learning,
                &mut parked.learning,
                &defaults.learning,
            );
            if let Some(l) = on {
                let default = LearningConfig::default();
                let meaning = "How much each energy change alters the weights, in the starting creatures. Offspring inherit it.";
                number(ui, "Rate", meaning, &mut l.rate, default.rate, 0.0..=2.0, true);
                let meaning = "The share that is left, after each tick, of a connection's record of what \
                    happened. Higher lets a meal reward earlier actions.";
                number(ui, "Keep", meaning, &mut l.keep, default.keep, 0.0..=1.0, false);
                let meaning = "On: energy changes count relative to the creature's energy, so a meal means more \
                    to a hungry one. Off: relative to the energy in a piece of food.";
                let mut relative = l.energy_change == EnergyChange::Relative;
                row(ui, "Hunger matters", meaning, &mut relative, &true, |ui, on| ui.checkbox(on, ""));
                l.energy_change = if relative { EnergyChange::Relative } else { EnergyChange::PerFood };
                let meaning = "On: creatures learn from how an energy change differs from its recent average. \
                    Off: from the energy change itself.";
                let average = switch(
                    ui,
                    "Compare with usual",
                    meaning,
                    &mut l.average_ticks,
                    &mut parked.average_ticks,
                    &default.average_ticks,
                );
                if let Some(ticks) = average {
                    let meaning = "About how many ticks the average covers.";
                    number(ui, "Usual: ticks", meaning, ticks, 100.0, 1.0..=1000.0, true);
                }
                let meaning = "On: offspring start with the weights learned so far. Off: with the ones their \
                    parent was born with.";
                row(ui, "Pass on learning", meaning, &mut l.pass_on, &default.pass_on, |ui, on| {
                    ui.checkbox(on, "")
                });
                let meaning = "On: each neuron's bias learns too, like the weight of a connection that always \
                    carries 1.";
                row(ui, "Biases learn", meaning, &mut l.biases, &default.biases, |ui, on| {
                    ui.checkbox(on, "")
                });
                let meaning = "How fast biases learn, compared with weights. At 1 they learn equally fast. Has \
                    no effect if biases don't learn.";
                let (share, d) = (&mut l.bias_share, default.bias_share);
                number(ui, "Biases: share of rate", meaning, share, d, 0.001..=1.0, true);
                let meaning = "Which way weights change. The random ones are for comparison: changes are as \
                    large as learned ones, but some are reversed at random, either each time or for life.";
                row(ui, "Direction", meaning, &mut l.direction, &default.direction, |ui, direction| {
                    let name = |d| match d {
                        LearningDirection::Learned => "Learned",
                        LearningDirection::RandomEachTick => "Random each tick",
                        LearningDirection::RandomEachLife => "Random each life",
                    };
                    egui::ComboBox::from_id_salt("learning direction")
                        .selected_text(name(*direction))
                        .show_ui(ui, |ui| {
                            for d in [
                                LearningDirection::Learned,
                                LearningDirection::RandomEachTick,
                                LearningDirection::RandomEachLife,
                            ] {
                                ui.selectable_value(direction, d, name(d));
                            }
                        })
                        .response
                });
            }
        });

        let (m, m0) = (&mut draft.mutation, &defaults.mutation);
        section(ui, "Mutation", m != m0, false, |ui| {
            let meaning = "Chance at each split that each possible connection is redrawn at random.";
            let (redraw, d) = (&mut m.connection_redraw, m0.connection_redraw);
            number(ui, "Connections redrawn", meaning, redraw, d, 0.0..=0.5, true);
            let meaning = "Standard deviation of the change to each bias at each split.";
            number(ui, "Change in biases", meaning, &mut m.bias_sd, m0.bias_sd, 0.0..=2.0, false);
            let meaning = "Standard deviation of the change to each weight at each split. Has no effect unless \
                weights can be any number (see Starting networks).";
            number(ui, "Change in weights", meaning, &mut m.weight_sd, m0.weight_sd, 0.0..=2.0, false);
            let meaning = "Chance at each split that each neuron's rate of adapting is redrawn. Has no effect \
                unless some neurons adapt (see Starting networks).";
            number(ui, "Rates redrawn", meaning, &mut m.rate_redraw, m0.rate_redraw, 0.0..=0.5, true);
            let meaning = "Standard deviation of the change to the learning rate at each split. Has no effect \
                unless creatures learn (see Learning).";
            let (sd, d) = (&mut m.learning_rate_sd, m0.learning_rate_sd);
            number(ui, "Change in learning", meaning, sd, d, 0.0..=1.0, false);
            let meaning = "On: only a few weights and biases, picked at random, change at each split. Off: all \
                of them do.";
            let few = switch(
                ui,
                "Change only a few",
                meaning,
                &mut m.values_changed,
                &mut parked.values_changed,
                &m0.values_changed,
            );
            if let Some(count) = few {
                let meaning = "How many weights and biases change at each split, on average.";
                number(ui, "Few: how many", meaning, count, 2.0, 0.1..=50.0, true);
            }
            let meaning = "Some offspring change much more than the rest.";
            let on = switch(ui, "Large mutations", meaning, &mut m.large, &mut parked.large, &m0.large);
            if let Some(l) = on {
                let default = LargeMutationConfig::default();
                let meaning = "Chance that an offspring is one of them.";
                number(ui, "Large: chance", meaning, &mut l.chance, default.chance, 0.0..=1.0, true);
                let meaning = "For them, the chance that each possible connection is redrawn.";
                let (redraw, d) = (&mut l.connection_redraw, default.connection_redraw);
                number(ui, "Large: redrawn", meaning, redraw, d, 0.0..=1.0, true);
                let meaning = "For them, the standard deviation of the change to each bias.";
                number(ui, "Large: biases", meaning, &mut l.bias_sd, default.bias_sd, 0.0..=5.0, false);
                let meaning = "For them, the standard deviation of the change to each weight, if weights can \
                    be any number.";
                let (weights, d) = (&mut l.weight_sd, default.weight_sd);
                number(ui, "Large: weights", meaning, weights, d, 0.0..=5.0, false);
            }
        });

        let (n, n0) = (&mut draft.network, &defaults.network);
        section(ui, "Starting networks", n != n0, false, |ui| {
            let meaning = "Hidden neurons, between the inputs and the actions.";
            whole(ui, "Hidden neurons", meaning, &mut n.hidden, n0.hidden, 0..=50);
            let meaning = "On: weights are drawn from a normal distribution with standard deviation 1. Off: \
                each is -1 or 1. Also applies when a connection is redrawn.";
            row(ui, "Weights: any number", meaning, &mut n.real_weights, &n0.real_weights, |ui, on| {
                ui.checkbox(on, "")
            });
            let meaning = "Average number of incoming connections per neuron.";
            let (incoming, d) = (&mut n.mean_incoming, n0.mean_incoming);
            number(ui, "Incoming connections", meaning, incoming, d, 0.0..=20.0, false);
            let meaning = "On: connections from senses to hidden neurons have their own chance, at the start \
                and when mutation redraws one. Off: they are like any other.";
            let on = switch(
                ui,
                "Senses wired in",
                meaning,
                &mut n.input_to_hidden,
                &mut parked.input_to_hidden,
                &n0.input_to_hidden,
            );
            if let Some(chance) = on {
                let meaning = "Chance that each sense connects to each hidden neuron. At 1 all do.";
                number(ui, "Sense to hidden", meaning, chance, 1.0, 0.0..=1.0, false);
            }
            let meaning = "Standard deviation of the biases.";
            number(ui, "Spread of biases", meaning, &mut n.bias_sd, n0.bias_sd, 0.0..=5.0, false);
            let meaning = "How sharply a neuron's chance of firing rises with its total input. Applies \
                throughout the run.";
            number(ui, "Steepness", meaning, &mut n.steepness, n0.steepness, 0.1..=20.0, true);
            let meaning = "The share of neurons that adapt: they get used to what they receive, and respond to \
                changes in it. Also applies when a rate is redrawn.";
            number(ui, "Adapting neurons", meaning, &mut n.adapting, n0.adapting, 0.0..=1.0, false);
            let meaning = "The lowest rate that can be drawn. A rate of 0.02 averages over about 50 ticks, \
                and 1 compares with the last tick only.";
            let (slowest, d) = (&mut n.slowest_rate, n0.slowest_rate);
            number(ui, "Slowest rate", meaning, slowest, d, 0.001..=1.0, true);
            let meaning = "How many inputs sense this. 0 leaves the sense out.";
            for sense in Sense::all() {
                let label = format!("Sense: {}", sense.name().replace('_', " "));
                copies(ui, &label, meaning, &mut n.inputs, &n0.inputs, sense, Sense::all());
            }
            let meaning = "How many output neurons vote for this. The action with the most votes is taken.";
            for action in Action::all() {
                let label = format!("Action: {}", action.name().replace('_', " "));
                copies(ui, &label, meaning, &mut n.outputs, &n0.outputs, action, Action::all());
            }
        });
    }
}

fn read(path: &Path) -> Result<(Config, Option<u64>), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let (config, seed) = if json.get("config").is_some() {
        let run: RunFile = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        (run.config, Some(run.seed))
    } else {
        (serde_json::from_str(&text).map_err(|e| e.to_string())?, None)
    };
    config.validate()?;
    Ok((config, seed))
}

fn name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

fn section(ui: &mut Ui, title: &str, changed: bool, open: bool, rows: impl FnOnce(&mut Ui)) {
    let text = if changed { format!("{title} (changed)") } else { title.to_string() };
    CollapsingHeader::new(RichText::new(text).strong()).id_salt(title).default_open(open).show(ui, |ui| {
        Grid::new(title).num_columns(3).spacing([8.0, 5.0]).show(ui, rows);
    });
}

/// A name with its meaning, a way to edit the value, and a reset button if it isn't at its
/// default.
fn row<T: Clone + PartialEq>(
    ui: &mut Ui,
    name: &str,
    meaning: &str,
    value: &mut T,
    default: &T,
    edit: impl FnOnce(&mut Ui, &mut T) -> egui::Response,
) {
    let label = ui.horizontal(|ui| {
        // The same in every section, so that the controls line up.
        ui.set_min_width(140.0);
        ui.label(name)
    });
    let label = label.inner.on_hover_text(meaning);
    edit(ui, value).labelled_by(label.id);
    if value == default {
        ui.label("");
    } else if ui.small_button("Reset").on_hover_text(format!("Reset {name}")).clicked() {
        *value = default.clone();
    }
    ui.end_row();
}

/// The slider covers useful values. Others can be typed.
fn number(
    ui: &mut Ui,
    name: &str,
    meaning: &str,
    value: &mut f64,
    default: f64,
    range: RangeInclusive<f64>,
    logarithmic: bool,
) {
    row(ui, name, meaning, value, &default, |ui, value| {
        ui.spacing_mut().slider_width = 90.0;
        ui.add(
            Slider::new(value, range)
                .logarithmic(logarithmic)
                .smallest_positive(1e-5)
                .max_decimals(5)
                .clamping(SliderClamping::Never),
        )
    });
}

fn whole(
    ui: &mut Ui,
    name: &str,
    meaning: &str,
    value: &mut usize,
    default: usize,
    range: RangeInclusive<usize>,
) {
    row(ui, name, meaning, value, &default, |ui, value| ui.add(DragValue::new(value).range(range)));
}

/// How many times an item appears in a list. Keeps the list in the order of `all`, so
/// that adding and removing an item gives back the same list.
fn copies<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    meaning: &str,
    list: &mut Vec<T>,
    defaults: &[T],
    item: T,
    all: impl Iterator<Item = T>,
) {
    let count_in = |list: &[T], item: T| list.iter().filter(|&&x| x == item).count();
    let before = count_in(list, item);
    let mut count = before;
    whole(ui, name, meaning, &mut count, count_in(defaults, item), 0..=10);
    if count != before {
        *list = all
            .flat_map(|x| std::iter::repeat_n(x, if x == item { count } else { count_in(list, x) }))
            .collect();
    }
}

/// Turns an optional part on or off, and returns it if it is on.
fn switch<'a, T: Clone + PartialEq>(
    ui: &mut Ui,
    name: &str,
    meaning: &str,
    value: &'a mut Option<T>,
    parked: &mut T,
    default: &Option<T>,
) -> Option<&'a mut T> {
    if let Some(value) = value {
        *parked = value.clone();
    }
    let mut on = value.is_some();
    row(ui, name, meaning, &mut on, &default.is_some(), |ui, on| ui.checkbox(on, ""));
    if on != value.is_some() {
        *value = on.then(|| parked.clone());
    }
    value.as_mut()
}
