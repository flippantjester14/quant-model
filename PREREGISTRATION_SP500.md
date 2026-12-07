# S&P 500 sector test: pre-registration

Committed before any S&P data was fetched. Nothing below changes after seeing
output. The detector is run exactly once.

## Universe

The nine original Select Sector SPDR ETFs: XLB, XLE, XLF, XLI, XLK, XLP, XLU,
XLV, XLY. Yahoo Finance adjusted daily closes, 2003-01-01 to the fetch date.

N = 9, so results are not comparable one-to-one with Nifty's 44 stocks:
entropy is normalized by `ln 9`, and sector funds are already diversified.

## Data handling

`scripts/fetch_sp_sectors.py` reports gaps, rows with missing prices and
one-day moves beyond ±15%. Rows with a missing price are listed and dropped
(the detector would skip them anyway). **No price is altered.** If a reported
move looks like a data error, it is noted in the results and the run is not
repeated.

## Configuration (frozen, v0.2 defaults)

```
cargo run --release -- run data/sp_sectors.csv --events data/sp_events.csv --out data/sp_signals.csv
```

Window `max(60, 2N)` = 60, lookback 250, Z = 2.0, flat window, no EWMA, no
downside filter. Rules evaluated: `entropy_alarm`, `index_vol_alarm`,
`stock_vol_alarm`. The tool still prints `combined_alarm`; it is ignored.

Analysis:

```
python scripts/event_report.py data/sp_signals.csv data/sp_events.csv --rules entropy_alarm,index_vol_alarm,stock_vol_alarm --criterion
```

## Events (S&P 500 closing peak and closing low)

```csv
name,date
2008_peak,2007-10-09
2008_low,2009-03-09
2011_peak,2011-04-29
2011_low,2011-10-03
2018_peak,2018-09-20
2018_low,2018-12-24
2020_peak,2020-02-19
2020_low,2020-03-23
2022_peak,2022-01-03
2022_low,2022-10-12
2025_peak,2025-02-19
2025_low,2025-04-08
```

## Primary test

Count the peaks with a **new** alarm: an episode starting within the 90
calendar days before the peak (the peak day excluded), not one carried over
from earlier.

## Success criterion

Entropy succeeds only if all three hold:

- **(a)** it has a new pre-peak alarm on more peaks than index vol;
- **(b)** it has no more false-alarm episodes than index vol (episodes starting
  more than 90 days from every peak and low);
- **(c)** its number of peak hits exceeds the number its chance rate predicts,
  6 × p.

The chance rate p is the share of all 90-day periods, ending on any day with
z-scores, in which an entropy episode **starts**; this matches the primary test,
which counts new alarms only. The binomial probability of at least that many
hits by chance (6 peaks, rate p, peaks treated as independent) is reported.
It is not an extra condition, because the request did not set a significance
level.

## Known weaknesses, stated in advance

- Six peaks are few. Condition (c) is weak on its own: one hit above
  expectation can easily happen by luck, which is why the binomial probability
  is reported alongside it.
- The event dates are well-known market history. The detector's output on this
  data has not been seen, but the market's behaviour around these dates is no
  secret.
- The 2020 peak and low are 33 days apart, so their periods overlap.
- Z-scores start about 310 trading days after 2003-01-01 (around mid-2004), so
  all events are covered.
- The method itself was developed on the Nifty data and the synthetic market;
  this is the first test on data not used for any choice.
