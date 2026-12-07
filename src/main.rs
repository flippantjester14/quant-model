//! `quantum_stress`: a quantum-inspired market stress detector. A research
//! tool, not a trading system.

mod calibrate;
mod data;
mod events;
mod quantum;
mod synthetic;

use std::error::Error;
use std::io::Write;
use std::ops::RangeInclusive;
use std::path::Path;
use std::process::ExitCode;

use data::Prices;
use quantum::{Weighting, WindowStats};

const USAGE: &str = "usage:
  quantum_stress demo
  quantum_stress synth <out.csv> [n_stocks]
  quantum_stress calibrate [--seeds 200] [--target-fa 2.0]
  quantum_stress run <prices.csv> [--window max(60,2N)] [--lookback 250] [--z 2.0] [--out signals.csv]
                     [--from YYYY-MM-DD] [--to YYYY-MM-DD] [--events events.csv]
                     [--ewma-halflife H] [--downside]";

const DEMO_STOCKS: usize = 30;
const DEMO_SEED: u64 = 42;
#[derive(Clone, Copy)]
struct Config {
    window: usize,
    lookback: usize,
    z: f64,
    weighting: Weighting,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            window: 60,
            lookback: 250,
            z: 2.0,
            weighting: Weighting::default(),
        }
    }
}

/// Trailing z-scores of one day. `None` until `lookback` values exist.
#[derive(Clone, Copy)]
struct ZScores {
    entropy: Option<f64>,
    index_vol: Option<f64>,
    stock_vol: Option<f64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Rule {
    Entropy,
    IndexVol,
    StockVol,
    /// Entropy and index volatility must agree.
    Combined,
}

/// In declaration order, so `rule as usize` indexes `Signal::alarms`.
const RULES: [Rule; 4] = [
    Rule::Entropy,
    Rule::IndexVol,
    Rule::StockVol,
    Rule::Combined,
];

impl Rule {
    /// Name used in reports and as the output CSV column.
    fn name(self) -> &'static str {
        match self {
            Rule::Entropy => "entropy_alarm",
            Rule::IndexVol => "index_vol_alarm",
            Rule::StockVol => "stock_vol_alarm",
            Rule::Combined => "combined_alarm",
        }
    }

    /// Whether the rule is in alarm at threshold `t`.
    fn fires(self, z: &ZScores, t: f64) -> bool {
        let entropy_low = z.entropy.is_some_and(|v| v < -t);
        let index_above = |t: f64| z.index_vol.is_some_and(|v| v > t);
        match self {
            Rule::Entropy => entropy_low,
            Rule::IndexVol => index_above(t),
            Rule::StockVol => z.stock_vol.is_some_and(|v| v > t),
            Rule::Combined => entropy_low && index_above(t / 2.0),
        }
    }
}

/// One output row: everything known at the close of the window's last day.
struct Signal {
    date: String,
    /// `None` only with `--downside`, when the window has too few down days.
    stats: Option<WindowStats>,
    index_vol: f64,
    avg_stock_vol: f64,
    z: ZScores,
    /// In the order of [`RULES`].
    alarms: [bool; 4],
}

fn detect(prices: &Prices, cfg: Config) -> Result<Vec<Signal>, Box<dyn Error>> {
    let returns = data::log_returns(&prices.rows);
    let needed = cfg.window.saturating_add(cfg.lookback);
    if returns.len() < needed {
        return Err(format!(
            "not enough data: {} return days, but window + lookback = {needed}",
            returns.len()
        )
        .into());
    }

    let windows: Vec<&[Vec<f64>]> = returns.windows(cfg.window).collect();
    let stats: Vec<Option<WindowStats>> = windows
        .iter()
        .map(|w| quantum::window_stats(w, cfg.weighting))
        .collect();
    let index_vol: Vec<f64> = windows.iter().map(|w| quantum::index_vol(w)).collect();
    let stock_vol: Vec<f64> = windows.iter().map(|w| quantum::avg_stock_vol(w)).collect();

    let entropy: Vec<Option<f64>> = stats.iter().map(|s| s.map(|s| s.entropy)).collect();
    let entropy_z = quantum::trailing_z_present(&entropy, cfg.lookback);
    let index_vol_z = quantum::trailing_z(&index_vol, cfg.lookback);
    let stock_vol_z = quantum::trailing_z(&stock_vol, cfg.lookback);

    Ok(stats
        .into_iter()
        .enumerate()
        .map(|(i, stats)| {
            let z = ZScores {
                entropy: entropy_z[i],
                index_vol: index_vol_z[i],
                stock_vol: stock_vol_z[i],
            };
            Signal {
                // Window `i` ends on return `i + window - 1`, which is price
                // day `i + window`.
                date: prices.dates[i + cfg.window].clone(),
                stats,
                index_vol: index_vol[i],
                avg_stock_vol: stock_vol[i],
                z,
                alarms: RULES.map(|rule| rule.fires(&z, cfg.z)),
            }
        })
        .collect())
}

/// Runs of consecutive alarm days, as ranges of positions in `alarms`.
fn episodes(alarms: impl IntoIterator<Item = bool>) -> Vec<RangeInclusive<usize>> {
    let mut found: Vec<RangeInclusive<usize>> = Vec::new();
    for (i, _) in alarms.into_iter().enumerate().filter(|(_, on)| *on) {
        match found.last_mut() {
            Some(run) if *run.end() + 1 == i => *run = *run.start()..=i,
            _ => found.push(i..=i),
        }
    }
    found
}

fn rule_episodes(signals: &[Signal], rule: Rule) -> Vec<RangeInclusive<usize>> {
    episodes(signals.iter().map(|s| s.alarms[rule as usize]))
}

fn write_signals(path: &Path, signals: &[Signal]) -> Result<(), Box<dyn Error>> {
    let opt = |v: Option<f64>| v.map_or(String::new(), |v| format!("{v:.6}"));
    let mut out = data::create_file(path)?;
    writeln!(
        out,
        "date,entropy,entropy_z,market_mode_share,n_signal_eigs,mp_upper,absorption_ratio,\
         index_vol,index_vol_z,avg_stock_vol,avg_stock_vol_z,{}",
        RULES.map(Rule::name).join(",")
    )?;
    for s in signals {
        // Dates come from user input, so quote them if they need it.
        let date = if s.date.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", s.date.replace('"', "\"\""))
        } else {
            s.date.clone()
        };
        let spectral = match &s.stats {
            Some(w) => format!(
                "{:.6},{},{:.6},{},{:.6},{:.6}",
                w.entropy,
                opt(s.z.entropy),
                w.market_mode_share,
                w.n_signal_eigs,
                w.mp_upper,
                w.absorption_ratio
            ),
            None => ",,,,,".to_owned(),
        };
        writeln!(
            out,
            "{date},{spectral},{:.6},{},{:.6},{},{}",
            s.index_vol,
            opt(s.z.index_vol),
            s.avg_stock_vol,
            opt(s.z.stock_vol),
            s.alarms.map(|a| a.to_string()).join(","),
        )?;
    }
    out.flush()?;
    Ok(())
}

fn demo() -> Result<(), Box<dyn Error>> {
    let cfg = Config::default();
    let prices_path = Path::new("data/synthetic_prices.csv");
    let signals_path = Path::new("data/synthetic_signals.csv");

    // Run on the file just written, so the demo exercises the same path as `run`.
    data::write_prices(prices_path, &synthetic::generate(DEMO_STOCKS, DEMO_SEED))?;
    let prices = data::load_prices(prices_path)?;
    let signals = detect(&prices, cfg)?;
    write_signals(signals_path, &signals)?;

    println!(
        "config: N={} stocks, {} days, W={}, L={}, Z={:.1} (seed {DEMO_SEED})",
        prices.tickers.len(),
        prices.rows.len(),
        cfg.window,
        cfg.lookback,
        cfg.z
    );
    print_phase_table(&signals, cfg);
    print_alarm_report(&signals, cfg);
    println!(
        "\nwrote {} and {}",
        prices_path.display(),
        signals_path.display()
    );
    println!("Synthetic data only: this checks the code, and says nothing about real markets.");
    Ok(())
}

fn print_phase_table(signals: &[Signal], cfg: Config) {
    use synthetic::{CRASH_START, RECOVERY_START};
    // `signals[i]` is the window ending on day `i + window`.
    let phases = [
        ("calm", 400..=999),
        ("end of herding", 1055..=1059),
        ("crash", CRASH_START + cfg.window - 1..=RECOVERY_START - 1),
    ];

    println!(
        "\n{:<15} {:>11} {:>8} {:>12} {:>10} {:>14}",
        "phase", "end days", "entropy", "market_mode", "index_vol", "avg_stock_vol"
    );
    for (name, days) in phases {
        let rows = &signals[days.start() - cfg.window..=days.end() - cfg.window];
        let avg = |f: fn(&Signal) -> f64| rows.iter().map(f).sum::<f64>() / rows.len() as f64;
        println!(
            "{name:<15} {:>11} {:>8.3} {:>12.3} {:>9.1}% {:>13.1}%",
            format!("{}-{}", days.start(), days.end()),
            avg(|s| s.stats.map_or(f64::NAN, |w| w.entropy)),
            avg(|s| s.stats.map_or(f64::NAN, |w| w.market_mode_share)),
            avg(|s| s.index_vol) * 100.0,
            avg(|s| s.avg_stock_vol) * 100.0,
        );
    }
}

fn print_alarm_report(signals: &[Signal], cfg: Config) {
    use synthetic::{CRASH_START, HERDING_START};
    let day = |i: usize| i + cfg.window;
    let herding = HERDING_START - cfg.window;

    println!(
        "\nalarms (crash starts on day {CRASH_START}; negative = early warning; \
         false alarms counted over days {}-{})",
        day(cfg.lookback),
        HERDING_START - 1
    );
    println!(
        "{:<16} {:>15} {:>15} {:>21}",
        "rule", "first >= 1000", "vs crash start", "false-alarm episodes"
    );
    let mut notes = Vec::new();
    for rule in RULES {
        let name = rule.name();
        let runs = rule_episodes(signals, rule);
        let false_alarms = runs.iter().filter(|r| *r.start() < herding).count();
        let first = (herding..signals.len()).find(|&i| signals[i].alarms[rule as usize]);
        let (first_text, lead_text) = match first {
            Some(i) => (
                format!("day {}", day(i)),
                format!("{:+} days", day(i) as i64 - CRASH_START as i64),
            ),
            None => ("never".into(), "-".into()),
        };
        println!("{name:<16} {first_text:>15} {lead_text:>15} {false_alarms:>21}");

        // An alarm already on when herding starts is not a detection of it.
        if let Some(run) = runs
            .iter()
            .find(|r| *r.start() < herding && *r.end() >= herding)
        {
            notes.push(format!(
                "note: {name} was already on since day {} (a false-alarm episode), so its \
                 first day above is not a fresh detection",
                day(*run.start())
            ));
        }
    }
    for note in notes {
        println!("{note}");
    }

    let first = |rule: Rule| (herding..signals.len()).find(|&i| signals[i].alarms[rule as usize]);
    let verdict = match (first(Rule::Entropy), first(Rule::StockVol)) {
        (Some(e), Some(v)) if e < v => format!("fired {} days BEFORE", v - e),
        (Some(e), Some(v)) if e > v => format!("fired {} days AFTER", e - v),
        (Some(_), Some(_)) => "fired the same day as".into(),
        (Some(_), None) => "fired, unlike".into(),
        (None, Some(_)) => "never fired, unlike".into(),
        (None, None) => "never fired, and neither did".into(),
    };
    println!("\nresult: entropy_alarm {verdict} stock_vol_alarm.");
}

fn synth(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (path, n) = match args {
        [path] => (path, DEMO_STOCKS),
        [path, n] => (
            path,
            n.parse()
                .map_err(|_| format!("n_stocks must be a whole number, got '{n}'"))?,
        ),
        _ => return Err(USAGE.into()),
    };
    // Above 1000 the file is far larger than the detector is meant for.
    if !(2..=1000).contains(&n) {
        return Err("n_stocks must be between 2 and 1000".into());
    }
    data::write_prices(Path::new(path), &synthetic::generate(n, DEMO_SEED))?;
    println!("wrote {path}: {n} stocks, {} days", synthetic::DAYS);
    Ok(())
}

/// Options of the `run` command.
struct RunArgs<'a> {
    input: &'a str,
    out: &'a str,
    /// `None` means [`default_window`].
    window: Option<usize>,
    lookback: usize,
    z: f64,
    from: Option<&'a str>,
    to: Option<&'a str>,
    events: Option<&'a str>,
    weighting: Weighting,
}

/// At least 60 days, and at least two per stock so the correlation matrix is
/// full rank.
fn default_window(n_stocks: usize) -> usize {
    Config::default().window.max(2 * n_stocks)
}

/// Split `--flag value` pairs.
fn flag_pairs(args: &[String]) -> Result<Vec<(&str, &str)>, Box<dyn Error>> {
    args.chunks(2)
        .map(|pair| match pair {
            [flag, value] => Ok((flag.as_str(), value.as_str())),
            _ => Err(format!("{} needs a value\n{USAGE}", pair[0]).into()),
        })
        .collect()
}

fn parse_value<T: std::str::FromStr>(flag: &str, value: &str) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("invalid value for {flag}: '{value}'"))
}

fn parse_run(args: &[String]) -> Result<RunArgs<'_>, Box<dyn Error>> {
    let (input, flags) = args.split_first().ok_or(USAGE)?;
    let defaults = Config::default();
    let mut run = RunArgs {
        input,
        out: "signals.csv",
        window: None,
        lookback: defaults.lookback,
        z: defaults.z,
        from: None,
        to: None,
        events: None,
        weighting: Weighting::default(),
    };
    let mut rest = flags;
    while let Some((flag, tail)) = rest.split_first() {
        // The only option without a value.
        if flag == "--downside" {
            run.weighting.downside = true;
            rest = tail;
            continue;
        }
        let (value, tail) = tail
            .split_first()
            .ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        rest = tail;
        let (flag, value) = (flag.as_str(), value.as_str());
        match flag {
            "--ewma-halflife" => run.weighting.halflife = Some(parse_value(flag, value)?),
            "--window" => run.window = Some(parse_value(flag, value)?),
            "--lookback" => run.lookback = parse_value(flag, value)?,
            "--z" => run.z = parse_value(flag, value)?,
            "--out" => run.out = value,
            "--from" => run.from = Some(value),
            "--to" => run.to = Some(value),
            "--events" => run.events = Some(value),
            _ => return Err(format!("unknown option {flag}\n{USAGE}").into()),
        }
    }
    if run.window.is_some_and(|w| w < 2) || run.lookback < 2 {
        return Err("--window and --lookback must be at least 2".into());
    }
    if run
        .weighting
        .halflife
        .is_some_and(|h| !(h.is_finite() && h > 0.0))
    {
        return Err("--ewma-halflife must be a positive number".into());
    }
    if !(run.z.is_finite() && run.z > 0.0) {
        return Err("--z must be a positive number".into());
    }
    Ok(run)
}

fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let args = parse_run(args)?;
    let (input, out) = (Path::new(args.input), Path::new(args.out));
    if let Ok(target) = std::fs::canonicalize(out) {
        let clashes = [Some(args.input), args.events]
            .into_iter()
            .flatten()
            .any(|p| std::fs::canonicalize(p).is_ok_and(|p| p == target));
        if clashes {
            return Err("--out would overwrite an input file".into());
        }
    }
    // Read the events first, so a bad file fails before any work is done.
    let events = args
        .events
        .map(|path| events::load(Path::new(path)))
        .transpose()?;

    let mut prices = data::load_prices(input)?;
    let n = prices.tickers.len();
    println!(
        "loaded {} rows, {n} tickers ({} rows skipped)",
        prices.rows.len(),
        prices.skipped
    );
    if args.from.is_some() || args.to.is_some() {
        data::filter_dates(&mut prices, args.from, args.to)?;
        println!("kept {} rows after --from/--to", prices.rows.len());
    }

    let cfg = Config {
        window: args.window.unwrap_or_else(|| default_window(n)),
        lookback: args.lookback,
        z: args.z,
        weighting: args.weighting,
    };
    let origin = match args.window {
        Some(_) => "from --window",
        None => "default max(60, 2N)",
    };
    println!(
        "config: W={} ({origin}), L={}, Z={}",
        cfg.window, cfg.lookback, cfg.z
    );
    if let Some(h) = cfg.weighting.halflife {
        println!("correlation: exponential weights, half-life {h} days");
    }
    if cfg.weighting.downside {
        println!(
            "correlation: down days only (at least {} per window)",
            quantum::MIN_DOWN_DAYS
        );
    }
    if cfg.window <= n {
        eprintln!(
            "warning: window ({}) <= number of stocks ({n}): the correlation matrix is \
             rank-deficient",
            cfg.window
        );
    }

    let signals = detect(&prices, cfg)?;
    write_signals(out, &signals)?;
    println!("z-scores start on {}", signals[cfg.lookback].date);
    if cfg.weighting.downside {
        let missing = signals.iter().filter(|s| s.stats.is_none()).count();
        println!(
            "{missing} of {} windows have too few down days: no entropy value",
            signals.len()
        );
    }
    for rule in RULES {
        let runs = rule_episodes(&signals, rule);
        let days: usize = runs.iter().map(|r| r.end() - r.start() + 1).sum();
        println!(
            "\n{}: {days} alarm days, {} episodes",
            rule.name(),
            runs.len()
        );
        let starts: Vec<&str> = runs
            .iter()
            .take(12)
            .map(|r| signals[*r.start()].date.as_str())
            .collect();
        if !starts.is_empty() {
            println!("  first episode starts: {}", starts.join(", "));
        }
    }
    if let Some(events) = events {
        events::report(&events, &signals[cfg.lookback..])?;
    }
    println!("\nwrote {}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((cmd, [])) if cmd == "demo" => demo(),
        Some((cmd, rest)) if cmd == "synth" => synth(rest),
        Some((cmd, rest)) if cmd == "calibrate" => calibrate::command(rest),
        Some((cmd, rest)) if cmd == "run" => run(rest),
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
