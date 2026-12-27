//! The window: controls, map, charts, and the selected creature.

use crate::colors;
use crate::playback::Playback;
use crate::{grid, network_view};
use alf_core::{Action, Config, Creature, CreatureId, FatigueConfig};
use eframe::egui::{
    self, CentralPanel, Color32, DragValue, Key, Panel, ProgressBar, RichText, ScrollArea, Slider, Theme, Ui,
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
                if ui.button(label).on_hover_text("Space").clicked() {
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
                    .suffix(" ticks/s")
                    .text("speed"),
            );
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
            ui.separator();
            ui.label("Color by");
            ui.selectable_value(&mut self.color_by, ColorBy::Energy, "Energy");
            ui.selectable_value(&mut self.color_by, ColorBy::Family, "Family");
        });
        ui.horizontal_wrapped(|ui| {
            let stats = self.playback.world().stats();
            let tick = self.playback.world().tick();
            ui.strong(format!("Tick {tick}"));
            ui.label(format!("{} creatures", stats.creatures));
            ui.label(format!("{} food", stats.food));
            if self.playback.is_extinct() {
                ui.strong("Died out");
            }
            ui.separator();
            self.legend(ui);
            if let Some(origin) = &self.origin {
                ui.separator();
                ui.weak(origin);
            }
        });
        ui.add_space(4.0);
    }

    fn legend(&self, ui: &mut Ui) {
        let mut row = |color, text: String| legend_item(ui, color, &text);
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
        if self.color_by == ColorBy::Family {
            let since = self.playback.families.since();
            ui.weak(format!("(families since tick {since})")).on_hover_text(FAMILY_MEANING);
        }
    }

    /// The energy drawn in the lightest color: halfway up the splitting range, since
    /// few creatures get past it.
    fn full_energy(&self) -> f64 {
        let splitting = &self.playback.world().config().splitting;
        (splitting.never_at + splitting.always_at) / 2.0
    }

    fn charts(&self, ui: &mut Ui) {
        let height = ui.available_height() / 2.0;
        chart(ui, "Creatures", self.playback.history.creatures(), height);
        chart(ui, "Food", self.playback.history.food(), height);
        // Without this the panel shrinks back after being resized.
        ui.take_available_space();
    }

    fn inspector(&self, ui: &mut Ui) {
        ui.add_space(4.0);
        if let Some(note) = &self.playback.note {
            ui.weak(note);
        }
        let Some(creature) = self.playback.selected() else {
            ui.weak("Click a creature to see its network.");
            return;
        };
        ui.heading(format!("Creature {}", creature.id));
        let founder = self.playback.families.founder(creature.id);
        let world = self.playback.world();
        facts(ui, creature, world.tick(), founder, world.config().fatigue.as_ref());
        ui.add_space(8.0);
        network_view::show(ui, creature);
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
        ui.weak(
            "Shows the latest tick: what it sensed, which neurons fired, and the action it took. \
             A thick blue or orange outline means a neuron connects to itself, with that weight.",
        );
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
        // The panels inside have their own margins.
        let frame = egui::Frame::side_top_panel(ui.style()).inner_margin(0.0);
        let side = Panel::right("side").default_size(400.0).size_range(300.0..=half.max(300.0));
        side.frame(frame).show(ui, |ui| {
            let most = (ui.available_height() - 120.0).max(140.0);
            Panel::top("charts").default_size(270.0).size_range(140.0..=most).resizable(true).show(
                ui,
                |ui| {
                    self.charts(ui);
                },
            );
            CentralPanel::default().show(ui, |ui| {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.inspector(ui));
            });
        });
        CentralPanel::default().show(ui, |ui| self.map(ui));
    }
}

fn legend_item(ui: &mut Ui, color: Color32, text: &str) {
    let (dot, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(dot.center(), 5.0, color);
    ui.label(RichText::new(text).color(colors::MUTED_TEXT));
}

const FAMILY_MEANING: &str = "The creature this family descends from. Families start as the \
    descendants of each starting creature. When only one family is left, every creature alive at that \
    tick founds a new one, so that colors stay useful.";

fn facts(
    ui: &mut Ui,
    creature: &Creature,
    tick: u64,
    family: Option<CreatureId>,
    fatigue: Option<&FatigueConfig>,
) {
    let name = |action: Action| action.name().replace('_', " ");
    let last_action = match creature.too_tired_for {
        Some(action) => format!("wait (too tired to {})", name(action)),
        None => name(creature.last_action),
    };
    let show = |id: Option<CreatureId>| id.map_or("none".into(), |id| id.to_string());
    let mut rows = vec![
        ("Energy", format!("{:.1}", creature.energy()), "Stored food. At 0 or below the creature starves."),
        (
            "Last action",
            last_action,
            "What it did in the latest tick. A move into an occupied square, or an attempt to eat where \
             there is no food, still counts.",
        ),
        (
            "Age",
            format!("{} ticks", tick - creature.birth_tick),
            "Ticks since the split that made it, or since the start.",
        ),
        (
            "Generation",
            creature.generation.to_string(),
            "How many splits separate it from its ancestor. Starting creatures are generation 0.",
        ),
        (
            "Parent",
            show(creature.parent),
            "The number of the creature that split to make it. Creatures are numbered in order of birth, \
             from 0. A split ends the parent, so it is never still alive.",
        ),
        ("Ancestor", creature.ancestor.to_string(), "The number of the starting creature it descends from."),
        ("Family", show(family), FAMILY_MEANING),
    ];
    if let Some(fatigue) = fatigue {
        let value = format!("{:.1} of {}", creature.fatigue(), fatigue.max);
        let meaning = "How tired it is. Actions add to it, and waiting lowers it. An action that would take it past the limit fails, and the creature must rest.";
        rows.insert(1, ("Fatigue", value, meaning));
    }
    egui::Grid::new("facts").num_columns(2).spacing([24.0, 4.0]).show(ui, |ui| {
        for (name, value, meaning) in &rows {
            ui.label(RichText::new(*name).color(colors::MUTED_TEXT)).on_hover_text(*meaning);
            ui.label(value).on_hover_text(*meaning);
            ui.end_row();
        }
    });
    ui.collapsing("What these mean", |ui| {
        for (name, _, meaning) in rows {
            ui.label(RichText::new(name).strong());
            ui.label(RichText::new(meaning).color(colors::MUTED_TEXT));
        }
    });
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

fn chart(ui: &mut Ui, name: &str, points: Vec<[f64; 2]>, height: f32) {
    ui.label(name);
    let height = (height - 28.0).max(40.0);
    Plot::new(name)
        .height(height)
        // Keeps the axes sensible before there is much to show.
        .include_x(0.0)
        .include_x(100.0)
        .include_y(0.0)
        .x_grid_spacer(round_marks)
        .y_grid_spacer(round_marks)
        .show_background(false)
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .label_formatter(|at| match at {
            HoverPosition::NearDataPoint { position, .. } => {
                Some(format!("tick {:.0}: {:.0}", position.x, position.y))
            }
            HoverPosition::Elsewhere { .. } => None,
        })
        .show(ui, |plot| plot.line(Line::new(name, points).color(colors::LINE).width(2.0)));
}

#[cfg(test)]
mod tests {
    use super::*;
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
        h.get_by_label("What these mean").click();
        h.run();
        h.get_by_label_contains("The number of the creature that split");
        h.state_mut().color_by = ColorBy::Energy;
        h.run();
        screenshot(&mut h, "definitions");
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
