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

/// Days since 1970-01-01 for a valid `YYYY-MM-DD` date, else `None`.
pub fn day_number(s: &str) -> Option<i64> {
    if !is_iso_date(s) {
        return None;
    }
    let y: i64 = s[0..4].parse().ok()?;
    let m: i64 = s[5..7].parse().ok()?;
    let d: i64 = s[8..10].parse().ok()?;
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let month_len = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if !(1..=month_len).contains(&d) {
        return None;
    }
    // Count years from March, so the leap day is the last day of the year.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let day_of_year = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

/// Keep only the rows dated within `[from, to]`, both inclusive.
///
/// This drops data before the detector sees it, so the first window and
/// lookback after `from` are used up as warm-up.
pub fn filter_dates(
    prices: &mut Prices,
    from: Option<&str>,
    to: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    let bound = |flag: &str, value: Option<&str>| {
        value
            .map(|v| {
                day_number(v).ok_or_else(|| format!("{flag} must be a YYYY-MM-DD date, got '{v}'"))
            })
            .transpose()
    };
    let from = bound("--from", from)?.unwrap_or(i64::MIN);
    let to = bound("--to", to)?.unwrap_or(i64::MAX);
    if from > to {
        return Err("--from is after --to".into());
    }

    let keep = prices
        .dates
        .iter()
        .map(|d| {
            day_number(d)
                .map(|day| (from..=to).contains(&day))
                .ok_or_else(|| format!("--from/--to need YYYY-MM-DD dates in the CSV, got '{d}'"))
        })
        .collect::<Result<Vec<bool>, _>>()?;
    let mut flags = keep.iter();
    prices.dates.retain(|_| flags.next() == Some(&true));
    let mut flags = keep.iter();
    prices.rows.retain(|_| flags.next() == Some(&true));
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Prices {
        let dates = ["2019-12-31", "2020-01-01", "2020-02-29", "2020-03-01"];
        Prices {
            tickers: vec!["A".into(), "B".into()],
            dates: dates.map(String::from).to_vec(),
            rows: (1..=4).map(|i| vec![f64::from(i); 2]).collect(),
            skipped: 0,
        }
    }

    #[test]
    fn day_numbers_follow_the_calendar() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2000-03-01"), Some(11_017));
        let gap = |a, b| day_number(b).unwrap() - day_number(a).unwrap();
        assert_eq!(gap("2020-02-28", "2020-03-01"), 2);
        assert_eq!(gap("2021-02-28", "2021-03-01"), 1);
        assert_eq!(gap("2019-12-31", "2020-01-01"), 1);
        for bad in [
            "2021-02-29",
            "2020-13-01",
            "2020-04-31",
            "day0001",
            "2020-1-1",
        ] {
            assert_eq!(day_number(bad), None, "{bad}");
        }
    }

    #[test]
    fn date_filters_are_inclusive_and_keep_rows_aligned() {
        let mut p = sample();
        filter_dates(&mut p, Some("2020-01-01"), Some("2020-02-29")).unwrap();
        assert_eq!(p.dates, ["2020-01-01", "2020-02-29"]);
        assert_eq!(p.rows, [vec![2.0; 2], vec![3.0; 2]]);

        let mut p = sample();
        filter_dates(&mut p, Some("2020-01-02"), None).unwrap();
        assert_eq!(p.dates, ["2020-02-29", "2020-03-01"]);

        let mut p = sample();
        filter_dates(&mut p, None, Some("2019-12-31")).unwrap();
        assert_eq!(p.rows, [vec![1.0; 2]]);
    }

    #[test]
    fn date_filters_reject_bad_input() {
        assert!(filter_dates(&mut sample(), Some("01-01-2020"), None).is_err());
        assert!(filter_dates(&mut sample(), Some("2020-03-01"), Some("2020-01-01")).is_err());
        let mut p = sample();
        p.dates[0] = "day0000".into();
        assert!(filter_dates(&mut p, Some("2020-01-01"), None).is_err());
    }
}
