//! Line charts over time, and how their numbers are written.

use crate::colors;
use eframe::egui::{Color32, RichText, Ui};
use egui_plot::{GridInput, GridMark, HoverPosition, Line, Plot};

/// A whole number with commas between thousands.
pub fn grouped(value: f64) -> String {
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
    // Everything shown is counted in whole numbers.
    if rough <= 1.0 {
        return (low.ceil() as i64..=high.floor() as i64)
            .map(|i| GridMark { value: i as f64, step_size: 1.0 })
            .collect();
    }
    let step = [1.0, 2.0, 5.0, 10.0].map(|m| m * power).into_iter().find(|&s| s >= rough).unwrap_or(rough);
    let marks = (low / step).ceil() as i64..=(high / step).floor() as i64;
    marks.map(|i| GridMark { value: i as f64 * step, step_size: step }).collect()
}

/// Fills the space it is given, with the latest value beside the name.
pub fn show(ui: &mut Ui, name: &str, points: Vec<[f64; 2]>, color: Color32) {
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
