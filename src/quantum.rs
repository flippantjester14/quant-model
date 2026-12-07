//! All the math: correlation, eigenvalues, entropy, random matrix theory,
//! classical volatility baselines and trailing z-scores.
//!
//! A "window" is a slice of return rows: `window[t][i]` is stock `i` on day `t`.

use nalgebra::{DMatrix, SymmetricEigen};

const TRADING_DAYS: f64 = 252.0;
const STD_FLOOR: f64 = 1e-12;

/// Spectral statistics of one rolling window.
pub struct WindowStats {
    /// Von Neumann entropy of `C / N`, normalized to `[0, 1]`.
    pub entropy: f64,
    /// `λ_max / Σλ`.
    pub market_mode_share: f64,
    /// Number of eigenvalues above the Marchenko–Pastur upper edge.
    pub n_signal_eigs: usize,
    /// Marchenko–Pastur upper edge `λ+`.
    pub mp_upper: f64,
    /// Share of `Σλ` held by the top `max(1, N/5)` eigenvalues.
    pub absorption_ratio: f64,
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// Sum of squared deviations from the mean.
fn sum_sq_dev(x: &[f64]) -> f64 {
    let m = mean(x);
    x.iter().map(|v| (v - m) * (v - m)).sum()
}

fn population_std(x: &[f64]) -> f64 {
    (sum_sq_dev(x) / x.len() as f64).sqrt().max(STD_FLOOR)
}

/// Annualized volatility using the sample variance.
fn annualized_vol(x: &[f64]) -> f64 {
    (sum_sq_dev(x) / (x.len() - 1) as f64 * TRADING_DAYS).sqrt()
}

fn column(window: &[Vec<f64>], i: usize) -> Vec<f64> {
    window.iter().map(|row| row[i]).collect()
}

/// `C = ZᵀZ / W`, where `Z` holds each stock's standardized returns.
///
/// The diagonal is 1, except for a stock whose price never moved inside the
/// window: it has no variance to standardize and gets a diagonal near 0.
pub fn correlation_matrix(window: &[Vec<f64>]) -> DMatrix<f64> {
    let (w, n) = (window.len(), window[0].len());
    let mut z = DMatrix::zeros(w, n);
    for i in 0..n {
        let col = column(window, i);
        let (m, s) = (mean(&col), population_std(&col));
        for (t, v) in col.iter().enumerate() {
            z[(t, i)] = (v - m) / s;
        }
    }
    z.tr_mul(&z) / w as f64
}

/// Eigenvalues of a symmetric matrix, clipped at 0 and sorted descending.
pub fn eigenvalues_desc(m: DMatrix<f64>) -> Vec<f64> {
    let mut eigs: Vec<f64> = SymmetricEigen::new(m)
        .eigenvalues
        .iter()
        .map(|l| l.max(0.0))
        .collect();
    eigs.sort_by(|a, b| b.total_cmp(a));
    eigs
}

/// Von Neumann entropy `−Σ p_k ln p_k / ln N`, with `p_k = λ_k / Σλ`.
///
/// The eigenvalues of the density matrix `ρ = C / N` are exactly these `p_k`.
/// Needs `N >= 2`.
pub fn entropy(eigs: &[f64]) -> f64 {
    let total: f64 = eigs.iter().sum();
    let s: f64 = eigs
        .iter()
        .map(|l| l / total)
        .filter(|&p| p >= 1e-15)
        .map(|p| -p * p.ln())
        .sum();
    s / (eigs.len() as f64).ln()
}

/// Marchenko–Pastur noise band `(1 ± √q)²` with `q = N / W`.
pub fn mp_bounds(n: usize, w: usize) -> (f64, f64) {
    let root_q = (n as f64 / w as f64).sqrt();
    ((1.0 - root_q).powi(2), (1.0 + root_q).powi(2))
}

pub fn window_stats(window: &[Vec<f64>]) -> WindowStats {
    let n = window[0].len();
    let eigs = eigenvalues_desc(correlation_matrix(window));
    let total: f64 = eigs.iter().sum();
    let (_, mp_upper) = mp_bounds(n, window.len());
    let k = (n / 5).max(1);
    WindowStats {
        entropy: entropy(&eigs),
        market_mode_share: eigs[0] / total,
        n_signal_eigs: eigs.iter().filter(|&&l| l > mp_upper).count(),
        mp_upper,
        absorption_ratio: eigs[..k].iter().sum::<f64>() / total,
    }
}

/// Annualized volatility of the equal-weight portfolio (the mean of the stocks'
/// log returns on each day).
///
/// This is **not** a pure-volatility baseline: it already rises with
/// correlation, because for `N` stocks with equal volatility `σ` and pairwise
/// correlation `ρ`, portfolio variance is `σ²(ρ + (1−ρ)/N)`.
pub fn index_vol(window: &[Vec<f64>]) -> f64 {
    let portfolio: Vec<f64> = window.iter().map(|row| mean(row)).collect();
    annualized_vol(&portfolio)
}

/// Mean of each stock's own annualized volatility. Blind to correlation, so
/// this is the pure-volatility baseline.
pub fn avg_stock_vol(window: &[Vec<f64>]) -> f64 {
    let n = window[0].len();
    (0..n)
        .map(|i| annualized_vol(&column(window, i)))
        .sum::<f64>()
        / n as f64
}

/// Z-score of `x[i]` against `x[i-lookback..i]`. The current point is never
/// part of its own baseline. `None` for the first `lookback` points.
pub fn trailing_z(x: &[f64], lookback: usize) -> Vec<Option<f64>> {
    (0..x.len())
        .map(|i| {
            let past = &x[i.checked_sub(lookback)?..i];
            Some((x[i] - mean(past)) / population_std(past))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data, synthetic};

    #[test]
    fn identity_has_maximal_entropy() {
        let eigs = eigenvalues_desc(DMatrix::identity(10, 10));
        assert!((entropy(&eigs) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn all_ones_matrix_is_one_pure_mode() {
        let n = 10;
        let eigs = eigenvalues_desc(DMatrix::from_element(n, n, 1.0));
        assert!((eigs[0] - n as f64).abs() < 1e-9);
        assert!(entropy(&eigs).abs() < 1e-9);
    }

    #[test]
    fn mp_bounds_when_n_equals_t() {
        let (lo, hi) = mp_bounds(50, 50);
        assert!(lo.abs() < 1e-12);
        assert!((hi - 4.0).abs() < 1e-12);
    }

    #[test]
    fn correlation_has_unit_diagonal() {
        let window: Vec<Vec<f64>> = (0..20)
            .map(|t| {
                let t = f64::from(t);
                vec![t.sin(), 100.0 * (t * 0.7).cos(), 0.001 * t]
            })
            .collect();
        let c = correlation_matrix(&window);
        for i in 0..3 {
            assert!((c[(i, i)] - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn trailing_z_excludes_the_current_point() {
        let x = [1.0, 3.0, 1.0, 3.0, 100.0, 2.0];
        let z = trailing_z(&x, 4);
        assert!(z[..4].iter().all(Option::is_none));
        // Baseline [1,3,1,3]: mean 2, population std 1. Including 100 would
        // give a z below 2.
        assert!((z[4].unwrap() - 98.0).abs() < 1e-12);

        // Changing x[i] moves z[i] one for one, so it is not in its baseline.
        let mut y = x;
        y[4] = 200.0;
        assert!((trailing_z(&y, 4)[4].unwrap() - 198.0).abs() < 1e-12);
    }

    #[test]
    fn synthetic_crash_has_lower_entropy_than_calm() {
        let prices = synthetic::generate(30, 42);
        let returns = data::log_returns(&prices.rows);
        let window = 60;
        // Mean entropy over windows whose last day is in `days` (return `d - 1`
        // belongs to price day `d`).
        let mean_entropy = |days: std::ops::RangeInclusive<usize>| {
            let values: Vec<f64> = days
                .map(|d| window_stats(&returns[d - window..d]).entropy)
                .collect();
            mean(&values)
        };
        assert!(mean_entropy(1119..=1149) < mean_entropy(400..=999));
    }
}
