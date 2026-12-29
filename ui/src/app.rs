//! The window: controls, map, charts, and the selected creature.

use crate::colors;
use crate::playback::Playback;
use crate::settings::{Request, Settings};
use crate::{grid, network_view};
use alf_core::{Action, Config, Creature};
use eframe::egui::{
    self, Button, CentralPanel, Color32, DragValue, Key, Panel, ProgressBar, Response, RichText, ScrollArea,
    Slider, Theme, Ui,
};
use egui_plot::{GridInput, GridMark, HoverPosition, Line, Plot};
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
        self.playback = Playback::new(config.clone(), self.seed_field);
        self.target = None;
        self.owed = 0.0;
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

    fn keys(&mut self, ui: &Ui) {
        // Leave the keys alone while a field is being edited.
        if self.target.is_some() || ui.ctx().memory(|m| m.focused().is_some()) {
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Space)) {
            self.playing = !self.playing;
        }
        if ui.input(|i| i.key_pressed(Key::ArrowRight)) {
            self.step_once();
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.toggle_value(&mut self.settings_open, "Settings")
                .on_hover_text("Change anything about the world");
            ui.separator();
            ui.add_enabled_ui(self.target.is_none(), |ui| {
                let label = if self.playing { "Pause" } else { "Play" };
                let button = Button::new(RichText::new(label).strong()).fill(colors::ACCENT);
                if ui.add_sized([60.0, 22.0], button).on_hover_text("Space").clicked() {
                    self.playing = !self.playing;
                    self.owed = 0.0;
                }
                if ui.button("Step").on_hover_text("Right arrow").clicked() {
                    self.step_once();
                }
            });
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
            ui.add_space(6.0);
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
                let full = self.full_energy();
                for part in [0.0, 0.33, 0.67, 1.0] {
                    let more = if part == 1.0 { "+" } else { "" };
                    row(colors::energy(part), format!("energy {:.0}{more}", part * full));
                }
            }
            ColorBy::Family => {
                self.playback.families.legend().into_iter().for_each(|(c, text)| row(c, text));
            }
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

    /// The energy drawn in the lightest color: halfway up the splitting range, since
    /// few creatures get past it.
    fn full_energy(&self) -> f64 {
        let splitting = &self.playback.world().config().splitting;
        (splitting.never_at + splitting.always_at) / 2.0
    }

    fn charts(&self, ui: &mut Ui) {
        let history = &self.playback.history;
        ui.add_space(4.0);
        ui.columns(2, |columns| {
            chart(&mut columns[0], "Creatures", history.creatures(), colors::CREATURES_LINE);
            let two = self.playback.world().config().world.food_b.is_some();
            chart(&mut columns[1], if two { "Food A" } else { "Food" }, history.food(), colors::FOOD_LINE);
        });
        // Without this the panel shrinks back after being resized.
        ui.take_available_space();
    }

    /// The selected creature. The network takes whatever `height` the rest leaves.
    fn inspector(&self, ui: &mut Ui, height: f32) {
        // Clear of the scroll bar.
        ui.set_max_width(ui.available_width() - 8.0);
        let top = ui.cursor().top();
        ui.add_space(4.0);
        if let Some(note) = &self.playback.note {
            ui.weak(note);
        }
        let Some(creature) = self.playback.selected() else {
            ui.weak("Click a creature to see its network.");
            return;
        };
        let families = &self.playback.families;
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Creature {}", creature.id)).strong().size(19.0));
            if let Some(founder) = families.founder(creature.id) {
                ui.add_space(8.0);
                legend_item(ui, families.color(creature.id), &format!("family {founder}"))
                    .on_hover_text(FAMILY_MEANING);
            }
        });
        ui.add_space(4.0);
        let world = self.playback.world();
        let config = world.config();
        let energy = (colors::energy(creature.energy() / self.full_energy()), config.splitting.always_at);
        meter(ui, "Energy", creature.energy(), energy.1, energy.0, ENERGY_MEANING);
        if let Some(fatigue) = &config.fatigue {
            meter(ui, "Fatigue", creature.fatigue(), fatigue.max, colors::MUTED_TEXT, FATIGUE_MEANING);
        }
        ui.add_space(2.0);
        let facts = facts(creature, world.tick());
        show_facts(ui, &facts);
        ui.add_space(4.0);
        // Room for the legend and the heading of the definitions below it.
        let left = height - (ui.cursor().top() - top) - 64.0;
        network_view::show(ui, creature, left.clamp(260.0, 520.0));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (color, text) in [
                (colors::POSITIVE, "weight +1"),
                (colors::NEGATIVE, "weight -1"),
                (colors::TEXT, "fired, or input is on"),
            ] {
                legend_item(ui, color, text);
            }
        });
        let meanings = ui.collapsing("What these mean", |ui| {
            let meters = [("Energy", ENERGY_MEANING), ("Fatigue", FATIGUE_MEANING)];
            let facts = facts.iter().map(|f| (f.0, f.2));
            let rest = [("Family", FAMILY_MEANING), ("Network", NETWORK_MEANING)];
            for (name, meaning) in meters.into_iter().chain(facts).chain(rest) {
                ui.label(RichText::new(name).strong());
                ui.weak(meaning);
            }
        });
        // They open below what is in view, so bring them up once they have unfolded.
        let header = meanings.header_response;
        let unfolding = header.id.with("unfolding");
        if header.clicked() {
            ui.data_mut(|d| d.insert_temp(unfolding, true));
        } else if meanings.openness == 1.0 && ui.data_mut(|d| d.remove_temp::<bool>(unfolding)).is_some() {
            ui.scroll_to_rect(header.rect, Some(egui::Align::TOP));
        }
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
        let full = self.full_energy();
        let world = self.playback.world();
        let color = |c: &Creature| match self.color_by {
            ColorBy::Energy => colors::energy(c.energy() / full),
            ColorBy::Family => self.playback.families.color(c.id),
        };
        let describe = |c: &Creature| {
            let family = self.playback.families.founder(c.id).unwrap_or(c.ancestor);
            format!("{}  energy {:.1}  family {family}", c.id, c.energy())
        };
        let ground = |position| match self.ground {
            Ground::Fertility => colors::ground(world.fertility_at(position)),
            Ground::Regions if world.traded_at(position) => colors::TRADED,
            Ground::Regions => colors::MAP,
            Ground::Smell => colors::smell(world.config().world.smell.sensed(world.smell_at(position))),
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
                let height = ui.available_height();
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.inspector(ui, height));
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

fn legend_item(ui: &mut Ui, color: Color32, text: &str) -> Response {
    let (dot, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    // The outline keeps dark colors visible.
    ui.painter().circle(
        dot.center(),
        5.0,
        color,
        egui::Stroke::new(1.0, colors::MUTED_TEXT.gamma_multiply(0.5)),
    );
    ui.label(RichText::new(text).color(colors::MUTED_TEXT))
}

const FAMILY_MEANING: &str = "A family is named by the number of the creature it descends from. In the \
    legend, the number alive follows in brackets. Families start as the descendants of each starting \
    creature. When only one family is left, every creature alive at that tick founds a new one, so that \
    colors stay useful.";

const ENERGY_MEANING: &str = "Stored food. At 0 or below the creature starves. A full bar means enough \
    energy that it is certain to split if there is room.";

const FATIGUE_MEANING: &str = "How tired it is. Actions add to it, and waiting lowers it. An action that \
    would fill the bar past its end fails, and the creature must rest.";

const NETWORK_MEANING: &str = "The latest tick: what it sensed on the left, which neurons fired, and the \
    votes for each action on the right. A thick blue or orange outline means that a neuron connects to \
    itself, with that weight. A thin ring around a neuron means that it adapts. A line is thicker for a larger weight. Point at a neuron to see its bias and only its own connections.";

/// Name, value, and meaning.
type Fact = (&'static str, String, &'static str);

fn facts(creature: &Creature, tick: u64) -> [Fact; 5] {
    let name = |action: Action| action.name().replace('_', " ");
    let last_action = match creature.too_tired_for {
        Some(action) => format!("wait (too tired to {})", name(action)),
        None => name(creature.last_action),
    };
    [
        (
            "Last action",
            last_action,
            "What it did in the latest tick. A move into an occupied square, or an attempt to eat where \
             there is no food, still counts.",
        ),
        (
            "Age",
            format!("{} ticks", grouped((tick - creature.birth_tick) as f64)),
            "Ticks since the split that made it, or since the start.",
        ),
        (
            "Generation",
            creature.generation.to_string(),
            "How many splits separate it from its ancestor. Starting creatures are generation 0.",
        ),
        (
            "Parent",
            creature.parent.map_or("none".into(), |id| id.to_string()),
            "The number of the creature that split to make it. Creatures are numbered in order of birth, \
             from 0. A split ends the parent, so it is never still alive.",
        ),
        ("Ancestor", creature.ancestor.to_string(), "The number of the starting creature it descends from."),
    ]
}

/// The first fact on its own line, since it can be long, and the rest two to a line.
fn show_facts(ui: &mut Ui, facts: &[Fact]) {
    let show = |ui: &mut Ui, (name, value, meaning): &Fact| {
        ui.horizontal(|ui| {
            let size = egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
            let label = egui::Label::new(RichText::new(*name).color(colors::MUTED_TEXT));
            ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(LABEL_WIDTH);
                ui.add(label).on_hover_text(*meaning);
            });
            ui.strong(value).on_hover_text(*meaning);
        });
    };
    ui.spacing_mut().item_spacing.y = 2.0;
    show(ui, &facts[0]);
    for pair in facts[1..].chunks(2) {
        ui.columns(2, |columns| {
            for (column, fact) in columns.iter_mut().zip(pair) {
                show(column, fact);
            }
        });
    }
}

const LABEL_WIDTH: f32 = 80.0;

/// A name, a bar filled in proportion to `value / full`, and the value.
fn meter(ui: &mut Ui, name: &str, value: f64, full: f64, color: Color32, meaning: &str) {
    let row = ui.horizontal(|ui| {
        let (area, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::hover());
        let painter = ui.painter_at(area);
        let font = egui::TextStyle::Body.resolve(ui.style());
        let (left, right) = (egui::Align2::LEFT_CENTER, egui::Align2::RIGHT_CENTER);
        painter.text(area.left_center(), left, name, font.clone(), colors::MUTED_TEXT);
        let text = format!("{value:.1} / {full}");
        painter.text(area.right_center(), right, text, font, colors::TEXT);
        let mut bar = area.shrink2(egui::vec2(0.0, 5.0));
        bar.min.x += LABEL_WIDTH + 8.0;
        bar.max.x -= 86.0;
        painter.rect_filled(bar, 3.0, colors::BUTTON);
        bar.set_width(bar.width() * (value / full).clamp(0.0, 1.0) as f32);
        painter.rect_filled(bar, 3.0, color);
    });
    row.response.on_hover_text(meaning);
}

/// A whole number with commas between thousands.
fn grouped(value: f64) -> String {
    let digits = format!("{value:.0}");
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// Short enough for an axis: 5000 is "5k".
fn short(value: f64) -> String {
    match value {
        v if v >= 1e6 => format!("{}M", v / 1e6),
        v if v >= 1e3 => format!("{}k", v / 1e3),
        v => format!("{v}"),
    }
}

/// A few axis marks at round numbers (steps of 1, 2, or 5 times a power of 10).
fn round_marks(input: GridInput) -> Vec<GridMark> {
    let (low, high) = input.bounds;
    let rough = (high - low) / 4.0;
    let power = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].map(|m| m * power).into_iter().find(|&s| s >= rough).unwrap_or(rough);
    let marks = (low / step).ceil() as i64..=(high / step).floor() as i64;
    marks.map(|i| GridMark { value: i as f64 * step, step_size: step }).collect()
}

/// Fills the space it is given, with the latest value beside the name.
fn chart(ui: &mut Ui, name: &str, points: Vec<[f64; 2]>, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(name).color(colors::MUTED_TEXT));
        ui.strong(grouped(points.last().map_or(0.0, |p| p[1])));
    });
    Plot::new(name)
        .height(ui.available_height().max(40.0))
        // Keeps the axes sensible before there is much to show.
        .include_x(0.0)
        .include_x(100.0)
        .include_y(0.0)
        .x_grid_spacer(round_marks)
        .y_grid_spacer(round_marks)
        .x_axis_formatter(|mark, _| short(mark.value))
        .y_axis_formatter(|mark, _| short(mark.value))
        .show_grid([false, true])
        .show_background(false)
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .label_formatter(|at| match at {
            HoverPosition::NearDataPoint { position, .. } => {
                Some(format!("tick {}: {}", grouped(position.x), grouped(position.y)))
            }
            HoverPosition::Elsewhere { .. } => None,
        })
        .show(ui, |plot| plot.line(Line::new(name, points).color(color).width(2.0)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use alf_core::WearConfig;
    use eframe::egui::accesskit::Role;
    use egui_kittest::{Harness, kittest::Queryable};

    fn harness(tick: Option<u64>) -> Harness<'static, App> {
        let source = Source { config: Config::default(), seed: 3, origin: None };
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
            let legend = h.get_by_label("weight +1").rect();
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

    #[test]
    fn every_section_opens() {
        let mut h = harness(None);
        h.set_size([1280.0, 2200.0].into());
        h.get_by_label("Settings").click();
        h.run();
        for title in ["World", "Splitting", "Energy costs", "Fatigue", "Mutation", "Starting networks"] {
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
        assert_eq!(app.playback.seed(), 3);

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
