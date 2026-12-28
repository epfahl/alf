//! Ground on which food grows faster in some places than in others.

use crate::{FertilityConfig, Rng, genome::gaussian};

/// The growth rate of each square relative to the average, which is exactly 1.
///
/// `exp(log_sd * z)`, scaled to average 1, where `z` is a random field: each square's
/// value is Gaussian with mean 0 and standard deviation 1, and squares a distance `r`
/// apart have correlation `exp(-r^2 / (2 * correlation_length^2))`. It wraps around like the world.
pub fn map(config: &FertilityConfig, width: usize, height: usize, rng: &mut Rng) -> Vec<f64> {
    let mut field = field(config.correlation_length, width, height, rng);
    for z in &mut field {
        *z = (config.log_sd * *z).exp();
    }
    let mean = field.iter().sum::<f64>() / field.len() as f64;
    field.iter().map(|f| f / mean).collect()
}

/// Splits the world into regions of two kinds, each covering half of the squares: true where a
/// random field like the one behind `map` is above its median.
pub fn regions(correlation_length: f64, width: usize, height: usize, rng: &mut Rng) -> Vec<bool> {
    let field = field(correlation_length, width, height, rng);
    let mut sorted = field.clone();
    sorted.sort_by(f64::total_cmp);
    let median = sorted[sorted.len() / 2];
    field.iter().map(|&z| z >= median).collect()
}

/// The random field `z` of `map`.
fn field(correlation_length: f64, width: usize, height: usize, rng: &mut Rng) -> Vec<f64> {
    let noise = (0..width * height).map(|_| gaussian(rng)).collect();
    // Blurring independent noise by s gives correlation exp(-r^2 / (4 * s^2)).
    let kernel = kernel(correlation_length / std::f64::consts::SQRT_2);
    let across = blur(noise, &kernel, width, |i, step| i - i % width + (i % width + step) % width);
    let mut field = blur(across, &kernel, height, |i, step| (i + step * width) % (width * height));

    let count = field.len() as f64;
    let mean = field.iter().sum::<f64>() / count;
    let sd = (field.iter().map(|z| (z - mean).powi(2)).sum::<f64>() / count).sqrt();
    for z in &mut field {
        *z = (*z - mean) / sd;
    }
    field
}

/// Gaussian weights for distances 0, 1, 2, and so on.
fn kernel(sd: f64) -> Vec<f64> {
    (0..=(4.0 * sd).ceil() as usize).map(|r| (-0.5 * (r as f64 / sd).powi(2)).exp()).collect()
}

/// Weighted sums along one direction. `at(i, step)` is the square `step` further along,
/// wrapping after `length` steps.
fn blur(from: Vec<f64>, kernel: &[f64], length: usize, at: impl Fn(usize, usize) -> usize) -> Vec<f64> {
    let sum = |i| {
        let pairs = kernel.iter().enumerate().skip(1).map(|(r, weight)| {
            let r = r % length;
            weight * (from[at(i, r)] + from[at(i, length - r)])
        });
        kernel[0] * from[i] + pairs.sum::<f64>()
    };
    (0..from.len()).map(sum).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn field_has_the_stated_spread_and_correlation() {
        let (width, height) = (60, 40);
        let config = FertilityConfig { correlation_length: 3.0, log_sd: 0.8 };
        let mut sums = [[0.0; 2]; 7];
        let maps = 200;
        for seed in 0..maps {
            let map = map(&config, width, height, &mut Rng::seed_from_u64(seed));
            assert!((map.iter().sum::<f64>() / map.len() as f64 - 1.0).abs() < 1e-9);
            let logs: Vec<f64> = map.iter().map(|f| f.ln()).collect();
            let mean = logs.iter().sum::<f64>() / logs.len() as f64;
            let z = |x: usize, y: usize| (logs[(y % height) * width + x % width] - mean) / config.log_sd;
            for (r, sum) in sums.iter_mut().enumerate() {
                for i in 0..logs.len() {
                    let (x, y) = (i % width, i / width);
                    sum[0] += z(x, y) * z(x + r, y) / (logs.len() as f64 * maps as f64);
                    sum[1] += z(x, y) * z(x, y + r) / (logs.len() as f64 * maps as f64);
                }
            }
        }
        for (r, sum) in sums.iter().enumerate() {
            let expected = (-(r as f64).powi(2) / 18.0).exp();
            assert!(sum.iter().all(|s| (s - expected).abs() < 0.03), "{r}: {sum:?} {expected}");
        }
    }
}
