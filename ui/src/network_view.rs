//! Draws a creature's network: inputs on the left, hidden neurons in the middle,
//! output neurons on the right.

use crate::colors;
use alf_core::{Connection, Creature, NodeId};
use eframe::egui::epaint::{CubicBezierShape, Stroke};
use eframe::egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Ui, pos2, vec2};
use std::collections::BTreeMap;

/// Of a circle. Smaller if there are so many that they would overlap.
const RADIUS: f32 = 9.0;

struct Node {
    at: Pos2,
    /// 0 to 1: an input's value, or a neuron's output, which counts as 1 above that.
    lit: f32,
    label: String,
    side: Align2,
    detail: String,
    /// Weight of its connection to itself, if it has one.
    to_itself: Option<f64>,
    adapts: bool,
}

fn weight_color(weight: f64) -> Color32 {
    if weight > 0.0 { colors::POSITIVE } else { colors::NEGATIVE }
}

pub fn show(ui: &mut Ui, creature: &Creature, height: f32) {
    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(area);
    let nodes = place(creature, area);
    let radius = radius(creature, height);
    let hovered = response
        .hover_pos()
        .and_then(|p| nodes.iter().find(|(_, n)| n.at.distance(p) <= radius * 1.5).map(|(&id, _)| id));

    // Connections from a neuron to itself are shown by its outline instead.
    let mut connections: Vec<_> = weights_now(creature).into_iter().filter(|c| c.0 != c.1).collect();
    // Active ones last, so that they aren't covered.
    connections.sort_by(|a, b| nodes[&a.0].lit.total_cmp(&nodes[&b.0].lit));
    for connection in connections {
        let (from, to) = (&nodes[&connection.0], &nodes[&connection.1]);
        let color = weight_color(connection.2);
        let strength = match hovered {
            Some(id) if id == connection.0 || id == connection.1 => 1.0,
            Some(_) => 0.12,
            None => 0.4 + 0.6 * from.lit,
        };
        // Stays visible when weak, and doesn't take over when strong.
        let width = (1.5 * connection.2.abs() as f32).clamp(0.4, 4.0);
        let stroke = Stroke::new(width + from.lit, color.gamma_multiply(strength));
        let (start, end) = (from.at + vec2(radius, 0.0), to.at - vec2(radius, 0.0));
        // Links back or within a column swing out sideways so that they stay visible.
        let bend = vec2(((end.x - start.x) / 2.0).max(45.0), 0.0);
        painter.add(CubicBezierShape::from_points_stroke(
            [start, start + bend, end - bend, end],
            false,
            Color32::TRANSPARENT,
            stroke,
        ));
    }

    for (&id, node) in &nodes {
        let outline = match node.to_itself {
            Some(weight) => Stroke::new(4.0 * radius / RADIUS, weight_color(weight)),
            None if hovered == Some(id) => Stroke::new(1.5, colors::TEXT),
            None => Stroke::new(1.5, colors::MUTED_TEXT),
        };
        painter.circle(node.at, radius, colors::SURFACE.lerp_to_gamma(colors::TEXT, node.lit), outline);
        if node.adapts {
            painter.circle_stroke(node.at, radius * 1.45, Stroke::new(1.0, colors::TEXT));
        }
        if node.label.is_empty() {
            continue;
        }
        let gap = radius + 6.0;
        let at = node.at + if node.side == Align2::RIGHT_CENTER { vec2(-gap, 0.0) } else { vec2(gap, 0.0) };
        let color = colors::MUTED_TEXT.lerp_to_gamma(colors::TEXT, node.lit);
        let text = painter.layout_no_wrap(node.label.clone(), FontId::proportional(13.0), color);
        let place = node.side.anchor_size(at, text.size());
        // Keeps the label readable where a connection passes behind it.
        painter.rect_filled(place.expand2(vec2(2.0, 0.0)), 2.0, colors::SURFACE.gamma_multiply(0.85));
        painter.galley(place.min, text, color);
    }
    if let Some(id) = hovered {
        response.on_hover_text_at_pointer(&nodes[&id].detail);
    }
}

/// Leaves some room between the circles of the fullest column.
fn radius(creature: &Creature, height: f32) -> f32 {
    let neurons = &creature.genome.neurons;
    let hidden = neurons.iter().filter(|n| n.action.is_none()).count();
    let fullest = hidden.max(neurons.len() - hidden).max(creature.genome.inputs.len()).max(1);
    RADIUS.min(0.35 * height / fullest as f32)
}

/// The connections with their weights now, which differ from those at birth if creatures learn.
fn weights_now(creature: &Creature) -> Vec<Connection> {
    let genes = creature.genome.connections.iter();
    genes.zip(creature.network.weights()).map(|(c, weight)| Connection(c.0, c.1, weight)).collect()
}

fn place(creature: &Creature, area: Rect) -> BTreeMap<NodeId, Node> {
    let genome = &creature.genome;
    let weights = weights_now(creature);
    let (left, right) = (area.left() + 108.0, area.right() - 110.0);
    let row = |i: usize, count: usize| area.top() + area.height() * (i as f32 + 0.5) / count as f32;
    let mut nodes = BTreeMap::new();

    for (i, (gene, &value)) in genome.inputs.iter().zip(creature.network.inputs()).enumerate() {
        let name = gene.sense.name().replace('_', " ");
        nodes.insert(
            gene.id,
            Node {
                at: pos2(left, row(i, genome.inputs.len())),
                lit: value.clamp(0.0, 1.0) as f32,
                detail: format!("{name}: {value:.2}"),
                label: name,
                side: Align2::RIGHT_CENTER,
                to_itself: None,
                adapts: false,
            },
        );
    }

    let hidden = genome.neurons.iter().filter(|n| n.action.is_none()).count();
    let (mut next_hidden, mut next_output) = (0, 0);
    let biases = creature.network.biases();
    for ((gene, &output), bias) in genome.neurons.iter().zip(creature.network.outputs()).zip(biases) {
        let to_itself = weights.iter().find(|c| c.0 == gene.id && c.1 == gene.id).map(|c| c.2);
        let itself = to_itself.map_or(String::new(), |w| format!("\nconnects to itself, weight {w:+.2}"));
        let adapts = gene.rate > 0.0;
        let rate = if adapts {
            format!("\nadapts, rate {:.2} (over about {:.0} ticks)", gene.rate, 1.0 / gene.rate)
        } else {
            String::new()
        };
        let (at, label) = match gene.action {
            None => {
                next_hidden += 1;
                (pos2((left + right) / 2.0, row(next_hidden - 1, hidden)), String::new())
            }
            Some(action) => {
                next_output += 1;
                let outputs = genome.neurons.len() - hidden;
                (pos2(right, row(next_output - 1, outputs)), action.name().replace('_', " "))
            }
        };
        nodes.insert(
            gene.id,
            Node {
                at,
                lit: output.min(1.0) as f32,
                label,
                side: Align2::LEFT_CENTER,
                detail: format!("neuron {}\noutput {output:.2}\nbias {bias:+.2}{rate}{itself}", gene.id),
                to_itself,
                adapts,
            },
        );
    }
    nodes
}
