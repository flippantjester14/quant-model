//! Equal-false-alarm comparison of the alarm rules on many synthetic markets.
//!
//! Rules that fire more often look "earlier" for free. Here each rule gets its
//! own threshold, chosen so that all rules raise the same number of false-alarm
//! episodes, and only then are their lead times compared.

use std::error::Error;

use crate::synthetic::{self, CRASH_START, HERDING_START};
use crate::{detect, episodes, flag_pairs, parse_value, Config, Rule, ZScores, RULES, USAGE};

const STOCKS: usize = 30;
const Z_RANGE: (f64, f64) = (1.0, 5.0);
const TRADEOFF_Z: [f64; 4] = [1.5, 2.0, 2.5, 3.0];

/// The z-scores of one synthetic market per seed. Computing them is the slow
/// part; every threshold can then be tried cheaply.
struct Sweep {
    markets: Vec<Vec<ZScores>>,
    window: usize,
}

impl Sweep {
    /// Seeds `1..=seeds`, spread over the available cores.
    fn new(seeds: u64) -> Sweep {
        let cfg = Config::default();
        let market = |seed| -> Vec<ZScores> {
            detect(&synthetic::generate(STOCKS, seed), cfg)
                .expect("synthetic market is long enough")
                .iter()
                .map(|s| s.z)
                .collect()
        };
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as u64;
        let mut markets: Vec<(u64, Vec<ZScores>)> = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..threads)
                .map(|first| {
                    scope.spawn(move || {
                        (first + 1..=seeds)
                            .step_by(threads as usize)
                            .map(|seed| (seed, market(seed)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|w| w.join().expect("worker panicked"))
                .collect()
        });
        markets.sort_by_key(|(seed, _)| *seed);
        Sweep {
            markets: markets.into_iter().map(|(_, z)| z).collect(),
            window: cfg.window,
        }
    }

    /// Position of the first herding day in each z series.
    fn herding(&self) -> usize {
        HERDING_START - self.window
    }

    /// Mean per market of (episodes, alarm days) before herding. All of these
    /// are false alarms.
    fn false_alarms(&self, rule: Rule, t: f64) -> (f64, f64) {
        let (mut count, mut days) = (0, 0);
        for market in &self.markets {
            let calm = market[..self.herding()].iter().map(|z| rule.fires(z, t));
            let runs = episodes(calm);
            count += runs.len();
            days += runs.iter().map(|r| r.end() - r.start() + 1).sum::<usize>();
        }
        let n = self.markets.len() as f64;
        (count as f64 / n, days as f64 / n)
    }

    /// Bisect for the threshold giving `target` mean false-alarm episodes.
    ///
    /// The mean moves in steps of `1 / seeds`, so the result is the threshold
    /// at the step where it drops to `target` or below. `None` if the target is
    /// not bracketed by [`Z_RANGE`].
    fn calibrate(&self, rule: Rule, target: f64) -> Option<f64> {
        let (mut lo, mut hi) = Z_RANGE;
        let fa = |t| self.false_alarms(rule, t).0;
        if fa(lo) < target || fa(hi) > target {
            return None;
        }
        while hi - lo > 1e-4 {
            let mid = (lo + hi) / 2.0;
            if fa(mid) > target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(hi)
    }

    /// Per market: the first alarm day on or after the start of herding.
    fn first_alarms(&self, rule: Rule, t: f64) -> Vec<Option<usize>> {
        self.markets
            .iter()
            .map(|market| {
                (self.herding()..market.len())
                    .find(|&i| rule.fires(&market[i], t))
                    .map(|i| i + self.window)
            })
            .collect()
    }

    /// Markets where an alarm that began before herding was still on when it
    /// started.
    fn carried_over(&self, rule: Rule, t: f64) -> usize {
        let h = self.herding();
        self.markets
            .iter()
            .filter(|m| rule.fires(&m[h - 1], t) && rule.fires(&m[h], t))
            .count()
    }
}

/// `p`-th quantile (0 to 1) of lead vs crash start, over markets that alarmed.
fn lead_quantile(firsts: &[Option<usize>], p: f64) -> Option<i64> {
    let mut leads: Vec<i64> = firsts
        .iter()
        .flatten()
        .map(|&d| d as i64 - CRASH_START as i64)
        .collect();
    leads.sort_unstable();
    let last = leads.len().checked_sub(1)?;
    Some(leads[(last as f64 * p).round() as usize])
}

fn signed(v: Option<i64>) -> String {
    v.map_or("-".into(), |v| format!("{v:+}"))
}

/// How often `a` alarmed [earlier than, together with, later than] `b`.
/// Never alarming counts as later than any day.
fn head_to_head(a: &[Option<usize>], b: &[Option<usize>]) -> [usize; 3] {
    let mut counts = [0; 3];
    for (a, b) in a.iter().zip(b) {
        let key = |d: &Option<usize>| d.unwrap_or(usize::MAX);
        counts[(key(a).cmp(&key(b)) as i8 + 1) as usize] += 1;
    }
    counts
}

fn parse(args: &[String]) -> Result<(u64, f64), Box<dyn Error>> {
    let (mut seeds, mut target) = (200_u64, 2.0_f64);
    for (flag, value) in flag_pairs(args)? {
        match flag {
            "--seeds" => seeds = parse_value(flag, value)?,
            "--target-fa" => target = parse_value(flag, value)?,
            _ => return Err(format!("unknown option {flag}\n{USAGE}").into()),
        }
    }
    if !(1..=10_000).contains(&seeds) {
        return Err("--seeds must be between 1 and 10000".into());
    }
    if !(target.is_finite() && target > 0.0) {
        return Err("--target-fa must be a positive number".into());
    }
    Ok((seeds, target))
}

pub fn command(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (seeds, target) = parse(args)?;
    let cfg = Config::default();
    println!(
        "calibrate: {seeds} synthetic markets, N={STOCKS}, W={}, L={}",
        cfg.window, cfg.lookback
    );
    println!(
        "false alarms: days {}-{}; lead = first alarm day from {HERDING_START} minus crash \
         start {CRASH_START} (negative = early)",
        cfg.window + cfg.lookback,
        HERDING_START - 1
    );
    let sweep = Sweep::new(seeds);

    println!("\nthresholds giving {target} false-alarm episodes per market");
    println!(
        "{:<16} {:>6} {:>9} {:>6} {:>7} {:>5} {:>5} {:>13} {:>11}",
        "rule", "Z", "false eps", "days", "median", "p10", "p90", "before crash", "already on"
    );
    let mut calibrated = Vec::new();
    for rule in RULES {
        let Some(t) = sweep.calibrate(rule, target) else {
            println!(
                "{:<16} target not reachable with Z in [{}, {}]",
                rule.name(),
                Z_RANGE.0,
                Z_RANGE.1
            );
            continue;
        };
        let (count, days) = sweep.false_alarms(rule, t);
        let firsts = sweep.first_alarms(rule, t);
        let before = firsts
            .iter()
            .filter(|d| d.is_some_and(|d| d < CRASH_START))
            .count();
        println!(
            "{:<16} {t:>6.3} {count:>9.2} {days:>6.1} {:>7} {:>5} {:>5} {:>12.1}% {:>11}",
            rule.name(),
            signed(lead_quantile(&firsts, 0.5)),
            signed(lead_quantile(&firsts, 0.1)),
            signed(lead_quantile(&firsts, 0.9)),
            100.0 * before as f64 / seeds as f64,
            sweep.carried_over(rule, t),
        );
        let never = firsts.iter().filter(|d| d.is_none()).count();
        if never > 0 {
            println!("  ({never} markets never alarmed; they are left out of the quantiles)");
        }
        calibrated.push((rule, firsts));
    }
    println!("days = mean false-alarm days per market");
    println!("already on = markets still in a pre-herding alarm on day {HERDING_START}");

    println!("\nhead to head at those thresholds (markets: earlier / tie / later)");
    let pairs = [
        (Rule::Entropy, Rule::IndexVol),
        (Rule::Entropy, Rule::StockVol),
        (Rule::Combined, Rule::IndexVol),
        (Rule::Combined, Rule::StockVol),
        (Rule::Combined, Rule::Entropy),
    ];
    let find = |rule| calibrated.iter().find(|(r, _)| *r == rule).map(|(_, f)| f);
    for (a, b) in pairs {
        if let (Some(fa), Some(fb)) = (find(a), find(b)) {
            let [earlier, tie, later] = head_to_head(fa, fb);
            println!(
                "{:<16} vs {:<16} {earlier:>5} / {tie:>5} / {later:>5}",
                a.name(),
                b.name()
            );
        }
    }

    println!("\ntradeoff: mean false-alarm episodes | median lead");
    print!("{:<4}", "Z");
    for rule in RULES {
        print!(" {:>16}", rule.name());
    }
    println!();
    for t in TRADEOFF_Z {
        print!("{t:<4.1}");
        for rule in RULES {
            let cell = format!(
                "{:.2} | {}",
                sweep.false_alarms(rule, t).0,
                signed(lead_quantile(&sweep.first_alarms(rule, t), 0.5))
            );
            print!(" {cell:>16}");
        }
        println!();
    }
    println!("\nSynthetic data only: this says nothing about real markets.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_threshold_gives_fewer_false_alarms() {
        let sweep = Sweep::new(8);
        for rule in RULES {
            let counts: Vec<(f64, f64)> = [1.5, 2.0, 2.5, 3.0, 3.5]
                .map(|t| sweep.false_alarms(rule, t))
                .to_vec();
            for w in counts.windows(2) {
                assert!(w[1].0 <= w[0].0, "{} episodes {counts:?}", rule.name());
                assert!(w[1].1 <= w[0].1, "{} days {counts:?}", rule.name());
            }
        }
    }

    #[test]
    fn calibration_hits_the_target() {
        let sweep = Sweep::new(8);
        for rule in RULES {
            let t = sweep.calibrate(rule, 2.0).expect("target in range");
            // At the returned threshold the target is met, just below it is not.
            assert!(sweep.false_alarms(rule, t).0 <= 2.0);
            assert!(sweep.false_alarms(rule, t - 2e-4).0 > 2.0);
        }
        assert!(sweep.calibrate(Rule::Entropy, 1000.0).is_none());
    }

    #[test]
    fn head_to_head_treats_never_as_latest() {
        let a = [Some(1), Some(5), None, None, Some(9)];
        let b = [Some(2), Some(5), Some(3), None, Some(4)];
        assert_eq!(head_to_head(&a, &b), [1, 2, 2]);
    }
}
