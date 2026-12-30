//! The panel about the selected creature: its facts, its network, and what they mean.

use crate::charts::grouped;
use crate::playback::Playback;
use crate::{colors, network_view};
use alf_core::{Action, Creature};
use eframe::egui::{self, Color32, Response, RichText, Ui};

/// The selected creature. The network takes whatever `height` the rest leaves.
pub fn show(ui: &mut Ui, playback: &Playback, height: f32) {
    // Clear of the scroll bar.
    ui.set_max_width(ui.available_width() - 8.0);
    let top = ui.cursor().top();
    ui.add_space(4.0);
    if let Some(note) = &playback.note {
        ui.weak(note);
    }
    let Some(creature) = playback.selected() else {
        ui.weak("Click a creature to see its network.");
        return;
    };
    let families = &playback.families;
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Creature {}", creature.id)).strong().size(19.0));
        if let Some(founder) = families.founder(creature.id) {
            ui.add_space(8.0);
            legend_item(ui, families.color(creature.id), &format!("family {founder}"))
                .on_hover_text(FAMILY_MEANING);
        }
    });
    ui.add_space(4.0);
    let world = playback.world();
    let config = world.config();
    let energy = (
        colors::energy(creature.energy() / colors::full_energy(&config.splitting)),
        config.splitting.always_at,
    );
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
            (colors::POSITIVE, "positive weight"),
            (colors::NEGATIVE, "negative weight"),
            (colors::TEXT, "output or input, brighter for more"),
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

/// A colored dot with its meaning beside it. One piece, so that a line never breaks inside it.
pub fn legend_item(ui: &mut Ui, color: Color32, text: &str) -> Response {
    const DOT: f32 = 10.0;
    let font = egui::TextStyle::Body.resolve(ui.style());
    let words = ui.painter().layout_no_wrap(text.to_string(), font, colors::MUTED_TEXT);
    let gap = ui.spacing().item_spacing.x;
    let size = egui::vec2(DOT + gap + words.size().x, words.size().y.max(DOT));
    let (area, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    // The outline keeps dark colors visible.
    let outline = egui::Stroke::new(1.0, colors::MUTED_TEXT.gamma_multiply(0.5));
    let center = area.left_center() + egui::vec2(DOT / 2.0, 0.0);
    ui.painter().circle(center, DOT / 2.0, color, outline);
    let corner = area.right_center() - egui::vec2(words.size().x, words.size().y / 2.0);
    ui.painter().galley(corner, words, colors::MUTED_TEXT);
    response
}

pub const FAMILY_MEANING: &str = "A family is named by the number of the creature it descends from. In the \
    legend, the number alive follows in brackets. Families start as the descendants of each starting \
    creature. When only one family is left, every creature alive at that tick founds a new one, so that \
    colors stay useful.";

const ENERGY_MEANING: &str = "Stored food. At 0 or below the creature starves. A full bar means enough \
    energy that it is certain to split if there is room.";

const FATIGUE_MEANING: &str = "How tired it is. Actions add to it, and waiting lowers it. An action that \
    would fill the bar past its end fails, and the creature must rest.";

const NETWORK_MEANING: &str = "The latest tick: what it sensed on the left, what each neuron put out, \
    and the neurons for each action on the right. A thick blue or orange outline means that a neuron connects to \
    itself, with that weight. A thin ring around a neuron means that it adapts. A line is thicker for a \
    larger weight. Point at a neuron to see its bias and only its own connections.";

/// Name, value, and meaning.
type Fact = (&'static str, String, &'static str);

fn facts(creature: &Creature, tick: u64) -> [Fact; 5] {
    let name = |action: Action| action.name().replace('_', " ");
    let mut last_action = match creature.too_tired_for {
        Some(action) => format!("wait (too tired to {})", name(action)),
        None => name(creature.last_action),
    };
    if creature.signaling {
        last_action += ", signal";
    }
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
