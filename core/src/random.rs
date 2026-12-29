//! Random draws used in more than one place.

use crate::Rng;
use rand::RngExt;

/// Mean 0, standard deviation 1 (Box-Muller method).
pub fn gaussian(rng: &mut Rng) -> f64 {
    let radius = (-2.0 * (1.0 - rng.random::<f64>()).ln()).sqrt();
    radius * (std::f64::consts::TAU * rng.random::<f64>()).cos()
}
