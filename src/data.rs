//! CSV loading and log returns.

use std::error::Error;
use std::io::{BufWriter, Write};
use std::path::Path;

/// A wide price table: one row per trading day, one column per ticker.
pub struct Prices {
    pub tickers: Vec<String>,
    pub dates: Vec<String>,
    /// `rows[t][i]` is the price of ticker `i` on day `t`.
    pub rows: Vec<Vec<f64>>,
    /// Number of input rows dropped for missing or invalid prices.
    pub skipped: usize,
}

/// Load `date,TICKER1,TICKER2,...`. Rows must be in chronological order.
///
/// A row is skipped if it has the wrong number of fields, or any price is
/// missing, non-numeric, non-finite or not positive. The return that follows a
/// skipped row therefore spans more than one day.
///
/// If every date looks like `YYYY-MM-DD`, they must be strictly increasing:
/// a newest-first export would otherwise turn the trailing z-score into
/// look-ahead. Other date formats are not checked.
pub fn load_prices(path: &Path) -> Result<Prices, Box<dyn Error>> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;

    let headers = reader.headers()?.clone();
    if headers.len() < 3 {
        return Err("need a date column and at least 2 ticker columns".into());
    }
    let tickers: Vec<String> = headers.iter().skip(1).map(str::to_owned).collect();

    let mut dates = Vec::new();
    let mut rows = Vec::new();
    let mut skipped = 0;
    for record in reader.records() {
        let record = record?;
        let prices: Option<Vec<f64>> = (record.len() == headers.len())
            .then(|| {
                record
                    .iter()
                    .skip(1)
                    .map(|s| s.parse::<f64>().ok().filter(|p| p.is_finite() && *p > 0.0))
                    .collect()
            })
            .flatten();
        match prices {
            Some(p) => {
                dates.push(record[0].to_owned());
                rows.push(p);
            }
            None => skipped += 1,
        }
    }

    if dates.iter().all(|d| is_iso_date(d)) && dates.windows(2).any(|w| w[0] >= w[1]) {
        return Err("dates must be strictly increasing (oldest first, no duplicates)".into());
    }

    Ok(Prices {
        tickers,
        dates,
        rows,
        skipped,
    })
}

fn is_iso_date(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

/// Create (or truncate) an output file, making parent directories as needed.
pub fn create_file(path: &Path) -> Result<BufWriter<std::fs::File>, Box<dyn Error>> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let file =
        std::fs::File::create(path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(BufWriter::new(file))
}

/// Write prices in the same wide format that [`load_prices`] reads.
pub fn write_prices(path: &Path, prices: &Prices) -> Result<(), Box<dyn Error>> {
    let mut out = create_file(path)?;
    writeln!(out, "date,{}", prices.tickers.join(","))?;
    for (date, row) in prices.dates.iter().zip(&prices.rows) {
        write!(out, "{date}")?;
        for p in row {
            write!(out, ",{p:.6}")?;
        }
        writeln!(out)?;
    }
    out.flush()?;
    Ok(())
}

/// `r_i(t) = ln(P_i(t) / P_i(t-1))`. Element `t` of the result belongs to
/// price day `t + 1`.
pub fn log_returns(rows: &[Vec<f64>]) -> Vec<Vec<f64>> {
    rows.windows(2)
        .map(|w| {
            w[1].iter()
                .zip(&w[0])
                .map(|(now, prev)| (now / prev).ln())
                .collect()
        })
        .collect()
}
