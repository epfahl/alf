//! The window: controls, map, charts, and the selected creature.

use crate::colors;
use crate::playback::Playback;
use crate::{grid, network_view};
use alf_core::{Action, Config, Creature};
use eframe::egui::{
    self, Button, CentralPanel, Color32, DragValue, Key, Panel, ProgressBar, Response, RichText, ScrollArea,
    Slider, Theme, Ui,
};
use egui_plot::{GridInput, GridMark, HoverPosition, Line, Plot};
use std::time::{Duration, Instant};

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
    seed_field: u64,
    tick_field: u64,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, source: Source, tick: Option<u64>) -> Self {
        cc.egui_ctx.set_theme(Theme::Dark);
        cc.egui_ctx.all_styles_mut(|style| colors::apply(&mut style.visuals));
        Self {
            seed_field: source.seed,
            tick_field: tick.unwrap_or(10_000),
            playback: Playback::new(source.config, source.seed),
            origin: source.origin,
            playing: false,
            ticks_per_second: 10.0,
            owed: 0.0,
            target: tick,
            color_by: ColorBy::Energy,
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
            self.playback.restart(self.playback.seed());
        }
        self.playing = false;
        self.target = Some(tick);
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
            if ui.button("Restart").clicked() {
                if self.seed_field != self.playback.seed() {
                    // No longer the recorded run.
                    self.origin = None;
                }
                self.playback.restart(self.seed_field);
                self.target = None;
                self.owed = 0.0;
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
        row(colors::FOOD, "food".into());
        if self.playback.world().config().world.fertility.is_some() {
            row(colors::FERTILE, "fertile".into());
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
            chart(&mut columns[1], "Food", history.food(), colors::FOOD_LINE);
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
        let selected = self.playback.selected().map(|c| c.id);
        if let Some(clicked) = grid::show(ui, world, selected, color, describe) {
            self.playback.select(clicked);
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
                let height = ui.available_height();
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.inspector(ui, height));
            });
        });
        CentralPanel::default().show(ui, |ui| self.map(ui));
    }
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
    itself, with that weight. Point at a neuron to see its bias and only its own connections.";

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
    use alf_core::FertilityConfig;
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
    fn fertile_ground_is_shown() {
        let mut config = Config::default();
        config.world.fertility = Some(FertilityConfig { correlation_length: 8.0, log_sd: 1.0 });
        let source = Source { config, seed: 3, origin: None };
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_max_steps(2000)
            .wgpu()
            .build_eframe(|cc| App::new(cc, source, Some(5000)));
        h.run();
        h.get_by_label("fertile");
        screenshot(&mut h, "fertility");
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
