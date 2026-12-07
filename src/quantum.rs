//! All the math: correlation, eigenvalues, entropy, random matrix theory,
//! classical volatility baselines and trailing z-scores.
//!
//! A "window" is a slice of return rows: `window[t][i]` is stock `i` on day `t`.

use nalgebra::{DMatrix, SymmetricEigen};

const TRADING_DAYS: f64 = 252.0;
const STD_FLOOR: f64 = 1e-12;
/// Fewest down days from which a downside correlation is computed.
pub const MIN_DOWN_DAYS: usize = 30;

/// How the days of a window enter the correlation matrix. The default is the
/// flat window: every day, equally weighted.
#[derive(Clone, Copy, Default)]
pub struct Weighting {
    /// Half-life in trading days of exponential weights inside the window.
    pub halflife: Option<f64>,
    /// Use only days on which the equal-weight portfolio return was negative.
    pub downside: bool,
}

/// The days of `window` that count, with weights summing to 1. A day's age is
/// its distance in trading days from the window's last day, whether or not
/// days in between were filtered out.
///
/// `None` if `downside` leaves fewer than [`MIN_DOWN_DAYS`] days.
pub fn select_days(window: &[Vec<f64>], weighting: Weighting) -> Option<(Vec<usize>, Vec<f64>)> {
    let days: Vec<usize> = (0..window.len())
        .filter(|&t| !weighting.downside || mean(&window[t]) < 0.0)
        .collect();
    if weighting.downside && days.len() < MIN_DOWN_DAYS {
        return None;
    }
    let raw: Vec<f64> = days
        .iter()
        .map(|&t| match weighting.halflife {
            Some(h) => 0.5_f64.powf((window.len() - 1 - t) as f64 / h),
            None => 1.0,
        })
        .collect();
    let total: f64 = raw.iter().sum();
    Some((days, raw.iter().map(|w| w / total).collect()))
}

/// Spectral statistics of one rolling window.
#[derive(Clone, Copy)]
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

/// Weighted correlation `C = Σ_t w_t z_t z_tᵀ` over the chosen `days`, where
/// `z` is each stock's returns standardized with the same weights (population
/// form). With every day and `w_t = 1/W` this is `ZᵀZ / W`.
///
/// The diagonal is 1, except for a stock whose price never moved on those
/// days: it has no variance to standardize and gets a diagonal near 0.
pub fn correlation_matrix(window: &[Vec<f64>], days: &[usize], weights: &[f64]) -> DMatrix<f64> {
    let n = window[0].len();
    // Rows are `√w_t · z_t`, so that `C` is `ZᵀZ`.
    let mut z = DMatrix::zeros(days.len(), n);
    for i in 0..n {
        let col: Vec<f64> = days.iter().map(|&t| window[t][i]).collect();
        let m: f64 = col.iter().zip(weights).map(|(v, w)| w * v).sum();
        let var: f64 = col
            .iter()
            .zip(weights)
            .map(|(v, w)| w * (v - m) * (v - m))
            .sum();
        let s = var.sqrt().max(STD_FLOOR);
        for (row, (v, w)) in col.iter().zip(weights).enumerate() {
            z[(row, i)] = w.sqrt() * (v - m) / s;
        }
    }
    z.tr_mul(&z)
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
pub fn mp_bounds(n: usize, w: f64) -> (f64, f64) {
    let root_q = (n as f64 / w).sqrt();
    ((1.0 - root_q).powi(2), (1.0 + root_q).powi(2))
}

/// `None` if the weighting leaves too few days (see [`select_days`]).
///
/// The Marchenko–Pastur edge uses the effective number of days `1 / Σw²`,
/// which is the day count for equal weights and only an approximation for
/// exponential ones.
pub fn window_stats(window: &[Vec<f64>], weighting: Weighting) -> Option<WindowStats> {
    let n = window[0].len();
    let (days, weights) = select_days(window, weighting)?;
    let eigs = eigenvalues_desc(correlation_matrix(window, &days, &weights));
    let total: f64 = eigs.iter().sum();
    let effective_days = 1.0 / weights.iter().map(|w| w * w).sum::<f64>();
    let (_, mp_upper) = mp_bounds(n, effective_days);
    let k = (n / 5).max(1);
    Some(WindowStats {
        entropy: entropy(&eigs),
        market_mode_share: eigs[0] / total,
        n_signal_eigs: eigs.iter().filter(|&&l| l > mp_upper).count(),
        mp_upper,
        absorption_ratio: eigs[..k].iter().sum::<f64>() / total,
    })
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

/// [`trailing_z`] for a series with gaps: the baseline is the previous
/// `lookback` days that have a value, and a missing day gets no z-score.
pub fn trailing_z_present(x: &[Option<f64>], lookback: usize) -> Vec<Option<f64>> {
    let present: Vec<f64> = x.iter().flatten().copied().collect();
    let mut z = trailing_z(&present, lookback).into_iter();
    x.iter()
        .map(|v| v.and_then(|_| z.next().flatten()))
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
        let (lo, hi) = mp_bounds(50, 50.0);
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
        let (days, weights) = select_days(&window, Weighting::default()).unwrap();
        let c = correlation_matrix(&window, &days, &weights);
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
                .map(|d| {
                    let w = &returns[d - window..d];
                    window_stats(w, Weighting::default()).unwrap().entropy
                })
                .collect();
            mean(&values)
        };
        assert!(mean_entropy(1119..=1149) < mean_entropy(400..=999));
    }

    /// Three stocks over `n` days with no special structure.
    fn wavy(n: usize) -> Vec<Vec<f64>> {
        (0..n)
            .map(|t| {
                let t = t as f64;
                vec![t.sin(), (t * 0.7).sin() + 0.3 * t.sin(), (t * 1.9).cos()]
            })
            .collect()
    }

    fn max_gap(a: &DMatrix<f64>, b: &DMatrix<f64>) -> f64 {
        (a - b).abs().max()
    }

    fn ewma(halflife: f64) -> Weighting {
        Weighting {
            halflife: Some(halflife),
            downside: false,
        }
    }

    fn corr(window: &[Vec<f64>], weighting: Weighting) -> DMatrix<f64> {
        let (days, weights) = select_days(window, weighting).unwrap();
        correlation_matrix(window, &days, &weights)
    }

    #[test]
    fn ewma_weights_sum_to_one_and_halve() {
        let window = wavy(88);
        let (days, w) = select_days(&window, ewma(30.0)).unwrap();
        assert_eq!(days.len(), 88);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((w[87 - 30] / w[87] - 0.5).abs() < 1e-12);
        let c = corr(&window, ewma(30.0));
        for i in 0..3 {
            assert!((c[(i, i)] - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn ewma_with_huge_halflife_matches_the_flat_window() {
        let window = wavy(88);
        let flat = corr(&window, Weighting::default());
        assert!(max_gap(&corr(&window, ewma(1e12)), &flat) < 1e-9);
        // A short half-life must differ, or the test above proves nothing.
        assert!(max_gap(&corr(&window, ewma(5.0)), &flat) > 1e-3);
    }

    /// `down` days where both stocks fall, then `up` days where both rise.
    fn two_sided(down: usize, up: usize) -> Vec<Vec<f64>> {
        let fall = (0..down).map(|t| {
            let t = t as f64;
            vec![-2.0 + t.sin(), -2.0 + (t * 1.7).sin()]
        });
        let rise = (0..up).map(|t| {
            let v = 2.0 + (t as f64).sin();
            vec![v, v]
        });
        fall.chain(rise).collect()
    }

    #[test]
    fn downside_keeps_only_days_the_portfolio_fell() {
        let down = Weighting {
            halflife: None,
            downside: true,
        };
        let window = two_sided(40, 40);
        let (days, weights) = select_days(&window, down).unwrap();
        assert_eq!(days, (0..40).collect::<Vec<_>>());
        assert!((weights.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        // Same answer as if the rising days had never existed.
        let only_down = corr(&window[..40], Weighting::default());
        assert!(max_gap(&corr(&window, down), &only_down) < 1e-12);
    }

    #[test]
    fn downside_needs_thirty_down_days() {
        let down = Weighting {
            halflife: None,
            downside: true,
        };
        assert!(window_stats(&two_sided(29, 60), down).is_none());
        assert!(window_stats(&two_sided(30, 60), down).is_some());
    }

    #[test]
    fn downside_and_ewma_age_days_by_position_in_the_window() {
        let both = Weighting {
            halflife: Some(10.0),
            downside: true,
        };
        // Rising days after the falls still age the falls.
        let (days, w) = select_days(&two_sided(40, 20), both).unwrap();
        assert_eq!(days.len(), 40);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((w[29] / w[39] - 0.5).abs() < 1e-12);
    }

    #[test]
    fn trailing_z_skips_missing_values() {
        let x = [
            Some(1.0),
            None,
            Some(3.0),
            Some(1.0),
            None,
            Some(3.0),
            Some(4.0),
        ];
        let z = trailing_z_present(&x, 4);
        assert!(z[..6].iter().all(Option::is_none));
        assert!((z[6].unwrap() - 2.0).abs() < 1e-12);
    }
}
