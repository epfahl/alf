//! Draws the world and finds the creature under the pointer.

use crate::colors;
use alf_core::{Creature, CreatureId, Direction, Food, World};
use eframe::egui::epaint::{Mesh, Shape, Stroke};
use eframe::egui::{Color32, Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};

/// Where squares fall on the screen: as large as fits, centered in the area.
struct Layout<'a> {
    world: &'a World,
    map: Rect,
    cell: f32,
}

impl<'a> Layout<'a> {
    fn new(world: &'a World, area: Rect) -> Self {
        let size = vec2(world.grid().width as f32, world.grid().height as f32);
        let cell = (area.width() / size.x).min(area.height() / size.y);
        Self { world, map: Rect::from_center_size(area.center(), cell * size), cell }
    }

    fn center(&self, position: usize) -> Pos2 {
        let (x, y) = self.world.grid().coordinates(position);
        self.map.min + self.cell * vec2(x as f32 + 0.5, y as f32 + 0.5)
    }

    /// The creature closest to a point, if one is near enough to be meant.
    fn creature_near(&self, point: Pos2) -> Option<&'a Creature> {
        let distance = |c: &Creature| self.center(c.position).distance(point);
        self.world
            .creatures()
            .iter()
            .filter(|c| distance(c) <= self.cell * 1.5)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

/// Draws the map. If it was clicked, returns the creature there, or `Some(None)` for none.
pub fn show(
    ui: &mut Ui,
    world: &World,
    selected: Option<CreatureId>,
    ground: impl Fn(usize) -> Color32,
    color: impl Fn(&Creature) -> Color32,
    describe: impl Fn(&Creature) -> String,
) -> Option<Option<CreatureId>> {
    let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click());
    let layout = Layout::new(world, area);
    let cell = layout.cell;
    let painter = ui.painter_at(area);
    painter.rect_filled(layout.map, 0.0, colors::MAP);

    let mut mesh = Mesh::default();
    for position in 0..world.grid().size() {
        let square = Rect::from_center_size(layout.center(position), Vec2::splat(cell));
        mesh.add_colored_rect(square, ground(position));
    }
    for position in 0..world.grid().size() {
        if let Some(food) = world.ground().food_at(position) {
            let color = if food == Food::A { colors::FOOD } else { colors::FOOD_B };
            let food = Rect::from_center_size(layout.center(position), Vec2::splat(cell * 0.6));
            mesh.add_colored_rect(food, color);
        }
    }
    // A soft glow behind the creature, so that it isn't taken for a selection.
    for creature in world.creatures().iter().filter(|c| c.signaling) {
        add_glow(&mut mesh, layout.center(creature.position), cell * 2.2);
    }
    // Dark edges first, so that they separate creatures from food but never cover one.
    for creature in world.creatures() {
        let center = layout.center(creature.position);
        add_arrow(&mut mesh, center, direction(creature.facing), cell * 1.7, colors::MAP);
    }
    for creature in world.creatures() {
        let center = layout.center(creature.position);
        add_arrow(&mut mesh, center, direction(creature.facing), cell * 1.2, color(creature));
    }
    painter.add(Shape::mesh(mesh));

    // Only the selected creature and the one under the pointer get a ring.
    let ring = |creature: &Creature, stroke: Stroke| {
        painter.circle_stroke(layout.center(creature.position), cell * 1.9, stroke);
    };
    if let Some(creature) = world.creatures().iter().find(|c| Some(c.id) == selected) {
        ring(creature, Stroke::new(2.5, colors::TEXT));
    }
    let clicked = response
        .clicked()
        .then(|| response.interact_pointer_pos().and_then(|p| layout.creature_near(p)).map(|c| c.id));
    if let Some(creature) = response.hover_pos().and_then(|p| layout.creature_near(p)) {
        ring(creature, Stroke::new(1.5, colors::MUTED_TEXT));
        response.on_hover_text_at_pointer(describe(creature));
    }
    clicked
}

fn direction(facing: Direction) -> Vec2 {
    match facing {
        Direction::North => vec2(0.0, -1.0),
        Direction::East => vec2(1.0, 0.0),
        Direction::South => vec2(0.0, 1.0),
        Direction::West => vec2(-1.0, 0.0),
    }
}

/// Brightest in the middle, and fading to nothing at the radius.
fn add_glow(mesh: &mut Mesh, center: Pos2, radius: f32) {
    const EDGES: u32 = 16;
    let middle = mesh.vertices.len() as u32;
    mesh.colored_vertex(center, colors::SIGNAL);
    for i in 0..EDGES {
        let angle = std::f32::consts::TAU * i as f32 / EDGES as f32;
        mesh.colored_vertex(center + radius * Vec2::angled(angle), Color32::TRANSPARENT);
        mesh.add_triangle(middle, middle + 1 + i, middle + 1 + (i + 1) % EDGES);
    }
}

/// A triangle pointing the way the creature faces, a little larger than `size`.
fn add_arrow(mesh: &mut Mesh, center: Pos2, forward: Vec2, size: f32, color: Color32) {
    let side = pos2(-forward.y, forward.x).to_vec2();
    let first = mesh.vertices.len() as u32;
    mesh.colored_vertex(center + size * 0.75 * forward, color);
    mesh.colored_vertex(center + size * (0.55 * side - 0.55 * forward), color);
    mesh.colored_vertex(center - size * (0.55 * side + 0.55 * forward), color);
    mesh.add_triangle(first, first + 1, first + 2);
}
