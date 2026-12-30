//! The window: the controls, and what is shown where. Other modules draw the parts.

use crate::colors;
use crate::inspector::{self, FAMILY_MEANING, legend_item};
use crate::playback::Playback;
use crate::settings::{Request, Settings};
use crate::{
    charts::{self, grouped},
    grid,
};
use alf_core::{Config, Creature, Food};
use eframe::egui::{
    self, Button, CentralPanel, DragValue, Key, Panel, ProgressBar, RichText, ScrollArea, Slider, Theme, Ui,
};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Time per frame spent stepping, leaving the rest for drawing.
const PLAY_BUDGET: Duration = Duration::from_millis(12);
/// Longer when skipping ahead, since little is drawn.
const SKIP_BUDGET: Duration = Duration::from_millis(40);
const FASTEST: f64 = 10_000.0;

pub struct Source {
    pub config: Config,
    pub seed: u64,
    /// Describes the run file it came from, if any.
    pub origin: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum ColorBy {
    Energy,
    Family,
}

/// What the shade of the ground shows.
#[derive(Clone, Copy, PartialEq)]
enum Ground {
    Fertility,
    /// Where the two kinds of food trade energies.
    Regions,
    Smell,
}

pub struct App {
    playback: Playback,
    origin: Option<String>,
    playing: bool,
    ticks_per_second: f64,
    /// Part of a tick still to run, at slow speeds.
    owed: f64,
    /// Skipping ahead to this tick.
    target: Option<u64>,
    color_by: ColorBy,
    ground: Ground,
    seed_field: u64,
    tick_field: u64,
    settings: Settings,
    /// Shown in place of the selected creature.
    settings_open: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, source: Source, tick: Option<u64>) -> Self {
        cc.egui_ctx.set_theme(Theme::Dark);
        cc.egui_ctx.all_styles_mut(|style| colors::apply(&mut style.visuals));
        Self {
            seed_field: source.seed,
            tick_field: tick.unwrap_or(10_000),
            settings: Settings::new(source.config.clone()),
            settings_open: false,
            playback: Playback::new(source.config, source.seed),
            origin: source.origin,
            playing: false,
            ticks_per_second: 10.0,
            owed: 0.0,
            target: tick,
            color_by: ColorBy::Energy,
            ground: Ground::Fertility,
        }
    }

    fn advance(&mut self, ctx: &egui::Context) {
        if let Some(target) = self.target {
            if self.playback.run_towards(target, SKIP_BUDGET) {
                self.target = None;
            }
            ctx.request_repaint();
        } else if self.playing {
            let elapsed = f64::from(ctx.input(|i| i.stable_dt)).min(0.1);
            self.owed += self.ticks_per_second * elapsed;
            let start = Instant::now();
            while self.owed >= 1.0 && !self.playback.is_extinct() {
                self.playback.step();
                self.owed -= 1.0;
                if start.elapsed() >= PLAY_BUDGET {
                    // Can't keep up, so don't let the debt grow.
                    self.owed = 0.0;
                }
            }
            if self.playback.is_extinct() {
                self.playing = false;
            }
            ctx.request_repaint();
        }
    }

    fn go_to(&mut self, tick: u64) {
        if tick < self.playback.world().tick() {
            self.playback.restart();
        }
        self.playing = false;
        self.target = Some(tick);
    }

    /// Starts a new world with the settings and seed as they are in the window.
    fn restart(&mut self) {
        let config = &self.settings.draft;
        if config.validate().is_err() {
            // The panel says what is wrong.
            self.settings_open = true;
            return;
        }
        if self.seed_field != self.playback.seed() || config != self.playback.world().config() {
            // No longer the recorded run.
            self.origin = None;
        }
        let has_regions = config.world.food_b.as_ref().is_some_and(|b| b.trade.is_some());
        if self.ground == Ground::Regions && !has_regions {
            self.ground = Ground::Fertility;
        }
        self.playback = Playback::new(config.clone(), self.seed_field);
        self.target = None;
        self.owed = 0.0;
    }

    fn has_waiting_changes(&self) -> bool {
        self.settings.draft != *self.playback.world().config()
    }

    /// A world that hasn't started yet takes on changed settings at once, since nothing is lost.
    fn apply_before_start(&mut self) {
        let not_started = self.playback.world().tick() == 0 && self.target.is_none();
        if not_started && self.has_waiting_changes() && self.settings.draft.validate().is_ok() {
            self.restart();
        }
    }

    /// Says that this world doesn't run with the settings as they are now. The settings say so
    /// themselves when they are open.
    fn waiting_changes(&mut self, ui: &mut Ui) {
        let frame = egui::Frame::new().fill(colors::BUTTON).corner_radius(4.0).inner_margin(8.0);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.colored_label(
                colors::NEGATIVE,
                "You changed the settings, but this world still runs with the old ones.",
            );
            let apply = Button::new(RichText::new("Apply and restart").strong()).fill(colors::ACCENT);
            if ui.add(apply).clicked() {
                self.restart();
            }
        });
        ui.add_space(4.0);
    }

    fn open(&mut self, path: &Path) {
        if let Some(seed) = self.settings.open(path) {
            self.seed_field = seed.unwrap_or(self.seed_field);
            self.restart();
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        let dialog = || rfd::FileDialog::new().add_filter("JSON", &["json"]);
        match self.settings.show(ui, self.playback.world().config()) {
            Some(Request::Restart) => self.restart(),
            Some(Request::Open) => {
                if let Some(path) = dialog().pick_file() {
                    self.open(&path);
                }
            }
            Some(Request::Save) => {
                if let Some(path) = dialog().set_file_name("world.json").save_file() {
                    self.settings.save(&path);
                }
            }
            None => {}
        }
    }

    fn step_once(&mut self) {
        self.playing = false;
        if !self.playback.is_extinct() {
            self.playback.step();
        }
    }

    /// Plays or pauses. While skipping ahead, stops at the tick it has reached.
    fn play_or_stop(&mut self) {
        if self.target.take().is_none() {
            self.playing = !self.playing;
            self.owed = 0.0;
        }
    }

    fn keys(&mut self, ui: &Ui) {
        // Leave the keys alone while a field is being edited.
        if ui.ctx().memory(|m| m.focused().is_some()) {
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Space)) {
            self.play_or_stop();
        }
        if self.target.is_none() && ui.input(|i| i.key_pressed(Key::ArrowRight)) {
            self.step_once();
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.toggle_value(&mut self.settings_open, "Settings")
                .on_hover_text("Change anything about the world");
            ui.separator();
            let label = match (self.target, self.playing) {
                (Some(_), _) => "Stop",
                (None, true) => "Pause",
                (None, false) => "Play",
            };
            let button = Button::new(RichText::new(label).strong()).fill(colors::ACCENT);
            if ui.add_sized([60.0, 22.0], button).on_hover_text("Space").clicked() {
                self.play_or_stop();
            }
            let step = ui.add_enabled(self.target.is_none(), Button::new("Step"));
            if step.on_hover_text("Right arrow").clicked() {
                self.step_once();
            }
            ui.add(
                Slider::new(&mut self.ticks_per_second, 1.0..=FASTEST)
                    .logarithmic(true)
                    .max_decimals(0)
                    .suffix(" ticks/s"),
            )
            .on_hover_text("Speed");
            ui.separator();
            ui.add(DragValue::new(&mut self.tick_field).range(0..=u64::MAX).prefix("tick "));
            if ui.button("Go to tick").clicked() {
                self.go_to(self.tick_field);
            }
            ui.separator();
            ui.add(DragValue::new(&mut self.seed_field).prefix("seed "));
            let restart = ui.button("Restart");
            if restart.on_hover_text("Starts over with this seed and the current settings").clicked() {
                self.restart();
            }
            if ui.button("New seed").on_hover_text("Starts over with a seed picked at random").clicked() {
                self.seed_field = random_seed();
                self.restart();
            }
            if let Some(origin) = &self.origin {
                ui.separator();
                ui.weak(origin);
            }
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            let tick = self.playback.world().tick();
            ui.label(RichText::new(format!("Tick {}", grouped(tick as f64))).strong().size(17.0));
            if self.playback.is_extinct() {
                ui.strong("Died out");
            }
            if self.playback.world().config().attack.is_some() {
                ui.weak(format!("{} eaten", grouped(self.playback.eaten as f64)))
                    .on_hover_text("Creatures eaten by others since the start");
            }
            ui.separator();
            ui.label("Color by");
            ui.selectable_value(&mut self.color_by, ColorBy::Energy, "Energy");
            ui.selectable_value(&mut self.color_by, ColorBy::Family, "Family");
            ui.separator();
            ui.label("Ground");
            ui.selectable_value(&mut self.ground, Ground::Fertility, "Fertility")
                .on_hover_text("How fast food grows on each square now. If there are two kinds, food A");
            ui.selectable_value(&mut self.ground, Ground::Smell, "Smell").on_hover_text(
                "How strongly a creature on each square would smell food. If there are two kinds, food A",
            );
            let food_b = self.playback.world().config().world.food_b.as_ref();
            if food_b.is_some_and(|b| b.trade.is_some()) {
                ui.selectable_value(&mut self.ground, Ground::Regions, "Regions")
                    .on_hover_text("Where food A and food B trade energies");
            }
            ui.separator();
            self.legend(ui);
        });
        ui.add_space(4.0);
    }

    fn legend(&self, ui: &mut Ui) {
        let mut row = |color, text: String| {
            legend_item(ui, color, &text);
        };
        match self.color_by {
            ColorBy::Energy => {
                let full = colors::full_energy(&self.playback.world().config().splitting);
                for part in [0.0, 0.33, 0.67, 1.0] {
                    let more = if part == 1.0 { "+" } else { "" };
                    row(colors::energy(part), format!("energy {:.0}{more}", part * full));
                }
            }
            ColorBy::Family => {
                self.playback.families.legend().into_iter().for_each(|(c, text)| row(c, text));
            }
        }
        if self.playback.world().config().signal.is_some() {
            row(colors::SIGNAL, "signaling".into());
        }
        if self.playback.world().config().world.food_b.is_some() {
            row(colors::FOOD, "food A".into());
            row(colors::FOOD_B, "food B".into());
        } else {
            row(colors::FOOD, "food".into());
        }
        match self.ground {
            Ground::Fertility => row(colors::FERTILE, "fertile".into()),
            Ground::Smell => row(colors::SMELL, "smells".into()),
            Ground::Regions => row(colors::TRADED, "A and B traded".into()),
        }
        if self.color_by == ColorBy::Family {
            let since = self.playback.families.since();
            ui.weak(format!("families since tick {}", grouped(since as f64))).on_hover_text(FAMILY_MEANING);
        }
    }

    fn charts(&self, ui: &mut Ui) {
        let history = &self.playback.history;
        ui.add_space(4.0);
        ui.columns(2, |columns| {
            charts::show(&mut columns[0], "Creatures", history.creatures(), colors::CREATURES_LINE);
            let two = self.playback.world().config().world.food_b.is_some();
            charts::show(
                &mut columns[1],
                if two { "Food A" } else { "Food" },
                history.food(),
                colors::FOOD_LINE,
            );
        });
        // Without this the panel shrinks back after being resized.
        ui.take_available_space();
    }

    fn map(&mut self, ui: &mut Ui) {
        if let Some(target) = self.target {
            let tick = self.playback.world().tick();
            ui.centered_and_justified(|ui| {
                ui.add(
                    ProgressBar::new(tick as f32 / target.max(1) as f32)
                        .desired_width(300.0)
                        .text(format!("tick {tick} of {target}")),
                );
            });
            return;
        }
        let full = colors::full_energy(&self.playback.world().config().splitting);
        let world = self.playback.world();
        let color = |c: &Creature| match self.color_by {
            ColorBy::Energy => colors::energy(c.energy() / full),
            ColorBy::Family => self.playback.families.color(c.id),
        };
        let describe = |c: &Creature| {
            let family = self.playback.families.founder(c.id).unwrap_or(c.ancestor);
            let signaling = if c.signaling { "  signaling" } else { "" };
            format!("{}  energy {:.1}  family {family}{signaling}", c.id, c.energy())
        };
        let ground = |position| match self.ground {
            Ground::Fertility => colors::ground(world.ground().fertility_at(position, Food::A)),
            Ground::Regions if world.ground().traded_at(position) => colors::TRADED,
            Ground::Regions => colors::MAP,
            Ground::Smell => {
                colors::smell(world.config().world.smell.sensed(world.ground().smell_at(position, Food::A)))
            }
        };
        let selected = self.playback.selected().map(|c| c.id);
        if let Some(clicked) = grid::show(ui, world, selected, ground, color, describe) {
            self.playback.select(clicked);
            // Make way for its details.
            self.settings_open &= clicked.is_none();
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.advance(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.apply_before_start();
        self.keys(ui);
        Panel::top("controls").show(ui, |ui| self.controls(ui));
        let half = ui.available_width() / 2.0;
        // The map is square, so give the panel the width that the map can't use.
        let spare = ui.available_width() - ui.available_height();
        // The panels inside have their own margins.
        let frame = egui::Frame::side_top_panel(ui.style()).inner_margin(0.0);
        let side = Panel::right("side")
            .default_size(spare.clamp(400.0, half.max(400.0)))
            .size_range(340.0..=half.max(340.0));
        side.frame(frame).show(ui, |ui| {
            let most = (ui.available_height() - 120.0).max(110.0);
            Panel::top("charts").default_size(150.0).size_range(110.0..=most).resizable(true).show(
                ui,
                |ui| {
                    self.charts(ui);
                },
            );
            CentralPanel::default().show(ui, |ui| {
                if self.settings_open {
                    self.settings(ui);
                    return;
                }
                if self.has_waiting_changes() {
                    self.waiting_changes(ui);
                }
                let height = ui.available_height();
                ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| inspector::show(ui, &self.playback, height));
            });
        });
        CentralPanel::default().show(ui, |ui| self.map(ui));
    }
}

/// Short enough to read and type.
fn random_seed() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::from(now.subsec_nanos()) / 1000 % 1_000_000
}

#[cfg(test)]
mod tests {
    use super::*;
    use alf_core::WearConfig;
    use eframe::egui::accesskit::Role;
    use egui_kittest::{Harness, kittest::Queryable};

    fn harness(tick: Option<u64>) -> Harness<'static, App> {
        let source = Source { config: Config::default(), seed: 4, origin: None };
        Harness::builder()
            .with_size([1280.0, 900.0])
            .with_max_steps(2000)
            .wgpu()
            .build_eframe(|cc| App::new(cc, source, tick))
    }

    /// Saves what the window looks like if `ALF_SCREENSHOTS` names a folder.
    fn screenshot(harness: &mut Harness<'_, App>, name: &str) {
        if let Ok(folder) = std::env::var("ALF_SCREENSHOTS") {
            harness.render().unwrap().save(format!("{folder}/{name}.png")).unwrap();
        }
    }

    #[test]
    fn buttons_and_keys_drive_the_world() {
        let mut h = harness(None);
        h.run();
        screenshot(&mut h, "start");
        h.get_by_label("Step").click();
        h.run();
        assert_eq!(h.state().playback.world().tick(), 1);
        h.key_press(Key::ArrowRight);
        h.run();
        assert_eq!(h.state().playback.world().tick(), 2);
        h.get_by_label("Play").click();
        h.run_steps(60);
        assert!(h.state().playback.world().tick() > 2);
        h.get_by_label("Pause").click();
        h.run();
        let paused = h.state().playback.world().tick();
        h.run_steps(10);
        assert_eq!(h.state().playback.world().tick(), paused);
    }

    #[test]
    fn going_to_a_tick_and_back_repeats_the_run() {
        let mut h = harness(Some(3000));
        h.run();
        let stats = h.state().playback.world().stats().clone();
        assert_eq!(stats.tick, 3000);
        h.state_mut().tick_field = 1000;
        h.get_by_label("Go to tick").click();
        h.run();
        assert_eq!(h.state().playback.world().tick(), 1000);
        h.state_mut().tick_field = 3000;
        h.get_by_label("Go to tick").click();
        h.run();
        assert_eq!(h.state().playback.world().stats(), &stats);
    }

    #[test]
    fn clicking_a_creature_shows_it() {
        let mut h = harness(Some(800));
        h.run();
        h.state_mut().color_by = ColorBy::Family;
        // The map fills the space the panels leave, so find a creature by scanning it.
        let mut y = 90.0;
        while h.state().playback.selected().is_none() && y < 700.0 {
            for x in (100..800).step_by(14) {
                h.hover_at(egui::pos2(x as f32, y));
                h.drag_at(egui::pos2(x as f32, y));
                h.drop_at(egui::pos2(x as f32, y));
                h.run();
                if h.state().playback.selected().is_some() {
                    break;
                }
            }
            y += 14.0;
        }
        let id = h.state().playback.selected().expect("a creature was clicked").id;
        h.get_by_label(&format!("Creature {id}"));
        screenshot(&mut h, "selected");
        for (size, name) in
            [([1280.0, 900.0], "energy"), ([1000.0, 700.0], "small"), ([1720.0, 1050.0], "large")]
        {
            h.state_mut().color_by = ColorBy::Energy;
            h.set_size(size.into());
            h.run();
            screenshot(&mut h, name);
            // The legend is below the network, so the whole network is in view.
            let legend = h.get_by_label("positive weight").rect();
            assert!(name == "small" || legend.max.y < size[1], "{name}: {legend}");
        }
        h.set_size([1280.0, 900.0].into());
        h.run();
        h.get_by_label("What these mean").click();
        h.run();
        let meaning = h.get_by_label_contains("The number of the creature that split").rect();
        assert!(meaning.max.y < 900.0, "opening the definitions should bring them into view");
        h.state_mut().color_by = ColorBy::Energy;
        h.run();
        screenshot(&mut h, "definitions");
    }

    #[test]
    fn eaten_creatures_are_counted() {
        let config = Config { attack: Some(alf_core::AttackConfig::default()), ..Default::default() };
        let source = Source { config, seed: 4, origin: None };
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_max_steps(2000)
            .wgpu()
            .build_eframe(|cc| App::new(cc, source, Some(300)));
        h.run();
        assert!(h.state().playback.eaten > 0);
        h.get_by_label_contains(" eaten");
        screenshot(&mut h, "attacks");
    }

    #[test]
    fn signals_and_patches_are_shown() {
        let mut config = Config { signal: Some(alf_core::SignalConfig::default()), ..Default::default() };
        config.network.inputs.push(alf_core::Sense::CreatureSmell);
        config.network.outputs.push(alf_core::Action::Signal);
        config.world.patches = Some(alf_core::PatchConfig::default());
        let source = Source { config, seed: 4, origin: None };
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_max_steps(2000)
            .wgpu()
            .build_eframe(|cc| App::new(cc, source, Some(300)));
        h.run();
        h.get_by_label("signaling");
        let world = h.state().playback.world();
        let id = world.creatures().iter().find(|c| c.signaling).expect("a creature signals").id;
        h.state_mut().playback.select(Some(id));
        h.run();
        h.get_by_label_contains(", signal");
        screenshot(&mut h, "signals");
    }

    #[test]
    fn both_kinds_of_food_are_shown() {
        let mut config = Config::default();
        let trade = Some(alf_core::TradeConfig::default());
        config.world.food_b = Some(alf_core::FoodBConfig { trade, ..Default::default() });
        let source = Source { config, seed: 4, origin: None };
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_max_steps(2000)
            .wgpu()
            .build_eframe(|cc| App::new(cc, source, Some(300)));
        h.run();
        h.get_by_label("food A");
        h.get_by_label("Food A");
        h.get_by_label("food B");
        screenshot(&mut h, "food_b");
        h.get_by_label("Regions").click();
        h.run();
        h.get_by_label("A and B traded");
        screenshot(&mut h, "regions");
    }

    #[test]
    fn fertile_ground_is_shown() {
        let mut config = Config::default();
        config.world.wear = Some(WearConfig { per_meal: 0.1, recovery_ticks: 1000.0 });
        let source = Source { config, seed: 4, origin: None };
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_max_steps(2000)
            .wgpu()
            .build_eframe(|cc| App::new(cc, source, Some(5000)));
        h.run();
        h.get_by_label("fertile");
        screenshot(&mut h, "fertility");
        h.get_by_role_and_label(Role::Button, "Smell").click();
        h.run();
        h.get_by_label("smells");
        screenshot(&mut h, "smell");
    }

    #[test]
    fn settings_take_effect_on_restart() {
        let mut h = harness(Some(50));
        h.run();
        h.get_by_label("Settings").click();
        h.run();
        screenshot(&mut h, "settings");
        // Showing the panel must not alter anything, for example by rounding.
        assert_eq!(h.state().settings.draft, Config::default());
        h.get_by_label("These settings are running.");

        let on = |h: &Harness<'_, App>| h.state().settings.draft.world.wear.is_some();
        assert!(on(&h));
        let switch = |h: &mut Harness<'_, App>| {
            h.get_by_role_and_label(Role::CheckBox, "Ground wears out").click();
            h.run();
        };
        switch(&mut h);
        assert!(!on(&h));
        h.get_by_label("Changed, but not running yet.");
        assert_eq!(h.state().playback.world().config(), &Config::default());
        // Turning a part off and on again keeps its values.
        switch(&mut h);
        h.state_mut().settings.draft.world.wear.as_mut().unwrap().per_meal = 0.07;
        h.run();
        switch(&mut h);
        assert!(!on(&h));
        switch(&mut h);
        assert_eq!(h.state().settings.draft.world.wear.as_ref().unwrap().per_meal, 0.07);
        screenshot(&mut h, "settings-changed");

        h.get_by_label("Apply and restart").click();
        h.run();
        let world = h.state().playback.world();
        assert_eq!((world.tick(), world.config()), (0, &h.state().settings.draft));
        h.get_by_label("These settings are running.");

        h.state_mut().settings.draft.world.food_growth = 2.0;
        h.run();
        h.get_by_label("world.food_growth must be 0 to 1");
        h.get_by_label("Restart").click();
        h.run();
        assert_eq!(h.state().playback.world().config().world.food_growth, 0.006);
        h.get_by_label("Reset all").click();
        h.run();
        assert_eq!(h.state().settings.draft, Config::default());
    }

    /// Types a value into the settings.
    fn enter(h: &mut Harness<'_, App>, name: &str, value: &str) {
        h.get_by_role_and_label(Role::SpinButton, name).click();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        h.event(egui::Event::Text(value.into()));
        h.run();
        h.key_press(Key::Enter);
        h.run();
    }

    #[test]
    fn changed_networks_reach_the_creatures() {
        let mut h = harness(Some(20));
        h.set_size([1280.0, 2200.0].into());
        h.get_by_label("Settings").click();
        h.run();
        h.get_by_label("Starting networks").click();
        h.run();
        enter(&mut h, "Hidden neurons", "5");
        enter(&mut h, "Action: signal", "1");
        enter(&mut h, "Action: wait", "1");
        // Visible without the settings, too.
        h.get_by_label("Settings").click();
        h.run();
        screenshot(&mut h, "not-applied");
        h.get_by_label_contains("still runs with the old ones");
        h.get_by_label("Apply and restart").click();
        h.run();
        assert!(h.query_by_label_contains("still runs with the old ones").is_none());
        let world = h.state().playback.world();
        let creature = &world.creatures()[0];
        let hidden = creature.genome.neurons.iter().filter(|n| n.action.is_none()).count();
        let has = |action| creature.genome.neurons.iter().any(|n| n.action == Some(action));
        assert_eq!((hidden, has(alf_core::Action::Signal), has(alf_core::Action::Wait)), (5, true, true));

        // Before the first tick, changes apply at once.
        h.state_mut().settings.draft.network.hidden = 4;
        h.run();
        assert_eq!(h.state().playback.world().config().network.hidden, 4);
        // But not ones that can't work.
        h.state_mut().settings.draft.world.food_growth = 2.0;
        h.run();
        assert_eq!(h.state().playback.world().config().world.food_growth, 0.006);
        h.state_mut().settings.draft.world.food_growth = 0.006;
        h.run();

        // The switch and the neuron go together.
        h.get_by_label("Settings").click();
        h.run();
        h.get_by_label("Signals (changed)").click();
        h.run();
        for on in [false, true] {
            h.get_by_role_and_label(Role::CheckBox, "Smell by choice").click();
            h.run();
            let draft = &h.state().settings.draft;
            assert_eq!(draft.signal.is_some(), on);
            assert_eq!(draft.network.outputs.contains(&alf_core::Action::Signal), on);
            assert_eq!(draft.validate(), Ok(()));
        }
    }

    /// A file can hold values that the controls don't reach.
    #[test]
    fn showing_settings_changes_nothing() {
        let mut h = harness(None);
        let draft = &mut h.state_mut().settings.draft;
        (draft.world.width, draft.network.hidden) = (500, 60);
        (draft.energy.food, draft.world.food_growth) = (77.123_456_7, 0.000_012_345_6);
        draft.network.inputs.extend([alf_core::Sense::Smell; 12]);
        let before = draft.clone();
        h.get_by_label("Settings").click();
        h.run();
        h.get_by_label("World (changed)").click();
        h.run();
        h.get_by_label("Starting networks (changed)").click();
        h.run();
        assert_eq!(h.state().settings.draft, before);
    }

    #[test]
    fn skipping_ahead_can_be_stopped() {
        let mut h = harness(None);
        h.state_mut().go_to(u64::MAX);
        h.run_steps(3);
        h.get_by_label("Stop").click();
        h.run_steps(3);
        let app = h.state();
        assert!(app.target.is_none() && !app.playing && app.playback.world().tick() > 0);
        h.get_by_label("Play");
    }

    #[test]
    fn shading_of_regions_ends_with_them() {
        let mut h = harness(None);
        let trade = Some(alf_core::TradeConfig::default());
        let food_b = alf_core::FoodBConfig { trade, ..Default::default() };
        h.state_mut().settings.draft.world.food_b = Some(food_b);
        h.state_mut().restart();
        h.run();
        h.get_by_label("Regions").click();
        h.run();
        h.state_mut().restart();
        assert!(h.state().ground == Ground::Regions);
        h.state_mut().settings.draft.world.food_b = None;
        h.state_mut().restart();
        assert!(h.state().ground == Ground::Fertility);
    }

    /// The smallest window, with many neurons and a busy legend.
    #[test]
    fn a_crowded_window_still_draws() {
        let mut config = Config { signal: Some(alf_core::SignalConfig::default()), ..Default::default() };
        config.network.inputs.push(alf_core::Sense::CreatureSmell);
        config.network.outputs.push(alf_core::Action::Signal);
        config.network.hidden = 40;
        let source = Source { config, seed: 4, origin: None };
        let mut h = Harness::builder()
            .with_size([900.0, 600.0])
            .with_max_steps(2000)
            .wgpu()
            .build_eframe(|cc| App::new(cc, source, Some(20)));
        h.run();
        let id = h.state().playback.world().creatures()[3].id;
        h.state_mut().playback.select(Some(id));
        h.state_mut().color_by = ColorBy::Family;
        h.run();
        screenshot(&mut h, "crowded-small");
        h.set_size([1280.0, 900.0].into());
        h.run();
        screenshot(&mut h, "crowded");
    }

    #[test]
    fn every_section_opens() {
        let mut h = harness(None);
        h.set_size([1280.0, 2200.0].into());
        h.get_by_label("Settings").click();
        h.run();
        for title in [
            "World",
            "Splitting",
            "Energy costs",
            "Fatigue",
            "Mutation",
            "Food patches",
            "Signals",
            "Starting networks",
        ] {
            h.get_by_label(title).click();
            h.run();
        }
        h.get_by_label_contains("Sense: food here");
        h.get_by_label_contains("Action: eat");
        assert_eq!(h.state().settings.draft, Config::default());
        screenshot(&mut h, "settings-all");
    }

    #[test]
    fn settings_can_be_saved_and_opened() {
        let folder = std::env::temp_dir().join(format!("alf-settings-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut h = harness(None);
        let app = h.state_mut();
        app.settings.draft.world.food_decay = 0.0123;
        let saved = app.settings.draft.clone();
        app.settings.save(&folder.join("world.json"));
        app.settings.draft = Config::default();
        app.open(&folder.join("world.json"));
        assert_eq!(app.playback.world().config(), &saved);
        assert_eq!(app.playback.seed(), 4);

        // A recorded run also brings its seed.
        let run = serde_json::json!({
            "seed": 12, "ticks": 10, "commit": null, "uncommitted_changes": false, "config": {},
        });
        std::fs::write(folder.join("run.json"), run.to_string()).unwrap();
        app.open(&folder.join("run.json"));
        assert_eq!((app.playback.seed(), app.playback.world().config()), (12, &Config::default()));

        // A file that can't be used changes nothing.
        std::fs::write(folder.join("bad.json"), r#"{"world": {"food_growth": 7}}"#).unwrap();
        app.open(&folder.join("bad.json"));
        assert_eq!((app.playback.seed(), &app.settings.draft), (12, &Config::default()));
        assert!(app.settings.message.as_ref().unwrap().starts_with("Can't open bad.json"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn dragging_the_dividers_resizes_the_panels() {
        let mut h = harness(Some(5000));
        h.run();
        let corner = |h: &Harness<'_, App>| h.get_by_label("Creatures").rect().min;
        let hint = |h: &Harness<'_, App>| h.get_by_label("Click a creature to see its network.").rect().min;
        let drag = |h: &mut Harness<'_, App>, from: egui::Pos2, to: egui::Pos2| {
            h.hover_at(from);
            h.run();
            h.drag_at(from);
            h.run();
            h.hover_at(to);
            h.run();
            h.drop_at(to);
            h.run();
        };
        let before = corner(&h);
        // The divider is just outside the panel's margin.
        let edge = egui::pos2(before.x - 8.0, 500.0);
        drag(&mut h, edge, edge - egui::vec2(100.0, 0.0));
        let wider = corner(&h);
        assert!((before.x - wider.x - 100.0).abs() < 5.0, "{before} {wider}");
        h.run_steps(5);
        assert_eq!(corner(&h), wider, "the panel should keep its new size");
        let edge = egui::pos2(wider.x - 8.0, 500.0);
        drag(&mut h, edge, edge + egui::vec2(150.0, 0.0));
        assert!((corner(&h).x - wider.x - 150.0).abs() < 5.0);

        let above = hint(&h);
        let mut divider = above - egui::vec2(-100.0, 0.0);
        // Look upward from the text for the line between charts and details.
        while (hint(&h).y - above.y).abs() < 1.0 && divider.y > above.y - 30.0 {
            divider.y -= 3.0;
            drag(&mut h, divider, divider + egui::vec2(0.0, 80.0));
        }
        assert!((hint(&h).y - above.y - 80.0).abs() < 8.0);
        h.state_mut().color_by = ColorBy::Family;
        h.run();
        screenshot(&mut h, "resized");
    }
}
