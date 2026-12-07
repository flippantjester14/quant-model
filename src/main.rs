//! `quantum_stress`: a quantum-inspired market stress detector. A research
//! tool, not a trading system.

mod data;
mod quantum;
mod synthetic;

use std::error::Error;
use std::io::Write;
use std::ops::RangeInclusive;
use std::path::Path;
use std::process::ExitCode;

use data::Prices;
use quantum::WindowStats;

const USAGE: &str = "usage:
  quantum_stress demo
  quantum_stress synth <out.csv> [n_stocks]
  quantum_stress run <prices.csv> [--window 60] [--lookback 250] [--z 2.0] [--out signals.csv]";

const DEMO_STOCKS: usize = 30;
const DEMO_SEED: u64 = 42;
const RULES: [&str; 3] = ["entropy_alarm", "index_vol_alarm", "stock_vol_alarm"];

#[derive(Clone, Copy)]
struct Config {
    window: usize,
    lookback: usize,
    z: f64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            window: 60,
            lookback: 250,
            z: 2.0,
        }
    }
}

/// One output row: everything known at the close of the window's last day.
struct Signal {
    date: String,
    stats: WindowStats,
    entropy_z: Option<f64>,
    index_vol: f64,
    index_vol_z: Option<f64>,
    avg_stock_vol: f64,
    avg_stock_vol_z: Option<f64>,
    /// In the order of [`RULES`].
    alarms: [bool; 3],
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
    let stats: Vec<WindowStats> = windows.iter().map(|w| quantum::window_stats(w)).collect();
    let index_vol: Vec<f64> = windows.iter().map(|w| quantum::index_vol(w)).collect();
    let stock_vol: Vec<f64> = windows.iter().map(|w| quantum::avg_stock_vol(w)).collect();

    let entropy: Vec<f64> = stats.iter().map(|s| s.entropy).collect();
    let entropy_z = quantum::trailing_z(&entropy, cfg.lookback);
    let index_vol_z = quantum::trailing_z(&index_vol, cfg.lookback);
    let stock_vol_z = quantum::trailing_z(&stock_vol, cfg.lookback);

    Ok(stats
        .into_iter()
        .enumerate()
        .map(|(i, stats)| Signal {
            // Window `i` ends on return `i + window - 1`, which is price day
            // `i + window`.
            date: prices.dates[i + cfg.window].clone(),
            stats,
            entropy_z: entropy_z[i],
            index_vol: index_vol[i],
            index_vol_z: index_vol_z[i],
            avg_stock_vol: stock_vol[i],
            avg_stock_vol_z: stock_vol_z[i],
            alarms: [
                entropy_z[i].is_some_and(|z| z < -cfg.z),
                index_vol_z[i].is_some_and(|z| z > cfg.z),
                stock_vol_z[i].is_some_and(|z| z > cfg.z),
            ],
        })
        .collect())
}

/// Runs of consecutive alarm days for one rule, as index ranges into `signals`.
fn episodes(signals: &[Signal], rule: usize) -> Vec<RangeInclusive<usize>> {
    let mut found: Vec<RangeInclusive<usize>> = Vec::new();
    for (i, _) in signals.iter().enumerate().filter(|(_, s)| s.alarms[rule]) {
        match found.last_mut() {
            Some(run) if *run.end() + 1 == i => *run = *run.start()..=i,
            _ => found.push(i..=i),
        }
    }
    found
}

fn write_signals(path: &Path, signals: &[Signal]) -> Result<(), Box<dyn Error>> {
    let opt = |v: Option<f64>| v.map_or(String::new(), |v| format!("{v:.6}"));
    let mut out = data::create_file(path)?;
    writeln!(
        out,
        "date,entropy,entropy_z,market_mode_share,n_signal_eigs,mp_upper,absorption_ratio,\
         index_vol,index_vol_z,avg_stock_vol,avg_stock_vol_z,{}",
        RULES.join(",")
    )?;
    for s in signals {
        // Dates come from user input, so quote them if they need it.
        let date = if s.date.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", s.date.replace('"', "\"\""))
        } else {
            s.date.clone()
        };
        writeln!(
            out,
            "{date},{:.6},{},{:.6},{},{:.6},{:.6},{:.6},{},{:.6},{},{},{},{}",
            s.stats.entropy,
            opt(s.entropy_z),
            s.stats.market_mode_share,
            s.stats.n_signal_eigs,
            s.stats.mp_upper,
            s.stats.absorption_ratio,
            s.index_vol,
            opt(s.index_vol_z),
            s.avg_stock_vol,
            opt(s.avg_stock_vol_z),
            s.alarms[0],
            s.alarms[1],
            s.alarms[2],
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
            avg(|s| s.stats.entropy),
            avg(|s| s.stats.market_mode_share),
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
    for (rule, name) in RULES.iter().enumerate() {
        let runs = episodes(signals, rule);
        let false_alarms = runs.iter().filter(|r| *r.start() < herding).count();
        let first = (herding..signals.len()).find(|&i| signals[i].alarms[rule]);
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

    let first = |rule: usize| (herding..signals.len()).find(|&i| signals[i].alarms[rule]);
    let verdict = match (first(0), first(2)) {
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

fn parse_run(args: &[String]) -> Result<(&str, Config, &str), Box<dyn Error>> {
    let (input, flags) = args.split_first().ok_or(USAGE)?;
    let mut cfg = Config::default();
    let mut out = "signals.csv";
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        let value = flags
            .next()
            .ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        let bad = || format!("invalid value for {flag}: '{value}'");
        match flag.as_str() {
            "--window" => cfg.window = value.parse().map_err(|_| bad())?,
            "--lookback" => cfg.lookback = value.parse().map_err(|_| bad())?,
            "--z" => cfg.z = value.parse().map_err(|_| bad())?,
            "--out" => out = value,
            _ => return Err(format!("unknown option {flag}\n{USAGE}").into()),
        }
    }
    if cfg.window < 2 || cfg.lookback < 2 {
        return Err("--window and --lookback must be at least 2".into());
    }
    if !(cfg.z.is_finite() && cfg.z > 0.0) {
        return Err("--z must be a positive number".into());
    }
    Ok((input, cfg, out))
}

fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (input, cfg, out) = parse_run(args)?;
    let (input, out) = (Path::new(input), Path::new(out));
    if out.exists() && std::fs::canonicalize(out)? == std::fs::canonicalize(input)? {
        return Err("--out would overwrite the input file".into());
    }

    let prices = data::load_prices(input)?;
    let n = prices.tickers.len();
    println!(
        "loaded {} rows, {n} tickers ({} rows skipped)",
        prices.rows.len(),
        prices.skipped
    );
    if cfg.window <= n {
        eprintln!(
            "warning: window ({}) <= number of stocks ({n}): the correlation matrix is \
             rank-deficient",
            cfg.window
        );
    }

    let signals = detect(&prices, cfg)?;
    write_signals(out, &signals)?;
    println!(
        "config: W={}, L={}, Z={}; z-scores start on {}",
        cfg.window, cfg.lookback, cfg.z, signals[cfg.lookback].date
    );
    for (rule, name) in RULES.iter().enumerate() {
        let runs = episodes(&signals, rule);
        let days: usize = runs.iter().map(|r| r.end() - r.start() + 1).sum();
        println!("\n{name}: {days} alarm days, {} episodes", runs.len());
        let starts: Vec<&str> = runs
            .iter()
            .take(12)
            .map(|r| signals[*r.start()].date.as_str())
            .collect();
        if !starts.is_empty() {
            println!("  first episode starts: {}", starts.join(", "));
        }
    }
    println!("\nwrote {}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((cmd, [])) if cmd == "demo" => demo(),
        Some((cmd, rest)) if cmd == "synth" => synth(rest),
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
