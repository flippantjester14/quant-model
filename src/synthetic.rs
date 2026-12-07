//! Synthetic one-factor market with a planted crisis.
//!
//! **This only checks that the code detects what it was built to detect. It
//! proves nothing about real markets.** The crisis is defined as a rise in
//! correlation followed by a rise in volatility, which is exactly what the
//! detector looks for.

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rand_distr::{Distribution, StandardNormal, Uniform};

use crate::data::Prices;

pub const DAYS: usize = 1500;
pub const HERDING_START: usize = 1000;
pub const CRASH_START: usize = 1060;
pub const RECOVERY_START: usize = 1150;
const RECOVERY_RAMP: usize = 120;

/// Linear ramp that is `from` at step 0 and `to` at step `len - 1` and after.
fn ramp(from: f64, to: f64, step: usize, len: usize) -> f64 {
    let f = (step as f64 / (len - 1) as f64).min(1.0);
    from + (to - from) * f
}

/// `(s, σ)`: factor correlation and daily volatility on day `t`.
fn regime(t: usize) -> (f64, f64) {
    if t < HERDING_START {
        (0.20, 0.015)
    } else if t < CRASH_START {
        let len = CRASH_START - HERDING_START;
        (ramp(0.20, 0.65, t - HERDING_START, len), 0.015)
    } else if t < RECOVERY_START {
        (0.80, 0.045)
    } else {
        let step = t - RECOVERY_START;
        (
            ramp(0.80, 0.25, step, RECOVERY_RAMP),
            ramp(0.045, 0.015, step, RECOVERY_RAMP),
        )
    }
}

/// `r_i(t) = σ(t)·[√s(t)·β_i·f(t) + √(1 − s(t)·β_i²)·ε_i(t)]`.
///
/// Produces [`DAYS`] price rows starting at 100. The return `r(t)` is the one
/// that arrives on day `t`: `P(t) = P(t−1)·exp(r(t))`.
pub fn generate(n_stocks: usize, seed: u64) -> Prices {
    let mut rng = StdRng::seed_from_u64(seed);
    let beta_dist = Uniform::new(0.9, 1.1).expect("valid range");
    let betas: Vec<f64> = (0..n_stocks).map(|_| beta_dist.sample(&mut rng)).collect();
    let normal = |rng: &mut StdRng| -> f64 { rng.sample(StandardNormal) };

    let mut rows = vec![vec![100.0; n_stocks]];
    for t in 1..DAYS {
        let (s, sigma) = regime(t);
        let f = normal(&mut rng);
        let row: Vec<f64> = betas
            .iter()
            .zip(&rows[t - 1])
            .map(|(beta, prev)| {
                let eps = normal(&mut rng);
                let r = sigma * (s.sqrt() * beta * f + (1.0 - s * beta * beta).sqrt() * eps);
                prev * r.exp()
            })
            .collect();
        rows.push(row);
    }

    Prices {
        tickers: (1..=n_stocks).map(|i| format!("STK{i:02}")).collect(),
        dates: (0..DAYS).map(|t| format!("day{t:04}")).collect(),
        rows,
        skipped: 0,
    }
}
